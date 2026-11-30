//! Shared-mode Rust `tuner_module` conformance fixture (CONFIG §6, §8; stepSDK-plan §7.1 R3).

#[rustfmt::skip]
#[path = "../../../goldens/rendered/tuner_module/tuner_module_types.rs"]
pub mod tuner_module_types;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/tuner_module/tuner_module_provider.rs"]
pub mod tuner_module_provider;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/tuner_module/tuner_module_module.rs"]
pub mod tuner_module_module;

/// Bridges exported C symbols to the shared-mode Rust provider runtime.
pub type Hooks = logos_sdk::provider::SharedHooks<tuner_module_provider::Runtime<imp::Tuner>>;

#[forbid(unsafe_code)]
mod imp {
    use super::tuner_module_provider::Provider;
    use super::tuner_module_types::configuration::tuner::Config;
    use super::tuner_module_types::radio::{NowRequest, NowResponse};
    use logos_sdk::failure::Failure;
    use logos_sdk::provider::ModuleInit;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[derive(Debug)]
    struct Active {
        station: String,
        volume: u32,
    }

    #[derive(Debug)]
    pub struct Tuner {
        revision: u64,
        applied: AtomicU64,
        active: Mutex<Active>,
    }

    impl Provider for Tuner {
        fn init(init: ModuleInit, config: Config) -> Result<Self, Failure> {
            if config.station.0.as_str() == "broken" {
                return Err(Failure::module("the tuner is broken"));
            }
            Ok(Tuner {
                revision: init.configuration_revision.unwrap_or(0),
                applied: AtomicU64::new(0),
                active: Mutex::new(Active {
                    station: config.station.0.as_str().to_owned(),
                    volume: config.volume,
                }),
            })
        }

        fn apply_configuration(&self, config: Config) -> Result<(), Failure> {
            if config.station.0.as_str() == "refuse" {
                return Err(Failure::module("the tuner refuses"));
            }
            let mut active = self.active.lock().map_err(|_| Failure::module("poisoned lock"))?;
            active.station = config.station.0.as_str().to_owned();
            active.volume = config.volume;
            self.applied.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }

        fn now(&self, _request: NowRequest) -> Result<NowResponse, Failure> {
            let active = self.active.lock().map_err(|_| Failure::module("poisoned lock"))?;
            Ok(NowResponse {
                applied: self.applied.load(Ordering::SeqCst),
                band: None,
                revision: self.revision,
                station: active.station.clone(),
                volume: active.volume,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::tuner_module_module::*;
    use super::tuner_module_types::configuration::ROOTS;
    use super::tuner_module_types::configuration::tuner::{Config, Station};
    use super::tuner_module_types::radio::{NowRequest, NowResponse};
    use logos_sdk::abi::{
        LOGOS_C_CONTEXT_MODEL, LOGOS_C_CONTEXT_PROFILE, LOGOS_C_CONTEXT_SUITE,
        LOGOS_MODULE_INIT_ABI_VERSION, LOGOS_OK, LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION,
        LogosInvocationAccess, LogosInvocationContext, LogosModuleContext, LogosModuleInitInput,
        LogosResult, LogosRuntimeControlBinding, LogosRuntimeControlVtable,
    };
    use logos_sdk::cbor::{self, Value};
    use logos_sdk::failure::ErrorCode;
    use logos_sdk::typed::{BoundedText, decode, to_cbor};
    use std::ffi::{c_char, c_void};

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

    fn make_cfg_input(station: &str, volume: u32, rev: u64, bad_root: bool) -> Vec<u8> {
        let cfg = Config {
            pad: None,
            presets: None,
            station: Station(BoundedText::new(station).unwrap()),
            volume,
        };
        let mut sroot = ROOTS.schema_root;
        if bad_root {
            sroot[0] ^= 0xFF;
        }
        let commit = Value::Map(vec![
            (Value::text("commitment_model"), Value::text(LOGOS_C_CONTEXT_MODEL)),
            (Value::text("hash_profile"), Value::text(LOGOS_C_CONTEXT_PROFILE)),
            (Value::text("hash_suite"), Value::text(LOGOS_C_CONTEXT_SUITE)),
            (Value::text("schema_root"), Value::Bytes(sroot.to_vec())),
            (Value::text("schema_subtree_root"), Value::Bytes(ROOTS.subtree_root.to_vec())),
        ]);
        let doc = Value::Map(vec![
            (Value::text("schema_commitment"), commit),
            (Value::text("value"), Value::Bytes(to_cbor(&cfg))),
            (Value::text("value_revision"), Value::Uint(rev)),
        ]);
        cbor::encode(&doc).unwrap()
    }

    #[test]
    fn tuner_config_and_live_reconfiguration() {
        let mut dummy = 1u8;
        let dummy_ptr: *mut c_void = (&raw mut dummy).cast();
        let rc = LogosRuntimeControlBinding { vtable: &VT, state: dummy_ptr };
        let base_inp = |cfg: &[u8]| LogosModuleInitInput {
            abi_version: LOGOS_MODULE_INIT_ABI_VERSION,
            struct_size: size_of::<LogosModuleInitInput>(),
            runtime_control: &rc,
            publish_user_data: std::ptr::null_mut(),
            publish: None,
            state_dir: std::ptr::null(),
            configuration_cbor: if cfg.is_empty() { std::ptr::null() } else { cfg.as_ptr() },
            configuration_cbor_len: cfg.len(),
            invocation_access: LogosInvocationAccess { state: dummy_ptr, current: Some(s_cur) },
        };

        // Missing config -> INVALID_PARAMS
        let mut ctx: *mut LogosModuleContext = std::ptr::null_mut();
        let inp = base_inp(&[]);
        // SAFETY: test ABI call.
        let r = unsafe { logos_tuner_module_MODULE_init(&inp, &mut ctx) };
        assert_eq!(r.code, ErrorCode::InvalidParams.raw());
        assert!(ctx.is_null());

        // Stale commitment -> VERSION_MISMATCH
        let stale = make_cfg_input("jazz", 5, 1, true);
        let inp = base_inp(&stale);
        // SAFETY: test ABI call.
        let r = unsafe { logos_tuner_module_MODULE_init(&inp, &mut ctx) };
        assert_eq!(r.code, ErrorCode::VersionMismatch.raw());
        assert!(ctx.is_null());

        // Station "broken" -> MODULE_ERROR
        let broken = make_cfg_input("broken", 5, 1, false);
        let inp = base_inp(&broken);
        // SAFETY: test ABI call.
        let r = unsafe { logos_tuner_module_MODULE_init(&inp, &mut ctx) };
        assert_eq!(r.code, ErrorCode::Module.raw());
        assert!(ctx.is_null());

        // Valid init
        let init_cfg = make_cfg_input("jazz", 5, 3, false);
        let inp = base_inp(&init_cfg);
        // SAFETY: test ABI call.
        let r = unsafe { logos_tuner_module_MODULE_init(&inp, &mut ctx) };
        assert_eq!(r.code, LOGOS_OK);
        assert!(!ctx.is_null());

        let call_now = |ctx: *mut LogosModuleContext| -> NowResponse {
            let req = to_cbor(&NowRequest { verbose: None });
            let mut out: *mut u8 = std::ptr::null_mut();
            let mut out_len: usize = 0;
            // SAFETY: live context and valid buffers.
            let r = unsafe {
                logos_tuner_module_MODULE_dispatch(
                    ctx,
                    c"now".as_ptr(),
                    req.as_ptr(),
                    req.len(),
                    &mut out,
                    &mut out_len,
                )
            };
            assert_eq!(r.code, LOGOS_OK);
            // SAFETY: valid response buffer returned by dispatch.
            let slice = unsafe { std::slice::from_raw_parts(out, out_len) };
            let resp = decode::<NowResponse>(slice, false).unwrap();
            // SAFETY: free returned buffer once.
            unsafe { logos_tuner_module_MODULE_free(ctx, out.cast()) };
            resp
        };

        let n0 = call_now(ctx);
        assert_eq!((n0.station.as_str(), n0.volume, n0.revision, n0.applied), ("jazz", 5, 3, 0));

        // Live apply -> updates active config
        let next_cfg = make_cfg_input("rock", 9, 4, false);
        // SAFETY: live context.
        let r = unsafe {
            logos_tuner_module_MODULE_apply_configuration(ctx, next_cfg.as_ptr(), next_cfg.len())
        };
        assert_eq!(r.code, LOGOS_OK);
        let n1 = call_now(ctx);
        assert_eq!((n1.station.as_str(), n1.volume, n1.applied), ("rock", 9, 1));

        // Refused apply -> leaves previous config in force
        let refuse_cfg = make_cfg_input("refuse", 1, 5, false);
        // SAFETY: live context.
        let r = unsafe {
            logos_tuner_module_MODULE_apply_configuration(
                ctx,
                refuse_cfg.as_ptr(),
                refuse_cfg.len(),
            )
        };
        assert_eq!(r.code, ErrorCode::Module.raw());
        let n2 = call_now(ctx);
        assert_eq!((n2.station.as_str(), n2.volume, n2.applied), ("rock", 9, 1));

        // SAFETY: destroy once.
        unsafe { logos_tuner_module_MODULE_destroy(ctx) };
    }
}
