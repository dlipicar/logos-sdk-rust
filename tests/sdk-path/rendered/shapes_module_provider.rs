// shapes_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module shapes_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of shapes_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::shapes_module_types as t__;
use ::sdk_reexport::sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance.
    fn init(init: sdk__::provider::ModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `pick` (`shapes.pick`).
    fn pick(&self, request: t__::shapes::PickRequest) -> ::core::result::Result<t__::shapes::PickResponse, sdk__::failure::Failure>;
    /// Handles `ping` (`shapes.ping`).
    fn ping(&self, request: t__::shapes::PingRequest) -> ::core::result::Result<t__::shapes::PingResponse, sdk__::failure::Failure>;
    /// Handles `reflect` (`shapes.reflect`).
    fn reflect(&self, request: t__::shapes::ReflectRequest) -> ::core::result::Result<t__::shapes::ReflectResponse, sdk__::failure::Failure>;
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
    /// Handles `pick` (`shapes.pick`) asynchronously on the confined module thread.
    fn pick(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::shapes::PickRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::shapes::PickResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `ping` (`shapes.ping`) asynchronously on the confined module thread.
    fn ping(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::shapes::PingRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::shapes::PingResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `reflect` (`shapes.reflect`) asynchronously on the confined module thread.
    fn reflect(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::shapes::ReflectRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::shapes::ReflectResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Blob_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Blob_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(unsafe { sdk__::arena::in_bytes(s__.data, s__.len)? }))
}
#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Blob_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Blob_t>() };
    let (p__, n__) = sdk__::convert::out_bytes(a__, f__.v)?;
    d__.data = p__; d__.len = n__;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Digest_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Digest_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Digest_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Digest_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Entry_AR_Dir_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Entry_AR_Dir_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.entries, s__.entries_count)?; let mut out__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let el__ = unsafe { *s__.entries.add(i__) }; out__.push(unsafe { sdk__::arena::in_text(el__)? }); } f__.entries.push((sdk__::cbor::Value::text("entries"), sdk__::cbor::Value::Array(out__))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("path"), unsafe { sdk__::arena::in_text(s__.path)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Entry_AR_Dir_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Entry_AR_Dir_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("entries").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<*const ::std::ffi::c_char>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_text(a__, x__)?; } } d__.entries = buf__.cast_const(); d__.entries_count = xs__.len(); f__.pc = 1; }
        1 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("path").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.path = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Entry_AR_File_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Entry_AR_File_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("path"), unsafe { sdk__::arena::in_text(s__.path)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Entry_AR_File_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Entry_AR_File_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("path").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.path = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Names_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Names_t>() };
    let n__ = sdk__::arena::counted(s__.items, s__.count)?;
    let mut out__ = ::std::vec::Vec::with_capacity(n__);
    for i__ in 0..n__ { let el__ = unsafe { *s__.items.add(i__) }; out__.push(unsafe { sdk__::arena::in_text(el__)? }); }
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(out__)))
}
#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Names_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Names_t>() };
    let xs__ = f__.v.as_array().ok_or_else(|| ::std::string::String::from("expected array"))?;
    let buf__ = a__.list::<t__::C::logos_tstr_size_1_8_t>(xs__.len())?;
    for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_text(a__, x__)?; } }
    d__.items = buf__.cast_const(); d__.count = xs__.len();
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Pair_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Pair_t>() };
    if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); }
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Tree_t, sdk__::arena::present(s__.item_0)?.cast(), f__.depth + 1))); }
        1 => { f__.list.push(sdk__::cbor::Value::Uint(s__.item_1)); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Pair_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Pair_t>() };
    let xs__ = f__.v.as_array().ok_or_else(|| ::std::string::String::from("expected tuple"))?;
    if xs__.len() != 2 { return ::core::result::Result::Err(::std::string::String::from("tuple length mismatch")); }
    loop { match f__.pc {
        0 => { let p__ = a__.boxed::<t__::C::logos_shapes_Tree_t>()?; d__.item_0 = p__.cast_const(); f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Tree_t, &xs__[0], p__.cast(), f__.depth + 1))); }
        1 => { d__.item_1 = sdk__::convert::out_u64(&xs__[1])?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Pick_request_AR_Id_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Pick_request_AR_Id_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("by"), unsafe { sdk__::arena::in_text(s__.by)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("id"), sdk__::cbor::Value::Uint(s__.id))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Pick_request_AR_Id_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Pick_request_AR_Id_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("by").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.by = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.id = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Pick_request_AR_Name_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Pick_request_AR_Name_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("by"), unsafe { sdk__::arena::in_text(s__.by)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("name"), unsafe { sdk__::arena::in_text(s__.name)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Pick_request_AR_Name_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Pick_request_AR_Name_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("by").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.by = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("name").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.name = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Pick_response_AR_False_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Pick_response_AR_False_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("found"), sdk__::cbor::Value::Bool(s__.found))); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Pick_response_AR_False_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Pick_response_AR_False_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("found").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.found = sdk__::convert::out_bool(fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_request_E_LI_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_request_E_LI_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_request_E_LI_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_request_E_LI_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_request_F_LI_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_request_F_LI_t>() };
    if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); }
    loop { match f__.pc {
        0 => { f__.list.push(sdk__::cbor::Value::Uint(s__.item_0)); f__.pc = 1; }
        1 => { f__.list.push(unsafe { sdk__::arena::in_text(s__.item_1)? }); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_request_F_LI_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_request_F_LI_t>() };
    let xs__ = f__.v.as_array().ok_or_else(|| ::std::string::String::from("expected tuple"))?;
    if xs__.len() != 2 { return ::core::result::Result::Err(::std::string::String::from("tuple length mismatch")); }
    loop { match f__.pc {
        0 => { d__.item_0 = sdk__::convert::out_u64(&xs__[0])?; f__.pc = 1; }
        1 => { d__.item_1 = sdk__::convert::out_text(a__, &xs__[1])?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_request_G_AR_Tuple1_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_request_G_AR_Tuple1_t>() };
    if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); }
    loop { match f__.pc {
        0 => { f__.list.push(sdk__::cbor::Value::Uint(s__.item_0)); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_request_G_AR_Tuple1_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_request_G_AR_Tuple1_t>() };
    let xs__ = f__.v.as_array().ok_or_else(|| ::std::string::String::from("expected tuple"))?;
    if xs__.len() != 1 { return ::core::result::Result::Err(::std::string::String::from("tuple length mismatch")); }
    loop { match f__.pc {
        0 => { d__.item_0 = sdk__::convert::out_u64(&xs__[0])?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_request_G_AR_Tuple2_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_request_G_AR_Tuple2_t>() };
    if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); }
    loop { match f__.pc {
        0 => { f__.list.push(sdk__::cbor::Value::Uint(s__.item_0)); f__.pc = 1; }
        1 => { f__.list.push(sdk__::cbor::Value::Uint(s__.item_1)); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_request_G_AR_Tuple2_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_request_G_AR_Tuple2_t>() };
    let xs__ = f__.v.as_array().ok_or_else(|| ::std::string::String::from("expected tuple"))?;
    if xs__.len() != 2 { return ::core::result::Result::Err(::std::string::String::from("tuple length mismatch")); }
    loop { match f__.pc {
        0 => { d__.item_0 = sdk__::convert::out_u64(&xs__[0])?; f__.pc = 1; }
        1 => { d__.item_1 = sdk__::convert::out_u64(&xs__[1])?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_request_H_TU1_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_request_H_TU1_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(unsafe { sdk__::arena::in_bytes(s__.data, s__.len)? }))
}
#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_request_H_TU1_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_request_H_TU1_t>() };
    let (p__, n__) = sdk__::convert::out_bytes(a__, f__.v)?;
    d__.data = p__; d__.len = n__;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_request_V_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_request_V_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("w"), sdk__::cbor::Value::Bool(s__.w))); f__.pc = 1; }
        1 => { if !s__.has_x { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("x"), unsafe { sdk__::arena::in_text(s__.x)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_request_V_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_request_V_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("w").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.w = sdk__::convert::out_bool(fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("x") else { d__.has_x = false; f__.pc = 2; continue; }; d__.has_x = true; d__.x = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_response_E_LI_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_response_E_LI_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_response_E_LI_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_response_E_LI_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_response_F_LI_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_response_F_LI_t>() };
    if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); }
    loop { match f__.pc {
        0 => { f__.list.push(sdk__::cbor::Value::Uint(s__.item_0)); f__.pc = 1; }
        1 => { f__.list.push(unsafe { sdk__::arena::in_text(s__.item_1)? }); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_response_F_LI_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_response_F_LI_t>() };
    let xs__ = f__.v.as_array().ok_or_else(|| ::std::string::String::from("expected tuple"))?;
    if xs__.len() != 2 { return ::core::result::Result::Err(::std::string::String::from("tuple length mismatch")); }
    loop { match f__.pc {
        0 => { d__.item_0 = sdk__::convert::out_u64(&xs__[0])?; f__.pc = 1; }
        1 => { d__.item_1 = sdk__::convert::out_text(a__, &xs__[1])?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_response_G_AR_Tuple1_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_response_G_AR_Tuple1_t>() };
    if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); }
    loop { match f__.pc {
        0 => { f__.list.push(sdk__::cbor::Value::Uint(s__.item_0)); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_response_G_AR_Tuple1_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_response_G_AR_Tuple1_t>() };
    let xs__ = f__.v.as_array().ok_or_else(|| ::std::string::String::from("expected tuple"))?;
    if xs__.len() != 1 { return ::core::result::Result::Err(::std::string::String::from("tuple length mismatch")); }
    loop { match f__.pc {
        0 => { d__.item_0 = sdk__::convert::out_u64(&xs__[0])?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_response_G_AR_Tuple2_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_response_G_AR_Tuple2_t>() };
    if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); }
    loop { match f__.pc {
        0 => { f__.list.push(sdk__::cbor::Value::Uint(s__.item_0)); f__.pc = 1; }
        1 => { f__.list.push(sdk__::cbor::Value::Uint(s__.item_1)); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_response_G_AR_Tuple2_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_response_G_AR_Tuple2_t>() };
    let xs__ = f__.v.as_array().ok_or_else(|| ::std::string::String::from("expected tuple"))?;
    if xs__.len() != 2 { return ::core::result::Result::Err(::std::string::String::from("tuple length mismatch")); }
    loop { match f__.pc {
        0 => { d__.item_0 = sdk__::convert::out_u64(&xs__[0])?; f__.pc = 1; }
        1 => { d__.item_1 = sdk__::convert::out_u64(&xs__[1])?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_response_H_TU1_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_response_H_TU1_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(unsafe { sdk__::arena::in_bytes(s__.data, s__.len)? }))
}
#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_response_H_TU1_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_response_H_TU1_t>() };
    let (p__, n__) = sdk__::convert::out_bytes(a__, f__.v)?;
    d__.data = p__; d__.len = n__;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_response_V_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_response_V_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("w"), sdk__::cbor::Value::Bool(s__.w))); f__.pc = 1; }
        1 => { if !s__.has_x { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("x"), unsafe { sdk__::arena::in_text(s__.x)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_response_V_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_response_V_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("w").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.w = sdk__::convert::out_bool(fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("x") else { d__.has_x = false; f__.pc = 2; continue; }; d__.has_x = true; d__.x = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Value_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Value_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bool(unsafe { s__.value.arm_Bool }))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(unsafe { sdk__::arena::in_text(unsafe { s__.value.arm_Tstr })? })),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Uint(unsafe { s__.value.arm_Uint64 }))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_shapes_Value_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Value_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::shapes::Value as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; d__.value.arm_Bool = sdk__::convert::out_bool(f__.v)?; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 1; d__.value.arm_Tstr = sdk__::convert::out_text(a__, f__.v)?; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; d__.value.arm_Uint64 = sdk__::convert::out_u64(f__.v)?; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Entry_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Entry_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Entry_AR_Dir_t, (unsafe { &raw const s__.value.arm_Dir }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Entry_AR_File_t, (unsafe { &raw const s__.value.arm_File }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_shapes_Entry_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Entry_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Entry_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::shapes::Entry as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Entry_AR_Dir_t, f__.v, (unsafe { &raw mut d__.value.arm_Dir }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Entry_AR_File_t, f__.v, (unsafe { &raw mut d__.value.arm_File }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Pick_request_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Pick_request_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Pick_request_AR_Id_t, (unsafe { &raw const s__.value.arm_Id }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Pick_request_AR_Name_t, (unsafe { &raw const s__.value.arm_Name }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_shapes_Pick_request_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Pick_request_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Pick_request_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::shapes::PickRequest as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Pick_request_AR_Id_t, f__.v, (unsafe { &raw mut d__.value.arm_Id }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Pick_request_AR_Name_t, f__.v, (unsafe { &raw mut d__.value.arm_Name }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_request_G_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_request_G_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_G_AR_Tuple1_t, (unsafe { &raw const s__.value.arm_Tuple1 }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_G_AR_Tuple2_t, (unsafe { &raw const s__.value.arm_Tuple2 }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Value_t, (unsafe { &raw const s__.value.arm_shapes_Value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_shapes_Reflect_request_G_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_request_G_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_request_G_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::shapes::ReflectRequest_G as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_request_G_AR_Tuple1_t, f__.v, (unsafe { &raw mut d__.value.arm_Tuple1 }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_request_G_AR_Tuple2_t, f__.v, (unsafe { &raw mut d__.value.arm_Tuple2 }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Value_t, f__.v, (unsafe { &raw mut d__.value.arm_shapes_Value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Reflect_response_G_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Reflect_response_G_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_response_G_AR_Tuple1_t, (unsafe { &raw const s__.value.arm_Tuple1 }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_response_G_AR_Tuple2_t, (unsafe { &raw const s__.value.arm_Tuple2 }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Value_t, (unsafe { &raw const s__.value.arm_shapes_Value }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_shapes_Reflect_response_G_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Reflect_response_G_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Reflect_response_G_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::shapes::ReflectResponse_G as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_G_AR_Tuple1_t, f__.v, (unsafe { &raw mut d__.value.arm_Tuple1 }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_G_AR_Tuple2_t, f__.v, (unsafe { &raw mut d__.value.arm_Tuple2 }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Value_t, f__.v, (unsafe { &raw mut d__.value.arm_shapes_Value }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Tree_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Tree_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.kids, s__.kids_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("kids"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Tree_t, s__.kids.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.kids_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Tree_t, unsafe { s__.kids.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("kids"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { if !s__.has_left { f__.pc = 4; continue; } f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Tree_t, sdk__::arena::present(s__.left)?.cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("left"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("tag"), unsafe { sdk__::arena::in_text(s__.tag)? })); f__.pc = 5; }
        5 => { if !s__.has_twin { f__.pc = 7; continue; } f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Pair_t, sdk__::arena::present(s__.twin)?.cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("twin"), inc__.take().unwrap())); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Tree_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Tree_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kids").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_shapes_Tree_t>(xs__.len())?; d__.kids = buf__.cast_const(); d__.kids_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Tree_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("kids").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_shapes_Tree_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Tree_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("left") else { d__.has_left = false; f__.pc = 3; continue; }; d__.has_left = true; let p__ = a__.boxed::<t__::C::logos_shapes_Tree_t>()?; d__.left = p__.cast_const(); f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Tree_t, fv__, p__.cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("tag").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.tag = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let ::core::option::Option::Some(fv__) = f__.v.get("twin") else { d__.has_twin = false; f__.pc = 5; continue; }; d__.has_twin = true; let p__ = a__.boxed::<t__::C::logos_shapes_Pair_t>()?; d__.twin = p__.cast_const(); f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Pair_t, fv__, p__.cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Pick_response_AR_True_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Pick_response_AR_True_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Entry_t, (&raw const s__.entry).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("entry"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("found"), sdk__::cbor::Value::Bool(s__.found))); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Pick_response_AR_True_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Pick_response_AR_True_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("entry").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Entry_t, fv__, (&raw mut d__.entry).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("found").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.found = sdk__::convert::out_bool(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_shapes_Pick_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_shapes_Pick_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Pick_response_AR_False_t, (unsafe { &raw const s__.value.arm_False }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_shapes_Pick_response_AR_True_t, (unsafe { &raw const s__.value.arm_True }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_shapes_Pick_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_shapes_Pick_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_shapes_Pick_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::shapes::PickResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Pick_response_AR_False_t, f__.v, (unsafe { &raw mut d__.value.arm_False }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_shapes_Pick_response_AR_True_t, f__.v, (unsafe { &raw mut d__.value.arm_True }).cast(), f__.depth + 1))) }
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
            "pick" => {
                let req__ = sdk__::provider::decode_request::<t__::shapes::PickRequest>(params, false)?;
                let resp__ = instance.pick(req__)?;
                sdk__::provider::encode_checked_response::<t__::shapes::PickResponse>(&resp__, false)
            }
            "ping" => {
                let req__ = sdk__::provider::decode_request::<t__::shapes::PingRequest>(params, false)?;
                let resp__ = instance.ping(req__)?;
                sdk__::provider::encode_checked_response::<t__::shapes::PingResponse>(&resp__, false)
            }
            "reflect" => {
                let req__ = sdk__::provider::decode_request::<t__::shapes::ReflectRequest>(params, false)?;
                let resp__ = instance.reflect(req__)?;
                sdk__::provider::encode_checked_response::<t__::shapes::ReflectResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_1__: *mut t__::C::logos_shapes_Pick_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_shapes_Pick_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let ptr__: *const t__::C::logos_shapes_Pick_request_t = unsafe { *params[0].cast::<*const t__::C::logos_shapes_Pick_request_t>() };
                    let ptr__ = sdk__::arena::present(ptr__)?;
                    unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Pick_request_t, ptr__.cast(), 0)) }
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::shapes::PickRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.pick(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::shapes::PickResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_shapes_Pick_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Pick_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            1 => {
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::shapes::PingRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.ping(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::shapes::PingResponse>(&resp__, false) {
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
                let out_30__: *mut u64 = unsafe { *params[30].cast::<*mut u64>() };
                if out_30__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_31__: *mut i64 = unsafe { *params[31].cast::<*mut i64>() };
                if out_31__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_32__: *mut *const ::std::ffi::c_char = unsafe { *params[32].cast::<*mut *const ::std::ffi::c_char>() };
                if out_32__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_33__: *mut [u8; 32] = unsafe { *params[33].cast::<*mut [u8; 32]>() };
                if out_33__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_34__: *mut *mut t__::C::logos_shapes_Reflect_response_E_LI_t = unsafe { *params[34].cast::<*mut *mut t__::C::logos_shapes_Reflect_response_E_LI_t>() };
                if out_34__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_35__: *mut usize = unsafe { *params[35].cast::<*mut usize>() };
                if out_35__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_36__: *mut *mut t__::C::logos_shapes_Reflect_response_F_LI_t = unsafe { *params[36].cast::<*mut *mut t__::C::logos_shapes_Reflect_response_F_LI_t>() };
                if out_36__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_37__: *mut usize = unsafe { *params[37].cast::<*mut usize>() };
                if out_37__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_38__: *mut t__::C::logos_shapes_Reflect_response_G_t = unsafe { *params[38].cast::<*mut t__::C::logos_shapes_Reflect_response_G_t>() };
                if out_38__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_39__: *mut bool = unsafe { *params[39].cast::<*mut bool>() };
                if out_39__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_40__: *mut u64 = unsafe { *params[40].cast::<*mut u64>() };
                if out_40__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_41__: *mut t__::C::logos_shapes_Reflect_response_H_TU1_t = unsafe { *params[41].cast::<*mut t__::C::logos_shapes_Reflect_response_H_TU1_t>() };
                if out_41__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_42__: *mut sdk__::abi::c::logos_schema_commitment_t = unsafe { *params[42].cast::<*mut sdk__::abi::c::logos_schema_commitment_t>() };
                if out_42__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_43__: *mut sdk__::abi::c::logos_tuple_size_0_t = unsafe { *params[43].cast::<*mut sdk__::abi::c::logos_tuple_size_0_t>() };
                if out_43__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_44__: *mut sdk__::abi::c::logos_bstr_size_0_t = unsafe { *params[44].cast::<*mut sdk__::abi::c::logos_bstr_size_0_t>() };
                if out_44__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_45__: *mut i8 = unsafe { *params[45].cast::<*mut i8>() };
                if out_45__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_46__: *mut u16 = unsafe { *params[46].cast::<*mut u16>() };
                if out_46__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_47__: *mut t__::C::logos_shapes_Counter_t = unsafe { *params[47].cast::<*mut t__::C::logos_shapes_Counter_t>() };
                if out_47__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_48__: *mut sdk__::abi::c::logos_error_code_t = unsafe { *params[48].cast::<*mut sdk__::abi::c::logos_error_code_t>() };
                if out_48__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_49__: *mut bool = unsafe { *params[49].cast::<*mut bool>() };
                if out_49__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_50__: *mut sdk__::abi::c::logos_error_detail_t = unsafe { *params[50].cast::<*mut sdk__::abi::c::logos_error_detail_t>() };
                if out_50__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_51__: *mut t__::C::logos_shapes_Names_t = unsafe { *params[51].cast::<*mut t__::C::logos_shapes_Names_t>() };
                if out_51__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_52__: *mut *const u8 = unsafe { *params[52].cast::<*mut *const u8>() };
                if out_52__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_53__: *mut usize = unsafe { *params[53].cast::<*mut usize>() };
                if out_53__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_54__: *mut *mut t__::C::logos_shapes_Entry_t = unsafe { *params[54].cast::<*mut *mut t__::C::logos_shapes_Entry_t>() };
                if out_54__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_55__: *mut usize = unsafe { *params[55].cast::<*mut usize>() };
                if out_55__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_56__: *mut t__::C::logos_shapes_Tree_t = unsafe { *params[56].cast::<*mut t__::C::logos_shapes_Tree_t>() };
                if out_56__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_57__: *mut t__::C::logos_shapes_Reflect_response_V_t = unsafe { *params[57].cast::<*mut t__::C::logos_shapes_Reflect_response_V_t>() };
                if out_57__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_58__: *mut t__::C::logos_shapes_Blob_t = unsafe { *params[58].cast::<*mut t__::C::logos_shapes_Blob_t>() };
                if out_58__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_59__: *mut t__::C::logos_shapes_Digest_t = unsafe { *params[59].cast::<*mut t__::C::logos_shapes_Digest_t>() };
                if out_59__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("a"), sdk__::cbor::Value::Uint(val__)));
                    let val__: i64 = unsafe { *params[1].cast::<i64>() }; entries__.push((sdk__::cbor::Value::text("b"), sdk__::convert::in_signed(val__)));
                    let val__: *const ::std::ffi::c_char = unsafe { *params[2].cast::<*const ::std::ffi::c_char>() }; entries__.push((sdk__::cbor::Value::text("c"), unsafe { sdk__::arena::in_text(val__)? }));
                    let ptr__: *const [u8; 32] = unsafe { *params[3].cast::<*const [u8; 32]>() }; let ptr__ = sdk__::arena::present(ptr__)?; entries__.push((sdk__::cbor::Value::text("d"), sdk__::cbor::Value::Bytes(unsafe { (&*ptr__)[..32].to_vec() })));
                    let lp__: *const t__::C::logos_shapes_Reflect_request_E_LI_t = unsafe { *params[4].cast::<*const t__::C::logos_shapes_Reflect_request_E_LI_t>() }; let lc__: usize = unsafe { *params[5].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_E_LI_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.push((sdk__::cbor::Value::text("e"), sdk__::cbor::Value::Array(xs__)));
                    let lp__: *const t__::C::logos_shapes_Reflect_request_F_LI_t = unsafe { *params[6].cast::<*const t__::C::logos_shapes_Reflect_request_F_LI_t>() }; let lc__: usize = unsafe { *params[7].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_F_LI_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.push((sdk__::cbor::Value::text("f"), sdk__::cbor::Value::Array(xs__)));
                    let ptr__: *const t__::C::logos_shapes_Reflect_request_G_t = unsafe { *params[8].cast::<*const t__::C::logos_shapes_Reflect_request_G_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_G_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("g"), v__));
                    let pres__ = unsafe { *params[9].cast::<bool>() }; if pres__ { let mut xs__ = ::std::vec::Vec::with_capacity(2); { let val__: u64 = unsafe { *params[10].cast::<u64>() }; xs__.push(sdk__::cbor::Value::Uint(val__)); } { let ptr__: *const t__::C::logos_shapes_Reflect_request_H_TU1_t = unsafe { *params[11].cast::<*const t__::C::logos_shapes_Reflect_request_H_TU1_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; xs__.push(unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_H_TU1_t, ptr__.cast(), 2))? }); } entries__.push((sdk__::cbor::Value::text("h"), sdk__::cbor::Value::Array(xs__))); }
                    let ptr__: *const sdk__::abi::c::logos_schema_commitment_t = unsafe { *params[12].cast::<*const sdk__::abi::c::logos_schema_commitment_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_schema_commitment_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("i"), v__));
                    let ptr__: *const sdk__::abi::c::logos_tuple_size_0_t = unsafe { *params[13].cast::<*const sdk__::abi::c::logos_tuple_size_0_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let val__ = unsafe { *ptr__ }; entries__.push((sdk__::cbor::Value::text("j"), { let _ = val__; sdk__::cbor::Value::Array(::std::vec::Vec::new()) }));
                    let ptr__: *const sdk__::abi::c::logos_bstr_size_0_t = unsafe { *params[14].cast::<*const sdk__::abi::c::logos_bstr_size_0_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let val__ = unsafe { *ptr__ }; entries__.push((sdk__::cbor::Value::text("l"), { let _ = val__; sdk__::cbor::Value::Bytes(::std::vec::Vec::new()) }));
                    let val__: i8 = unsafe { *params[15].cast::<i8>() }; entries__.push((sdk__::cbor::Value::text("m"), sdk__::convert::in_signed(i64::from(val__))));
                    let val__: u16 = unsafe { *params[16].cast::<u16>() }; entries__.push((sdk__::cbor::Value::text("n"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: t__::C::logos_shapes_Counter_t = unsafe { *params[17].cast::<t__::C::logos_shapes_Counter_t>() }; entries__.push((sdk__::cbor::Value::text("o"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: sdk__::abi::c::logos_error_code_t = unsafe { *params[18].cast::<sdk__::abi::c::logos_error_code_t>() }; entries__.push((sdk__::cbor::Value::text("p"), sdk__::convert::in_error_code(val__)));
                    let pres__ = unsafe { *params[19].cast::<bool>() }; if pres__ { let ptr__: *const sdk__::abi::c::logos_error_detail_t = unsafe { *params[20].cast::<*const sdk__::abi::c::logos_error_detail_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_error_detail_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("q"), v__)); }
                    let ptr__: *const t__::C::logos_shapes_Names_t = unsafe { *params[21].cast::<*const t__::C::logos_shapes_Names_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Names_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("r"), v__));
                    let bp__: *const u8 = unsafe { *params[22].cast::<*const u8>() }; let bl__: usize = unsafe { *params[23].cast::<usize>() }; entries__.push((sdk__::cbor::Value::text("s"), unsafe { sdk__::arena::in_bytes(bp__, bl__)? }));
                    let lp__: *const t__::C::logos_shapes_Entry_t = unsafe { *params[24].cast::<*const t__::C::logos_shapes_Entry_t>() }; let lc__: usize = unsafe { *params[25].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Entry_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.push((sdk__::cbor::Value::text("t"), sdk__::cbor::Value::Array(xs__)));
                    let ptr__: *const t__::C::logos_shapes_Tree_t = unsafe { *params[26].cast::<*const t__::C::logos_shapes_Tree_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Tree_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("u"), v__));
                    let ptr__: *const t__::C::logos_shapes_Reflect_request_V_t = unsafe { *params[27].cast::<*const t__::C::logos_shapes_Reflect_request_V_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_V_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("v"), v__));
                    let ptr__: *const t__::C::logos_shapes_Blob_t = unsafe { *params[28].cast::<*const t__::C::logos_shapes_Blob_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Blob_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("y"), v__));
                    let ptr__: *const t__::C::logos_shapes_Digest_t = unsafe { *params[29].cast::<*const t__::C::logos_shapes_Digest_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Digest_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("z"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::shapes::ReflectRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.reflect(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::shapes::ReflectResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_30__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_31__: i64 = unsafe { ::core::mem::zeroed() };
                let mut loc_32__: *const ::std::ffi::c_char = unsafe { ::core::mem::zeroed() };
                let mut loc_33__: [u8; 32] = unsafe { ::core::mem::zeroed() };
                let mut loc_34__: *mut t__::C::logos_shapes_Reflect_response_E_LI_t = unsafe { ::core::mem::zeroed() };
                let mut loc_35__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_36__: *mut t__::C::logos_shapes_Reflect_response_F_LI_t = unsafe { ::core::mem::zeroed() };
                let mut loc_37__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_38__: t__::C::logos_shapes_Reflect_response_G_t = unsafe { ::core::mem::zeroed() };
                let mut loc_39__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_40__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_41__: t__::C::logos_shapes_Reflect_response_H_TU1_t = unsafe { ::core::mem::zeroed() };
                let mut loc_42__: sdk__::abi::c::logos_schema_commitment_t = unsafe { ::core::mem::zeroed() };
                let mut loc_43__: sdk__::abi::c::logos_tuple_size_0_t = unsafe { ::core::mem::zeroed() };
                let mut loc_44__: sdk__::abi::c::logos_bstr_size_0_t = unsafe { ::core::mem::zeroed() };
                let mut loc_45__: i8 = unsafe { ::core::mem::zeroed() };
                let mut loc_46__: u16 = unsafe { ::core::mem::zeroed() };
                let mut loc_47__: t__::C::logos_shapes_Counter_t = unsafe { ::core::mem::zeroed() };
                let mut loc_48__: sdk__::abi::c::logos_error_code_t = unsafe { ::core::mem::zeroed() };
                let mut loc_49__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_50__: sdk__::abi::c::logos_error_detail_t = unsafe { ::core::mem::zeroed() };
                let mut loc_51__: t__::C::logos_shapes_Names_t = unsafe { ::core::mem::zeroed() };
                let mut loc_52__: *const u8 = unsafe { ::core::mem::zeroed() };
                let mut loc_53__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_54__: *mut t__::C::logos_shapes_Entry_t = unsafe { ::core::mem::zeroed() };
                let mut loc_55__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_56__: t__::C::logos_shapes_Tree_t = unsafe { ::core::mem::zeroed() };
                let mut loc_57__: t__::C::logos_shapes_Reflect_response_V_t = unsafe { ::core::mem::zeroed() };
                let mut loc_58__: t__::C::logos_shapes_Blob_t = unsafe { ::core::mem::zeroed() };
                let mut loc_59__: t__::C::logos_shapes_Digest_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("a").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_30__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("b").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_31__ = sdk__::convert::out_i64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("c").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_32__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("d").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        sdk__::convert::out_exact_bytes(fv__, &mut loc_33__)?;
                    }
                    { let fv__ = resp_val__.get("e").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_shapes_Reflect_response_E_LI_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_E_LI_t, x__, buf__.add(i__).cast(), 2))? }; } loc_34__ = buf__; loc_35__ = xs__.len();
                    }
                    { let fv__ = resp_val__.get("f").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_shapes_Reflect_response_F_LI_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_F_LI_t, x__, buf__.add(i__).cast(), 2))? }; } loc_36__ = buf__; loc_37__ = xs__.len();
                    }
                    { let fv__ = resp_val__.get("g").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_G_t, fv__, (&raw mut loc_38__).cast(), 1))? };
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("h") { loc_39__ = true;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected tuple"))?; if xs__.len() != 2 { return ::core::result::Result::Err(::std::string::String::from("tuple length")); }
                        loc_40__ = sdk__::convert::out_u64(&xs__[0])?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_H_TU1_t, &xs__[1], (&raw mut loc_41__).cast(), 2))? };
                    }
                    { let fv__ = resp_val__.get("i").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(sdk__::convert::c_out_logos_schema_commitment_t, fv__, (&raw mut loc_42__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("j").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_43__ = sdk__::convert::out_tuple_size_0(fv__)?;
                    }
                    { let fv__ = resp_val__.get("l").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_44__ = sdk__::convert::out_bstr_size_0(fv__)?;
                    }
                    { let fv__ = resp_val__.get("m").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_45__ = sdk__::convert::out_i8(fv__)?;
                    }
                    { let fv__ = resp_val__.get("n").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_46__ = sdk__::convert::out_u16(fv__)?;
                    }
                    { let fv__ = resp_val__.get("o").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_47__ = sdk__::convert::out_u32(fv__)?;
                    }
                    { let fv__ = resp_val__.get("p").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_48__ = sdk__::convert::out_error_code(fv__)?;
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("q") { loc_49__ = true;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(sdk__::convert::c_out_logos_error_detail_t, fv__, (&raw mut loc_50__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("r").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Names_t, fv__, (&raw mut loc_51__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("s").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; loc_52__ = p__; loc_53__ = n__;
                    }
                    { let fv__ = resp_val__.get("t").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_shapes_Entry_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Entry_t, x__, buf__.add(i__).cast(), 2))? }; } loc_54__ = buf__; loc_55__ = xs__.len();
                    }
                    { let fv__ = resp_val__.get("u").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Tree_t, fv__, (&raw mut loc_56__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("v").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_V_t, fv__, (&raw mut loc_57__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("y").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Blob_t, fv__, (&raw mut loc_58__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("z").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Digest_t, fv__, (&raw mut loc_59__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_30__ = loc_30__; } unsafe { *out_31__ = loc_31__; } unsafe { *out_32__ = loc_32__; } unsafe { *out_33__ = loc_33__; } unsafe { *out_34__ = loc_34__; } unsafe { *out_35__ = loc_35__; } unsafe { *out_36__ = loc_36__; } unsafe { *out_37__ = loc_37__; } unsafe { *out_38__ = loc_38__; } unsafe { *out_39__ = loc_39__; } unsafe { *out_40__ = loc_40__; } unsafe { *out_41__ = loc_41__; } unsafe { *out_42__ = loc_42__; } unsafe { *out_43__ = loc_43__; } unsafe { *out_44__ = loc_44__; } unsafe { *out_45__ = loc_45__; } unsafe { *out_46__ = loc_46__; } unsafe { *out_47__ = loc_47__; } unsafe { *out_48__ = loc_48__; } unsafe { *out_49__ = loc_49__; } unsafe { *out_50__ = loc_50__; } unsafe { *out_51__ = loc_51__; } unsafe { *out_52__ = loc_52__; } unsafe { *out_53__ = loc_53__; } unsafe { *out_54__ = loc_54__; } unsafe { *out_55__ = loc_55__; } unsafe { *out_56__ = loc_56__; } unsafe { *out_57__ = loc_57__; } unsafe { *out_58__ = loc_58__; } unsafe { *out_59__ = loc_59__; }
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
                "pick" => {
                    let req__ = sdk__::provider::decode_request::<t__::shapes::PickRequest>(&params, false)?;
                    let resp__ = M::pick(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::shapes::PickResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "ping" => {
                    let req__ = sdk__::provider::decode_request::<t__::shapes::PingRequest>(&params, false)?;
                    let resp__ = M::ping(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::shapes::PingResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "reflect" => {
                    let req__ = sdk__::provider::decode_request::<t__::shapes::ReflectRequest>(&params, false)?;
                    let resp__ = M::reflect(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::shapes::ReflectResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_1__: *mut t__::C::logos_shapes_Pick_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_shapes_Pick_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let ptr__: *const t__::C::logos_shapes_Pick_request_t = unsafe { *params[0].cast::<*const t__::C::logos_shapes_Pick_request_t>() };
                    let ptr__ = sdk__::arena::present(ptr__)?;
                    unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Pick_request_t, ptr__.cast(), 0)) }
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::shapes::PickRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::pick(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::shapes::PickResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_shapes_Pick_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Pick_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_shapes_Pick_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            1 => {
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::shapes::PingRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::ping(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::shapes::PingResponse>(&resp__, false) {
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
                let out_30__: *mut u64 = unsafe { *params[30].cast::<*mut u64>() };
                if out_30__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_31__: *mut i64 = unsafe { *params[31].cast::<*mut i64>() };
                if out_31__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_32__: *mut *const ::std::ffi::c_char = unsafe { *params[32].cast::<*mut *const ::std::ffi::c_char>() };
                if out_32__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_33__: *mut [u8; 32] = unsafe { *params[33].cast::<*mut [u8; 32]>() };
                if out_33__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_34__: *mut *mut t__::C::logos_shapes_Reflect_response_E_LI_t = unsafe { *params[34].cast::<*mut *mut t__::C::logos_shapes_Reflect_response_E_LI_t>() };
                if out_34__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_35__: *mut usize = unsafe { *params[35].cast::<*mut usize>() };
                if out_35__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_36__: *mut *mut t__::C::logos_shapes_Reflect_response_F_LI_t = unsafe { *params[36].cast::<*mut *mut t__::C::logos_shapes_Reflect_response_F_LI_t>() };
                if out_36__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_37__: *mut usize = unsafe { *params[37].cast::<*mut usize>() };
                if out_37__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_38__: *mut t__::C::logos_shapes_Reflect_response_G_t = unsafe { *params[38].cast::<*mut t__::C::logos_shapes_Reflect_response_G_t>() };
                if out_38__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_39__: *mut bool = unsafe { *params[39].cast::<*mut bool>() };
                if out_39__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_40__: *mut u64 = unsafe { *params[40].cast::<*mut u64>() };
                if out_40__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_41__: *mut t__::C::logos_shapes_Reflect_response_H_TU1_t = unsafe { *params[41].cast::<*mut t__::C::logos_shapes_Reflect_response_H_TU1_t>() };
                if out_41__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_42__: *mut sdk__::abi::c::logos_schema_commitment_t = unsafe { *params[42].cast::<*mut sdk__::abi::c::logos_schema_commitment_t>() };
                if out_42__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_43__: *mut sdk__::abi::c::logos_tuple_size_0_t = unsafe { *params[43].cast::<*mut sdk__::abi::c::logos_tuple_size_0_t>() };
                if out_43__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_44__: *mut sdk__::abi::c::logos_bstr_size_0_t = unsafe { *params[44].cast::<*mut sdk__::abi::c::logos_bstr_size_0_t>() };
                if out_44__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_45__: *mut i8 = unsafe { *params[45].cast::<*mut i8>() };
                if out_45__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_46__: *mut u16 = unsafe { *params[46].cast::<*mut u16>() };
                if out_46__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_47__: *mut t__::C::logos_shapes_Counter_t = unsafe { *params[47].cast::<*mut t__::C::logos_shapes_Counter_t>() };
                if out_47__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_48__: *mut sdk__::abi::c::logos_error_code_t = unsafe { *params[48].cast::<*mut sdk__::abi::c::logos_error_code_t>() };
                if out_48__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_49__: *mut bool = unsafe { *params[49].cast::<*mut bool>() };
                if out_49__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_50__: *mut sdk__::abi::c::logos_error_detail_t = unsafe { *params[50].cast::<*mut sdk__::abi::c::logos_error_detail_t>() };
                if out_50__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_51__: *mut t__::C::logos_shapes_Names_t = unsafe { *params[51].cast::<*mut t__::C::logos_shapes_Names_t>() };
                if out_51__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_52__: *mut *const u8 = unsafe { *params[52].cast::<*mut *const u8>() };
                if out_52__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_53__: *mut usize = unsafe { *params[53].cast::<*mut usize>() };
                if out_53__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_54__: *mut *mut t__::C::logos_shapes_Entry_t = unsafe { *params[54].cast::<*mut *mut t__::C::logos_shapes_Entry_t>() };
                if out_54__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_55__: *mut usize = unsafe { *params[55].cast::<*mut usize>() };
                if out_55__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_56__: *mut t__::C::logos_shapes_Tree_t = unsafe { *params[56].cast::<*mut t__::C::logos_shapes_Tree_t>() };
                if out_56__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_57__: *mut t__::C::logos_shapes_Reflect_response_V_t = unsafe { *params[57].cast::<*mut t__::C::logos_shapes_Reflect_response_V_t>() };
                if out_57__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_58__: *mut t__::C::logos_shapes_Blob_t = unsafe { *params[58].cast::<*mut t__::C::logos_shapes_Blob_t>() };
                if out_58__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_59__: *mut t__::C::logos_shapes_Digest_t = unsafe { *params[59].cast::<*mut t__::C::logos_shapes_Digest_t>() };
                if out_59__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("a"), sdk__::cbor::Value::Uint(val__)));
                    let val__: i64 = unsafe { *params[1].cast::<i64>() }; entries__.push((sdk__::cbor::Value::text("b"), sdk__::convert::in_signed(val__)));
                    let val__: *const ::std::ffi::c_char = unsafe { *params[2].cast::<*const ::std::ffi::c_char>() }; entries__.push((sdk__::cbor::Value::text("c"), unsafe { sdk__::arena::in_text(val__)? }));
                    let ptr__: *const [u8; 32] = unsafe { *params[3].cast::<*const [u8; 32]>() }; let ptr__ = sdk__::arena::present(ptr__)?; entries__.push((sdk__::cbor::Value::text("d"), sdk__::cbor::Value::Bytes(unsafe { (&*ptr__)[..32].to_vec() })));
                    let lp__: *const t__::C::logos_shapes_Reflect_request_E_LI_t = unsafe { *params[4].cast::<*const t__::C::logos_shapes_Reflect_request_E_LI_t>() }; let lc__: usize = unsafe { *params[5].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_E_LI_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.push((sdk__::cbor::Value::text("e"), sdk__::cbor::Value::Array(xs__)));
                    let lp__: *const t__::C::logos_shapes_Reflect_request_F_LI_t = unsafe { *params[6].cast::<*const t__::C::logos_shapes_Reflect_request_F_LI_t>() }; let lc__: usize = unsafe { *params[7].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_F_LI_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.push((sdk__::cbor::Value::text("f"), sdk__::cbor::Value::Array(xs__)));
                    let ptr__: *const t__::C::logos_shapes_Reflect_request_G_t = unsafe { *params[8].cast::<*const t__::C::logos_shapes_Reflect_request_G_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_G_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("g"), v__));
                    let pres__ = unsafe { *params[9].cast::<bool>() }; if pres__ { let mut xs__ = ::std::vec::Vec::with_capacity(2); { let val__: u64 = unsafe { *params[10].cast::<u64>() }; xs__.push(sdk__::cbor::Value::Uint(val__)); } { let ptr__: *const t__::C::logos_shapes_Reflect_request_H_TU1_t = unsafe { *params[11].cast::<*const t__::C::logos_shapes_Reflect_request_H_TU1_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; xs__.push(unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_H_TU1_t, ptr__.cast(), 2))? }); } entries__.push((sdk__::cbor::Value::text("h"), sdk__::cbor::Value::Array(xs__))); }
                    let ptr__: *const sdk__::abi::c::logos_schema_commitment_t = unsafe { *params[12].cast::<*const sdk__::abi::c::logos_schema_commitment_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_schema_commitment_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("i"), v__));
                    let ptr__: *const sdk__::abi::c::logos_tuple_size_0_t = unsafe { *params[13].cast::<*const sdk__::abi::c::logos_tuple_size_0_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let val__ = unsafe { *ptr__ }; entries__.push((sdk__::cbor::Value::text("j"), { let _ = val__; sdk__::cbor::Value::Array(::std::vec::Vec::new()) }));
                    let ptr__: *const sdk__::abi::c::logos_bstr_size_0_t = unsafe { *params[14].cast::<*const sdk__::abi::c::logos_bstr_size_0_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let val__ = unsafe { *ptr__ }; entries__.push((sdk__::cbor::Value::text("l"), { let _ = val__; sdk__::cbor::Value::Bytes(::std::vec::Vec::new()) }));
                    let val__: i8 = unsafe { *params[15].cast::<i8>() }; entries__.push((sdk__::cbor::Value::text("m"), sdk__::convert::in_signed(i64::from(val__))));
                    let val__: u16 = unsafe { *params[16].cast::<u16>() }; entries__.push((sdk__::cbor::Value::text("n"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: t__::C::logos_shapes_Counter_t = unsafe { *params[17].cast::<t__::C::logos_shapes_Counter_t>() }; entries__.push((sdk__::cbor::Value::text("o"), sdk__::cbor::Value::Uint(u64::from(val__))));
                    let val__: sdk__::abi::c::logos_error_code_t = unsafe { *params[18].cast::<sdk__::abi::c::logos_error_code_t>() }; entries__.push((sdk__::cbor::Value::text("p"), sdk__::convert::in_error_code(val__)));
                    let pres__ = unsafe { *params[19].cast::<bool>() }; if pres__ { let ptr__: *const sdk__::abi::c::logos_error_detail_t = unsafe { *params[20].cast::<*const sdk__::abi::c::logos_error_detail_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_error_detail_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("q"), v__)); }
                    let ptr__: *const t__::C::logos_shapes_Names_t = unsafe { *params[21].cast::<*const t__::C::logos_shapes_Names_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Names_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("r"), v__));
                    let bp__: *const u8 = unsafe { *params[22].cast::<*const u8>() }; let bl__: usize = unsafe { *params[23].cast::<usize>() }; entries__.push((sdk__::cbor::Value::text("s"), unsafe { sdk__::arena::in_bytes(bp__, bl__)? }));
                    let lp__: *const t__::C::logos_shapes_Entry_t = unsafe { *params[24].cast::<*const t__::C::logos_shapes_Entry_t>() }; let lc__: usize = unsafe { *params[25].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Entry_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.push((sdk__::cbor::Value::text("t"), sdk__::cbor::Value::Array(xs__)));
                    let ptr__: *const t__::C::logos_shapes_Tree_t = unsafe { *params[26].cast::<*const t__::C::logos_shapes_Tree_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Tree_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("u"), v__));
                    let ptr__: *const t__::C::logos_shapes_Reflect_request_V_t = unsafe { *params[27].cast::<*const t__::C::logos_shapes_Reflect_request_V_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Reflect_request_V_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("v"), v__));
                    let ptr__: *const t__::C::logos_shapes_Blob_t = unsafe { *params[28].cast::<*const t__::C::logos_shapes_Blob_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Blob_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("y"), v__));
                    let ptr__: *const t__::C::logos_shapes_Digest_t = unsafe { *params[29].cast::<*const t__::C::logos_shapes_Digest_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_shapes_Digest_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("z"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::shapes::ReflectRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_30_addr__ = out_30__ as usize;
                let out_31_addr__ = out_31__ as usize;
                let out_32_addr__ = out_32__ as usize;
                let out_33_addr__ = out_33__ as usize;
                let out_34_addr__ = out_34__ as usize;
                let out_35_addr__ = out_35__ as usize;
                let out_36_addr__ = out_36__ as usize;
                let out_37_addr__ = out_37__ as usize;
                let out_38_addr__ = out_38__ as usize;
                let out_39_addr__ = out_39__ as usize;
                let out_40_addr__ = out_40__ as usize;
                let out_41_addr__ = out_41__ as usize;
                let out_42_addr__ = out_42__ as usize;
                let out_43_addr__ = out_43__ as usize;
                let out_44_addr__ = out_44__ as usize;
                let out_45_addr__ = out_45__ as usize;
                let out_46_addr__ = out_46__ as usize;
                let out_47_addr__ = out_47__ as usize;
                let out_48_addr__ = out_48__ as usize;
                let out_49_addr__ = out_49__ as usize;
                let out_50_addr__ = out_50__ as usize;
                let out_51_addr__ = out_51__ as usize;
                let out_52_addr__ = out_52__ as usize;
                let out_53_addr__ = out_53__ as usize;
                let out_54_addr__ = out_54__ as usize;
                let out_55_addr__ = out_55__ as usize;
                let out_56_addr__ = out_56__ as usize;
                let out_57_addr__ = out_57__ as usize;
                let out_58_addr__ = out_58__ as usize;
                let out_59_addr__ = out_59__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::reflect(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::shapes::ReflectResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_30__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_31__: i64 = unsafe { ::core::mem::zeroed() };
                let mut loc_32__: *const ::std::ffi::c_char = unsafe { ::core::mem::zeroed() };
                let mut loc_33__: [u8; 32] = unsafe { ::core::mem::zeroed() };
                let mut loc_34__: *mut t__::C::logos_shapes_Reflect_response_E_LI_t = unsafe { ::core::mem::zeroed() };
                let mut loc_35__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_36__: *mut t__::C::logos_shapes_Reflect_response_F_LI_t = unsafe { ::core::mem::zeroed() };
                let mut loc_37__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_38__: t__::C::logos_shapes_Reflect_response_G_t = unsafe { ::core::mem::zeroed() };
                let mut loc_39__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_40__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_41__: t__::C::logos_shapes_Reflect_response_H_TU1_t = unsafe { ::core::mem::zeroed() };
                let mut loc_42__: sdk__::abi::c::logos_schema_commitment_t = unsafe { ::core::mem::zeroed() };
                let mut loc_43__: sdk__::abi::c::logos_tuple_size_0_t = unsafe { ::core::mem::zeroed() };
                let mut loc_44__: sdk__::abi::c::logos_bstr_size_0_t = unsafe { ::core::mem::zeroed() };
                let mut loc_45__: i8 = unsafe { ::core::mem::zeroed() };
                let mut loc_46__: u16 = unsafe { ::core::mem::zeroed() };
                let mut loc_47__: t__::C::logos_shapes_Counter_t = unsafe { ::core::mem::zeroed() };
                let mut loc_48__: sdk__::abi::c::logos_error_code_t = unsafe { ::core::mem::zeroed() };
                let mut loc_49__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_50__: sdk__::abi::c::logos_error_detail_t = unsafe { ::core::mem::zeroed() };
                let mut loc_51__: t__::C::logos_shapes_Names_t = unsafe { ::core::mem::zeroed() };
                let mut loc_52__: *const u8 = unsafe { ::core::mem::zeroed() };
                let mut loc_53__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_54__: *mut t__::C::logos_shapes_Entry_t = unsafe { ::core::mem::zeroed() };
                let mut loc_55__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_56__: t__::C::logos_shapes_Tree_t = unsafe { ::core::mem::zeroed() };
                let mut loc_57__: t__::C::logos_shapes_Reflect_response_V_t = unsafe { ::core::mem::zeroed() };
                let mut loc_58__: t__::C::logos_shapes_Blob_t = unsafe { ::core::mem::zeroed() };
                let mut loc_59__: t__::C::logos_shapes_Digest_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("a").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_30__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("b").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_31__ = sdk__::convert::out_i64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("c").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_32__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("d").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        sdk__::convert::out_exact_bytes(fv__, &mut loc_33__)?;
                    }
                    { let fv__ = resp_val__.get("e").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_shapes_Reflect_response_E_LI_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_E_LI_t, x__, buf__.add(i__).cast(), 2))? }; } loc_34__ = buf__; loc_35__ = xs__.len();
                    }
                    { let fv__ = resp_val__.get("f").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_shapes_Reflect_response_F_LI_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_F_LI_t, x__, buf__.add(i__).cast(), 2))? }; } loc_36__ = buf__; loc_37__ = xs__.len();
                    }
                    { let fv__ = resp_val__.get("g").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_G_t, fv__, (&raw mut loc_38__).cast(), 1))? };
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("h") { loc_39__ = true;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected tuple"))?; if xs__.len() != 2 { return ::core::result::Result::Err(::std::string::String::from("tuple length")); }
                        loc_40__ = sdk__::convert::out_u64(&xs__[0])?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_H_TU1_t, &xs__[1], (&raw mut loc_41__).cast(), 2))? };
                    }
                    { let fv__ = resp_val__.get("i").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(sdk__::convert::c_out_logos_schema_commitment_t, fv__, (&raw mut loc_42__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("j").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_43__ = sdk__::convert::out_tuple_size_0(fv__)?;
                    }
                    { let fv__ = resp_val__.get("l").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_44__ = sdk__::convert::out_bstr_size_0(fv__)?;
                    }
                    { let fv__ = resp_val__.get("m").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_45__ = sdk__::convert::out_i8(fv__)?;
                    }
                    { let fv__ = resp_val__.get("n").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_46__ = sdk__::convert::out_u16(fv__)?;
                    }
                    { let fv__ = resp_val__.get("o").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_47__ = sdk__::convert::out_u32(fv__)?;
                    }
                    { let fv__ = resp_val__.get("p").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_48__ = sdk__::convert::out_error_code(fv__)?;
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("q") { loc_49__ = true;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(sdk__::convert::c_out_logos_error_detail_t, fv__, (&raw mut loc_50__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("r").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Names_t, fv__, (&raw mut loc_51__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("s").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; loc_52__ = p__; loc_53__ = n__;
                    }
                    { let fv__ = resp_val__.get("t").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_shapes_Entry_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Entry_t, x__, buf__.add(i__).cast(), 2))? }; } loc_54__ = buf__; loc_55__ = xs__.len();
                    }
                    { let fv__ = resp_val__.get("u").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Tree_t, fv__, (&raw mut loc_56__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("v").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Reflect_response_V_t, fv__, (&raw mut loc_57__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("y").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Blob_t, fv__, (&raw mut loc_58__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("z").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_shapes_Digest_t, fv__, (&raw mut loc_59__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_30_addr__ as *mut u64) = loc_30__; } unsafe { *(out_31_addr__ as *mut i64) = loc_31__; } unsafe { *(out_32_addr__ as *mut *const ::std::ffi::c_char) = loc_32__; } unsafe { *(out_33_addr__ as *mut [u8; 32]) = loc_33__; } unsafe { *(out_34_addr__ as *mut *mut t__::C::logos_shapes_Reflect_response_E_LI_t) = loc_34__; } unsafe { *(out_35_addr__ as *mut usize) = loc_35__; } unsafe { *(out_36_addr__ as *mut *mut t__::C::logos_shapes_Reflect_response_F_LI_t) = loc_36__; } unsafe { *(out_37_addr__ as *mut usize) = loc_37__; } unsafe { *(out_38_addr__ as *mut t__::C::logos_shapes_Reflect_response_G_t) = loc_38__; } unsafe { *(out_39_addr__ as *mut bool) = loc_39__; } unsafe { *(out_40_addr__ as *mut u64) = loc_40__; } unsafe { *(out_41_addr__ as *mut t__::C::logos_shapes_Reflect_response_H_TU1_t) = loc_41__; } unsafe { *(out_42_addr__ as *mut sdk__::abi::c::logos_schema_commitment_t) = loc_42__; } unsafe { *(out_43_addr__ as *mut sdk__::abi::c::logos_tuple_size_0_t) = loc_43__; } unsafe { *(out_44_addr__ as *mut sdk__::abi::c::logos_bstr_size_0_t) = loc_44__; } unsafe { *(out_45_addr__ as *mut i8) = loc_45__; } unsafe { *(out_46_addr__ as *mut u16) = loc_46__; } unsafe { *(out_47_addr__ as *mut t__::C::logos_shapes_Counter_t) = loc_47__; } unsafe { *(out_48_addr__ as *mut sdk__::abi::c::logos_error_code_t) = loc_48__; } unsafe { *(out_49_addr__ as *mut bool) = loc_49__; } unsafe { *(out_50_addr__ as *mut sdk__::abi::c::logos_error_detail_t) = loc_50__; } unsafe { *(out_51_addr__ as *mut t__::C::logos_shapes_Names_t) = loc_51__; } unsafe { *(out_52_addr__ as *mut *const u8) = loc_52__; } unsafe { *(out_53_addr__ as *mut usize) = loc_53__; } unsafe { *(out_54_addr__ as *mut *mut t__::C::logos_shapes_Entry_t) = loc_54__; } unsafe { *(out_55_addr__ as *mut usize) = loc_55__; } unsafe { *(out_56_addr__ as *mut t__::C::logos_shapes_Tree_t) = loc_56__; } unsafe { *(out_57_addr__ as *mut t__::C::logos_shapes_Reflect_response_V_t) = loc_57__; } unsafe { *(out_58_addr__ as *mut t__::C::logos_shapes_Blob_t) = loc_58__; } unsafe { *(out_59_addr__ as *mut t__::C::logos_shapes_Digest_t) = loc_59__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
