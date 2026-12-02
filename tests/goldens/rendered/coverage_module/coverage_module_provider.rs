// coverage_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module coverage_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of coverage_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::coverage_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance.
    fn init(init: sdk__::provider::ModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `mark` (`coverage.mark`).
    fn mark(&self, request: sdk__::wipe::Sensitive<t__::coverage::MarkRequest>) -> ::core::result::Result<t__::coverage::MarkResponse, sdk__::failure::Failure>;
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
    /// Handles `mark` (`coverage.mark`) asynchronously on the confined module thread.
    fn mark(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: sdk__::wipe::Sensitive<t__::coverage::MarkRequest>) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::coverage::MarkResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_coverage_Flag_AR_False_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_coverage_Flag_AR_False_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("n"), sdk__::cbor::Value::Uint(u64::from(s__.n)))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("on"), sdk__::cbor::Value::Bool(s__.on))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_coverage_Flag_AR_False_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_coverage_Flag_AR_False_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("n").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.n = sdk__::convert::out_u8(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("on").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.on = sdk__::convert::out_bool(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_coverage_Flag_AR_True_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_coverage_Flag_AR_True_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("n"), sdk__::cbor::Value::Uint(u64::from(s__.n)))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("on"), sdk__::cbor::Value::Bool(s__.on))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_coverage_Flag_AR_True_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_coverage_Flag_AR_True_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("n").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.n = sdk__::convert::out_u8(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("on").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.on = sdk__::convert::out_bool(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_coverage_Level_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_coverage_Level_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::convert::in_signed(-1i64))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::convert::in_signed(-2i64))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Uint(0u64))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_coverage_Level_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_coverage_Level_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_coverage_Level_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::coverage::Level as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_coverage_Sign_AR_Neg1_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_coverage_Sign_AR_Neg1_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("sign"), sdk__::convert::in_signed(s__.sign))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("v"), sdk__::convert::in_signed(i64::from(s__.v)))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_coverage_Sign_AR_Neg1_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_coverage_Sign_AR_Neg1_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("sign").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.sign = sdk__::convert::out_i64(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("v").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.v = sdk__::convert::out_i16(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_coverage_Sign_AR_Num1_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_coverage_Sign_AR_Num1_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("sign"), sdk__::cbor::Value::Uint(s__.sign))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("v"), sdk__::convert::in_signed(i64::from(s__.v)))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_coverage_Sign_AR_Num1_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_coverage_Sign_AR_Num1_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("sign").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.sign = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("v").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.v = sdk__::convert::out_i16(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_coverage_Widths_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_coverage_Widths_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("short"), sdk__::convert::in_signed(i64::from(s__.short_)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("small"), sdk__::cbor::Value::Uint(u64::from(s__.small)))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("word"), sdk__::convert::in_signed(i64::from(s__.word)))); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_coverage_Widths_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_coverage_Widths_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("short").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.short_ = sdk__::convert::out_i16(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("small").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.small = sdk__::convert::out_u8(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("word").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.word = sdk__::convert::out_i32(fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_coverage_Flag_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_coverage_Flag_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_coverage_Flag_AR_False_t, (unsafe { &raw const s__.value.arm_False }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_coverage_Flag_AR_True_t, (unsafe { &raw const s__.value.arm_True }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_coverage_Flag_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_coverage_Flag_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_coverage_Flag_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::coverage::Flag as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_coverage_Flag_AR_False_t, f__.v, (unsafe { &raw mut d__.value.arm_False }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_coverage_Flag_AR_True_t, f__.v, (unsafe { &raw mut d__.value.arm_True }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_coverage_Sign_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_coverage_Sign_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_coverage_Sign_AR_Neg1_t, (unsafe { &raw const s__.value.arm_Neg1 }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_coverage_Sign_AR_Num1_t, (unsafe { &raw const s__.value.arm_Num1 }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_coverage_Sign_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_coverage_Sign_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_coverage_Sign_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::coverage::Sign as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_coverage_Sign_AR_Neg1_t, f__.v, (unsafe { &raw mut d__.value.arm_Neg1 }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_coverage_Sign_AR_Num1_t, f__.v, (unsafe { &raw mut d__.value.arm_Num1 }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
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
            "mark" => {
                let req__ = sdk__::provider::decode_request::<t__::coverage::MarkRequest>(params, true)?;
                let resp__ = instance.mark(sdk__::wipe::Sensitive::new(req__))?;
                sdk__::provider::encode_checked_response::<t__::coverage::MarkResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_4__: *mut bool = unsafe { *params[4].cast::<*mut bool>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_coverage_Flag_t = unsafe { *params[0].cast::<*const t__::C::logos_coverage_Flag_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_coverage_Flag_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("flag"), v__));
                    let ptr__: *const t__::C::logos_coverage_Level_t = unsafe { *params[1].cast::<*const t__::C::logos_coverage_Level_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_coverage_Level_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("level"), v__));
                    let ptr__: *const t__::C::logos_coverage_Sign_t = unsafe { *params[2].cast::<*const t__::C::logos_coverage_Sign_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_coverage_Sign_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("sign"), v__));
                    let ptr__: *const t__::C::logos_coverage_Widths_t = unsafe { *params[3].cast::<*const t__::C::logos_coverage_Widths_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_coverage_Widths_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("widths"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::coverage::MarkRequest>(&mut req_val__, true) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.mark(sdk__::wipe::Sensitive::new(req__)) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::coverage::MarkResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: bool = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("accepted").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_bool(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_4__ = loc_4__; }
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
        let params = sdk__::wipe::Sensitive::new(params);
        ::std::boxed::Box::pin(async move {
            match method.as_str() {
                "mark" => {
                    let req__ = sdk__::provider::decode_request::<t__::coverage::MarkRequest>(params.expose(), true)?;
                    let resp__ = M::mark(::std::rc::Rc::clone(&self.0), inv, sdk__::wipe::Sensitive::new(req__)).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::coverage::MarkResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_4__: *mut bool = unsafe { *params[4].cast::<*mut bool>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_coverage_Flag_t = unsafe { *params[0].cast::<*const t__::C::logos_coverage_Flag_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_coverage_Flag_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("flag"), v__));
                    let ptr__: *const t__::C::logos_coverage_Level_t = unsafe { *params[1].cast::<*const t__::C::logos_coverage_Level_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_coverage_Level_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("level"), v__));
                    let ptr__: *const t__::C::logos_coverage_Sign_t = unsafe { *params[2].cast::<*const t__::C::logos_coverage_Sign_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_coverage_Sign_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("sign"), v__));
                    let ptr__: *const t__::C::logos_coverage_Widths_t = unsafe { *params[3].cast::<*const t__::C::logos_coverage_Widths_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_coverage_Widths_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("widths"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::coverage::MarkRequest>(&mut req_val__, true) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_4_addr__ = out_4__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::mark(m__, inv, sdk__::wipe::Sensitive::new(req__)).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::coverage::MarkResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: bool = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("accepted").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_4__ = sdk__::convert::out_bool(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_4_addr__ as *mut bool) = loc_4__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
