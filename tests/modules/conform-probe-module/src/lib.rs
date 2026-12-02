//! Confined-mode + async-provider Rust `conform_probe_module` conformance fixture
//! (stepSDK-plan §6.2, §7.1 R4; Fable S2 gate).
//!
//! Declares ALL five producer/runtime probes (`gate`, `publish`, `lane`, `panic`, `counts`)
//! in confined mode with `_MODULE_async_api`, exercising `!Send` module state (`Cell<u64>`),
//! G337 64-event / 1 MiB publish bounds, G338 teardown cancellation, blocking lanes with
//! queued-job cancellation and destroy join, and Q4(a) prepared `report_failure` on panic.

#[rustfmt::skip]
#[path = "../../../goldens/rendered/conform_probe_module/conform_probe_module_types.rs"]
pub mod conform_probe_module_types;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/conform_probe_module/conform_probe_module_provider.rs"]
pub mod conform_probe_module_provider;
#[rustfmt::skip]
#[path = "generated/conform_probe_module_module.rs"]
pub mod conform_probe_module_module;

/// Bridges exported C symbols (including `_MODULE_async_api`) to the confined Rust runtime.
pub type Hooks = logos_sdk::async_provider::ConfinedHooks<
    conform_probe_module_provider::ConfinedRuntime<imp::ConformProbe>,
>;

#[forbid(unsafe_code)]
mod imp {
    use super::conform_probe_module_provider::ConfinedProvider;
    use super::conform_probe_module_types::conform_probe::{
        BurstEvent, CapabilitiesRequest, CapabilitiesResponse, CountsRequest, CountsResponse,
        HoldGateRequest, HoldGateResponse, LaneJobRequest, LaneJobResponse, LaneKind, Mode,
        PanicWhere, ProbeKind, PublishBurstRequest, PublishBurstResponse, ReleaseGateRequest,
        ReleaseGateResponse, TriggerPanicRequest, TriggerPanicResponse,
    };
    use logos_sdk::async_provider::{ConfinedModuleInit, ConfinedServices, Invocation};
    use logos_sdk::failure::{ErrorCode, Failure};
    use logos_sdk::lanes::{DestroyPolicy, FullQueuePolicy, LaneConfig, LanePool, LaneSubmitError};
    use logos_sdk::service::RcEndCallbackGuard;
    use logos_sdk::typed::BoundedBytes;
    use std::cell::Cell;
    use std::collections::HashMap;
    use std::future::Future;
    use std::hash::{Hash, Hasher};
    use std::pin::Pin;
    use std::rc::Rc;
    use std::sync::{Arc, Condvar, Mutex};
    use std::task::{Context, Poll, Waker};
    use std::time::{Duration, Instant};

    #[derive(Debug, Default)]
    struct GateEntry {
        waiters: u32,
        released: bool,
        wakers: Vec<Waker>,
    }

    #[derive(Debug)]
    struct GateHub {
        map: Mutex<HashMap<u32, GateEntry>>,
        cv: Condvar,
    }

    impl GateHub {
        fn new() -> Arc<Self> {
            Arc::new(GateHub { map: Mutex::new(HashMap::new()), cv: Condvar::new() })
        }

        fn release(&self, gate: u32) -> u32 {
            let (waiters, wakers) = {
                let mut g = self.map.lock().unwrap_or_else(|p| p.into_inner());
                let entry = g.entry(gate).or_default();
                let w = entry.waiters;
                entry.released = true;
                let ws = std::mem::take(&mut entry.wakers);
                self.cv.notify_all();
                (w, ws)
            };
            for w in wakers {
                w.wake();
            }
            waiters
        }

        /// Blocking wait used inside lane worker threads.
        fn wait_blocking(&self, gate: u32, inv: &Invocation, observe_cancel: bool) -> (bool, bool) {
            let deadline = Instant::now() + Duration::from_millis(500);
            let mut g = self.map.lock().unwrap_or_else(|p| p.into_inner());
            let entry = g.entry(gate).or_default();
            if entry.released {
                entry.released = false;
                return (true, observe_cancel && inv.is_cancelled());
            }
            entry.waiters += 1;
            let mut released = false;
            let mut cancelled = false;
            loop {
                if observe_cancel && inv.is_cancelled() {
                    cancelled = true;
                    break;
                }
                if g.get(&gate).is_some_and(|e| e.released) {
                    released = true;
                    break;
                }
                if Instant::now() >= deadline {
                    break;
                }
                g = self
                    .cv
                    .wait_timeout(g, Duration::from_millis(5))
                    .unwrap_or_else(|p| p.into_inner())
                    .0;
            }
            if let Some(e) = g.get_mut(&gate) {
                e.waiters = e.waiters.saturating_sub(1);
                if e.waiters == 0 {
                    g.remove(&gate);
                }
            }
            (released, cancelled)
        }
    }

    /// Async future awaiting either gate release, invocation cancellation, or deadline.
    struct GateWaitFuture {
        hub: Arc<GateHub>,
        gate: u32,
        inv: Invocation,
        cancelled_fut: Pin<Box<dyn Future<Output = ()> + 'static>>,
        registered: bool,
        deadline: Option<Instant>,
    }

    impl Drop for GateWaitFuture {
        fn drop(&mut self) {
            if self.registered {
                let mut g = self.hub.map.lock().unwrap_or_else(|p| p.into_inner());
                if let Some(e) = g.get_mut(&self.gate) {
                    e.waiters = e.waiters.saturating_sub(1);
                    if e.waiters == 0 && !e.released {
                        g.remove(&self.gate);
                    }
                }
            }
        }
    }

    impl Future for GateWaitFuture {
        type Output = Result<HoldGateResponse, Failure>;

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let this = self.get_mut();
            // Check cancellation first (including teardown cancellation -> NOT_READY via Invocation).
            if this.inv.is_cancelled() || this.cancelled_fut.as_mut().poll(cx).is_ready() {
                if this.inv.is_teardown_cancelled() {
                    return Poll::Ready(Err(Failure::new(
                        ErrorCode::NotReady,
                        "module instance is being destroyed",
                    )));
                }
                return Poll::Ready(Ok(HoldGateResponse {
                    cancelled: true,
                    released: false,
                    thread: thread_id_u64(),
                }));
            }
            let mut g = this.hub.map.lock().unwrap_or_else(|p| p.into_inner());
            let entry = g.entry(this.gate).or_default();
            if entry.released {
                entry.released = false;
                return Poll::Ready(Ok(HoldGateResponse {
                    cancelled: false,
                    released: true,
                    thread: thread_id_u64(),
                }));
            }
            if let Some(dl) = this.deadline {
                if Instant::now() >= dl {
                    return Poll::Ready(Ok(HoldGateResponse {
                        cancelled: false,
                        released: false,
                        thread: thread_id_u64(),
                    }));
                }
            }
            if !this.registered {
                entry.waiters += 1;
                this.registered = true;
            }
            entry.wakers.push(cx.waker().clone());
            Poll::Pending
        }
    }

    struct OneshotSlot<T> {
        state: Mutex<OneshotState<T>>,
    }

    struct OneshotState<T> {
        value: Option<T>,
        waker: Option<Waker>,
    }

    impl<T> OneshotSlot<T> {
        fn new() -> Arc<Self> {
            Arc::new(OneshotSlot { state: Mutex::new(OneshotState { value: None, waker: None }) })
        }

        fn send(&self, val: T) {
            let waker = {
                let mut g = self.state.lock().unwrap_or_else(|p| p.into_inner());
                if g.value.is_some() {
                    return;
                }
                g.value = Some(val);
                g.waker.take()
            };
            if let Some(w) = waker {
                w.wake();
            }
        }
    }

    struct OneshotFuture<T> {
        slot: Arc<OneshotSlot<T>>,
    }

    impl<T> Future for OneshotFuture<T> {
        type Output = T;

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
            let mut g = self.slot.state.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(v) = g.value.take() {
                return Poll::Ready(v);
            }
            g.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }

    /// Confined (`!Send`!) module state: `Cell<u64>` proves `!Send` ergonomics on the module thread.
    #[derive(Debug)]
    pub struct ConformProbe {
        services: ConfinedServices,
        gates: Arc<GateHub>,
        wait_lane: Arc<LanePool>,
        refuse_lane: Arc<LanePool>,
        seq: Cell<u64>,
    }

    fn thread_id_u64() -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        std::thread::current().id().hash(&mut h);
        h.finish()
    }

    impl ConfinedProvider for ConformProbe {
        fn init(init: ConfinedModuleInit) -> Result<Self, Failure> {
            let wait_lane = init.services.add_lane(LaneConfig {
                name: "wait".into(),
                workers: 1,
                queue_bound: 8,
                on_full: FullQueuePolicy::Wait,
                on_destroy: DestroyPolicy::Join,
            })?;
            let refuse_lane = init.services.add_lane(LaneConfig {
                name: "refuse".into(),
                workers: 1,
                queue_bound: 1,
                on_full: FullQueuePolicy::Refuse,
                on_destroy: DestroyPolicy::Join,
            })?;
            Ok(ConformProbe {
                services: init.services,
                gates: GateHub::new(),
                wait_lane,
                refuse_lane,
                seq: Cell::new(0),
            })
        }

        fn capabilities(
            self: Rc<Self>,
            _inv: Invocation,
            _request: CapabilitiesRequest,
        ) -> Pin<Box<dyn Future<Output = Result<CapabilitiesResponse, Failure>> + 'static>>
        {
            Box::pin(async move {
                Ok(CapabilitiesResponse {
                    async_api: true,
                    mode: Mode::Confined,
                    probes: vec![
                        ProbeKind::Gate,
                        ProbeKind::Publish,
                        ProbeKind::Lane,
                        ProbeKind::Panic,
                        ProbeKind::Counts,
                    ],
                })
            })
        }

        fn counts(
            self: Rc<Self>,
            _inv: Invocation,
            _request: CountsRequest,
        ) -> Pin<Box<dyn Future<Output = Result<CountsResponse, Failure>> + 'static>> {
            Box::pin(async move {
                Ok(CountsResponse {
                    invocations_outstanding: self.services.invocations_outstanding(),
                    last_publish_refusal_code: self.services.last_publish_refusal_code(),
                    live_tasks: self.services.live_tasks(),
                    posts_refused: self.services.posts_refused(),
                    publish_refusals: self.services.publish_refusals(),
                    running_lane_jobs: self.services.running_lane_jobs(),
                })
            })
        }

        fn hold_gate(
            self: Rc<Self>,
            inv: Invocation,
            request: HoldGateRequest,
        ) -> Pin<Box<dyn Future<Output = Result<HoldGateResponse, Failure>> + 'static>> {
            let deadline =
                request.timeout_ms.map(|ms| Instant::now() + Duration::from_millis(u64::from(ms)));
            let cancelled_fut = Box::pin(inv.cancelled());
            Box::pin(GateWaitFuture {
                hub: Arc::clone(&self.gates),
                gate: request.gate,
                inv,
                cancelled_fut,
                registered: false,
                deadline,
            })
        }

        fn release_gate(
            self: Rc<Self>,
            _inv: Invocation,
            request: ReleaseGateRequest,
        ) -> Pin<Box<dyn Future<Output = Result<ReleaseGateResponse, Failure>> + 'static>> {
            Box::pin(async move {
                let released_waiters = self.gates.release(request.gate);
                Ok(ReleaseGateResponse { released_waiters })
            })
        }

        fn publish_burst(
            self: Rc<Self>,
            inv: Invocation,
            request: PublishBurstRequest,
        ) -> Pin<Box<dyn Future<Output = Result<PublishBurstResponse, Failure>> + 'static>>
        {
            Box::pin(async move {
                let payload_len = (request.payload_size as usize).min(262_144);
                let data = BoundedBytes::new(vec![0xABu8; payload_len])
                    .map_err(|e| Failure::module(e.to_string()))?;
                let mut accepted = 0u32;
                let mut refused = 0u32;
                let mut results = Vec::with_capacity(request.count as usize);
                for _ in 0..request.count {
                    let seq = self.seq.get() + 1;
                    self.seq.set(seq);
                    let ev = BurstEvent { data: data.clone(), seq };
                    let r = if request.scoped {
                        inv.publish_scoped(&ev)
                    } else {
                        self.services.publish(&ev)
                    };
                    match r {
                        Ok(()) => {
                            accepted += 1;
                            results.push(0);
                        }
                        Err(e) => {
                            let code = e.code().raw().0 as u32;
                            refused += 1;
                            results.push(code);
                        }
                    }
                }
                Ok(PublishBurstResponse { accepted, refused, results })
            })
        }

        fn lane_job(
            self: Rc<Self>,
            inv: Invocation,
            request: LaneJobRequest,
        ) -> Pin<Box<dyn Future<Output = Result<LaneJobResponse, Failure>> + 'static>> {
            let pool = match request.lane {
                LaneKind::Wait => Arc::clone(&self.wait_lane),
                LaneKind::Refuse => Arc::clone(&self.refuse_lane),
            };
            let gates = Arc::clone(&self.gates);
            let fail_state = Arc::clone(self.services.fail_state());
            let slot: Arc<OneshotSlot<Result<LaneJobResponse, Failure>>> = OneshotSlot::new();
            let job_id = pool.alloc_job_id();

            // Attach queued-job cancellation hook BEFORE submitting so `request_cancel` removes
            // the job from the queue without running it and answers `CANCELLED`!
            let pool_cancel = Arc::clone(&pool);
            inv.set_cancel_hook(Box::new(move || {
                let _ = pool_cancel.cancel_queued(job_id);
            }));

            let slot_run = Arc::clone(&slot);
            let slot_abort = Arc::clone(&slot);
            let inv_run = inv.clone();
            let inv_check = inv.clone();
            let gate = request.gate;
            let hold_ms = request.hold_ms;
            let observe_cancel = request.observe_cancel;

            let submit_res = pool.submit(
                job_id,
                "lane_job",
                &move || inv_check.is_cancelled(),
                None,
                Box::new(move || {
                    inv_run.clear_cancel_hook();
                    let mut cancelled = false;
                    if gate != 0 {
                        let (_, c) = gates.wait_blocking(gate, &inv_run, observe_cancel);
                        cancelled |= c;
                    }
                    if hold_ms > 0 && !cancelled {
                        let deadline = Instant::now() + Duration::from_millis(u64::from(hold_ms));
                        while Instant::now() < deadline {
                            if observe_cancel && inv_run.is_cancelled() {
                                cancelled = true;
                                break;
                            }
                            let rem = deadline.saturating_duration_since(Instant::now());
                            std::thread::sleep(rem.min(Duration::from_millis(5)));
                        }
                    }
                    // Fable P12: if the instance failed while this lane job ran, replace its
                    // result with MODULE_ERROR.
                    if fail_state.is_failed() {
                        slot_run.send(Err(Failure::module(logos_sdk::panic::FAILED_MESSAGE)));
                        return;
                    }
                    slot_run.send(Ok(LaneJobResponse {
                        completed: !cancelled,
                        cancelled,
                        refused: false,
                        thread: thread_id_u64(),
                    }));
                }),
                Box::new(move |f| {
                    slot_abort.send(Err(f));
                }),
            );

            match submit_res {
                Ok(()) => Box::pin(OneshotFuture { slot }),
                Err(LaneSubmitError::QueueFull) => Box::pin(async move {
                    Ok(LaneJobResponse {
                        completed: false,
                        cancelled: false,
                        refused: true,
                        thread: thread_id_u64(),
                    })
                }),
                Err(e) => Box::pin(async move { Err(e.into_failure()) }),
            }
        }

        fn trigger_panic(
            self: Rc<Self>,
            inv: Invocation,
            request: TriggerPanicRequest,
        ) -> Pin<Box<dyn Future<Output = Result<TriggerPanicResponse, Failure>> + 'static>>
        {
            match request.r#where {
                PanicWhere::Handler | PanicWhere::Async => Box::pin(async move {
                    let _ = inv;
                    panic!("SECRET_PAYLOAD_DO_NOT_LEAK_42")
                }),
                PanicWhere::EndCallback => Box::pin(async move {
                    let _guard = RcEndCallbackGuard::enter();
                    let _ = inv;
                    panic!("SECRET_END_CALLBACK_PAYLOAD_42")
                }),
                PanicWhere::Lane => {
                    let pool = Arc::clone(&self.wait_lane);
                    let slot: Arc<OneshotSlot<Result<TriggerPanicResponse, Failure>>> =
                        OneshotSlot::new();
                    let slot_abort = Arc::clone(&slot);
                    let job_id = pool.alloc_job_id();
                    let _ = pool.submit(
                        job_id,
                        "trigger_panic",
                        &|| false,
                        None,
                        Box::new(|| {
                            panic!("SECRET_LANE_PAYLOAD_42");
                        }),
                        Box::new(move |f| slot_abort.send(Err(f))),
                    );
                    Box::pin(OneshotFuture { slot })
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::conform_probe_module_module::*;
    use super::conform_probe_module_types::conform_probe::{
        CountsRequest, PanicWhere, TriggerPanicRequest,
    };
    use logos_sdk::abi::{
        LOGOS_ASYNC_CALL_ABI_VERSION, LOGOS_MODULE_INIT_ABI_VERSION, LOGOS_OK,
        LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION, LogosAsyncCall, LogosAsyncCallVtable,
        LogosAsyncCallbacks, LogosAsyncOptions, LogosErrorCode, LogosInvocationAccess,
        LogosInvocationContext, LogosModuleContext, LogosModuleInitInput, LogosResponseOwner,
        LogosResult, LogosRuntimeControlBinding, LogosRuntimeControlVtable,
    };
    use logos_sdk::failure::ErrorCode;
    use logos_sdk::typed::to_cbor;
    use std::ffi::{CStr, c_char, c_void};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static REPORT_SUBMITS: AtomicUsize = AtomicUsize::new(0);
    static REPORT_RELEASES: AtomicUsize = AtomicUsize::new(0);

    struct FakeCall {
        cb: LogosAsyncCallbacks,
    }

    unsafe extern "C" fn fake_submit(call: *mut LogosAsyncCall) {
        REPORT_SUBMITS.fetch_add(1, Ordering::SeqCst);
        // SAFETY: `state` is our `FakeCall`.
        let fc = unsafe { &*(*call).state.cast::<FakeCall>() };
        if let Some(complete) = fc.cb.complete {
            let ud = fc.cb.user_data as usize;
            // Run completion on a separate worker thread as the Runtime does!
            std::thread::spawn(move || {
                // SAFETY: invoking Runtime Control completion callback with empty owner.
                unsafe {
                    complete(
                        ud as *mut c_void,
                        LogosResult::OK,
                        std::ptr::null(),
                        0,
                        LogosResponseOwner::EMPTY,
                    );
                }
            });
        }
    }

    unsafe extern "C" fn fake_cancel(_: *mut LogosAsyncCall) {}

    unsafe extern "C" fn fake_release(call: *mut LogosAsyncCall) {
        REPORT_RELEASES.fetch_add(1, Ordering::SeqCst);
        // SAFETY: freeing our `FakeCall` once.
        unsafe { drop(Box::from_raw((*call).state.cast::<FakeCall>())) };
    }

    static CALL_VT: LogosAsyncCallVtable = LogosAsyncCallVtable {
        abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
        struct_size: size_of::<LogosAsyncCallVtable>(),
        submit: Some(fake_submit),
        cancel: Some(fake_cancel),
        release: Some(fake_release),
    };

    unsafe extern "C" fn s_call(
        _: *const LogosRuntimeControlBinding,
        _: *const c_char,
        _: *const u8,
        _: usize,
        _: *mut *mut u8,
        _: *mut usize,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn s_rel_resp(_: *const LogosRuntimeControlBinding, _: *mut u8, _: usize) {}
    unsafe extern "C" fn s_sub(
        _: *const LogosRuntimeControlBinding,
        _: *const c_char,
        _: Option<logos_sdk::abi::LogosEventHandler>,
        _: *mut c_void,
        _: *mut logos_sdk::abi::LogosSubscriptionId,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn s_unsub(
        _: *const LogosRuntimeControlBinding,
        _: logos_sdk::abi::LogosSubscriptionId,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn s_mat(
        _: *const LogosRuntimeControlBinding,
        _: *const c_char,
        _: *const [u8; 32],
        _: *const u8,
        _: usize,
        _: *mut logos_sdk::abi::LogosRouteHandle,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn s_conn(
        _: *const LogosRuntimeControlBinding,
        _: *const u8,
        _: usize,
        _: *const [u8; 32],
        _: *mut LogosRuntimeControlBinding,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn s_rel(_: *mut LogosRuntimeControlBinding) {}
    unsafe extern "C" fn s_prep(
        _: *const LogosRuntimeControlBinding,
        method: *const c_char,
        _: *const u8,
        _: usize,
        _: *const LogosAsyncOptions,
        callbacks: *const LogosAsyncCallbacks,
        out_call: *mut LogosAsyncCall,
    ) -> LogosResult {
        // SAFETY: validating test `report_failure` method name and populating `out_call`.
        let m = unsafe { CStr::from_ptr(method) }.to_str().unwrap();
        assert_eq!(m, "report_failure");
        // SAFETY: `callbacks` is non-null from `report::submit_report_failure`.
        let cb = unsafe {
            LogosAsyncCallbacks {
                abi_version: (*callbacks).abi_version,
                struct_size: (*callbacks).struct_size,
                complete: (*callbacks).complete,
                user_data: (*callbacks).user_data,
            }
        };
        let state = Box::into_raw(Box::new(FakeCall { cb })).cast::<c_void>();
        // SAFETY: `out_call` is caller-owned.
        unsafe {
            *out_call = LogosAsyncCall { vtable: &CALL_VT, state };
        }
        LogosResult::OK
    }
    unsafe extern "C" fn s_obs(
        _: *const LogosRuntimeControlBinding,
        _: Option<logos_sdk::abi::LogosSubscriptionEndHandler>,
        _: *mut c_void,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn s_cur(_: *mut c_void) -> *const LogosInvocationContext {
        std::ptr::null()
    }
    unsafe extern "C" fn s_pub(
        _: *mut c_void,
        _: *const c_char,
        _: *const u8,
        _: usize,
    ) -> LogosErrorCode {
        LOGOS_OK
    }

    static VT: LogosRuntimeControlVtable = LogosRuntimeControlVtable {
        abi_version: LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION,
        struct_size: size_of::<LogosRuntimeControlVtable>(),
        call: Some(s_call),
        release_response: Some(s_rel_resp),
        subscribe: Some(s_sub),
        unsubscribe: Some(s_unsub),
        materialize_route: Some(s_mat),
        connect_remote: Some(s_conn),
        release: Some(s_rel),
        prepare_call: Some(s_prep),
        observe_subscription_end: Some(s_obs),
    };

    #[test]
    fn confined_panic_reports_failure_and_releases_before_destroy() {
        REPORT_SUBMITS.store(0, Ordering::SeqCst);
        REPORT_RELEASES.store(0, Ordering::SeqCst);
        let mut dummy = 1u8;
        let rc = LogosRuntimeControlBinding { vtable: &VT, state: (&raw mut dummy).cast() };
        let inp = LogosModuleInitInput {
            abi_version: LOGOS_MODULE_INIT_ABI_VERSION,
            struct_size: size_of::<LogosModuleInitInput>(),
            runtime_control: &rc,
            publish_user_data: std::ptr::null_mut(),
            publish: Some(s_pub),
            state_dir: std::ptr::null(),
            configuration_cbor: std::ptr::null(),
            configuration_cbor_len: 0,
            invocation_access: LogosInvocationAccess {
                state: (&raw mut dummy).cast(),
                current: Some(s_cur),
            },
        };
        let mut ctx: *mut LogosModuleContext = std::ptr::null_mut();
        // SAFETY: test ABI call.
        let r_init = unsafe { logos_conform_probe_module_MODULE_init(&inp, &mut ctx) };
        assert_eq!(r_init.code, LOGOS_OK);
        assert!(!logos_conform_probe_module_MODULE_async_api().is_null());

        let req = to_cbor(&TriggerPanicRequest { r#where: PanicWhere::Handler });
        let mut out: *mut u8 = std::ptr::null_mut();
        let mut out_len: usize = 0;
        // SAFETY: live context; panic must be caught, answered MODULE_ERROR, and reported once.
        let r = unsafe {
            logos_conform_probe_module_MODULE_dispatch(
                ctx,
                c"trigger_panic".as_ptr(),
                req.as_ptr(),
                req.len(),
                &mut out,
                &mut out_len,
            )
        };
        assert_eq!(r.code, ErrorCode::Module.raw());
        assert!(out.is_null() && out_len == 0);
        // SAFETY: thread-local diagnostic message is NUL-terminated.
        let msg = unsafe { CStr::from_ptr(r.message) }.to_str().unwrap();
        assert_eq!(msg, "panic in `trigger_panic`");
        assert!(!msg.contains("SECRET"));

        // Later call on failed instance must fail MODULE_ERROR without running handler.
        let req2 = to_cbor(&CountsRequest {});
        // SAFETY: live failed context.
        let r2 = unsafe {
            logos_conform_probe_module_MODULE_dispatch(
                ctx,
                c"counts".as_ptr(),
                req2.as_ptr(),
                req2.len(),
                &mut out,
                &mut out_len,
            )
        };
        assert_eq!(r2.code, ErrorCode::Module.raw());
        // SAFETY: thread-local diagnostic message is NUL-terminated.
        let msg2 = unsafe { CStr::from_ptr(r2.message) }.to_str().unwrap();
        assert_eq!(msg2, logos_sdk::panic::FAILED_MESSAGE);

        // SAFETY: destroy once; prepared `report_failure` must be released before return!
        unsafe { logos_conform_probe_module_MODULE_destroy(ctx) };
        assert_eq!(REPORT_SUBMITS.load(Ordering::SeqCst), 1);
        assert_eq!(REPORT_RELEASES.load(Ordering::SeqCst), 1);
    }
}
