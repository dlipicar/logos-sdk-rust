// gauge_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module gauge_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of gauge_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::gauge_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance.
    fn init(init: sdk__::provider::ModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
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
}

#[rustfmt::skip]
unsafe fn c_in_logos_gauge_Alarm_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_gauge_Alarm_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("bound"), sdk__::cbor::Value::Uint(s__.bound))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("level"), sdk__::cbor::Value::Uint(s__.level))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_gauge_Alarm_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_gauge_Alarm_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("bound").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.bound = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("level").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.level = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_gauge_Level_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_gauge_Level_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("level"), sdk__::cbor::Value::Uint(s__.level))); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_gauge_Level_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_gauge_Level_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("level").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.level = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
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
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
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
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
