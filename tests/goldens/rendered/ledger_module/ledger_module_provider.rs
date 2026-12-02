// ledger_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module ledger_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of ledger_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::ledger_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance.
    fn init(init: sdk__::provider::ModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `post` (`ledger.post`).
    fn post(&self, request: t__::ledger::PostRequest) -> ::core::result::Result<t__::ledger::PostResponse, sdk__::failure::Failure>;
    /// Handles `probe` (`ledger.probe`).
    fn probe(&self, request: t__::ledger::ProbeRequest) -> ::core::result::Result<t__::ledger::ProbeResponse, sdk__::failure::Failure>;
    /// Handles `seal` (`ledger.seal`).
    fn seal(&self, request: sdk__::wipe::Sensitive<t__::ledger::SealRequest>) -> ::core::result::Result<sdk__::wipe::Sensitive<t__::ledger::SealResponse>, sdk__::failure::Failure>;
    /// Handles `wait` (`ledger.wait`).
    fn wait(&self, request: t__::ledger::WaitRequest) -> ::core::result::Result<t__::ledger::WaitResponse, sdk__::failure::Failure>;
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
    /// Handles `post` (`ledger.post`) asynchronously on the confined module thread.
    fn post(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::ledger::PostRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::ledger::PostResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `probe` (`ledger.probe`) asynchronously on the confined module thread.
    fn probe(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::ledger::ProbeRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::ledger::ProbeResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `seal` (`ledger.seal`) asynchronously on the confined module thread.
    fn seal(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: sdk__::wipe::Sensitive<t__::ledger::SealRequest>) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<sdk__::wipe::Sensitive<t__::ledger::SealResponse>, sdk__::failure::Failure>> + 'static>>;
    /// Handles `wait` (`ledger.wait`) asynchronously on the confined module thread.
    fn wait(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::ledger::WaitRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::ledger::WaitResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_ledger_Posted_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_ledger_Posted_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("key"), unsafe { sdk__::arena::in_text(s__.key)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("total"), sdk__::cbor::Value::Uint(s__.total))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_ledger_Posted_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_ledger_Posted_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("key").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.key = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("total").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.total = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

/// Shared-mode runtime bridge for `logos_sdk::provider::SharedHooks<Runtime<M>>`.
#[derive(Debug)]
pub struct Runtime<M>(::core::marker::PhantomData<fn() -> M>);

#[rustfmt::skip]
impl<M: Provider> sdk__::provider::SharedRuntime for Runtime<M> {
    const DECLARES_EVENTS: bool = true;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::None;
    type Instance = M;

    fn create(init: sdk__::provider::ModuleInit) -> ::core::result::Result<M, sdk__::failure::Failure> {
        M::init(init)
    }

    fn destroy(instance: M) { M::destroy(instance); }

    fn dispatch(instance: &M, bare: &str, params: &[u8]) -> ::core::result::Result<::std::vec::Vec<u8>, sdk__::failure::Failure> {
        match bare {
            "post" => {
                let req__ = sdk__::provider::decode_request::<t__::ledger::PostRequest>(params, false)?;
                let resp__ = instance.post(req__)?;
                sdk__::provider::encode_checked_response::<t__::ledger::PostResponse>(&resp__, false)
            }
            "probe" => {
                let req__ = sdk__::provider::decode_request::<t__::ledger::ProbeRequest>(params, false)?;
                let resp__ = instance.probe(req__)?;
                sdk__::provider::encode_checked_response::<t__::ledger::ProbeResponse>(&resp__, false)
            }
            "seal" => {
                let req__ = sdk__::provider::decode_request::<t__::ledger::SealRequest>(params, true)?;
                let resp__ = instance.seal(sdk__::wipe::Sensitive::new(req__))?;
                sdk__::provider::encode_checked_response::<t__::ledger::SealResponse>(resp__.expose(), true)
            }
            "wait" => {
                let req__ = sdk__::provider::decode_request::<t__::ledger::WaitRequest>(params, false)?;
                let resp__ = instance.wait(req__)?;
                sdk__::provider::encode_checked_response::<t__::ledger::WaitResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_2__: *mut u64 = unsafe { *params[2].cast::<*mut u64>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_3__: *mut u64 = unsafe { *params[3].cast::<*mut u64>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("amount"), sdk__::cbor::Value::Uint(val__)));
                    let val__: t__::C::logos_tstr_size_1_64_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_1_64_t>() }; entries__.push((sdk__::cbor::Value::text("key"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::ledger::PostRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.post(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::ledger::PostResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("thread").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_2__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("total").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; } unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            1 => {
                let out_2__: *mut t__::C::logos_tstr_size_0_256_t = unsafe { *params[2].cast::<*mut t__::C::logos_tstr_size_0_256_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_3__: *mut u64 = unsafe { *params[3].cast::<*mut u64>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_4__: *mut u64 = unsafe { *params[4].cast::<*mut u64>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("channel"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u64 = unsafe { *params[1].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("value"), sdk__::cbor::Value::Uint(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::ledger::ProbeRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.probe(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::ledger::ProbeResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_tstr_size_0_256_t = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("note").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_2__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("thread").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("value").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; } unsafe { *out_3__ = loc_3__; } unsafe { *out_4__ = loc_4__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            2 => {
                let out_2__: *mut t__::C::logos_bstr_size_1_256_t = unsafe { *params[2].cast::<*mut t__::C::logos_bstr_size_1_256_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_3__: *mut usize = unsafe { *params[3].cast::<*mut usize>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let bp__: t__::C::logos_bstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_bstr_size_1_256_t>() }; let bl__: usize = unsafe { *params[1].cast::<usize>() }; entries__.push((sdk__::cbor::Value::text("secret"), unsafe { sdk__::arena::in_bytes(bp__, bl__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::ledger::SealRequest>(&mut req_val__, true) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.seal(sdk__::wipe::Sensitive::new(req__)) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::ledger::SealResponse>(resp__.expose(), true) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_bstr_size_1_256_t = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("sealed").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; loc_2__ = p__; loc_3__ = n__;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if true { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; } unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            3 => {
                let out_3__: *mut t__::C::logos_tstr_size_0_256_t = unsafe { *params[3].cast::<*mut t__::C::logos_tstr_size_0_256_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_4__: *mut u64 = unsafe { *params[4].cast::<*mut u64>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_5__: *mut u64 = unsafe { *params[5].cast::<*mut u64>() };
                if out_5__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("channel"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[1].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("millis"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u64 = unsafe { *params[2].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("value"), sdk__::cbor::Value::Uint(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::ledger::WaitRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.wait(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::ledger::WaitResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_tstr_size_0_256_t = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("note").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("thread").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("value").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_5__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; } unsafe { *out_4__ = loc_4__; } unsafe { *out_5__ = loc_5__; }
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
    const HAS_EVENTS: bool = true;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::None;
    const CONFIG_LIVE: bool = false;

    fn init(init: sdk__::async_provider::ConfinedModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> {
        M::init(init).map(|m__| ConfinedRuntime(::std::rc::Rc::new(m__)))
    }

    fn destroy(&self) { self.0.destroy(); }

    fn dispatch_async(self: ::std::rc::Rc<Self>, method: ::std::string::String, params: ::std::vec::Vec<u8>, inv: sdk__::async_provider::Invocation) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<(::std::vec::Vec<u8>, bool), sdk__::failure::Failure>> + 'static>> {
        let params = sdk__::wipe::Sensitive::new(params);
        ::std::boxed::Box::pin(async move {
            match method.as_str() {
                "post" => {
                    let req__ = sdk__::provider::decode_request::<t__::ledger::PostRequest>(params.expose(), false)?;
                    let resp__ = M::post(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::ledger::PostResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "probe" => {
                    let req__ = sdk__::provider::decode_request::<t__::ledger::ProbeRequest>(params.expose(), false)?;
                    let resp__ = M::probe(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::ledger::ProbeResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "seal" => {
                    let req__ = sdk__::provider::decode_request::<t__::ledger::SealRequest>(params.expose(), true)?;
                    let resp__ = M::seal(::std::rc::Rc::clone(&self.0), inv, sdk__::wipe::Sensitive::new(req__)).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::ledger::SealResponse>(resp__.expose(), true)?;
                    ::core::result::Result::Ok((bytes__, true))
                }
                "wait" => {
                    let req__ = sdk__::provider::decode_request::<t__::ledger::WaitRequest>(params.expose(), false)?;
                    let resp__ = M::wait(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::ledger::WaitResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_2__: *mut u64 = unsafe { *params[2].cast::<*mut u64>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_3__: *mut u64 = unsafe { *params[3].cast::<*mut u64>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("amount"), sdk__::cbor::Value::Uint(val__)));
                    let val__: t__::C::logos_tstr_size_1_64_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_1_64_t>() }; entries__.push((sdk__::cbor::Value::text("key"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::ledger::PostRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::post(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::ledger::PostResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("thread").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_2__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("total").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut u64) = loc_2__; } unsafe { *(out_3_addr__ as *mut u64) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            1 => {
                let out_2__: *mut t__::C::logos_tstr_size_0_256_t = unsafe { *params[2].cast::<*mut t__::C::logos_tstr_size_0_256_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_3__: *mut u64 = unsafe { *params[3].cast::<*mut u64>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_4__: *mut u64 = unsafe { *params[4].cast::<*mut u64>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("channel"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u64 = unsafe { *params[1].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("value"), sdk__::cbor::Value::Uint(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::ledger::ProbeRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let out_3_addr__ = out_3__ as usize;
                let out_4_addr__ = out_4__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::probe(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::ledger::ProbeResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_tstr_size_0_256_t = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("note").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_2__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("thread").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("value").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_tstr_size_0_256_t) = loc_2__; } unsafe { *(out_3_addr__ as *mut u64) = loc_3__; } unsafe { *(out_4_addr__ as *mut u64) = loc_4__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            2 => {
                let out_2__: *mut t__::C::logos_bstr_size_1_256_t = unsafe { *params[2].cast::<*mut t__::C::logos_bstr_size_1_256_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_3__: *mut usize = unsafe { *params[3].cast::<*mut usize>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let bp__: t__::C::logos_bstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_bstr_size_1_256_t>() }; let bl__: usize = unsafe { *params[1].cast::<usize>() }; entries__.push((sdk__::cbor::Value::text("secret"), unsafe { sdk__::arena::in_bytes(bp__, bl__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::ledger::SealRequest>(&mut req_val__, true) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::seal(m__, inv, sdk__::wipe::Sensitive::new(req__)).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::ledger::SealResponse>(resp__.expose(), true) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_bstr_size_1_256_t = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("sealed").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; loc_2__ = p__; loc_3__ = n__;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if true { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_bstr_size_1_256_t) = loc_2__; } unsafe { *(out_3_addr__ as *mut usize) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            3 => {
                let out_3__: *mut t__::C::logos_tstr_size_0_256_t = unsafe { *params[3].cast::<*mut t__::C::logos_tstr_size_0_256_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_4__: *mut u64 = unsafe { *params[4].cast::<*mut u64>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_5__: *mut u64 = unsafe { *params[5].cast::<*mut u64>() };
                if out_5__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("channel"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[1].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("millis"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u64 = unsafe { *params[2].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("value"), sdk__::cbor::Value::Uint(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::ledger::WaitRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let out_4_addr__ = out_4__ as usize;
                let out_5_addr__ = out_5__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::wait(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::ledger::WaitResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_tstr_size_0_256_t = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("note").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("thread").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("value").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_5__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut t__::C::logos_tstr_size_0_256_t) = loc_3__; } unsafe { *(out_4_addr__ as *mut u64) = loc_4__; } unsafe { *(out_5_addr__ as *mut u64) = loc_5__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
