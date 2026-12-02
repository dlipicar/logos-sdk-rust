// watch_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module watch_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of watch_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::watch_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance.
    fn init(init: sdk__::provider::ModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `probe` (`watch.probe`).
    fn probe(&self, request: t__::watch::ProbeRequest) -> ::core::result::Result<t__::watch::ProbeResponse, sdk__::failure::Failure>;
}

/// The confined-mode provider trait for this module (G335, INTERFACE §2.9.2).
/// The module type need not be `Send` or `Sync`: it is created, invoked, destroyed,
/// and dropped exclusively on its confined module thread.
#[rustfmt::skip]
pub trait ConfinedProvider: ::core::marker::Sized + 'static {
    /// Initializes a confined module instance on its module thread.
    fn init(init: sdk__::async_provider::ConfinedModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure>;
    /// Optional teardown hook run on the module thread during destroy step 2 (Fable S6).
    fn destroy(&self) {}
    /// Handles `probe` (`watch.probe`) asynchronously on the confined module thread.
    fn probe(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::watch::ProbeRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::watch::ProbeResponse, sdk__::failure::Failure>> + 'static>>;
}

/// Shared-mode runtime bridge for `logos_sdk::provider::SharedHooks<Runtime<M>>`.
#[derive(Debug)]
pub struct Runtime<M>(::core::marker::PhantomData<fn() -> M>);

#[rustfmt::skip]
impl<M: Provider> sdk__::provider::SharedRuntime for Runtime<M> {
    const DECLARES_EVENTS: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::None;
    type Instance = M;

    fn create(init: sdk__::provider::ModuleInit) -> ::core::result::Result<M, sdk__::failure::Failure> {
        M::init(init)
    }

    fn destroy(instance: M) { M::destroy(instance); }

    fn dispatch(instance: &M, bare: &str, params: &[u8]) -> ::core::result::Result<::std::vec::Vec<u8>, sdk__::failure::Failure> {
        match bare {
            "probe" => {
                let req__ = sdk__::provider::decode_request::<t__::watch::ProbeRequest>(params, false)?;
                let resp__ = instance.probe(req__)?;
                sdk__::provider::encode_checked_response::<t__::watch::ProbeResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_5__: *mut u32 = unsafe { *params[5].cast::<*mut u32>() };
                if out_5__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_6__: *mut t__::C::logos_tstr_size_0_512_t = unsafe { *params[6].cast::<*mut t__::C::logos_tstr_size_0_512_t>() };
                if out_6__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_7__: *mut u64 = unsafe { *params[7].cast::<*mut u64>() };
                if out_7__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("channel"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[1].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("op"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[2].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("route"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[3].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("slot"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u64 = unsafe { *params[4].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("value"), sdk__::cbor::Value::Uint(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::watch::ProbeRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.probe(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::watch::ProbeResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_5__: u32 = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: t__::C::logos_tstr_size_0_512_t = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("code").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_5__ = sdk__::convert::out_u32(fv__)?;
                    }
                    { let fv__ = resp_val__.get("note").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_6__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("value").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_7__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_5__ = loc_5__; } unsafe { *out_6__ = loc_6__; } unsafe { *out_7__ = loc_7__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            _ => sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index"),
        }
    }
}

/// Confined-mode runtime bridge for `logos_sdk::async_provider::ConfinedHooks<ConfinedRuntime<M>>`.
pub struct ConfinedRuntime<M>(::std::rc::Rc<M>);

#[rustfmt::skip]
impl<M: ConfinedProvider> sdk__::async_provider::ConfinedRuntime for ConfinedRuntime<M> {
    const HAS_EVENTS: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::None;
    const CONFIG_LIVE: bool = false;

    fn init(init: sdk__::async_provider::ConfinedModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> {
        M::init(init).map(|m__| ConfinedRuntime(::std::rc::Rc::new(m__)))
    }

    fn destroy(&self) { self.0.destroy(); }

    fn dispatch_async(self: ::std::rc::Rc<Self>, method: ::std::string::String, params: ::std::vec::Vec<u8>, inv: sdk__::async_provider::Invocation) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<(::std::vec::Vec<u8>, bool), sdk__::failure::Failure>> + 'static>> {
        ::std::boxed::Box::pin(async move {
            match method.as_str() {
                "probe" => {
                    let req__ = sdk__::provider::decode_request::<t__::watch::ProbeRequest>(&params, false)?;
                    let resp__ = M::probe(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::watch::ProbeResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_5__: *mut u32 = unsafe { *params[5].cast::<*mut u32>() };
                if out_5__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_6__: *mut t__::C::logos_tstr_size_0_512_t = unsafe { *params[6].cast::<*mut t__::C::logos_tstr_size_0_512_t>() };
                if out_6__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_7__: *mut u64 = unsafe { *params[7].cast::<*mut u64>() };
                if out_7__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("channel"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[1].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("op"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[2].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("route"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[3].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("slot"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u64 = unsafe { *params[4].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("value"), sdk__::cbor::Value::Uint(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::watch::ProbeRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_5_addr__ = out_5__ as usize;
                let out_6_addr__ = out_6__ as usize;
                let out_7_addr__ = out_7__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::probe(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::watch::ProbeResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_5__: u32 = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: t__::C::logos_tstr_size_0_512_t = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("code").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_5__ = sdk__::convert::out_u32(fv__)?;
                    }
                    { let fv__ = resp_val__.get("note").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_6__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("value").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_7__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_5_addr__ as *mut u32) = loc_5__; } unsafe { *(out_6_addr__ as *mut t__::C::logos_tstr_size_0_512_t) = loc_6__; } unsafe { *(out_7_addr__ as *mut u64) = loc_7__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
