//! Shared-mode Rust `conform_probe_module` conformance fixture (stepSDK-plan §6.2, §7.1 R3).

#[rustfmt::skip]
#[path = "../../../goldens/rendered/conform_probe_module/conform_probe_module_types.rs"]
pub mod conform_probe_module_types;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/conform_probe_module/conform_probe_module_provider.rs"]
pub mod conform_probe_module_provider;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/conform_probe_module/conform_probe_module_module.rs"]
pub mod conform_probe_module_module;

/// Bridges exported C symbols to the shared-mode Rust provider runtime.
pub type Hooks =
    logos_sdk::provider::SharedHooks<conform_probe_module_provider::Runtime<imp::ConformProbe>>;

#[forbid(unsafe_code)]
mod imp {
    use super::conform_probe_module_provider::Provider;
    use super::conform_probe_module_types::conform_probe::{
        BurstEvent, CapabilitiesRequest, CapabilitiesResponse, CountsRequest, CountsResponse,
        HoldGateRequest, HoldGateResponse, LaneJobRequest, LaneJobResponse, Mode, ProbeKind,
        PublishBurstRequest, PublishBurstResponse, ReleaseGateRequest, ReleaseGateResponse,
        TriggerPanicRequest, TriggerPanicResponse,
    };
    use logos_sdk::failure::Failure;
    use logos_sdk::provider::{ModuleInit, Services};
    use logos_sdk::typed::BoundedBytes;
    use std::collections::HashMap;
    use std::hash::{Hash, Hasher};
    use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
    use std::sync::{Condvar, Mutex};
    use std::time::{Duration, Instant};

    #[derive(Debug, Default)]
    struct GateState {
        waiters: u32,
        released: bool,
    }

    #[derive(Debug)]
    pub struct ConformProbe {
        services: Services,
        gates: Mutex<HashMap<u32, GateState>>,
        cv: Condvar,
        seq: AtomicU64,
        publish_refusals: AtomicU64,
        last_publish_refusal_code: AtomicU32,
    }

    fn thread_id_u64() -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        std::thread::current().id().hash(&mut h);
        h.finish()
    }

    impl Provider for ConformProbe {
        fn init(init: ModuleInit) -> Result<Self, Failure> {
            Ok(ConformProbe {
                services: init.services,
                gates: Mutex::new(HashMap::new()),
                cv: Condvar::new(),
                seq: AtomicU64::new(0),
                publish_refusals: AtomicU64::new(0),
                last_publish_refusal_code: AtomicU32::new(0),
            })
        }

        fn capabilities(
            &self,
            _request: CapabilitiesRequest,
        ) -> Result<CapabilitiesResponse, Failure> {
            Ok(CapabilitiesResponse {
                async_api: false,
                mode: Mode::Shared,
                // `ProbeKind::Lane` and `ProbeKind::Panic` (which requires the service thread
                // and prepared `report_failure` call per Fable S4) are enabled in R4.
                probes: vec![ProbeKind::Gate, ProbeKind::Publish, ProbeKind::Counts],
            })
        }

        fn counts(&self, _request: CountsRequest) -> Result<CountsResponse, Failure> {
            Ok(CountsResponse {
                invocations_outstanding: 0,
                last_publish_refusal_code: self.last_publish_refusal_code.load(Ordering::SeqCst),
                live_tasks: 0,
                posts_refused: 0,
                publish_refusals: self.publish_refusals.load(Ordering::SeqCst),
                running_lane_jobs: 0,
            })
        }

        fn hold_gate(&self, request: HoldGateRequest) -> Result<HoldGateResponse, Failure> {
            let timeout = Duration::from_millis(u64::from(request.timeout_ms.unwrap_or(10_000)));
            let deadline = Instant::now() + timeout;
            let mut map = self.gates.lock().map_err(|_| Failure::module("poisoned gate lock"))?;
            let entry = map.entry(request.gate).or_default();
            if entry.released {
                entry.released = false;
                return Ok(HoldGateResponse {
                    cancelled: self.services.is_cancelled(),
                    released: true,
                    thread: thread_id_u64(),
                });
            }
            entry.waiters += 1;
            let mut released = false;
            let mut cancelled = false;
            loop {
                if self.services.is_cancelled() {
                    cancelled = true;
                    break;
                }
                if map.get(&request.gate).is_some_and(|g| g.released) {
                    released = true;
                    break;
                }
                let now = Instant::now();
                if now >= deadline {
                    break;
                }
                let step = (deadline - now).min(Duration::from_millis(5));
                let (m, _) = self
                    .cv
                    .wait_timeout(map, step)
                    .map_err(|_| Failure::module("poisoned gate lock"))?;
                map = m;
            }
            if let Some(g) = map.get_mut(&request.gate) {
                g.waiters = g.waiters.saturating_sub(1);
                if g.waiters == 0 {
                    map.remove(&request.gate);
                }
            }
            Ok(HoldGateResponse { cancelled, released, thread: thread_id_u64() })
        }

        fn release_gate(
            &self,
            request: ReleaseGateRequest,
        ) -> Result<ReleaseGateResponse, Failure> {
            let mut map = self.gates.lock().map_err(|_| Failure::module("poisoned gate lock"))?;
            let entry = map.entry(request.gate).or_default();
            let waiters = entry.waiters;
            entry.released = true;
            self.cv.notify_all();
            Ok(ReleaseGateResponse { released_waiters: waiters })
        }

        fn publish_burst(
            &self,
            request: PublishBurstRequest,
        ) -> Result<PublishBurstResponse, Failure> {
            let payload_len = (request.payload_size as usize).min(262_144);
            let data = BoundedBytes::new(vec![0xABu8; payload_len])
                .map_err(|e| Failure::module(e.to_string()))?;
            let mut accepted = 0u32;
            let mut refused = 0u32;
            let mut results = Vec::with_capacity(request.count as usize);
            for _ in 0..request.count {
                let seq = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
                let ev = BurstEvent { data: data.clone(), seq };
                let r = if request.scoped {
                    self.services.publish_scoped(&ev)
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
                        self.publish_refusals.fetch_add(1, Ordering::SeqCst);
                        self.last_publish_refusal_code.store(code, Ordering::SeqCst);
                        results.push(code);
                    }
                }
            }
            Ok(PublishBurstResponse { accepted, refused, results })
        }

        fn lane_job(&self, _request: LaneJobRequest) -> Result<LaneJobResponse, Failure> {
            Err(Failure::module("lanes require confined mode (R4)"))
        }

        fn trigger_panic(
            &self,
            _request: TriggerPanicRequest,
        ) -> Result<TriggerPanicResponse, Failure> {
            panic!("conform_probe secret payload 42")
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
        LOGOS_MODULE_INIT_ABI_VERSION, LOGOS_OK, LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION,
        LogosErrorCode, LogosInvocationAccess, LogosInvocationContext, LogosModuleContext,
        LogosModuleInitInput, LogosResult, LogosRuntimeControlBinding, LogosRuntimeControlVtable,
    };
    use logos_sdk::failure::ErrorCode;
    use logos_sdk::typed::to_cbor;
    use std::ffi::{CStr, c_char, c_void};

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
        _: *const c_char,
        _: *const u8,
        _: usize,
        _: *const logos_sdk::abi::LogosAsyncOptions,
        _: *const logos_sdk::abi::LogosAsyncCallbacks,
        _: *mut logos_sdk::abi::LogosAsyncCall,
    ) -> LogosResult {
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
    fn panic_is_caught_with_fixed_text_and_fails_instance() {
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

        let req = to_cbor(&TriggerPanicRequest { r#where: PanicWhere::Handler });
        let mut out: *mut u8 = std::ptr::null_mut();
        let mut out_len: usize = 0;
        // SAFETY: live context; panic must be caught and answered MODULE_ERROR.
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
        assert!(!msg.contains("secret"));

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

        // SAFETY: destroy once.
        unsafe { logos_conform_probe_module_MODULE_destroy(ctx) };
    }
}
