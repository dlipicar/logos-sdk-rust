//! Confined instances entered through their ABI hooks, with a Runtime Control binding and
//! invocation contexts the tests observe: what every waiter gets when the instance fails
//! [G611, G612].

use logos_sdk::abi::{
    LOGOS_ASYNC_CALL_ABI_VERSION, LOGOS_ASYNC_PROVIDER_ABI_VERSION,
    LOGOS_INVOCATION_CONTEXT_ABI_VERSION, LOGOS_MODULE_INIT_ABI_VERSION,
    LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION, LogosAsyncCall, LogosAsyncCallVtable,
    LogosAsyncCallbacks, LogosAsyncOptions, LogosCallerView, LogosEventHandler,
    LogosInvocationAccess, LogosInvocationContext, LogosInvocationContextVtable,
    LogosModuleContext, LogosModuleInitInput, LogosProviderInvocation, LogosResponseOwner,
    LogosResult, LogosRouteHandle, LogosRuntimeControlBinding, LogosRuntimeControlVtable,
    LogosSubscriptionEndHandler, LogosSubscriptionId,
};
use logos_sdk::async_provider::{
    CallTypedFuture, ConfinedHooks, ConfinedModuleInit, ConfinedRuntime, ConfinedServices,
    DispatchFuture, Invocation,
};
use logos_sdk::failure::{ErrorCode, Failure};
use logos_sdk::lanes::{DestroyPolicy, FullQueuePolicy, LaneConfig, LanePool};
use logos_sdk::module::{Binding, Hooks};
use logos_sdk::panic::FAILED_MESSAGE;
use logos_sdk::provider::ConfigurationRoots;
use std::ffi::{CStr, CString, c_char, c_void};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

/// How long a call may take before a test calls it hung.
const HUNG: Duration = Duration::from_secs(10);

// The Runtime's side ---------------------------------------------------------------------------

/// One instance's Runtime: the state of its Runtime Control binding and invocation access, which
/// the module reaches too. Leaked, so a use after destroy is counted rather than undefined.
struct Runtime {
    binding: LogosRuntimeControlBinding,
    /// The context of every invocation.
    context: LogosInvocationContext,
    /// The invocation that had the context is over.
    context_ended: AtomicBool,
    /// Uses of the context that began or went on after that.
    late_context_uses: AtomicUsize,
    reports: AtomicUsize,
    /// Handlers that reached a wait.
    waiting: AtomicUsize,
    /// What a lane job waits for.
    gate: (Mutex<bool>, Condvar),
}

// SAFETY: `binding` is written once, before the instance exists, and only read afterwards.
unsafe impl Send for Runtime {}
// SAFETY: As above.
unsafe impl Sync for Runtime {}

impl Runtime {
    fn new() -> &'static Runtime {
        let rt = Box::leak(Box::new(Runtime {
            binding: LogosRuntimeControlBinding { vtable: &RC_VTABLE, state: std::ptr::null_mut() },
            context: LogosInvocationContext {
                vtable: &CONTEXT_VTABLE,
                state: std::ptr::null_mut(),
            },
            context_ended: AtomicBool::new(false),
            late_context_uses: AtomicUsize::new(0),
            reports: AtomicUsize::new(0),
            waiting: AtomicUsize::new(0),
            gate: (Mutex::new(false), Condvar::new()),
        }));
        rt.binding.state = (&raw mut *rt).cast();
        rt.context.state = rt.binding.state;
        rt
    }

    fn wait_for_waiting(&self, n: usize) {
        let until = Instant::now() + HUNG;
        while self.waiting.load(Ordering::SeqCst) < n {
            assert!(Instant::now() < until, "the handler did not start");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn open_gate(&self) {
        *self.gate.0.lock().unwrap() = true;
        self.gate.1.notify_all();
    }

    fn wait_gate(&self) {
        let mut g = self.gate.0.lock().unwrap();
        while !*g {
            g = self.gate.1.wait(g).unwrap();
        }
    }
}

struct PreparedCall {
    callbacks: LogosAsyncCallbacks,
}

unsafe extern "C" fn call_submit(call: *mut LogosAsyncCall) {
    // SAFETY: `state` is the `PreparedCall` that `rc_prepare` made, not yet released.
    let cb = unsafe { &(*(*call).state.cast::<PreparedCall>()).callbacks };
    let (complete, user_data) = (cb.complete.unwrap(), cb.user_data as usize);
    std::thread::spawn(move || {
        // SAFETY: the submitted call's one completion.
        unsafe {
            complete(
                user_data as *mut c_void,
                LogosResult::OK,
                std::ptr::null(),
                0,
                LogosResponseOwner::EMPTY,
            );
        }
    });
}

unsafe extern "C" fn call_cancel(_: *mut LogosAsyncCall) {}

unsafe extern "C" fn call_release(call: *mut LogosAsyncCall) {
    // SAFETY: released once, as `rc_prepare` made it.
    drop(unsafe { Box::from_raw((*call).state.cast::<PreparedCall>()) });
}

static CALL_VTABLE: LogosAsyncCallVtable = LogosAsyncCallVtable {
    abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
    struct_size: size_of::<LogosAsyncCallVtable>(),
    submit: Some(call_submit),
    cancel: Some(call_cancel),
    release: Some(call_release),
};

unsafe extern "C" fn rc_prepare(
    rc: *const LogosRuntimeControlBinding,
    method: *const c_char,
    _: *const u8,
    _: usize,
    _: *const LogosAsyncOptions,
    callbacks: *const LogosAsyncCallbacks,
    out_call: *mut LogosAsyncCall,
) -> LogosResult {
    // SAFETY: the binding's state is the test's leaked `Runtime`; the rest is the SDK's call.
    unsafe {
        let rt = &*(*rc).state.cast::<Runtime>();
        assert_eq!(CStr::from_ptr(method), c"report_failure");
        rt.reports.fetch_add(1, Ordering::SeqCst);
        let state = Box::into_raw(Box::new(PreparedCall { callbacks: callbacks.read() }));
        out_call.write(LogosAsyncCall { vtable: &CALL_VTABLE, state: state.cast() });
    }
    LogosResult::OK
}

unsafe extern "C" fn rc_call(
    _: *const LogosRuntimeControlBinding,
    _: *const c_char,
    _: *const u8,
    _: usize,
    _: *mut *mut u8,
    _: *mut usize,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_release_response(
    _: *const LogosRuntimeControlBinding,
    _: *mut u8,
    _: usize,
) {
}
unsafe extern "C" fn rc_subscribe(
    _: *const LogosRuntimeControlBinding,
    _: *const c_char,
    _: Option<LogosEventHandler>,
    _: *mut c_void,
    _: *mut LogosSubscriptionId,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_unsubscribe(
    _: *const LogosRuntimeControlBinding,
    _: LogosSubscriptionId,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_materialize(
    _: *const LogosRuntimeControlBinding,
    _: *const c_char,
    _: *const [u8; 32],
    _: *const u8,
    _: usize,
    _: *mut LogosRouteHandle,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_connect(
    _: *const LogosRuntimeControlBinding,
    _: *const u8,
    _: usize,
    _: *const [u8; 32],
    _: *mut LogosRuntimeControlBinding,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_release(_: *mut LogosRuntimeControlBinding) {}
unsafe extern "C" fn rc_observe(
    _: *const LogosRuntimeControlBinding,
    _: Option<LogosSubscriptionEndHandler>,
    _: *mut c_void,
) -> LogosResult {
    LogosResult::OK
}

static RC_VTABLE: LogosRuntimeControlVtable = LogosRuntimeControlVtable {
    abi_version: LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION,
    struct_size: size_of::<LogosRuntimeControlVtable>(),
    call: Some(rc_call),
    release_response: Some(rc_release_response),
    subscribe: Some(rc_subscribe),
    unsubscribe: Some(rc_unsubscribe),
    materialize_route: Some(rc_materialize),
    connect_remote: Some(rc_connect),
    release: Some(rc_release),
    prepare_call: Some(rc_prepare),
    observe_subscription_end: Some(rc_observe),
};

unsafe extern "C" fn current(state: *mut c_void) -> *const LogosInvocationContext {
    // SAFETY: the invocation access's state is the test's leaked `Runtime`.
    unsafe { &raw const (*state.cast::<Runtime>()).context }
}

/// A context operation. On a lane's thread it waits for the gate.
unsafe extern "C" fn context_is_cancelled(ctx: *const LogosInvocationContext) -> bool {
    // SAFETY: the context's state is the test's leaked `Runtime`.
    let rt = unsafe { &*(*ctx).state.cast::<Runtime>() };
    if std::thread::current().name().is_some_and(|n| n.starts_with("lcn-lane")) {
        rt.waiting.fetch_add(1, Ordering::SeqCst);
        rt.wait_gate();
    }
    if rt.context_ended.load(Ordering::SeqCst) {
        rt.late_context_uses.fetch_add(1, Ordering::SeqCst);
    }
    false
}

unsafe extern "C" fn context_caller(
    ctx: *const LogosInvocationContext,
    _: *mut LogosCallerView,
) -> LogosResult {
    // SAFETY: as above.
    unsafe { context_is_cancelled(ctx) };
    logos_sdk::diag::fail(ErrorCode::NotReady, "no caller")
}

unsafe extern "C" fn context_publish(
    ctx: *const LogosInvocationContext,
    _: *const c_char,
    _: *const u8,
    _: usize,
) -> LogosResult {
    // SAFETY: as above.
    unsafe { context_is_cancelled(ctx) };
    LogosResult::OK
}

static CONTEXT_VTABLE: LogosInvocationContextVtable = LogosInvocationContextVtable {
    abi_version: LOGOS_INVOCATION_CONTEXT_ABI_VERSION,
    struct_size: size_of::<LogosInvocationContextVtable>(),
    caller: Some(context_caller),
    is_cancelled: Some(context_is_cancelled),
    publish: Some(context_publish),
};

// The module ------------------------------------------------------------------------------------

type Answer = Result<Vec<u8>, Failure>;

/// A value another thread sends to a task on the module thread.
struct Oneshot(Mutex<(Option<Answer>, Option<Waker>)>);

impl Oneshot {
    fn new() -> Arc<Self> {
        Arc::new(Oneshot(Mutex::new((None, None))))
    }

    fn send(&self, v: Answer) {
        let waker = {
            let mut g = self.0.lock().unwrap();
            g.0.get_or_insert(v);
            g.1.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

struct Receive(Arc<Oneshot>);

impl Future for Receive {
    type Output = Answer;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut g = self.0.0.lock().unwrap();
        match g.0.take() {
            Some(v) => Poll::Ready(v),
            None => {
                g.1 = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// Waits until it is dropped.
struct Forever<'a>(&'a Runtime);

impl Future for Forever<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        self.0.waiting.fetch_add(1, Ordering::SeqCst);
        Poll::Pending
    }
}

struct Probe {
    runtime: &'static Runtime,
    services: ConfinedServices,
    lane: Arc<LanePool>,
}

impl Probe {
    fn lane_job(&self, method: &str, job: impl FnOnce() -> Answer + Send + 'static) -> Receive {
        let slot = Oneshot::new();
        let (run, abort) = (Arc::clone(&slot), Arc::clone(&slot));
        let id = self.lane.alloc_job_id();
        self.lane
            .submit(
                id,
                method,
                &|| false,
                None,
                Box::new(move || run.send(job())),
                Box::new(move |f| abort.send(Err(f))),
            )
            .unwrap();
        Receive(slot)
    }

    async fn handle(self: Rc<Self>, method: String, inv: Invocation) -> Answer {
        let rt = self.runtime;
        match method.as_str() {
            "echo" => Ok(vec![0xA0]),
            "hold" => {
                Forever(rt).await;
                unreachable!()
            }
            "panic" => panic!("a probe's panic"),
            "lane_panic" => self.lane_job("lane_panic", || panic!("a probe's panic")).await,
            "lane_hold" => {
                self.lane_job("lane_hold", move || {
                    rt.waiting.fetch_add(1, Ordering::SeqCst);
                    rt.wait_gate();
                    Ok(vec![0xA0])
                })
                .await
            }
            "lane_context" => {
                self.lane_job("lane_context", move || {
                    inv.is_cancelled();
                    let after = inv.publish_scoped_encoded(c"probe.tick_event", &[0xA0]);
                    assert_eq!(after.unwrap_err().code(), ErrorCode::NotReady);
                    rt.waiting.fetch_add(1, Ordering::SeqCst);
                    Ok(vec![0xA0])
                })
                .await
            }
            other => Err(Failure::module(format!("no probe named {other}"))),
        }
    }
}

impl ConfinedRuntime for Probe {
    const HAS_EVENTS: bool = false;
    const CONFIG_ROOTS: Option<ConfigurationRoots> = None;
    const CONFIG_LIVE: bool = false;

    fn init(init: ConfinedModuleInit) -> Result<Self, Failure> {
        // SAFETY: the binding is the test's, whose state is its leaked `Runtime`.
        let runtime = unsafe { &*(*init.services.runtime_control()).state.cast::<Runtime>() };
        let lane = init.services.add_lane(LaneConfig {
            name: "probe".into(),
            workers: 2,
            queue_bound: 8,
            on_full: FullQueuePolicy::Wait,
            on_destroy: DestroyPolicy::Join,
        });
        Ok(Probe { runtime, services: init.services, lane })
    }

    fn destroy(&self) {
        let _ = &self.services;
    }

    fn dispatch_async(
        self: Rc<Self>,
        method: String,
        _params: Vec<u8>,
        inv: Invocation,
    ) -> DispatchFuture {
        Box::pin(async move { Ok((self.handle(method, inv).await?, false)) })
    }

    unsafe fn call_typed(
        self: Rc<Self>,
        method: usize,
        inv: Invocation,
        _: *mut LogosResponseOwner,
        _: &[*const c_void],
    ) -> CallTypedFuture {
        Box::pin(async move {
            match self.handle(BINDING.methods[method].to_owned(), inv).await {
                Ok(_) => LogosResult::OK,
                Err(f) => logos_sdk::diag::failure_result(&f),
            }
        })
    }
}

static BINDING: Binding = Binding {
    module: c"probe_module",
    exports: &[],
    call_surface: None,
    methods: &["hold", "panic", "echo"],
};

type H = ConfinedHooks<Probe>;

/// A live instance, entered from any thread. Dropped, it is destroyed.
struct Instance {
    runtime: &'static Runtime,
    ctx: *mut LogosModuleContext,
}

// SAFETY: a module's entries may be called from any thread (INTERFACE §2.8).
unsafe impl Send for Instance {}
// SAFETY: As above.
unsafe impl Sync for Instance {}

impl Instance {
    fn new() -> Arc<Instance> {
        let runtime = Runtime::new();
        let input = LogosModuleInitInput {
            abi_version: LOGOS_MODULE_INIT_ABI_VERSION,
            struct_size: size_of::<LogosModuleInitInput>(),
            runtime_control: &runtime.binding,
            publish_user_data: std::ptr::null_mut(),
            publish: None,
            state_dir: std::ptr::null(),
            configuration_cbor: std::ptr::null(),
            configuration_cbor_len: 0,
            invocation_access: LogosInvocationAccess {
                state: runtime.binding.state,
                current: Some(current),
            },
        };
        let mut ctx: *mut LogosModuleContext = std::ptr::null_mut();
        // SAFETY: a valid initialization input.
        let r = unsafe { H::init(&BINDING, &input, &mut ctx) };
        assert_eq!(r.code, ErrorCode::Ok.raw());
        Arc::new(Instance { runtime, ctx })
    }

    /// `_MODULE_dispatch`: the result's code and message.
    fn dispatch(&self, method: &str) -> (ErrorCode, String) {
        let name = CString::new(method).unwrap();
        let (mut out, mut len) = (std::ptr::null_mut(), 0);
        // SAFETY: the instance is live and the arguments are valid for the call.
        unsafe {
            let r = H::dispatch(
                &BINDING,
                self.ctx,
                name.as_ptr(),
                [0xA0].as_ptr(),
                1,
                &mut out,
                &mut len,
            );
            let a = answer(&r);
            H::free(&BINDING, self.ctx, out.cast());
            a
        }
    }

    /// The `_CALL_` function of `BINDING.methods[method]`.
    fn call(&self, method: usize) -> (ErrorCode, String) {
        let mut owner = LogosResponseOwner::EMPTY;
        // SAFETY: the instance is live; these probes read no parameters.
        unsafe { answer(&H::call(&BINDING, method, self.ctx, &mut owner, &[])) }
    }

    /// Runs `f` on a thread of its own; the receiver gets its answer.
    fn spawn<T: Send + 'static>(
        self: &Arc<Self>,
        f: impl FnOnce(&Instance) -> T + Send + 'static,
    ) -> mpsc::Receiver<T> {
        let (tx, rx) = mpsc::channel();
        let me = Arc::clone(self);
        std::thread::spawn(move || {
            let r = f(&me);
            drop(me);
            let _ = tx.send(r);
        });
        rx
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        // SAFETY: the last user of the instance is gone, and destroy runs once.
        unsafe { H::destroy(&BINDING, self.ctx) };
    }
}

unsafe fn answer(r: &LogosResult) -> (ErrorCode, String) {
    let message = if r.message.is_null() {
        String::new()
    } else {
        // SAFETY: a result's message is a NUL-terminated string in this thread's buffer, or in
        // storage its owner holds.
        unsafe { CStr::from_ptr(r.message) }.to_str().unwrap().to_owned()
    };
    (ErrorCode::from_raw(r.code).unwrap(), message)
}

fn within<T>(rx: &mpsc::Receiver<T>, what: &str) -> T {
    rx.recv_timeout(HUNG).unwrap_or_else(|_| panic!("{what} hung"))
}

/// A deferred invocation's Runtime side: what its completion said.
#[repr(C)]
#[allow(dead_code, reason = "the module reads `raw` through its address")]
struct Deferred {
    raw: LogosProviderInvocation,
    tx: mpsc::Sender<(ErrorCode, String)>,
    released: AtomicBool,
}

unsafe extern "C" fn deferred_complete(
    inv: *mut LogosProviderInvocation,
    result: LogosResult,
    _: *const u8,
    _: usize,
    mut owner: LogosResponseOwner,
) {
    // SAFETY: `inv` is the first field of its leaked `Deferred`; the owner is cleared once.
    unsafe {
        let d = &*inv.cast::<Deferred>();
        d.tx.send(answer(&result)).unwrap();
        owner.clear();
    }
}

unsafe extern "C" fn deferred_release(inv: *mut LogosProviderInvocation) {
    // SAFETY: as in `deferred_complete`.
    let d = unsafe { &*inv.cast::<Deferred>() };
    assert!(!d.released.swap(true, Ordering::SeqCst), "released twice");
}

impl Instance {
    /// `_MODULE_async_api.submit`: the receiver gets the completion's result.
    fn submit(
        &self,
        method: &'static CStr,
    ) -> (mpsc::Receiver<(ErrorCode, String)>, &'static Deferred) {
        let (tx, rx) = mpsc::channel();
        let d = Box::into_raw(Box::new(Deferred {
            raw: LogosProviderInvocation {
                abi_version: LOGOS_ASYNC_PROVIDER_ABI_VERSION,
                struct_size: size_of::<LogosProviderInvocation>(),
                method: method.as_ptr(),
                params_cbor: std::ptr::null(),
                params_cbor_len: 0,
                context: &self.runtime.context,
                complete: Some(deferred_complete),
                execution_release: Some(deferred_release),
            },
            tx,
            released: AtomicBool::new(false),
        }));
        // SAFETY: the instance is live and the invocation is leaked.
        unsafe {
            (H::ASYNC_API.submit.unwrap())(self.ctx, d.cast());
            (rx, &*d)
        }
    }
}

// Failure: every waiter is answered -------------------------------------------------------------

/// [G611, G612] A panic in one call answers the calls in flight MODULE_ERROR: the instance runs
/// none of its handlers again, so nothing else would.
#[test]
fn a_panic_answers_every_call_in_flight() {
    let inst = Instance::new();
    let dispatch = inst.spawn(|i| i.dispatch("hold"));
    let typed = inst.spawn(|i| i.call(0));
    let (deferred, _) = inst.submit(c"hold");
    inst.runtime.wait_for_waiting(3);

    let failed = inst.dispatch("panic");
    assert_eq!(failed, (ErrorCode::Module, "panic in `panic`".into()), "the panic's own call");
    let failed = (ErrorCode::Module, FAILED_MESSAGE.to_owned());
    assert_eq!(within(&dispatch, "a dispatch in flight"), failed);
    assert_eq!(within(&typed, "a typed call in flight"), failed);
    assert_eq!(within(&deferred, "a deferred invocation in flight"), failed);
    assert_eq!(inst.dispatch("echo"), failed, "a later call");
    let runtime = inst.runtime;
    drop(inst);
    assert_eq!(runtime.reports.load(Ordering::SeqCst), 1);
}

/// [G611] A panic in a lane job answers the job's own call, whichever entry it came through, and
/// the other calls in flight.
#[test]
fn a_lane_panic_answers_its_own_call() {
    for deferred in [false, true] {
        let inst = Instance::new();
        let other = inst.spawn(|i| i.dispatch("hold"));
        inst.runtime.wait_for_waiting(1);
        let own = if deferred {
            inst.submit(c"lane_panic").0
        } else {
            inst.spawn(|i| i.dispatch("lane_panic"))
        };
        assert_eq!(
            within(&own, "the lane job's own call"),
            (ErrorCode::Module, "panic in `lane_panic`".into())
        );
        assert_eq!(
            within(&other, "a call in flight"),
            (ErrorCode::Module, FAILED_MESSAGE.to_owned())
        );
        let runtime = inst.runtime;
        drop(inst);
        assert_eq!(runtime.reports.load(Ordering::SeqCst), 1);
    }
}

/// [G612] A lane job that was running when the instance failed runs to its end; its call answers
/// MODULE_ERROR.
#[test]
fn a_call_with_a_running_lane_job_is_answered() {
    let inst = Instance::new();
    let held = inst.spawn(|i| i.dispatch("lane_hold"));
    inst.runtime.wait_for_waiting(1);
    assert_eq!(inst.dispatch("panic").0, ErrorCode::Module);
    inst.runtime.open_gate();
    assert_eq!(
        within(&held, "a call with a running lane job"),
        (ErrorCode::Module, FAILED_MESSAGE.to_owned())
    );
}

/// [SPEC INTERFACE §2.9.2, §2.9.3] A call answered while its lane job runs: the job's use of the
/// invocation context in progress ends first, and the job begins no other.
#[test]
fn a_context_is_not_used_after_its_call() {
    let inst = Instance::new();
    let held = inst.spawn(|i| {
        let r = i.dispatch("lane_context");
        i.runtime.context_ended.store(true, Ordering::SeqCst);
        r
    });
    inst.runtime.wait_for_waiting(1);
    assert_eq!(inst.dispatch("panic").0, ErrorCode::Module);
    assert!(
        held.recv_timeout(Duration::from_millis(100)).is_err(),
        "the call returned while the Runtime was still in a use of its context"
    );
    inst.runtime.open_gate();
    assert_eq!(within(&held, "the call"), (ErrorCode::Module, FAILED_MESSAGE.to_owned()));
    inst.runtime.wait_for_waiting(2);
    assert_eq!(inst.runtime.late_context_uses.load(Ordering::SeqCst), 0);
}

/// [SPEC INTERFACE §2.9.2] A deferred invocation's ownership is released once no thread of the
/// module uses its context.
#[test]
fn a_deferred_context_is_released_after_its_last_use() {
    let inst = Instance::new();
    let (held, deferred) = inst.submit(c"lane_context");
    inst.runtime.wait_for_waiting(1);
    assert_eq!(inst.dispatch("panic").0, ErrorCode::Module);
    assert_eq!(within(&held, "the invocation"), (ErrorCode::Module, FAILED_MESSAGE.to_owned()));
    assert!(!deferred.released.load(Ordering::SeqCst), "released during a use of its context");
    inst.runtime.open_gate();
    inst.runtime.wait_for_waiting(2);
    assert!(deferred.released.load(Ordering::SeqCst), "never released");
}
