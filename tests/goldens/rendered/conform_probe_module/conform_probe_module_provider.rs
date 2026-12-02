// conform_probe_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module conform_probe_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of conform_probe_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::conform_probe_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance.
    fn init(init: sdk__::provider::ModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `capabilities` (`conform_probe.capabilities`).
    fn capabilities(&self, request: t__::conform_probe::CapabilitiesRequest) -> ::core::result::Result<t__::conform_probe::CapabilitiesResponse, sdk__::failure::Failure>;
    /// Handles `counts` (`conform_probe.counts`).
    fn counts(&self, request: t__::conform_probe::CountsRequest) -> ::core::result::Result<t__::conform_probe::CountsResponse, sdk__::failure::Failure>;
    /// Handles `hold_gate` (`conform_probe.hold_gate`).
    fn hold_gate(&self, request: t__::conform_probe::HoldGateRequest) -> ::core::result::Result<t__::conform_probe::HoldGateResponse, sdk__::failure::Failure>;
    /// Handles `lane_job` (`conform_probe.lane_job`).
    fn lane_job(&self, request: t__::conform_probe::LaneJobRequest) -> ::core::result::Result<t__::conform_probe::LaneJobResponse, sdk__::failure::Failure>;
    /// Handles `publish_burst` (`conform_probe.publish_burst`).
    fn publish_burst(&self, request: t__::conform_probe::PublishBurstRequest) -> ::core::result::Result<t__::conform_probe::PublishBurstResponse, sdk__::failure::Failure>;
    /// Handles `release_gate` (`conform_probe.release_gate`).
    fn release_gate(&self, request: t__::conform_probe::ReleaseGateRequest) -> ::core::result::Result<t__::conform_probe::ReleaseGateResponse, sdk__::failure::Failure>;
    /// Handles `trigger_panic` (`conform_probe.trigger_panic`).
    fn trigger_panic(&self, request: t__::conform_probe::TriggerPanicRequest) -> ::core::result::Result<t__::conform_probe::TriggerPanicResponse, sdk__::failure::Failure>;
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
    /// Handles `capabilities` (`conform_probe.capabilities`) asynchronously on the confined module thread.
    fn capabilities(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::conform_probe::CapabilitiesRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::conform_probe::CapabilitiesResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `counts` (`conform_probe.counts`) asynchronously on the confined module thread.
    fn counts(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::conform_probe::CountsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::conform_probe::CountsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `hold_gate` (`conform_probe.hold_gate`) asynchronously on the confined module thread.
    fn hold_gate(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::conform_probe::HoldGateRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::conform_probe::HoldGateResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `lane_job` (`conform_probe.lane_job`) asynchronously on the confined module thread.
    fn lane_job(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::conform_probe::LaneJobRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::conform_probe::LaneJobResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `publish_burst` (`conform_probe.publish_burst`) asynchronously on the confined module thread.
    fn publish_burst(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::conform_probe::PublishBurstRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::conform_probe::PublishBurstResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `release_gate` (`conform_probe.release_gate`) asynchronously on the confined module thread.
    fn release_gate(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::conform_probe::ReleaseGateRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::conform_probe::ReleaseGateResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `trigger_panic` (`conform_probe.trigger_panic`) asynchronously on the confined module thread.
    fn trigger_panic(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::conform_probe::TriggerPanicRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::conform_probe::TriggerPanicResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_conform_probe_Burst_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_conform_probe_Burst_event_t>() };
    loop { match f__.pc {
        0 => { let v__ = unsafe { sdk__::arena::in_bytes(s__.data, s__.data_len)? }; f__.entries.push((sdk__::cbor::Value::text("data"), v__)); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("seq"), sdk__::cbor::Value::Uint(s__.seq))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_conform_probe_Burst_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_conform_probe_Burst_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("data").ok_or_else(|| ::std::string::String::from("missing field"))?; let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; d__.data = p__; d__.data_len = n__; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("seq").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.seq = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_conform_probe_Lane_kind_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_conform_probe_Lane_kind_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("refuse"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("wait"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_conform_probe_Lane_kind_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_conform_probe_Lane_kind_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_conform_probe_Lane_kind_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::conform_probe::LaneKind as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_conform_probe_Mode_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_conform_probe_Mode_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("confined"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("shared"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_conform_probe_Mode_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_conform_probe_Mode_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_conform_probe_Mode_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::conform_probe::Mode as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_conform_probe_Panic_where_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_conform_probe_Panic_where_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("async"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("end_callback"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("handler"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("lane"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_conform_probe_Panic_where_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_conform_probe_Panic_where_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_conform_probe_Panic_where_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::conform_probe::PanicWhere as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_conform_probe_Probe_kind_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_conform_probe_Probe_kind_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("consumer"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("counts"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("fatal"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("gate"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("lane"))),
        5 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("panic"))),
        6 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("publish"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_conform_probe_Probe_kind_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_conform_probe_Probe_kind_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_conform_probe_Probe_kind_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::conform_probe::ProbeKind as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        6 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        4 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 5; ::core::result::Result::Ok(::core::option::Option::None) }
        5 => { d__.kind = 6; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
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
            "capabilities" => {
                let req__ = sdk__::provider::decode_request::<t__::conform_probe::CapabilitiesRequest>(params, false)?;
                let resp__ = instance.capabilities(req__)?;
                sdk__::provider::encode_checked_response::<t__::conform_probe::CapabilitiesResponse>(&resp__, false)
            }
            "counts" => {
                let req__ = sdk__::provider::decode_request::<t__::conform_probe::CountsRequest>(params, false)?;
                let resp__ = instance.counts(req__)?;
                sdk__::provider::encode_checked_response::<t__::conform_probe::CountsResponse>(&resp__, false)
            }
            "hold_gate" => {
                let req__ = sdk__::provider::decode_request::<t__::conform_probe::HoldGateRequest>(params, false)?;
                let resp__ = instance.hold_gate(req__)?;
                sdk__::provider::encode_checked_response::<t__::conform_probe::HoldGateResponse>(&resp__, false)
            }
            "lane_job" => {
                let req__ = sdk__::provider::decode_request::<t__::conform_probe::LaneJobRequest>(params, false)?;
                let resp__ = instance.lane_job(req__)?;
                sdk__::provider::encode_checked_response::<t__::conform_probe::LaneJobResponse>(&resp__, false)
            }
            "publish_burst" => {
                let req__ = sdk__::provider::decode_request::<t__::conform_probe::PublishBurstRequest>(params, false)?;
                let resp__ = instance.publish_burst(req__)?;
                sdk__::provider::encode_checked_response::<t__::conform_probe::PublishBurstResponse>(&resp__, false)
            }
            "release_gate" => {
                let req__ = sdk__::provider::decode_request::<t__::conform_probe::ReleaseGateRequest>(params, false)?;
                let resp__ = instance.release_gate(req__)?;
                sdk__::provider::encode_checked_response::<t__::conform_probe::ReleaseGateResponse>(&resp__, false)
            }
            "trigger_panic" => {
                let req__ = sdk__::provider::decode_request::<t__::conform_probe::TriggerPanicRequest>(params, false)?;
                let resp__ = instance.trigger_panic(req__)?;
                sdk__::provider::encode_checked_response::<t__::conform_probe::TriggerPanicResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_0__: *mut bool = unsafe { *params[0].cast::<*mut bool>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_1__: *mut t__::C::logos_conform_probe_Mode_t = unsafe { *params[1].cast::<*mut t__::C::logos_conform_probe_Mode_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_2__: *mut *mut t__::C::logos_conform_probe_Probe_kind_t = unsafe { *params[2].cast::<*mut *mut t__::C::logos_conform_probe_Probe_kind_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_3__: *mut usize = unsafe { *params[3].cast::<*mut usize>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::CapabilitiesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.capabilities(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::CapabilitiesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_1__: t__::C::logos_conform_probe_Mode_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: *mut t__::C::logos_conform_probe_Probe_kind_t = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("async_api").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("mode").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_conform_probe_Mode_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("probes").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_conform_probe_Probe_kind_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_conform_probe_Probe_kind_t, x__, buf__.add(i__).cast(), 2))? }; } loc_2__ = buf__; loc_3__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; } unsafe { *out_1__ = loc_1__; } unsafe { *out_2__ = loc_2__; } unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            1 => {
                let out_0__: *mut u64 = unsafe { *params[0].cast::<*mut u64>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_1__: *mut u32 = unsafe { *params[1].cast::<*mut u32>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_2__: *mut u64 = unsafe { *params[2].cast::<*mut u64>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_3__: *mut u64 = unsafe { *params[3].cast::<*mut u64>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_4__: *mut u64 = unsafe { *params[4].cast::<*mut u64>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_5__: *mut u64 = unsafe { *params[5].cast::<*mut u64>() };
                if out_5__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::CountsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.counts(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::CountsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_1__: u32 = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("invocations_outstanding").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("last_publish_refusal_code").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_1__ = sdk__::convert::out_u32(fv__)?;
                    }
                    { let fv__ = resp_val__.get("live_tasks").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_2__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("posts_refused").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("publish_refusals").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("running_lane_jobs").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_5__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; } unsafe { *out_1__ = loc_1__; } unsafe { *out_2__ = loc_2__; } unsafe { *out_3__ = loc_3__; } unsafe { *out_4__ = loc_4__; } unsafe { *out_5__ = loc_5__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            2 => {
                let out_3__: *mut bool = unsafe { *params[3].cast::<*mut bool>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_4__: *mut bool = unsafe { *params[4].cast::<*mut bool>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_5__: *mut u64 = unsafe { *params[5].cast::<*mut u64>() };
                if out_5__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("gate"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let pres__ = unsafe { *params[1].cast::<bool>() }; if pres__ { let val__: u32 = unsafe { *params[2].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("timeout_ms"), sdk__::cbor::Value::Uint(u64::from(val__)))); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::HoldGateRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.hold_gate(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::HoldGateResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("cancelled").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("released").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("thread").ok_or_else(|| ::std::string::String::from("missing response field"))?;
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
            3 => {
                let out_4__: *mut bool = unsafe { *params[4].cast::<*mut bool>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_5__: *mut bool = unsafe { *params[5].cast::<*mut bool>() };
                if out_5__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_6__: *mut bool = unsafe { *params[6].cast::<*mut bool>() };
                if out_6__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_7__: *mut u64 = unsafe { *params[7].cast::<*mut u64>() };
                if out_7__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("gate"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[1].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("hold_ms"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let ptr__: *const t__::C::logos_conform_probe_Lane_kind_t = unsafe { *params[2].cast::<*const t__::C::logos_conform_probe_Lane_kind_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_conform_probe_Lane_kind_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("lane"), v__));
                    let val__: bool = unsafe { *params[3].cast::<bool>() }; entries__.push((sdk__::cbor::Value::text("observe_cancel"), sdk__::cbor::Value::Bool(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::LaneJobRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.lane_job(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::LaneJobResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("cancelled").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("completed").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_5__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("refused").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_6__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("thread").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_7__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_4__ = loc_4__; } unsafe { *out_5__ = loc_5__; } unsafe { *out_6__ = loc_6__; } unsafe { *out_7__ = loc_7__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            4 => {
                let out_3__: *mut u32 = unsafe { *params[3].cast::<*mut u32>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_4__: *mut u32 = unsafe { *params[4].cast::<*mut u32>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_5__: *mut *mut u32 = unsafe { *params[5].cast::<*mut *mut u32>() };
                if out_5__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_6__: *mut usize = unsafe { *params[6].cast::<*mut usize>() };
                if out_6__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("count"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[1].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("payload_size"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: bool = unsafe { *params[2].cast::<bool>() }; entries__.push((sdk__::cbor::Value::text("scoped"), sdk__::cbor::Value::Bool(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::PublishBurstRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.publish_burst(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::PublishBurstResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: u32 = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: u32 = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: *mut u32 = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("accepted").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_u32(fv__)?;
                    }
                    { let fv__ = resp_val__.get("refused").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_u32(fv__)?;
                    }
                    { let fv__ = resp_val__.get("results").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<u32>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_u32(x__)?; } } loc_5__ = buf__; loc_6__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; } unsafe { *out_4__ = loc_4__; } unsafe { *out_5__ = loc_5__; } unsafe { *out_6__ = loc_6__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            5 => {
                let out_1__: *mut u32 = unsafe { *params[1].cast::<*mut u32>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("gate"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::ReleaseGateRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.release_gate(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::ReleaseGateResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: u32 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("released_waiters").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_1__ = sdk__::convert::out_u32(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            6 => {
                let out_1__: *mut bool = unsafe { *params[1].cast::<*mut bool>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_conform_probe_Panic_where_t = unsafe { *params[0].cast::<*const t__::C::logos_conform_probe_Panic_where_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_conform_probe_Panic_where_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("where"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::TriggerPanicRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.trigger_panic(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::TriggerPanicResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: bool = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("survived").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_1__ = sdk__::convert::out_bool(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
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
        ::std::boxed::Box::pin(async move {
            match method.as_str() {
                "capabilities" => {
                    let req__ = sdk__::provider::decode_request::<t__::conform_probe::CapabilitiesRequest>(&params, false)?;
                    let resp__ = M::capabilities(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::conform_probe::CapabilitiesResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "counts" => {
                    let req__ = sdk__::provider::decode_request::<t__::conform_probe::CountsRequest>(&params, false)?;
                    let resp__ = M::counts(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::conform_probe::CountsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "hold_gate" => {
                    let req__ = sdk__::provider::decode_request::<t__::conform_probe::HoldGateRequest>(&params, false)?;
                    let resp__ = M::hold_gate(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::conform_probe::HoldGateResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "lane_job" => {
                    let req__ = sdk__::provider::decode_request::<t__::conform_probe::LaneJobRequest>(&params, false)?;
                    let resp__ = M::lane_job(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::conform_probe::LaneJobResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "publish_burst" => {
                    let req__ = sdk__::provider::decode_request::<t__::conform_probe::PublishBurstRequest>(&params, false)?;
                    let resp__ = M::publish_burst(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::conform_probe::PublishBurstResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "release_gate" => {
                    let req__ = sdk__::provider::decode_request::<t__::conform_probe::ReleaseGateRequest>(&params, false)?;
                    let resp__ = M::release_gate(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::conform_probe::ReleaseGateResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "trigger_panic" => {
                    let req__ = sdk__::provider::decode_request::<t__::conform_probe::TriggerPanicRequest>(&params, false)?;
                    let resp__ = M::trigger_panic(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::conform_probe::TriggerPanicResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_0__: *mut bool = unsafe { *params[0].cast::<*mut bool>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_1__: *mut t__::C::logos_conform_probe_Mode_t = unsafe { *params[1].cast::<*mut t__::C::logos_conform_probe_Mode_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_2__: *mut *mut t__::C::logos_conform_probe_Probe_kind_t = unsafe { *params[2].cast::<*mut *mut t__::C::logos_conform_probe_Probe_kind_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_3__: *mut usize = unsafe { *params[3].cast::<*mut usize>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::CapabilitiesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let out_1_addr__ = out_1__ as usize;
                let out_2_addr__ = out_2__ as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::capabilities(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::CapabilitiesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_1__: t__::C::logos_conform_probe_Mode_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: *mut t__::C::logos_conform_probe_Probe_kind_t = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("async_api").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("mode").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_conform_probe_Mode_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("probes").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_conform_probe_Probe_kind_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_conform_probe_Probe_kind_t, x__, buf__.add(i__).cast(), 2))? }; } loc_2__ = buf__; loc_3__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut bool) = loc_0__; } unsafe { *(out_1_addr__ as *mut t__::C::logos_conform_probe_Mode_t) = loc_1__; } unsafe { *(out_2_addr__ as *mut *mut t__::C::logos_conform_probe_Probe_kind_t) = loc_2__; } unsafe { *(out_3_addr__ as *mut usize) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            1 => {
                let out_0__: *mut u64 = unsafe { *params[0].cast::<*mut u64>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_1__: *mut u32 = unsafe { *params[1].cast::<*mut u32>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_2__: *mut u64 = unsafe { *params[2].cast::<*mut u64>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_3__: *mut u64 = unsafe { *params[3].cast::<*mut u64>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_4__: *mut u64 = unsafe { *params[4].cast::<*mut u64>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_5__: *mut u64 = unsafe { *params[5].cast::<*mut u64>() };
                if out_5__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::CountsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let out_1_addr__ = out_1__ as usize;
                let out_2_addr__ = out_2__ as usize;
                let out_3_addr__ = out_3__ as usize;
                let out_4_addr__ = out_4__ as usize;
                let out_5_addr__ = out_5__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::counts(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::CountsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_1__: u32 = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("invocations_outstanding").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("last_publish_refusal_code").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_1__ = sdk__::convert::out_u32(fv__)?;
                    }
                    { let fv__ = resp_val__.get("live_tasks").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_2__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("posts_refused").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("publish_refusals").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("running_lane_jobs").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_5__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut u64) = loc_0__; } unsafe { *(out_1_addr__ as *mut u32) = loc_1__; } unsafe { *(out_2_addr__ as *mut u64) = loc_2__; } unsafe { *(out_3_addr__ as *mut u64) = loc_3__; } unsafe { *(out_4_addr__ as *mut u64) = loc_4__; } unsafe { *(out_5_addr__ as *mut u64) = loc_5__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            2 => {
                let out_3__: *mut bool = unsafe { *params[3].cast::<*mut bool>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_4__: *mut bool = unsafe { *params[4].cast::<*mut bool>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_5__: *mut u64 = unsafe { *params[5].cast::<*mut u64>() };
                if out_5__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("gate"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let pres__ = unsafe { *params[1].cast::<bool>() }; if pres__ { let val__: u32 = unsafe { *params[2].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("timeout_ms"), sdk__::cbor::Value::Uint(u64::from(val__)))); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::HoldGateRequest>(&mut req_val__, false) {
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
                let resp__ = match M::hold_gate(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::HoldGateResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("cancelled").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("released").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("thread").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_5__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut bool) = loc_3__; } unsafe { *(out_4_addr__ as *mut bool) = loc_4__; } unsafe { *(out_5_addr__ as *mut u64) = loc_5__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            3 => {
                let out_4__: *mut bool = unsafe { *params[4].cast::<*mut bool>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_5__: *mut bool = unsafe { *params[5].cast::<*mut bool>() };
                if out_5__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_6__: *mut bool = unsafe { *params[6].cast::<*mut bool>() };
                if out_6__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_7__: *mut u64 = unsafe { *params[7].cast::<*mut u64>() };
                if out_7__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("gate"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[1].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("hold_ms"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let ptr__: *const t__::C::logos_conform_probe_Lane_kind_t = unsafe { *params[2].cast::<*const t__::C::logos_conform_probe_Lane_kind_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_conform_probe_Lane_kind_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("lane"), v__));
                    let val__: bool = unsafe { *params[3].cast::<bool>() }; entries__.push((sdk__::cbor::Value::text("observe_cancel"), sdk__::cbor::Value::Bool(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::LaneJobRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_4_addr__ = out_4__ as usize;
                let out_5_addr__ = out_5__ as usize;
                let out_6_addr__ = out_6__ as usize;
                let out_7_addr__ = out_7__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::lane_job(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::LaneJobResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("cancelled").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("completed").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_5__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("refused").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_6__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("thread").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_7__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_4_addr__ as *mut bool) = loc_4__; } unsafe { *(out_5_addr__ as *mut bool) = loc_5__; } unsafe { *(out_6_addr__ as *mut bool) = loc_6__; } unsafe { *(out_7_addr__ as *mut u64) = loc_7__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            4 => {
                let out_3__: *mut u32 = unsafe { *params[3].cast::<*mut u32>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_4__: *mut u32 = unsafe { *params[4].cast::<*mut u32>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_5__: *mut *mut u32 = unsafe { *params[5].cast::<*mut *mut u32>() };
                if out_5__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_6__: *mut usize = unsafe { *params[6].cast::<*mut usize>() };
                if out_6__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("count"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: u32 = unsafe { *params[1].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("payload_size"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: bool = unsafe { *params[2].cast::<bool>() }; entries__.push((sdk__::cbor::Value::text("scoped"), sdk__::cbor::Value::Bool(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::PublishBurstRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let out_4_addr__ = out_4__ as usize;
                let out_5_addr__ = out_5__ as usize;
                let out_6_addr__ = out_6__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::publish_burst(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::PublishBurstResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: u32 = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: u32 = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: *mut u32 = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("accepted").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_u32(fv__)?;
                    }
                    { let fv__ = resp_val__.get("refused").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_u32(fv__)?;
                    }
                    { let fv__ = resp_val__.get("results").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<u32>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_u32(x__)?; } } loc_5__ = buf__; loc_6__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut u32) = loc_3__; } unsafe { *(out_4_addr__ as *mut u32) = loc_4__; } unsafe { *(out_5_addr__ as *mut *mut u32) = loc_5__; } unsafe { *(out_6_addr__ as *mut usize) = loc_6__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            5 => {
                let out_1__: *mut u32 = unsafe { *params[1].cast::<*mut u32>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("gate"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::ReleaseGateRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::release_gate(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::ReleaseGateResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: u32 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("released_waiters").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_1__ = sdk__::convert::out_u32(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut u32) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            6 => {
                let out_1__: *mut bool = unsafe { *params[1].cast::<*mut bool>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_conform_probe_Panic_where_t = unsafe { *params[0].cast::<*const t__::C::logos_conform_probe_Panic_where_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_conform_probe_Panic_where_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("where"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::conform_probe::TriggerPanicRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::trigger_panic(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::conform_probe::TriggerPanicResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: bool = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("survived").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_1__ = sdk__::convert::out_bool(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut bool) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
