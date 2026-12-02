// fetch_fake_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module fetch_fake_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of fetch_fake_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::fetch_fake_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance.
    fn init(init: sdk__::provider::ModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `fetch_readiness` (`lcn.storage_fetch.fetch_readiness`).
    fn fetch_readiness(&self, request: t__::lcn::storage_fetch::FetchReadinessRequest) -> ::core::result::Result<t__::lcn::storage_fetch::FetchReadinessResponse, sdk__::failure::Failure>;
    /// Handles `read_object` (`lcn.storage_fetch.read_object`).
    fn read_object(&self, request: t__::lcn::storage_fetch::ReadObjectRequest) -> ::core::result::Result<t__::lcn::storage_fetch::ReadObjectResponse, sdk__::failure::Failure>;
    /// Handles `set_fault` (`fetch_fake.set_fault`).
    fn set_fault(&self, request: t__::fetch_fake::SetFaultRequest) -> ::core::result::Result<t__::fetch_fake::SetFaultResponse, sdk__::failure::Failure>;
    /// Handles `set_readiness` (`fetch_fake.set_readiness`).
    fn set_readiness(&self, request: t__::fetch_fake::SetReadinessRequest) -> ::core::result::Result<t__::fetch_fake::SetReadinessResponse, sdk__::failure::Failure>;
    /// Handles `stat_object` (`lcn.storage_fetch.stat_object`).
    fn stat_object(&self, request: t__::lcn::storage_fetch::StatObjectRequest) -> ::core::result::Result<t__::lcn::storage_fetch::StatObjectResponse, sdk__::failure::Failure>;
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
    /// Handles `fetch_readiness` (`lcn.storage_fetch.fetch_readiness`) asynchronously on the confined module thread.
    fn fetch_readiness(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lcn::storage_fetch::FetchReadinessRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lcn::storage_fetch::FetchReadinessResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `read_object` (`lcn.storage_fetch.read_object`) asynchronously on the confined module thread.
    fn read_object(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lcn::storage_fetch::ReadObjectRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lcn::storage_fetch::ReadObjectResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `set_fault` (`fetch_fake.set_fault`) asynchronously on the confined module thread.
    fn set_fault(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::fetch_fake::SetFaultRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::fetch_fake::SetFaultResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `set_readiness` (`fetch_fake.set_readiness`) asynchronously on the confined module thread.
    fn set_readiness(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::fetch_fake::SetReadinessRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::fetch_fake::SetReadinessResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `stat_object` (`lcn.storage_fetch.stat_object`) asynchronously on the confined module thread.
    fn stat_object(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lcn::storage_fetch::StatObjectRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lcn::storage_fetch::StatObjectResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_fetch_fake_Set_readiness_request_Held_LI_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_fetch_fake_Set_readiness_request_Held_LI_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(unsafe { sdk__::arena::in_bytes(s__.data, s__.len)? }))
}
#[rustfmt::skip]
unsafe fn c_out_logos_fetch_fake_Set_readiness_request_Held_LI_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_fetch_fake_Set_readiness_request_Held_LI_t>() };
    let (p__, n__) = sdk__::convert::out_bytes(a__, f__.v)?;
    d__.data = p__; d__.len = n__;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_fetch_fake_Set_readiness_request_Readiness_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_fetch_fake_Set_readiness_request_Readiness_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("offline"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("ready"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("starting"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_fetch_fake_Set_readiness_request_Readiness_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_fetch_fake_Set_readiness_request_Readiness_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_fetch_fake_Set_readiness_request_Readiness_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::fetch_fake::SetReadinessRequest_Readiness as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_storage_fetch_Failure_Code_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_storage_fetch_Failure_Code_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("invalid-length"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("invalid-locator"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("not-ready"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("out-of-range"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("unavailable"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lcn_NS_storage_fetch_Failure_Code_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_storage_fetch_Failure_Code_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_storage_fetch_Failure_Code_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lcn::storage_fetch::Failure_Code as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        3 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        4 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_storage_fetch_Locator_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_storage_fetch_Locator_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(unsafe { sdk__::arena::in_bytes(s__.data, s__.len)? }))
}
#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_storage_fetch_Locator_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_storage_fetch_Locator_t>() };
    let (p__, n__) = sdk__::convert::out_bytes(a__, f__.v)?;
    d__.data = p__; d__.len = n__;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t>() };
    loop { match f__.pc {
        0 => { let v__ = unsafe { sdk__::arena::in_bytes(s__.data, s__.data_len)? }; f__.entries.push((sdk__::cbor::Value::text("data"), v__)); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("data").ok_or_else(|| ::std::string::String::from("missing field"))?; let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; d__.data = p__; d__.data_len = n__; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_storage_fetch_Readiness_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_storage_fetch_Readiness_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("offline"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("ready"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("starting"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lcn_NS_storage_fetch_Readiness_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_storage_fetch_Readiness_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_storage_fetch_Readiness_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lcn::storage_fetch::Readiness as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("size"), sdk__::cbor::Value::Uint(s__.size))); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("size").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.size = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_storage_fetch_Failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_storage_fetch_Failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Failure_Code_t, (&raw const s__.code).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("code"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_detail { f__.pc = 3; continue; } f__.entries.push((sdk__::cbor::Value::text("detail"), unsafe { sdk__::arena::in_text(s__.detail)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_storage_fetch_Failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_storage_fetch_Failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Failure_Code_t, fv__, (&raw mut d__.code).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("detail") else { d__.has_detail = false; f__.pc = 2; continue; }; d__.has_detail = true; d__.detail = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Readiness_t, (&raw const s__.readiness).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("readiness"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("readiness").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Readiness_t, fv__, (&raw mut d__.readiness).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_storage_fetch_Read_object_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t, (unsafe { &raw const s__.value.arm_Map_data }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lcn_NS_storage_fetch_Read_object_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_storage_fetch_Read_object_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lcn::storage_fetch::ReadObjectResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_data }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_storage_fetch_Stat_object_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t, (unsafe { &raw const s__.value.arm_Map_size }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lcn_NS_storage_fetch_Stat_object_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_storage_fetch_Stat_object_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lcn::storage_fetch::StatObjectResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_size }).cast(), f__.depth + 1))) }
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
            "fetch_readiness" => {
                let req__ = sdk__::provider::decode_request::<t__::lcn::storage_fetch::FetchReadinessRequest>(params, false)?;
                let resp__ = instance.fetch_readiness(req__)?;
                sdk__::provider::encode_checked_response::<t__::lcn::storage_fetch::FetchReadinessResponse>(&resp__, false)
            }
            "read_object" => {
                let req__ = sdk__::provider::decode_request::<t__::lcn::storage_fetch::ReadObjectRequest>(params, false)?;
                let resp__ = instance.read_object(req__)?;
                sdk__::provider::encode_checked_response::<t__::lcn::storage_fetch::ReadObjectResponse>(&resp__, false)
            }
            "set_fault" => {
                let req__ = sdk__::provider::decode_request::<t__::fetch_fake::SetFaultRequest>(params, false)?;
                let resp__ = instance.set_fault(req__)?;
                sdk__::provider::encode_checked_response::<t__::fetch_fake::SetFaultResponse>(&resp__, false)
            }
            "set_readiness" => {
                let req__ = sdk__::provider::decode_request::<t__::fetch_fake::SetReadinessRequest>(params, false)?;
                let resp__ = instance.set_readiness(req__)?;
                sdk__::provider::encode_checked_response::<t__::fetch_fake::SetReadinessResponse>(&resp__, false)
            }
            "stat_object" => {
                let req__ = sdk__::provider::decode_request::<t__::lcn::storage_fetch::StatObjectRequest>(params, false)?;
                let resp__ = instance.stat_object(req__)?;
                sdk__::provider::encode_checked_response::<t__::lcn::storage_fetch::StatObjectResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("delay_ms"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let bp__: sdk__::abi::c::logos_bstr_size_1_4096_t = unsafe { *params[1].cast::<sdk__::abi::c::logos_bstr_size_1_4096_t>() }; let bl__: usize = unsafe { *params[2].cast::<usize>() }; entries__.push((sdk__::cbor::Value::text("object"), unsafe { sdk__::arena::in_bytes(bp__, bl__)? }));
                    let val__: u32 = unsafe { *params[3].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("unavailable"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::fetch_fake::SetFaultRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.set_fault(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::fetch_fake::SetFaultResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            1 => {
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let lp__: *const t__::C::logos_fetch_fake_Set_readiness_request_Held_LI_t = unsafe { *params[0].cast::<*const t__::C::logos_fetch_fake_Set_readiness_request_Held_LI_t>() }; let lc__: usize = unsafe { *params[1].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_fetch_fake_Set_readiness_request_Held_LI_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.push((sdk__::cbor::Value::text("held"), sdk__::cbor::Value::Array(xs__)));
                    let ptr__: *const t__::C::logos_fetch_fake_Set_readiness_request_Readiness_t = unsafe { *params[2].cast::<*const t__::C::logos_fetch_fake_Set_readiness_request_Readiness_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_fetch_fake_Set_readiness_request_Readiness_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("readiness"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::fetch_fake::SetReadinessRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.set_readiness(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::fetch_fake::SetReadinessResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            2 => {
                let out_0__: *mut t__::C::logos_lcn_NS_storage_fetch_Readiness_t = unsafe { *params[0].cast::<*mut t__::C::logos_lcn_NS_storage_fetch_Readiness_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lcn::storage_fetch::FetchReadinessRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.fetch_readiness(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lcn::storage_fetch::FetchReadinessResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_lcn_NS_storage_fetch_Readiness_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("readiness").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Readiness_t, fv__, (&raw mut loc_0__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            3 => {
                let out_3__: *mut t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("length"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let ptr__: *const t__::C::logos_lcn_NS_storage_fetch_Locator_t = unsafe { *params[1].cast::<*const t__::C::logos_lcn_NS_storage_fetch_Locator_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Locator_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("object"), v__));
                    let val__: u64 = unsafe { *params[2].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("offset"), sdk__::cbor::Value::Uint(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lcn::storage_fetch::ReadObjectRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.read_object(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lcn::storage_fetch::ReadObjectResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Read_object_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            4 => {
                let out_1__: *mut t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_lcn_NS_storage_fetch_Locator_t = unsafe { *params[0].cast::<*const t__::C::logos_lcn_NS_storage_fetch_Locator_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Locator_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("object"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lcn::storage_fetch::StatObjectRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.stat_object(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lcn::storage_fetch::StatObjectResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Stat_object_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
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
                "fetch_readiness" => {
                    let req__ = sdk__::provider::decode_request::<t__::lcn::storage_fetch::FetchReadinessRequest>(&params, false)?;
                    let resp__ = M::fetch_readiness(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lcn::storage_fetch::FetchReadinessResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "read_object" => {
                    let req__ = sdk__::provider::decode_request::<t__::lcn::storage_fetch::ReadObjectRequest>(&params, false)?;
                    let resp__ = M::read_object(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lcn::storage_fetch::ReadObjectResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "set_fault" => {
                    let req__ = sdk__::provider::decode_request::<t__::fetch_fake::SetFaultRequest>(&params, false)?;
                    let resp__ = M::set_fault(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::fetch_fake::SetFaultResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "set_readiness" => {
                    let req__ = sdk__::provider::decode_request::<t__::fetch_fake::SetReadinessRequest>(&params, false)?;
                    let resp__ = M::set_readiness(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::fetch_fake::SetReadinessResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "stat_object" => {
                    let req__ = sdk__::provider::decode_request::<t__::lcn::storage_fetch::StatObjectRequest>(&params, false)?;
                    let resp__ = M::stat_object(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lcn::storage_fetch::StatObjectResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("delay_ms"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let bp__: sdk__::abi::c::logos_bstr_size_1_4096_t = unsafe { *params[1].cast::<sdk__::abi::c::logos_bstr_size_1_4096_t>() }; let bl__: usize = unsafe { *params[2].cast::<usize>() }; entries__.push((sdk__::cbor::Value::text("object"), unsafe { sdk__::arena::in_bytes(bp__, bl__)? }));
                    let val__: u32 = unsafe { *params[3].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("unavailable"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::fetch_fake::SetFaultRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::set_fault(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::fetch_fake::SetFaultResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            1 => {
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let lp__: *const t__::C::logos_fetch_fake_Set_readiness_request_Held_LI_t = unsafe { *params[0].cast::<*const t__::C::logos_fetch_fake_Set_readiness_request_Held_LI_t>() }; let lc__: usize = unsafe { *params[1].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_fetch_fake_Set_readiness_request_Held_LI_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.push((sdk__::cbor::Value::text("held"), sdk__::cbor::Value::Array(xs__)));
                    let ptr__: *const t__::C::logos_fetch_fake_Set_readiness_request_Readiness_t = unsafe { *params[2].cast::<*const t__::C::logos_fetch_fake_Set_readiness_request_Readiness_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_fetch_fake_Set_readiness_request_Readiness_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("readiness"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::fetch_fake::SetReadinessRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::set_readiness(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::fetch_fake::SetReadinessResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            2 => {
                let out_0__: *mut t__::C::logos_lcn_NS_storage_fetch_Readiness_t = unsafe { *params[0].cast::<*mut t__::C::logos_lcn_NS_storage_fetch_Readiness_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lcn::storage_fetch::FetchReadinessRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::fetch_readiness(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lcn::storage_fetch::FetchReadinessResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_lcn_NS_storage_fetch_Readiness_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("readiness").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Readiness_t, fv__, (&raw mut loc_0__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_lcn_NS_storage_fetch_Readiness_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            3 => {
                let out_3__: *mut t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u32 = unsafe { *params[0].cast::<u32>() }; entries__.push((sdk__::cbor::Value::text("length"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let ptr__: *const t__::C::logos_lcn_NS_storage_fetch_Locator_t = unsafe { *params[1].cast::<*const t__::C::logos_lcn_NS_storage_fetch_Locator_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Locator_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("object"), v__));
                    let val__: u64 = unsafe { *params[2].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("offset"), sdk__::cbor::Value::Uint(val__)));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lcn::storage_fetch::ReadObjectRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::read_object(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lcn::storage_fetch::ReadObjectResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Read_object_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            4 => {
                let out_1__: *mut t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_lcn_NS_storage_fetch_Locator_t = unsafe { *params[0].cast::<*const t__::C::logos_lcn_NS_storage_fetch_Locator_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_storage_fetch_Locator_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("object"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lcn::storage_fetch::StatObjectRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::stat_object(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lcn::storage_fetch::StatObjectResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_storage_fetch_Stat_object_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
