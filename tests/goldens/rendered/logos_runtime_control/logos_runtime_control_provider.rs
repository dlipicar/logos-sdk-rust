// logos_runtime_control_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module logos_runtime_control, rendered by logos-sdk-gen from description format version 1.
// A sibling of logos_runtime_control_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::logos_runtime_control_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance.
    fn init(init: sdk__::provider::ModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `apply_configuration` (`logos.runtime_control.apply_configuration`).
    fn apply_configuration(&self, request: t__::logos::runtime_control::ApplyConfigurationRequest) -> ::core::result::Result<t__::logos::runtime_control::ApplyConfigurationResponse, sdk__::failure::Failure>;
    /// Handles `close_route` (`logos.runtime_control.close_route`).
    fn close_route(&self, request: t__::logos::runtime_control::CloseRouteRequest) -> ::core::result::Result<t__::logos::runtime_control::CloseRouteResponse, sdk__::failure::Failure>;
    /// Handles `create_module` (`logos.runtime_control.create_module`).
    fn create_module(&self, request: t__::logos::runtime_control::CreateModuleRequest) -> ::core::result::Result<t__::logos::runtime_control::CreateModuleResponse, sdk__::failure::Failure>;
    /// Handles `describe_provider` (`logos.runtime_control.describe_provider`).
    fn describe_provider(&self, request: t__::logos::runtime_control::DescribeProviderRequest) -> ::core::result::Result<t__::logos::runtime_control::DescribeProviderResponse, sdk__::failure::Failure>;
    /// Handles `establish_route` (`logos.runtime_control.establish_route`).
    fn establish_route(&self, request: t__::logos::runtime_control::EstablishRouteRequest) -> ::core::result::Result<t__::logos::runtime_control::EstablishRouteResponse, sdk__::failure::Failure>;
    /// Handles `get_configuration` (`logos.runtime_control.get_configuration`).
    fn get_configuration(&self, request: t__::logos::runtime_control::GetConfigurationRequest) -> ::core::result::Result<t__::logos::runtime_control::GetConfigurationResponse, sdk__::failure::Failure>;
    /// Handles `get_configuration_schema` (`logos.runtime_control.get_configuration_schema`).
    fn get_configuration_schema(&self, request: t__::logos::runtime_control::GetConfigurationSchemaRequest) -> ::core::result::Result<t__::logos::runtime_control::GetConfigurationSchemaResponse, sdk__::failure::Failure>;
    /// Handles `get_configuration_summary` (`logos.runtime_control.get_configuration_summary`).
    fn get_configuration_summary(&self, request: t__::logos::runtime_control::GetConfigurationSummaryRequest) -> ::core::result::Result<t__::logos::runtime_control::GetConfigurationSummaryResponse, sdk__::failure::Failure>;
    /// Handles `get_execution_permissions` (`logos.runtime_control.get_execution_permissions`).
    fn get_execution_permissions(&self, request: t__::logos::runtime_control::GetExecutionPermissionsRequest) -> ::core::result::Result<t__::logos::runtime_control::GetExecutionPermissionsResponse, sdk__::failure::Failure>;
    /// Handles `get_execution_summary` (`logos.runtime_control.get_execution_summary`).
    fn get_execution_summary(&self, request: t__::logos::runtime_control::GetExecutionSummaryRequest) -> ::core::result::Result<t__::logos::runtime_control::GetExecutionSummaryResponse, sdk__::failure::Failure>;
    /// Handles `get_permission_settings` (`logos.runtime_control.get_permission_settings`).
    fn get_permission_settings(&self, request: t__::logos::runtime_control::GetPermissionSettingsRequest) -> ::core::result::Result<t__::logos::runtime_control::GetPermissionSettingsResponse, sdk__::failure::Failure>;
    /// Handles `get_readiness` (`logos.runtime_control.get_readiness`).
    fn get_readiness(&self, request: t__::logos::runtime_control::GetReadinessRequest) -> ::core::result::Result<t__::logos::runtime_control::GetReadinessResponse, sdk__::failure::Failure>;
    /// Handles `get_self` (`logos.runtime_control.get_self`).
    fn get_self(&self, request: t__::logos::runtime_control::GetSelfRequest) -> ::core::result::Result<t__::logos::runtime_control::GetSelfResponse, sdk__::failure::Failure>;
    /// Handles `list_modules` (`logos.runtime_control.list_modules`).
    fn list_modules(&self, request: t__::logos::runtime_control::ListModulesRequest) -> ::core::result::Result<t__::logos::runtime_control::ListModulesResponse, sdk__::failure::Failure>;
    /// Handles `list_provider_exports` (`logos.runtime_control.list_provider_exports`).
    fn list_provider_exports(&self, request: t__::logos::runtime_control::ListProviderExportsRequest) -> ::core::result::Result<t__::logos::runtime_control::ListProviderExportsResponse, sdk__::failure::Failure>;
    /// Handles `list_remote_listeners` (`logos.runtime_control.list_remote_listeners`).
    fn list_remote_listeners(&self, request: t__::logos::runtime_control::ListRemoteListenersRequest) -> ::core::result::Result<t__::logos::runtime_control::ListRemoteListenersResponse, sdk__::failure::Failure>;
    /// Handles `list_routes` (`logos.runtime_control.list_routes`).
    fn list_routes(&self, request: t__::logos::runtime_control::ListRoutesRequest) -> ::core::result::Result<t__::logos::runtime_control::ListRoutesResponse, sdk__::failure::Failure>;
    /// Handles `recover_module` (`logos.runtime_control.recover_module`).
    fn recover_module(&self, request: t__::logos::runtime_control::RecoverModuleRequest) -> ::core::result::Result<t__::logos::runtime_control::RecoverModuleResponse, sdk__::failure::Failure>;
    /// Handles `renew_route` (`logos.runtime_control.renew_route`).
    fn renew_route(&self, request: t__::logos::runtime_control::RenewRouteRequest) -> ::core::result::Result<t__::logos::runtime_control::RenewRouteResponse, sdk__::failure::Failure>;
    /// Handles `report_failure` (`logos.runtime_control.report_failure`).
    fn report_failure(&self, request: t__::logos::runtime_control::ReportFailureRequest) -> ::core::result::Result<t__::logos::runtime_control::ReportFailureResponse, sdk__::failure::Failure>;
    /// Handles `retire_module` (`logos.runtime_control.retire_module`).
    fn retire_module(&self, request: t__::logos::runtime_control::RetireModuleRequest) -> ::core::result::Result<t__::logos::runtime_control::RetireModuleResponse, sdk__::failure::Failure>;
    /// Handles `set_provider_export` (`logos.runtime_control.set_provider_export`).
    fn set_provider_export(&self, request: t__::logos::runtime_control::SetProviderExportRequest) -> ::core::result::Result<t__::logos::runtime_control::SetProviderExportResponse, sdk__::failure::Failure>;
    /// Handles `set_remote_listener` (`logos.runtime_control.set_remote_listener`).
    fn set_remote_listener(&self, request: t__::logos::runtime_control::SetRemoteListenerRequest) -> ::core::result::Result<t__::logos::runtime_control::SetRemoteListenerResponse, sdk__::failure::Failure>;
    /// Handles `shutdown_runtime` (`logos.runtime_control.shutdown_runtime`).
    fn shutdown_runtime(&self, request: t__::logos::runtime_control::ShutdownRuntimeRequest) -> ::core::result::Result<t__::logos::runtime_control::ShutdownRuntimeResponse, sdk__::failure::Failure>;
    /// Handles `start_module` (`logos.runtime_control.start_module`).
    fn start_module(&self, request: t__::logos::runtime_control::StartModuleRequest) -> ::core::result::Result<t__::logos::runtime_control::StartModuleResponse, sdk__::failure::Failure>;
    /// Handles `stop_module` (`logos.runtime_control.stop_module`).
    fn stop_module(&self, request: t__::logos::runtime_control::StopModuleRequest) -> ::core::result::Result<t__::logos::runtime_control::StopModuleResponse, sdk__::failure::Failure>;
    /// Handles `update_configuration` (`logos.runtime_control.update_configuration`).
    fn update_configuration(&self, request: t__::logos::runtime_control::UpdateConfigurationRequest) -> ::core::result::Result<t__::logos::runtime_control::UpdateConfigurationResponse, sdk__::failure::Failure>;
    /// Handles `update_permission_settings` (`logos.runtime_control.update_permission_settings`).
    fn update_permission_settings(&self, request: t__::logos::runtime_control::UpdatePermissionSettingsRequest) -> ::core::result::Result<t__::logos::runtime_control::UpdatePermissionSettingsResponse, sdk__::failure::Failure>;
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
    /// Handles `apply_configuration` (`logos.runtime_control.apply_configuration`) asynchronously on the confined module thread.
    fn apply_configuration(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::ApplyConfigurationRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::ApplyConfigurationResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `close_route` (`logos.runtime_control.close_route`) asynchronously on the confined module thread.
    fn close_route(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::CloseRouteRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::CloseRouteResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `create_module` (`logos.runtime_control.create_module`) asynchronously on the confined module thread.
    fn create_module(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::CreateModuleRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::CreateModuleResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `describe_provider` (`logos.runtime_control.describe_provider`) asynchronously on the confined module thread.
    fn describe_provider(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::DescribeProviderRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::DescribeProviderResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `establish_route` (`logos.runtime_control.establish_route`) asynchronously on the confined module thread.
    fn establish_route(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::EstablishRouteRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::EstablishRouteResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_configuration` (`logos.runtime_control.get_configuration`) asynchronously on the confined module thread.
    fn get_configuration(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::GetConfigurationRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::GetConfigurationResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_configuration_schema` (`logos.runtime_control.get_configuration_schema`) asynchronously on the confined module thread.
    fn get_configuration_schema(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::GetConfigurationSchemaRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::GetConfigurationSchemaResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_configuration_summary` (`logos.runtime_control.get_configuration_summary`) asynchronously on the confined module thread.
    fn get_configuration_summary(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::GetConfigurationSummaryRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::GetConfigurationSummaryResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_execution_permissions` (`logos.runtime_control.get_execution_permissions`) asynchronously on the confined module thread.
    fn get_execution_permissions(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::GetExecutionPermissionsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::GetExecutionPermissionsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_execution_summary` (`logos.runtime_control.get_execution_summary`) asynchronously on the confined module thread.
    fn get_execution_summary(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::GetExecutionSummaryRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::GetExecutionSummaryResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_permission_settings` (`logos.runtime_control.get_permission_settings`) asynchronously on the confined module thread.
    fn get_permission_settings(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::GetPermissionSettingsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::GetPermissionSettingsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_readiness` (`logos.runtime_control.get_readiness`) asynchronously on the confined module thread.
    fn get_readiness(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::GetReadinessRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::GetReadinessResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_self` (`logos.runtime_control.get_self`) asynchronously on the confined module thread.
    fn get_self(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::GetSelfRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::GetSelfResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `list_modules` (`logos.runtime_control.list_modules`) asynchronously on the confined module thread.
    fn list_modules(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::ListModulesRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::ListModulesResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `list_provider_exports` (`logos.runtime_control.list_provider_exports`) asynchronously on the confined module thread.
    fn list_provider_exports(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::ListProviderExportsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::ListProviderExportsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `list_remote_listeners` (`logos.runtime_control.list_remote_listeners`) asynchronously on the confined module thread.
    fn list_remote_listeners(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::ListRemoteListenersRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::ListRemoteListenersResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `list_routes` (`logos.runtime_control.list_routes`) asynchronously on the confined module thread.
    fn list_routes(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::ListRoutesRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::ListRoutesResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `recover_module` (`logos.runtime_control.recover_module`) asynchronously on the confined module thread.
    fn recover_module(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::RecoverModuleRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::RecoverModuleResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `renew_route` (`logos.runtime_control.renew_route`) asynchronously on the confined module thread.
    fn renew_route(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::RenewRouteRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::RenewRouteResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `report_failure` (`logos.runtime_control.report_failure`) asynchronously on the confined module thread.
    fn report_failure(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::ReportFailureRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::ReportFailureResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `retire_module` (`logos.runtime_control.retire_module`) asynchronously on the confined module thread.
    fn retire_module(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::RetireModuleRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::RetireModuleResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `set_provider_export` (`logos.runtime_control.set_provider_export`) asynchronously on the confined module thread.
    fn set_provider_export(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::SetProviderExportRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::SetProviderExportResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `set_remote_listener` (`logos.runtime_control.set_remote_listener`) asynchronously on the confined module thread.
    fn set_remote_listener(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::SetRemoteListenerRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::SetRemoteListenerResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `shutdown_runtime` (`logos.runtime_control.shutdown_runtime`) asynchronously on the confined module thread.
    fn shutdown_runtime(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::ShutdownRuntimeRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::ShutdownRuntimeResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `start_module` (`logos.runtime_control.start_module`) asynchronously on the confined module thread.
    fn start_module(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::StartModuleRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::StartModuleResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `stop_module` (`logos.runtime_control.stop_module`) asynchronously on the confined module thread.
    fn stop_module(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::StopModuleRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::StopModuleResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `update_configuration` (`logos.runtime_control.update_configuration`) asynchronously on the confined module thread.
    fn update_configuration(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::UpdateConfigurationRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::UpdateConfigurationResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `update_permission_settings` (`logos.runtime_control.update_permission_settings`) asynchronously on the confined module thread.
    fn update_permission_settings(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::logos::runtime_control::UpdatePermissionSettingsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::logos::runtime_control::UpdatePermissionSettingsResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_module_configuration_Configuration_value_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_module_configuration_Configuration_value_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(unsafe { sdk__::arena::in_bytes(s__.data, s__.len)? }))
}
#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_module_configuration_Configuration_value_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_module_configuration_Configuration_value_t>() };
    let (p__, n__) = sdk__::convert::out_bytes(a__, f__.v)?;
    d__.data = p__; d__.len = n__;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_module_configuration_Provenance_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_module_configuration_Provenance_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("package-default"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("protected-provisioning"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("runtime-control-update"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_module_configuration_Provenance_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_module_configuration_Provenance_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_module_configuration_Provenance_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::module_configuration::Provenance as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_module_configuration_Schema_commitment_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_module_configuration_Schema_commitment_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("commitment_model"), unsafe { sdk__::arena::in_text(s__.commitment_model)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("hash_profile"), unsafe { sdk__::arena::in_text(s__.hash_profile)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("hash_suite"), unsafe { sdk__::arena::in_text(s__.hash_suite)? })); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("schema_root"), sdk__::cbor::Value::Bytes(s__.schema_root[..32].to_vec()))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("schema_subtree_root"), sdk__::cbor::Value::Bytes(s__.schema_subtree_root[..32].to_vec()))); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_module_configuration_Schema_commitment_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_module_configuration_Schema_commitment_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("commitment_model").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.commitment_model = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("hash_profile").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.hash_profile = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("hash_suite").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.hash_suite = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("schema_root").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.schema_root)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("schema_subtree_root").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.schema_subtree_root)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_module_configuration_Value_commitment_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_module_configuration_Value_commitment_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("schema_subtree_root"), sdk__::cbor::Value::Bytes(s__.schema_subtree_root[..32].to_vec()))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("value_root"), sdk__::cbor::Value::Bytes(s__.value_root[..32].to_vec()))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_module_configuration_Value_commitment_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_module_configuration_Value_commitment_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("schema_subtree_root").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.schema_subtree_root)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("value_root").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.value_root)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Error_code_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Error_code_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("configuration-rejected"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("declaration-unavailable"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("stale-revision"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Error_code_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Error_code_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Error_code_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::ErrorCode as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_dynamic_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_dynamic_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("strategy"), unsafe { sdk__::arena::in_text(s__.strategy)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_dynamic_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_dynamic_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("strategy").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.strategy = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_static_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_static_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("strategy"), unsafe { sdk__::arena::in_text(s__.strategy)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_static_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_static_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("strategy").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.strategy = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("container"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("process"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("sandbox"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::ExecutionSelection_Implementation_HostedDynamic_Placement as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        2 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Implementation_specific_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Implementation_specific_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("strategy"), unsafe { sdk__::arena::in_text(s__.strategy)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Implementation_specific_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Implementation_specific_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("strategy").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.strategy = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_selection_Package_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Package_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("package"), unsafe { sdk__::arena::in_text(s__.package)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("version"), unsafe { sdk__::arena::in_text(s__.version)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_selection_Package_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Package_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("package").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.package = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("version").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.version = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_selection_Signer_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Signer_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("profile"), unsafe { sdk__::arena::in_text(s__.profile)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("public_key"), sdk__::cbor::Value::Bytes(s__.public_key[..48].to_vec()))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_selection_Signer_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Signer_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("profile").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.profile = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("public_key").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.public_key)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_state_Intent_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_state_Intent_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("requested"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("stopped"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("uninitialized"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Execution_state_Intent_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_state_Intent_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_state_Intent_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::ExecutionState_Intent as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("absent"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("current"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("unknown"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::GetExecutionSummaryResponse_Realization as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Inventory_collection_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Inventory_collection_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("modules"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("provider-exports"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("remote-listeners"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("routes"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Inventory_collection_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Inventory_collection_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Inventory_collection_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::InventoryCollection as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Mode_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Mode_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("direct"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("local-transport"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("remote-transport"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Mode_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Mode_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Mode_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::Mode as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Permission_setting_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Permission_setting_t>() };
    loop { match f__.pc {
        0 => { let v__ = unsafe { sdk__::arena::in_bytes(s__.constraints, s__.constraints_len)? }; f__.entries.push((sdk__::cbor::Value::text("constraints"), v__)); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("permission"), unsafe { sdk__::arena::in_text(s__.permission)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Permission_setting_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Permission_setting_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("constraints").ok_or_else(|| ::std::string::String::from("missing field"))?; let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; d__.constraints = p__; d__.constraints_len = n__; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("permission").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.permission = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Permission_settings_state_Application_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Permission_settings_state_Application_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("applied"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("failed"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("pending"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Permission_settings_state_Application_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Permission_settings_state_Application_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Permission_settings_state_Application_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::PermissionSettingsState_Application as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Provider_requirement_cardinality_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Provider_requirement_cardinality_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("all-runtime-visible"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("single"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Provider_requirement_cardinality_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Provider_requirement_cardinality_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Provider_requirement_cardinality_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::ProviderRequirementCardinality as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Retire_module_response_AR_Map_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::std::vec::Vec::new())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Retire_module_response_AR_Map_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Route_access_Methods_LI_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Route_access_Methods_LI_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Route_access_Methods_LI_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_access_Methods_LI_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Route_state_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Route_state_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("closed"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("establishing"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("failed"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("ready"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("revoked"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Route_state_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Route_state_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_state_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::RouteState as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        4 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_State_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_State_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("error"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("loaded"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("ready"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("stopping"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("unloaded"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_State_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_State_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_State_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::State as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        4 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_module_configuration_Configuration_input_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_module_configuration_Configuration_input_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Schema_commitment_t, (&raw const s__.schema_commitment).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("schema_commitment"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Configuration_value_t, (&raw const s__.value).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("value"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("value_revision"), sdk__::cbor::Value::Uint(s__.value_revision))); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_module_configuration_Configuration_input_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_module_configuration_Configuration_input_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("schema_commitment").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Schema_commitment_t, fv__, (&raw mut d__.schema_commitment).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Configuration_value_t, fv__, (&raw mut d__.value).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("value_revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_module_configuration_Schema_binding_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_module_configuration_Schema_binding_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("document"), unsafe { sdk__::arena::in_text(s__.document)? })); f__.pc = 1; }
        1 => { if !s__.has_live_reconfiguration { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("live_reconfiguration"), sdk__::cbor::Value::Bool(s__.live_reconfiguration))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("root"), unsafe { sdk__::arena::in_text(s__.root)? })); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Schema_commitment_t, (&raw const s__.schema_commitment).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("schema_commitment"), inc__.take().unwrap())); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_module_configuration_Schema_binding_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_module_configuration_Schema_binding_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("document").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.document = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("live_reconfiguration") else { d__.has_live_reconfiguration = false; f__.pc = 2; continue; }; d__.has_live_reconfiguration = true; d__.live_reconfiguration = sdk__::convert::out_bool(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("root").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.root = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("schema_commitment").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Schema_commitment_t, fv__, (&raw mut d__.schema_commitment).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_module_configuration_Value_record_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_module_configuration_Value_record_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Provenance_t, (&raw const s__.provenance).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("provenance"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Schema_commitment_t, (&raw const s__.schema_commitment).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("schema_commitment"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Configuration_value_t, (&raw const s__.value).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("value"), inc__.take().unwrap())); f__.pc = 6; }
        6 => { f__.pc = 7; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Value_commitment_t, (&raw const s__.value_commitment).cast(), f__.depth + 1))); }
        7 => { f__.entries.push((sdk__::cbor::Value::text("value_commitment"), inc__.take().unwrap())); f__.pc = 8; }
        8 => { f__.entries.push((sdk__::cbor::Value::text("value_revision"), sdk__::cbor::Value::Uint(s__.value_revision))); f__.pc = 9; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_module_configuration_Value_record_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_module_configuration_Value_record_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("provenance").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Provenance_t, fv__, (&raw mut d__.provenance).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("schema_commitment").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Schema_commitment_t, fv__, (&raw mut d__.schema_commitment).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Configuration_value_t, fv__, (&raw mut d__.value).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("value_commitment").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Value_commitment_t, fv__, (&raw mut d__.value_commitment).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("value_revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_module_configuration_Value_record_metadata_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_module_configuration_Value_record_metadata_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Provenance_t, (&raw const s__.provenance).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("provenance"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Schema_commitment_t, (&raw const s__.schema_commitment).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("schema_commitment"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Value_commitment_t, (&raw const s__.value_commitment).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("value_commitment"), inc__.take().unwrap())); f__.pc = 6; }
        6 => { f__.entries.push((sdk__::cbor::Value::text("value_revision"), sdk__::cbor::Value::Uint(s__.value_revision))); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_module_configuration_Value_record_metadata_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_module_configuration_Value_record_metadata_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("provenance").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Provenance_t, fv__, (&raw mut d__.provenance).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("schema_commitment").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Schema_commitment_t, fv__, (&raw mut d__.schema_commitment).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("value_commitment").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Value_commitment_t, fv__, (&raw mut d__.value_commitment).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("value_revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_Module_instance_address_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("module_instance_id"), unsafe { sdk__::arena::in_text(s__.module_instance_id)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("runtime_instance_id"), unsafe { sdk__::arena::in_text(s__.runtime_instance_id)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_Module_instance_address_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("module_instance_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.module_instance_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("runtime_instance_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.runtime_instance_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_Module_provider_address_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_Module_provider_address_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("provider"), unsafe { sdk__::arena::in_text(s__.provider)? })); f__.pc = 1; }
        1 => { if !s__.has_runtime_instance_id { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("runtime_instance_id"), unsafe { sdk__::arena::in_text(s__.runtime_instance_id)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_Module_provider_address_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_Module_provider_address_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("provider").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.provider = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("runtime_instance_id") else { d__.has_runtime_instance_id = false; f__.pc = 2; continue; }; d__.has_runtime_instance_id = true; d__.runtime_instance_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Create_module_response_AR_Map_instance_module_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Create_module_response_AR_Map_instance_module_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(s__.instance)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(s__.module)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Create_module_response_AR_Map_instance_module_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Create_module_response_AR_Map_instance_module_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("instance").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.instance = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("module").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.module = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Error_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Error_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Error_code_t, (&raw const s__.code).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("code"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_current_revision { f__.pc = 3; continue; } f__.entries.push((sdk__::cbor::Value::text("current_revision"), sdk__::cbor::Value::Uint(s__.current_revision))); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Error_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Error_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Error_code_t, fv__, (&raw mut d__.code).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("current_revision") else { d__.has_current_revision = false; f__.pc = 2; continue; }; d__.has_current_revision = true; d__.current_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_t, (&raw const s__.placement).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("placement"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("strategy"), unsafe { sdk__::arena::in_text(s__.strategy)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("placement").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_t, fv__, (&raw mut d__.placement).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("strategy").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.strategy = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_state_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_state_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Execution_state_Intent_t, (&raw const s__.intent).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("intent"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_intent_revision { f__.pc = 3; continue; } f__.entries.push((sdk__::cbor::Value::text("intent_revision"), sdk__::cbor::Value::Uint(s__.intent_revision))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("revision"), sdk__::cbor::Value::Uint(s__.revision))); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_state_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_state_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("intent").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_state_Intent_t, fv__, (&raw mut d__.intent).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("intent_revision") else { d__.has_intent_revision = false; f__.pc = 2; continue; }; d__.has_intent_revision = true; d__.intent_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.revision = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Available_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Available_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.permissions, s__.permissions_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("permissions"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Permission_setting_t, s__.permissions.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.permissions_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Permission_setting_t, unsafe { s__.permissions.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("permissions"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Available_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Available_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("permissions").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Permission_setting_t>(xs__.len())?; d__.permissions = buf__.cast_const(); d__.permissions_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Permission_setting_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("permissions").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_logos_NS_runtime_control_Permission_setting_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Permission_setting_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Inventory_changed_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Inventory_changed_event_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Inventory_collection_t, (&raw const s__.collection).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("collection"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Inventory_changed_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Inventory_changed_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("collection").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Inventory_collection_t, fv__, (&raw mut d__.collection).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Invocation_descriptor_AR0_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Invocation_descriptor_AR0_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("path"), unsafe { sdk__::arena::in_text(s__.path)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("profile"), unsafe { sdk__::arena::in_text(s__.profile)? })); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("ticket"), sdk__::cbor::Value::Bytes(s__.ticket[..32].to_vec()))); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Invocation_descriptor_AR0_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Invocation_descriptor_AR0_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("path").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.path = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("profile").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.profile = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("ticket").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.ticket)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Permission_settings_state_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Permission_settings_state_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Permission_settings_state_Application_t, (&raw const s__.application).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("application"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_failure { f__.pc = 3; continue; } f__.entries.push((sdk__::cbor::Value::text("failure"), unsafe { sdk__::arena::in_text(s__.failure)? })); f__.pc = 3; }
        3 => { let n__ = sdk__::arena::counted(s__.permissions, s__.permissions_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("permissions"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 5; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Permission_setting_t, s__.permissions.cast(), f__.depth + 2))); } }
        4 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.permissions_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Permission_setting_t, unsafe { s__.permissions.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("permissions"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("revision"), sdk__::cbor::Value::Uint(s__.revision))); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Permission_settings_state_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Permission_settings_state_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("application").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Permission_settings_state_Application_t, fv__, (&raw mut d__.application).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("failure") else { d__.has_failure = false; f__.pc = 2; continue; }; d__.has_failure = true; d__.failure = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("permissions").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Permission_setting_t>(xs__.len())?; d__.permissions = buf__.cast_const(); d__.permissions_count = xs__.len(); if xs__.is_empty() { f__.pc = 4; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Permission_setting_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        3 => { let xs__ = f__.v.get("permissions").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_logos_NS_runtime_control_Permission_setting_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Permission_setting_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 4; }
        4 => { let fv__ = f__.v.get("revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.revision = sdk__::convert::out_u64(fv__)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Quic_runtime_address_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Quic_runtime_address_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_alpn { f__.pc = 1; continue; } f__.entries.push((sdk__::cbor::Value::text("alpn"), unsafe { sdk__::arena::in_text(s__.alpn)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("host"), unsafe { sdk__::arena::in_text(s__.host)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("port"), sdk__::cbor::Value::Uint(u64::from(s__.port)))); f__.pc = 3; }
        3 => { if !s__.has_profile { f__.pc = 4; continue; } f__.entries.push((sdk__::cbor::Value::text("profile"), unsafe { sdk__::arena::in_text(s__.profile)? })); f__.pc = 4; }
        4 => { if !s__.has_server_name { f__.pc = 5; continue; } f__.entries.push((sdk__::cbor::Value::text("server_name"), unsafe { sdk__::arena::in_text(s__.server_name)? })); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("transport"), unsafe { sdk__::arena::in_text(s__.transport)? })); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Quic_runtime_address_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Quic_runtime_address_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("alpn") else { d__.has_alpn = false; f__.pc = 1; continue; }; d__.has_alpn = true; d__.alpn = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("host").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.host = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("port").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.port = sdk__::convert::out_u16(fv__)?; f__.pc = 3; }
        3 => { let ::core::option::Option::Some(fv__) = f__.v.get("profile") else { d__.has_profile = false; f__.pc = 4; continue; }; d__.has_profile = true; d__.profile = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let ::core::option::Option::Some(fv__) = f__.v.get("server_name") else { d__.has_server_name = false; f__.pc = 5; continue; }; d__.has_server_name = true; d__.server_name = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("transport").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.transport = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Recover_module_response_AR_Map_instance_module_state_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Recover_module_response_AR_Map_instance_module_state_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(s__.instance)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(s__.module)? })); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_State_t, (&raw const s__.state).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("state"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Recover_module_response_AR_Map_instance_module_state_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Recover_module_response_AR_Map_instance_module_state_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("instance").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.instance = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("module").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.module = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_State_t, fv__, (&raw mut d__.state).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Route_access_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Route_access_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_methods { f__.pc = 2; continue; } let n__ = sdk__::arena::counted(s__.methods, s__.methods_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("methods"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_access_Methods_LI_t, s__.methods.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.methods_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_access_Methods_LI_t, unsafe { s__.methods.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("methods"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { if !s__.has_publish_events { f__.pc = 4; continue; } let n__ = sdk__::arena::counted(s__.publish_events, s__.publish_events_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("publish_events"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 4; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t, s__.publish_events.cast(), f__.depth + 2))); } }
        3 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.publish_events_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t, unsafe { s__.publish_events.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("publish_events"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 4; }
        4 => { if !s__.has_subscribe_events { f__.pc = 6; continue; } let n__ = sdk__::arena::counted(s__.subscribe_events, s__.subscribe_events_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("subscribe_events"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 6; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t, s__.subscribe_events.cast(), f__.depth + 2))); } }
        5 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.subscribe_events_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t, unsafe { s__.subscribe_events.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("subscribe_events"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Route_access_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_access_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("methods") else { d__.has_methods = false; f__.pc = 2; continue; }; d__.has_methods = true; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Route_access_Methods_LI_t>(xs__.len())?; d__.methods = buf__.cast_const(); d__.methods_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_access_Methods_LI_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("methods").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_access_Methods_LI_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_access_Methods_LI_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("publish_events") else { d__.has_publish_events = false; f__.pc = 4; continue; }; d__.has_publish_events = true; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t>(xs__.len())?; d__.publish_events = buf__.cast_const(); d__.publish_events_count = xs__.len(); if xs__.is_empty() { f__.pc = 4; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        3 => { let xs__ = f__.v.get("publish_events").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 4; }
        4 => { let ::core::option::Option::Some(fv__) = f__.v.get("subscribe_events") else { d__.has_subscribe_events = false; f__.pc = 6; continue; }; d__.has_subscribe_events = true; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t>(xs__.len())?; d__.subscribe_events = buf__.cast_const(); d__.subscribe_events_count = xs__.len(); if xs__.is_empty() { f__.pc = 6; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        5 => { let xs__ = f__.v.get("subscribe_events").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Route_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Route_failure_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { if !s__.has_message { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("message"), unsafe { sdk__::arena::in_text(s__.message)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Route_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("message") else { d__.has_message = false; f__.pc = 2; continue; }; d__.has_message = true; d__.message = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Tls_tcp_runtime_address_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Tls_tcp_runtime_address_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("host"), unsafe { sdk__::arena::in_text(s__.host)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("port"), sdk__::cbor::Value::Uint(u64::from(s__.port)))); f__.pc = 2; }
        2 => { if !s__.has_profile { f__.pc = 3; continue; } f__.entries.push((sdk__::cbor::Value::text("profile"), unsafe { sdk__::arena::in_text(s__.profile)? })); f__.pc = 3; }
        3 => { if !s__.has_server_name { f__.pc = 4; continue; } f__.entries.push((sdk__::cbor::Value::text("server_name"), unsafe { sdk__::arena::in_text(s__.server_name)? })); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("transport"), unsafe { sdk__::arena::in_text(s__.transport)? })); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Tls_tcp_runtime_address_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Tls_tcp_runtime_address_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("host").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.host = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("port").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.port = sdk__::convert::out_u16(fv__)?; f__.pc = 2; }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("profile") else { d__.has_profile = false; f__.pc = 3; continue; }; d__.has_profile = true; d__.profile = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let ::core::option::Option::Some(fv__) = f__.v.get("server_name") else { d__.has_server_name = false; f__.pc = 4; continue; }; d__.has_server_name = true; d__.server_name = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("transport").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.transport = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Unix_stream_runtime_address_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Unix_stream_runtime_address_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("path"), unsafe { sdk__::arena::in_text(s__.path)? })); f__.pc = 1; }
        1 => { if !s__.has_profile { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("profile"), unsafe { sdk__::arena::in_text(s__.profile)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("transport"), unsafe { sdk__::arena::in_text(s__.transport)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Unix_stream_runtime_address_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Unix_stream_runtime_address_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("path").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.path = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("profile") else { d__.has_profile = false; f__.pc = 2; continue; }; d__.has_profile = true; d__.profile = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("transport").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.transport = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_module_configuration_Configuration_declaration_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_module_configuration_Configuration_declaration_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_default_value { f__.pc = 2; continue; } f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Configuration_value_t, (&raw const s__.default_value).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("default_value"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Schema_binding_t, (&raw const s__.schema).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("schema"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_module_configuration_Configuration_declaration_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_module_configuration_Configuration_declaration_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("default_value") else { d__.has_default_value = false; f__.pc = 1; continue; }; d__.has_default_value = true; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Configuration_value_t, fv__, (&raw mut d__.default_value).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("schema").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Schema_binding_t, fv__, (&raw mut d__.schema).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_module_configuration_Configuration_state_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_module_configuration_Configuration_state_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_current { f__.pc = 2; continue; } f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Value_record_t, (&raw const s__.current).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("current"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Schema_commitment_t, (&raw const s__.schema_commitment).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("schema_commitment"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { if !s__.has_staged { f__.pc = 6; continue; } f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Value_record_t, (&raw const s__.staged).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("staged"), inc__.take().unwrap())); f__.pc = 6; }
        6 => { f__.entries.push((sdk__::cbor::Value::text("state_revision"), sdk__::cbor::Value::Uint(s__.state_revision))); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_module_configuration_Configuration_state_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_module_configuration_Configuration_state_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("current") else { d__.has_current = false; f__.pc = 1; continue; }; d__.has_current = true; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Value_record_t, fv__, (&raw mut d__.current).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("schema_commitment").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Schema_commitment_t, fv__, (&raw mut d__.schema_commitment).cast(), f__.depth + 1))); }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("staged") else { d__.has_staged = false; f__.pc = 3; continue; }; d__.has_staged = true; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Value_record_t, fv__, (&raw mut d__.staged).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("state_revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.state_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_module_configuration_Configuration_state_summary_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_module_configuration_Configuration_state_summary_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_current { f__.pc = 2; continue; } f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Value_record_metadata_t, (&raw const s__.current).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("current"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_schema_commitment { f__.pc = 4; continue; } f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Schema_commitment_t, (&raw const s__.schema_commitment).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("schema_commitment"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { if !s__.has_staged { f__.pc = 6; continue; } f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Value_record_metadata_t, (&raw const s__.staged).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("staged"), inc__.take().unwrap())); f__.pc = 6; }
        6 => { f__.entries.push((sdk__::cbor::Value::text("state_revision"), sdk__::cbor::Value::Uint(s__.state_revision))); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_module_configuration_Configuration_state_summary_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_module_configuration_Configuration_state_summary_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("current") else { d__.has_current = false; f__.pc = 1; continue; }; d__.has_current = true; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Value_record_metadata_t, fv__, (&raw mut d__.current).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("schema_commitment") else { d__.has_schema_commitment = false; f__.pc = 2; continue; }; d__.has_schema_commitment = true; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Schema_commitment_t, fv__, (&raw mut d__.schema_commitment).cast(), f__.depth + 1))); }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("staged") else { d__.has_staged = false; f__.pc = 3; continue; }; d__.has_staged = true; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Value_record_metadata_t, fv__, (&raw mut d__.staged).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("state_revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.state_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_applied_value_revision_state_revision_target_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_applied_value_revision_state_revision_target_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("applied_value_revision"), sdk__::cbor::Value::Uint(s__.applied_value_revision))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("state_revision"), sdk__::cbor::Value::Uint(s__.state_revision))); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, (&raw const s__.target).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("target"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_applied_value_revision_state_revision_target_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_applied_value_revision_state_revision_target_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("applied_value_revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.applied_value_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("state_revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.state_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("target").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut d__.target).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_error_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Error_t, (&raw const s__.error).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("error"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_error_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("error").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Error_t, fv__, (&raw mut d__.error).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Create_module_response_AR_Map_error_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Create_module_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Error_t, (&raw const s__.error).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("error"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Create_module_response_AR_Map_error_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Create_module_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("error").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Error_t, fv__, (&raw mut d__.error).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_dynamic_t, (unsafe { &raw const s__.value.arm_Direct_dynamic }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_static_t, (unsafe { &raw const s__.value.arm_Direct_static }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_t, (unsafe { &raw const s__.value.arm_Hosted_dynamic }).cast(), f__.depth + 1))) }
        3 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Implementation_specific_t, (unsafe { &raw const s__.value.arm_Implementation_specific }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Execution_selection_Implementation_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_Implementation_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::ExecutionSelection_Implementation as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_dynamic_t, f__.v, (unsafe { &raw mut d__.value.arm_Direct_dynamic }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_static_t, f__.v, (unsafe { &raw mut d__.value.arm_Direct_static }).cast(), f__.depth + 1))) }
        3 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_t, f__.v, (unsafe { &raw mut d__.value.arm_Hosted_dynamic }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Implementation_specific_t, f__.v, (unsafe { &raw mut d__.value.arm_Implementation_specific }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_state_changed_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Execution_state_t, (&raw const s__.execution).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("execution"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(s__.instance)? })); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(s__.module)? })); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_state_changed_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("execution").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_state_t, fv__, (&raw mut d__.execution).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("instance").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.instance = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("module").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.module = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Get_execution_permissions_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Available_t, (unsafe { &raw const s__.value.arm_Available }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Get_execution_permissions_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Get_execution_permissions_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::GetExecutionPermissionsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Available_t, f__.v, (unsafe { &raw mut d__.value.arm_Available }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Module_state_changed_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Module_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_failure { f__.pc = 1; continue; } f__.entries.push((sdk__::cbor::Value::text("failure"), unsafe { sdk__::arena::in_text(s__.failure)? })); f__.pc = 1; }
        1 => { if !s__.has_instance { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(s__.instance)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(s__.module)? })); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_State_t, (&raw const s__.new_state).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("new_state"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_State_t, (&raw const s__.old_state).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("old_state"), inc__.take().unwrap())); f__.pc = 7; }
        7 => { if !s__.has_provider { f__.pc = 9; continue; } f__.pc = 8; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, (&raw const s__.provider).cast(), f__.depth + 1))); }
        8 => { f__.entries.push((sdk__::cbor::Value::text("provider"), inc__.take().unwrap())); f__.pc = 9; }
        9 => { if !s__.has_reason { f__.pc = 10; continue; } f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 10; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Module_state_changed_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Module_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("failure") else { d__.has_failure = false; f__.pc = 1; continue; }; d__.has_failure = true; d__.failure = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("instance") else { d__.has_instance = false; f__.pc = 2; continue; }; d__.has_instance = true; d__.instance = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("module").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.module = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("new_state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_State_t, fv__, (&raw mut d__.new_state).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("old_state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_State_t, fv__, (&raw mut d__.old_state).cast(), f__.depth + 1))); }
        5 => { let ::core::option::Option::Some(fv__) = f__.v.get("provider") else { d__.has_provider = false; f__.pc = 6; continue; }; d__.has_provider = true; f__.pc = 6; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut d__.provider).cast(), f__.depth + 1))); }
        6 => { let ::core::option::Option::Some(fv__) = f__.v.get("reason") else { d__.has_reason = false; f__.pc = 7; continue; }; d__.has_reason = true; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 7; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Permission_settings_changed_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Permission_settings_changed_event_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Permission_settings_state_t, (&raw const s__.state).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("state"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, (&raw const s__.target).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("target"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Permission_settings_changed_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Permission_settings_changed_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Permission_settings_state_t, fv__, (&raw mut d__.state).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("target").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut d__.target).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Recover_module_response_AR_Map_error_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Recover_module_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Error_t, (&raw const s__.error).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("error"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Recover_module_response_AR_Map_error_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Recover_module_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("error").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Error_t, fv__, (&raw mut d__.error).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Remote_listener_address_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Remote_listener_address_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Quic_runtime_address_t, (unsafe { &raw const s__.value.arm_logos_NS_runtime_control_Quic_runtime_address }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Tls_tcp_runtime_address_t, (unsafe { &raw const s__.value.arm_logos_NS_runtime_control_Tls_tcp_runtime_address }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Remote_listener_address_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Remote_listener_address_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Remote_listener_address_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::RemoteListenerAddress as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Quic_runtime_address_t, f__.v, (unsafe { &raw mut d__.value.arm_logos_NS_runtime_control_Quic_runtime_address }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Tls_tcp_runtime_address_t, f__.v, (unsafe { &raw mut d__.value.arm_logos_NS_runtime_control_Tls_tcp_runtime_address }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Retire_module_response_AR_Map_error_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Retire_module_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Error_t, (&raw const s__.error).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("error"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Retire_module_response_AR_Map_error_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Retire_module_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("error").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Error_t, fv__, (&raw mut d__.error).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Route_state_changed_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Route_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_module { f__.pc = 1; continue; } f__.entries.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(s__.module)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_state_t, (&raw const s__.new_state).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("new_state"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_state_t, (&raw const s__.old_state).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("old_state"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { if !s__.has_provider { f__.pc = 7; continue; } f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, (&raw const s__.provider).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("provider"), inc__.take().unwrap())); f__.pc = 7; }
        7 => { if !s__.has_reason { f__.pc = 8; continue; } f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 8; }
        8 => { f__.entries.push((sdk__::cbor::Value::text("route"), unsafe { sdk__::arena::in_text(s__.route)? })); f__.pc = 9; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Route_state_changed_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("module") else { d__.has_module = false; f__.pc = 1; continue; }; d__.has_module = true; d__.module = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("new_state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_state_t, fv__, (&raw mut d__.new_state).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("old_state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_state_t, fv__, (&raw mut d__.old_state).cast(), f__.depth + 1))); }
        3 => { let ::core::option::Option::Some(fv__) = f__.v.get("provider") else { d__.has_provider = false; f__.pc = 4; continue; }; d__.has_provider = true; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut d__.provider).cast(), f__.depth + 1))); }
        4 => { let ::core::option::Option::Some(fv__) = f__.v.get("reason") else { d__.has_reason = false; f__.pc = 5; continue; }; d__.has_reason = true; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("route").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.route = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Runtime_address_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Runtime_address_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Quic_runtime_address_t, (unsafe { &raw const s__.value.arm_logos_NS_runtime_control_Quic_runtime_address }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Tls_tcp_runtime_address_t, (unsafe { &raw const s__.value.arm_logos_NS_runtime_control_Tls_tcp_runtime_address }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Unix_stream_runtime_address_t, (unsafe { &raw const s__.value.arm_logos_NS_runtime_control_Unix_stream_runtime_address }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Runtime_address_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Runtime_address_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Runtime_address_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::RuntimeAddress as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Quic_runtime_address_t, f__.v, (unsafe { &raw mut d__.value.arm_logos_NS_runtime_control_Quic_runtime_address }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Tls_tcp_runtime_address_t, f__.v, (unsafe { &raw mut d__.value.arm_logos_NS_runtime_control_Tls_tcp_runtime_address }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Unix_stream_runtime_address_t, f__.v, (unsafe { &raw mut d__.value.arm_logos_NS_runtime_control_Unix_stream_runtime_address }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Start_module_response_AR_Map_error_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Start_module_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Error_t, (&raw const s__.error).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("error"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Start_module_response_AR_Map_error_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Start_module_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("error").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Error_t, fv__, (&raw mut d__.error).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Start_module_response_AR_Map_module_state_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Start_module_response_AR_Map_module_state_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_instance { f__.pc = 1; continue; } f__.entries.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(s__.instance)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(s__.module)? })); f__.pc = 2; }
        2 => { if !s__.has_provider { f__.pc = 4; continue; } f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, (&raw const s__.provider).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("provider"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_State_t, (&raw const s__.state).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("state"), inc__.take().unwrap())); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Start_module_response_AR_Map_module_state_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Start_module_response_AR_Map_module_state_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("instance") else { d__.has_instance = false; f__.pc = 1; continue; }; d__.has_instance = true; d__.instance = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("module").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.module = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("provider") else { d__.has_provider = false; f__.pc = 3; continue; }; d__.has_provider = true; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut d__.provider).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_State_t, fv__, (&raw mut d__.state).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Stop_module_response_AR_Map_error_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Stop_module_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Error_t, (&raw const s__.error).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("error"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Stop_module_response_AR_Map_error_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Stop_module_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("error").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Error_t, fv__, (&raw mut d__.error).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Stop_module_response_AR_Map_module_state_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Stop_module_response_AR_Map_module_state_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_instance { f__.pc = 1; continue; } f__.entries.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(s__.instance)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(s__.module)? })); f__.pc = 2; }
        2 => { if !s__.has_provider { f__.pc = 4; continue; } f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, (&raw const s__.provider).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("provider"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_State_t, (&raw const s__.state).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("state"), inc__.take().unwrap())); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Stop_module_response_AR_Map_module_state_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Stop_module_response_AR_Map_module_state_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("instance") else { d__.has_instance = false; f__.pc = 1; continue; }; d__.has_instance = true; d__.instance = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("module").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.module = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("provider") else { d__.has_provider = false; f__.pc = 3; continue; }; d__.has_provider = true; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut d__.provider).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_State_t, fv__, (&raw mut d__.state).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Update_configuration_request_AR_Discard_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_request_AR_Discard_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("action"), unsafe { sdk__::arena::in_text(s__.action)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Schema_commitment_t, (&raw const s__.expected_schema_commitment).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("expected_schema_commitment"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("expected_state_revision"), sdk__::cbor::Value::Uint(s__.expected_state_revision))); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, (&raw const s__.target).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("target"), inc__.take().unwrap())); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Update_configuration_request_AR_Discard_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_request_AR_Discard_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("action").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.action = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("expected_schema_commitment").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Schema_commitment_t, fv__, (&raw mut d__.expected_schema_commitment).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("expected_state_revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.expected_state_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("target").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut d__.target).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Update_configuration_request_AR_Stage_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_request_AR_Stage_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("action"), unsafe { sdk__::arena::in_text(s__.action)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Schema_commitment_t, (&raw const s__.expected_schema_commitment).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("expected_schema_commitment"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("expected_state_revision"), sdk__::cbor::Value::Uint(s__.expected_state_revision))); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, (&raw const s__.target).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("target"), inc__.take().unwrap())); f__.pc = 6; }
        6 => { f__.pc = 7; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Configuration_value_t, (&raw const s__.value).cast(), f__.depth + 1))); }
        7 => { f__.entries.push((sdk__::cbor::Value::text("value"), inc__.take().unwrap())); f__.pc = 8; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Update_configuration_request_AR_Stage_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_request_AR_Stage_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("action").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.action = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("expected_schema_commitment").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Schema_commitment_t, fv__, (&raw mut d__.expected_schema_commitment).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("expected_state_revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.expected_state_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("target").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut d__.target).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Configuration_value_t, fv__, (&raw mut d__.value).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_error_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Error_t, (&raw const s__.error).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("error"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_error_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("error").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Error_t, fv__, (&raw mut d__.error).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_state_revision_target_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_state_revision_target_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_staged { f__.pc = 2; continue; } f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Value_record_t, (&raw const s__.staged).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("staged"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("state_revision"), sdk__::cbor::Value::Uint(s__.state_revision))); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, (&raw const s__.target).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("target"), inc__.take().unwrap())); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_state_revision_target_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_state_revision_target_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("staged") else { d__.has_staged = false; f__.pc = 1; continue; }; d__.has_staged = true; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Value_record_t, fv__, (&raw mut d__.staged).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("state_revision").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.state_revision = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("target").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut d__.target).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_error_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Error_t, (&raw const s__.error).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("error"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_error_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_error_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("error").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Error_t, fv__, (&raw mut d__.error).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_state_target_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_state_target_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Permission_settings_state_t, (&raw const s__.state).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("state"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, (&raw const s__.target).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("target"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_state_target_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_state_target_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Permission_settings_state_t, fv__, (&raw mut d__.state).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("target").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut d__.target).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Apply_configuration_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_applied_value_revision_state_revision_target_t, (unsafe { &raw const s__.value.arm_Map_applied_value_revision_state_revision_target }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_error_t, (unsafe { &raw const s__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Apply_configuration_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Apply_configuration_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::ApplyConfigurationResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_applied_value_revision_state_revision_target_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_applied_value_revision_state_revision_target }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_error_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Configuration_state_changed_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Configuration_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_module_configuration_Configuration_state_summary_t, (&raw const s__.state).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("state"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, (&raw const s__.target).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("target"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Configuration_state_changed_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Configuration_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Configuration_state_summary_t, fv__, (&raw mut d__.state).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("target").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut d__.target).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Create_module_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Create_module_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Create_module_response_AR_Map_error_t, (unsafe { &raw const s__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Create_module_response_AR_Map_instance_module_t, (unsafe { &raw const s__.value.arm_Map_instance_module }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Create_module_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Create_module_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Create_module_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::CreateModuleResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Create_module_response_AR_Map_error_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Create_module_response_AR_Map_instance_module_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_instance_module }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Execution_selection_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Execution_selection_Implementation_t, (&raw const s__.implementation).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("implementation"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_package { f__.pc = 4; continue; } f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Execution_selection_Package_t, (&raw const s__.package).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("package"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { if !s__.has_signer { f__.pc = 6; continue; } f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Execution_selection_Signer_t, (&raw const s__.signer).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("signer"), inc__.take().unwrap())); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Execution_selection_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Execution_selection_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("implementation").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_selection_Implementation_t, fv__, (&raw mut d__.implementation).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("package") else { d__.has_package = false; f__.pc = 2; continue; }; d__.has_package = true; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_selection_Package_t, fv__, (&raw mut d__.package).cast(), f__.depth + 1))); }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("signer") else { d__.has_signer = false; f__.pc = 3; continue; }; d__.has_signer = true; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_selection_Signer_t, fv__, (&raw mut d__.signer).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Invocation_descriptor_AR1_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Invocation_descriptor_AR1_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Remote_listener_address_t, (&raw const s__.endpoint).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("endpoint"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("provider"), unsafe { sdk__::arena::in_text(s__.provider)? })); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("runtime"), unsafe { sdk__::arena::in_text(s__.runtime)? })); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("ticket"), sdk__::cbor::Value::Bytes(s__.ticket[..32].to_vec()))); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Invocation_descriptor_AR1_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Invocation_descriptor_AR1_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("endpoint").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Remote_listener_address_t, fv__, (&raw mut d__.endpoint).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("provider").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.provider = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("runtime").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.runtime = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("ticket").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.ticket)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Provider_export_record_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Provider_export_record_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("enabled"), sdk__::cbor::Value::Bool(s__.enabled))); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Remote_listener_address_t, (&raw const s__.listener).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("listener"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, (&raw const s__.provider).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("provider"), inc__.take().unwrap())); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Provider_export_record_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Provider_export_record_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("enabled").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.enabled = sdk__::convert::out_bool(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("listener").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Remote_listener_address_t, fv__, (&raw mut d__.listener).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("provider").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut d__.provider).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Recover_module_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Recover_module_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Recover_module_response_AR_Map_error_t, (unsafe { &raw const s__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Recover_module_response_AR_Map_instance_module_state_t, (unsafe { &raw const s__.value.arm_Map_instance_module_state }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Recover_module_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Recover_module_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Recover_module_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::RecoverModuleResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Recover_module_response_AR_Map_error_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Recover_module_response_AR_Map_instance_module_state_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_instance_module_state }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Remote_listener_record_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Remote_listener_address_t, (&raw const s__.address).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("address"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("enabled"), sdk__::cbor::Value::Bool(s__.enabled))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("runtime_control_enabled"), sdk__::cbor::Value::Bool(s__.runtime_control_enabled))); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Remote_listener_record_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("address").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Remote_listener_address_t, fv__, (&raw mut d__.address).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("enabled").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.enabled = sdk__::convert::out_bool(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("runtime_control_enabled").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.runtime_control_enabled = sdk__::convert::out_bool(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Retire_module_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Retire_module_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Retire_module_response_AR_Map_t, (unsafe { &raw const s__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Retire_module_response_AR_Map_error_t, (unsafe { &raw const s__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Retire_module_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Retire_module_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Retire_module_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::RetireModuleResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Retire_module_response_AR_Map_t, f__.v, (unsafe { &raw mut d__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Retire_module_response_AR_Map_error_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Runtime_endpoint_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Runtime_endpoint_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Runtime_address_t, (&raw const s__.address).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("address"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_runtime_instance_id { f__.pc = 3; continue; } f__.entries.push((sdk__::cbor::Value::text("runtime_instance_id"), unsafe { sdk__::arena::in_text(s__.runtime_instance_id)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Runtime_endpoint_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Runtime_endpoint_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("address").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Runtime_address_t, fv__, (&raw mut d__.address).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("runtime_instance_id") else { d__.has_runtime_instance_id = false; f__.pc = 2; continue; }; d__.has_runtime_instance_id = true; d__.runtime_instance_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Start_module_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Start_module_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Start_module_response_AR_Map_error_t, (unsafe { &raw const s__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Start_module_response_AR_Map_module_state_t, (unsafe { &raw const s__.value.arm_Map_module_state }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Start_module_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Start_module_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Start_module_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::StartModuleResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Start_module_response_AR_Map_error_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Start_module_response_AR_Map_module_state_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_module_state }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Stop_module_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Stop_module_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Stop_module_response_AR_Map_error_t, (unsafe { &raw const s__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Stop_module_response_AR_Map_module_state_t, (unsafe { &raw const s__.value.arm_Map_module_state }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Stop_module_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Stop_module_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Stop_module_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::StopModuleResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Stop_module_response_AR_Map_error_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Stop_module_response_AR_Map_module_state_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_module_state }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Update_configuration_request_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_request_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Update_configuration_request_AR_Discard_t, (unsafe { &raw const s__.value.arm_Discard }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Update_configuration_request_AR_Stage_t, (unsafe { &raw const s__.value.arm_Stage }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Update_configuration_request_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Update_configuration_request_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_request_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::UpdateConfigurationRequest as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Update_configuration_request_AR_Discard_t, f__.v, (unsafe { &raw mut d__.value.arm_Discard }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Update_configuration_request_AR_Stage_t, f__.v, (unsafe { &raw mut d__.value.arm_Stage }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Update_configuration_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_error_t, (unsafe { &raw const s__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_state_revision_target_t, (unsafe { &raw const s__.value.arm_Map_state_revision_target }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Update_configuration_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Update_configuration_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Update_configuration_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::UpdateConfigurationResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_error_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_state_revision_target_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_state_revision_target }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Update_permission_settings_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_error_t, (unsafe { &raw const s__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_state_target_t, (unsafe { &raw const s__.value.arm_Map_state_target }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Update_permission_settings_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Update_permission_settings_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::UpdatePermissionSettingsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_error_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_error }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_state_target_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_state_target }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Invocation_descriptor_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Invocation_descriptor_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Invocation_descriptor_AR0_t, (unsafe { &raw const s__.value.arm_0 }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Invocation_descriptor_AR1_t, (unsafe { &raw const s__.value.arm_1 }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_logos_NS_runtime_control_Invocation_descriptor_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Invocation_descriptor_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Invocation_descriptor_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::logos::runtime_control::InvocationDescriptor as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Invocation_descriptor_AR0_t, f__.v, (unsafe { &raw mut d__.value.arm_0 }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Invocation_descriptor_AR1_t, f__.v, (unsafe { &raw mut d__.value.arm_1 }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Remote_provider_target_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Remote_provider_target_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_module { f__.pc = 1; continue; } f__.entries.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(s__.module)? })); f__.pc = 1; }
        1 => { if !s__.has_provider { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("provider"), unsafe { sdk__::arena::in_text(s__.provider)? })); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Runtime_endpoint_t, (&raw const s__.runtime).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("runtime"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Remote_provider_target_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Remote_provider_target_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("module") else { d__.has_module = false; f__.pc = 1; continue; }; d__.has_module = true; d__.module = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("provider") else { d__.has_provider = false; f__.pc = 2; continue; }; d__.has_provider = true; d__.provider = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("runtime").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Runtime_endpoint_t, fv__, (&raw mut d__.runtime).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Module_record_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Module_record_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_execution { f__.pc = 2; continue; } f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Execution_state_t, (&raw const s__.execution).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("execution"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_extends { f__.pc = 4; continue; } let n__ = sdk__::arena::counted(s__.extends, s__.extends_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("extends"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 4; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_schema_commitment_t, s__.extends.cast(), f__.depth + 2))); } }
        3 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.extends_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_schema_commitment_t, unsafe { s__.extends.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("extends"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 4; }
        4 => { if !s__.has_failure { f__.pc = 5; continue; } f__.entries.push((sdk__::cbor::Value::text("failure"), unsafe { sdk__::arena::in_text(s__.failure)? })); f__.pc = 5; }
        5 => { if !s__.has_implements { f__.pc = 7; continue; } let n__ = sdk__::arena::counted(s__.implements, s__.implements_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("implements"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 7; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_schema_commitment_t, s__.implements.cast(), f__.depth + 2))); } }
        6 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.implements_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_schema_commitment_t, unsafe { s__.implements.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("implements"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 7; }
        7 => { if !s__.has_instance { f__.pc = 8; continue; } f__.entries.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(s__.instance)? })); f__.pc = 8; }
        8 => { f__.pc = 9; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Mode_t, (&raw const s__.mode).cast(), f__.depth + 1))); }
        9 => { f__.entries.push((sdk__::cbor::Value::text("mode"), inc__.take().unwrap())); f__.pc = 10; }
        10 => { f__.entries.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(s__.module)? })); f__.pc = 11; }
        11 => { if !s__.has_primary_contract { f__.pc = 13; continue; } f__.pc = 12; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_schema_commitment_t, (&raw const s__.primary_contract).cast(), f__.depth + 1))); }
        12 => { f__.entries.push((sdk__::cbor::Value::text("primary_contract"), inc__.take().unwrap())); f__.pc = 13; }
        13 => { if !s__.has_provider { f__.pc = 15; continue; } f__.pc = 14; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, (&raw const s__.provider).cast(), f__.depth + 1))); }
        14 => { f__.entries.push((sdk__::cbor::Value::text("provider"), inc__.take().unwrap())); f__.pc = 15; }
        15 => { if !s__.has_reason { f__.pc = 16; continue; } f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 16; }
        16 => { if !s__.has_remote { f__.pc = 18; continue; } f__.pc = 17; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Remote_provider_target_t, (&raw const s__.remote).cast(), f__.depth + 1))); }
        17 => { f__.entries.push((sdk__::cbor::Value::text("remote"), inc__.take().unwrap())); f__.pc = 18; }
        18 => { f__.pc = 19; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_State_t, (&raw const s__.state).cast(), f__.depth + 1))); }
        19 => { f__.entries.push((sdk__::cbor::Value::text("state"), inc__.take().unwrap())); f__.pc = 20; }
        20 => { if !s__.has_state_assignment { f__.pc = 21; continue; } f__.entries.push((sdk__::cbor::Value::text("state_assignment"), unsafe { sdk__::arena::in_text(s__.state_assignment)? })); f__.pc = 21; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Module_record_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Module_record_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("execution") else { d__.has_execution = false; f__.pc = 1; continue; }; d__.has_execution = true; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_state_t, fv__, (&raw mut d__.execution).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("extends") else { d__.has_extends = false; f__.pc = 3; continue; }; d__.has_extends = true; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<sdk__::abi::c::logos_schema_commitment_t>(xs__.len())?; d__.extends = buf__.cast_const(); d__.extends_count = xs__.len(); if xs__.is_empty() { f__.pc = 3; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(sdk__::convert::c_out_logos_schema_commitment_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        2 => { let xs__ = f__.v.get("extends").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<sdk__::abi::c::logos_schema_commitment_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(sdk__::convert::c_out_logos_schema_commitment_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 3; }
        3 => { let ::core::option::Option::Some(fv__) = f__.v.get("failure") else { d__.has_failure = false; f__.pc = 4; continue; }; d__.has_failure = true; d__.failure = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let ::core::option::Option::Some(fv__) = f__.v.get("implements") else { d__.has_implements = false; f__.pc = 6; continue; }; d__.has_implements = true; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<sdk__::abi::c::logos_schema_commitment_t>(xs__.len())?; d__.implements = buf__.cast_const(); d__.implements_count = xs__.len(); if xs__.is_empty() { f__.pc = 6; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(sdk__::convert::c_out_logos_schema_commitment_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        5 => { let xs__ = f__.v.get("implements").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<sdk__::abi::c::logos_schema_commitment_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(sdk__::convert::c_out_logos_schema_commitment_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 6; }
        6 => { let ::core::option::Option::Some(fv__) = f__.v.get("instance") else { d__.has_instance = false; f__.pc = 7; continue; }; d__.has_instance = true; d__.instance = sdk__::convert::out_text(a__, fv__)?; f__.pc = 7; }
        7 => { let fv__ = f__.v.get("mode").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 8; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Mode_t, fv__, (&raw mut d__.mode).cast(), f__.depth + 1))); }
        8 => { let fv__ = f__.v.get("module").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.module = sdk__::convert::out_text(a__, fv__)?; f__.pc = 9; }
        9 => { let ::core::option::Option::Some(fv__) = f__.v.get("primary_contract") else { d__.has_primary_contract = false; f__.pc = 10; continue; }; d__.has_primary_contract = true; f__.pc = 10; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(sdk__::convert::c_out_logos_schema_commitment_t, fv__, (&raw mut d__.primary_contract).cast(), f__.depth + 1))); }
        10 => { let ::core::option::Option::Some(fv__) = f__.v.get("provider") else { d__.has_provider = false; f__.pc = 11; continue; }; d__.has_provider = true; f__.pc = 11; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut d__.provider).cast(), f__.depth + 1))); }
        11 => { let ::core::option::Option::Some(fv__) = f__.v.get("reason") else { d__.has_reason = false; f__.pc = 12; continue; }; d__.has_reason = true; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 12; }
        12 => { let ::core::option::Option::Some(fv__) = f__.v.get("remote") else { d__.has_remote = false; f__.pc = 13; continue; }; d__.has_remote = true; f__.pc = 13; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Remote_provider_target_t, fv__, (&raw mut d__.remote).cast(), f__.depth + 1))); }
        13 => { let fv__ = f__.v.get("state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 14; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_State_t, fv__, (&raw mut d__.state).cast(), f__.depth + 1))); }
        14 => { let ::core::option::Option::Some(fv__) = f__.v.get("state_assignment") else { d__.has_state_assignment = false; f__.pc = 15; continue; }; d__.has_state_assignment = true; d__.state_assignment = sdk__::convert::out_text(a__, fv__)?; f__.pc = 15; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Route_continuation_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Route_continuation_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, (&raw const s__.provider).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("provider"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Remote_provider_target_t, (&raw const s__.target).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("target"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Route_continuation_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_continuation_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("provider").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut d__.provider).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("target").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Remote_provider_target_t, fv__, (&raw mut d__.target).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_logos_NS_runtime_control_Route_record_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_logos_NS_runtime_control_Route_record_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_access_t, (&raw const s__.access).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("access"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, (&raw const s__.consumer).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("consumer"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { if !s__.has_decision_id { f__.pc = 5; continue; } f__.entries.push((sdk__::cbor::Value::text("decision_id"), unsafe { sdk__::arena::in_text(s__.decision_id)? })); f__.pc = 5; }
        5 => { if !s__.has_expected_contract { f__.pc = 7; continue; } f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_schema_commitment_t, (&raw const s__.expected_contract).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("expected_contract"), inc__.take().unwrap())); f__.pc = 7; }
        7 => { if !s__.has_expires_at { f__.pc = 8; continue; } f__.entries.push((sdk__::cbor::Value::text("expires_at"), sdk__::cbor::Value::Uint(s__.expires_at))); f__.pc = 8; }
        8 => { if !s__.has_failure { f__.pc = 10; continue; } f__.pc = 9; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        9 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 10; }
        10 => { if !s__.has_instance { f__.pc = 11; continue; } f__.entries.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(s__.instance)? })); f__.pc = 11; }
        11 => { if !s__.has_invocation { f__.pc = 13; continue; } f__.pc = 12; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Invocation_descriptor_t, (&raw const s__.invocation).cast(), f__.depth + 1))); }
        12 => { f__.entries.push((sdk__::cbor::Value::text("invocation"), inc__.take().unwrap())); f__.pc = 13; }
        13 => { f__.entries.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(s__.module)? })); f__.pc = 14; }
        14 => { f__.entries.push((sdk__::cbor::Value::text("route"), unsafe { sdk__::arena::in_text(s__.route)? })); f__.pc = 15; }
        15 => { f__.pc = 16; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_state_t, (&raw const s__.state).cast(), f__.depth + 1))); }
        16 => { f__.entries.push((sdk__::cbor::Value::text("state"), inc__.take().unwrap())); f__.pc = 17; }
        17 => { f__.pc = 18; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, (&raw const s__.target_provider).cast(), f__.depth + 1))); }
        18 => { f__.entries.push((sdk__::cbor::Value::text("target_provider"), inc__.take().unwrap())); f__.pc = 19; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_logos_NS_runtime_control_Route_record_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_logos_NS_runtime_control_Route_record_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("access").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_access_t, fv__, (&raw mut d__.access).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("consumer").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut d__.consumer).cast(), f__.depth + 1))); }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("decision_id") else { d__.has_decision_id = false; f__.pc = 3; continue; }; d__.has_decision_id = true; d__.decision_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let ::core::option::Option::Some(fv__) = f__.v.get("expected_contract") else { d__.has_expected_contract = false; f__.pc = 4; continue; }; d__.has_expected_contract = true; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(sdk__::convert::c_out_logos_schema_commitment_t, fv__, (&raw mut d__.expected_contract).cast(), f__.depth + 1))); }
        4 => { let ::core::option::Option::Some(fv__) = f__.v.get("expires_at") else { d__.has_expires_at = false; f__.pc = 5; continue; }; d__.has_expires_at = true; d__.expires_at = sdk__::convert::out_u64(fv__)?; f__.pc = 5; }
        5 => { let ::core::option::Option::Some(fv__) = f__.v.get("failure") else { d__.has_failure = false; f__.pc = 6; continue; }; d__.has_failure = true; f__.pc = 6; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        6 => { let ::core::option::Option::Some(fv__) = f__.v.get("instance") else { d__.has_instance = false; f__.pc = 7; continue; }; d__.has_instance = true; d__.instance = sdk__::convert::out_text(a__, fv__)?; f__.pc = 7; }
        7 => { let ::core::option::Option::Some(fv__) = f__.v.get("invocation") else { d__.has_invocation = false; f__.pc = 8; continue; }; d__.has_invocation = true; f__.pc = 8; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Invocation_descriptor_t, fv__, (&raw mut d__.invocation).cast(), f__.depth + 1))); }
        8 => { let fv__ = f__.v.get("module").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.module = sdk__::convert::out_text(a__, fv__)?; f__.pc = 9; }
        9 => { let fv__ = f__.v.get("route").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.route = sdk__::convert::out_text(a__, fv__)?; f__.pc = 10; }
        10 => { let fv__ = f__.v.get("state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 11; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_state_t, fv__, (&raw mut d__.state).cast(), f__.depth + 1))); }
        11 => { let fv__ = f__.v.get("target_provider").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 12; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut d__.target_provider).cast(), f__.depth + 1))); }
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
            "apply_configuration" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ApplyConfigurationRequest>(params, false)?;
                let resp__ = instance.apply_configuration(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ApplyConfigurationResponse>(&resp__, false)
            }
            "close_route" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::CloseRouteRequest>(params, false)?;
                let resp__ = instance.close_route(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::CloseRouteResponse>(&resp__, false)
            }
            "create_module" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::CreateModuleRequest>(params, false)?;
                let resp__ = instance.create_module(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::CreateModuleResponse>(&resp__, false)
            }
            "describe_provider" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::DescribeProviderRequest>(params, false)?;
                let resp__ = instance.describe_provider(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::DescribeProviderResponse>(&resp__, false)
            }
            "establish_route" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::EstablishRouteRequest>(params, false)?;
                let resp__ = instance.establish_route(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::EstablishRouteResponse>(&resp__, false)
            }
            "get_configuration" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetConfigurationRequest>(params, false)?;
                let resp__ = instance.get_configuration(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetConfigurationResponse>(&resp__, false)
            }
            "get_configuration_schema" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetConfigurationSchemaRequest>(params, false)?;
                let resp__ = instance.get_configuration_schema(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetConfigurationSchemaResponse>(&resp__, false)
            }
            "get_configuration_summary" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetConfigurationSummaryRequest>(params, false)?;
                let resp__ = instance.get_configuration_summary(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetConfigurationSummaryResponse>(&resp__, false)
            }
            "get_execution_permissions" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetExecutionPermissionsRequest>(params, false)?;
                let resp__ = instance.get_execution_permissions(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetExecutionPermissionsResponse>(&resp__, false)
            }
            "get_execution_summary" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetExecutionSummaryRequest>(params, false)?;
                let resp__ = instance.get_execution_summary(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetExecutionSummaryResponse>(&resp__, false)
            }
            "get_permission_settings" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetPermissionSettingsRequest>(params, false)?;
                let resp__ = instance.get_permission_settings(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetPermissionSettingsResponse>(&resp__, false)
            }
            "get_readiness" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetReadinessRequest>(params, false)?;
                let resp__ = instance.get_readiness(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetReadinessResponse>(&resp__, false)
            }
            "get_self" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetSelfRequest>(params, false)?;
                let resp__ = instance.get_self(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetSelfResponse>(&resp__, false)
            }
            "list_modules" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ListModulesRequest>(params, false)?;
                let resp__ = instance.list_modules(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ListModulesResponse>(&resp__, false)
            }
            "list_provider_exports" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ListProviderExportsRequest>(params, false)?;
                let resp__ = instance.list_provider_exports(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ListProviderExportsResponse>(&resp__, false)
            }
            "list_remote_listeners" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ListRemoteListenersRequest>(params, false)?;
                let resp__ = instance.list_remote_listeners(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ListRemoteListenersResponse>(&resp__, false)
            }
            "list_routes" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ListRoutesRequest>(params, false)?;
                let resp__ = instance.list_routes(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ListRoutesResponse>(&resp__, false)
            }
            "recover_module" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::RecoverModuleRequest>(params, false)?;
                let resp__ = instance.recover_module(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::RecoverModuleResponse>(&resp__, false)
            }
            "renew_route" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::RenewRouteRequest>(params, false)?;
                let resp__ = instance.renew_route(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::RenewRouteResponse>(&resp__, false)
            }
            "report_failure" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ReportFailureRequest>(params, false)?;
                let resp__ = instance.report_failure(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ReportFailureResponse>(&resp__, false)
            }
            "retire_module" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::RetireModuleRequest>(params, false)?;
                let resp__ = instance.retire_module(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::RetireModuleResponse>(&resp__, false)
            }
            "set_provider_export" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::SetProviderExportRequest>(params, false)?;
                let resp__ = instance.set_provider_export(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::SetProviderExportResponse>(&resp__, false)
            }
            "set_remote_listener" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::SetRemoteListenerRequest>(params, false)?;
                let resp__ = instance.set_remote_listener(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::SetRemoteListenerResponse>(&resp__, false)
            }
            "shutdown_runtime" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ShutdownRuntimeRequest>(params, false)?;
                let resp__ = instance.shutdown_runtime(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ShutdownRuntimeResponse>(&resp__, false)
            }
            "start_module" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::StartModuleRequest>(params, false)?;
                let resp__ = instance.start_module(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::StartModuleResponse>(&resp__, false)
            }
            "stop_module" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::StopModuleRequest>(params, false)?;
                let resp__ = instance.stop_module(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::StopModuleResponse>(&resp__, false)
            }
            "update_configuration" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::UpdateConfigurationRequest>(params, false)?;
                let resp__ = instance.update_configuration(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::UpdateConfigurationResponse>(&resp__, false)
            }
            "update_permission_settings" => {
                let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::UpdatePermissionSettingsRequest>(params, false)?;
                let resp__ = instance.update_permission_settings(req__)?;
                sdk__::provider::encode_checked_response::<t__::logos::runtime_control::UpdatePermissionSettingsResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_2__: *mut t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_state_revision"), sdk__::cbor::Value::Uint(val__)));
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[1].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ApplyConfigurationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.apply_configuration(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ApplyConfigurationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Apply_configuration_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            1 => {
                let out_3__: *mut t__::C::logos_logos_NS_runtime_Route_id_t = unsafe { *params[3].cast::<*mut t__::C::logos_logos_NS_runtime_Route_id_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_4__: *mut t__::C::logos_logos_NS_runtime_control_Route_state_t = unsafe { *params[4].cast::<*mut t__::C::logos_logos_NS_runtime_control_Route_state_t>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Reason_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Reason_t>() }; entries__.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let val__: t__::C::logos_logos_NS_runtime_Route_id_t = unsafe { *params[2].cast::<t__::C::logos_logos_NS_runtime_Route_id_t>() }; entries__.push((sdk__::cbor::Value::text("route"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::CloseRouteRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.close_route(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::CloseRouteResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_logos_NS_runtime_Route_id_t = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: t__::C::logos_logos_NS_runtime_control_Route_state_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("route").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_state_t, fv__, (&raw mut loc_4__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; } unsafe { *out_4__ = loc_4__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            2 => {
                let out_2__: *mut t__::C::logos_logos_NS_runtime_control_Create_module_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_control_Create_module_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[0].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? }));
                    let val__: t__::C::logos_tstr_size_1_128_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_1_128_t>() }; entries__.push((sdk__::cbor::Value::text("request_key"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::CreateModuleRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.create_module(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::CreateModuleResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_logos_NS_runtime_control_Create_module_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Create_module_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            3 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_Module_provider_address_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_2__: *mut t__::C::logos_bstr_size_1_8388608_t = unsafe { *params[2].cast::<*mut t__::C::logos_bstr_size_1_8388608_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_3__: *mut usize = unsafe { *params[3].cast::<*mut usize>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::DescribeProviderRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.describe_provider(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::DescribeProviderResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: t__::C::logos_bstr_size_1_8388608_t = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("provider").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("surface").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; loc_2__ = p__; loc_3__ = n__;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; } unsafe { *out_2__ = loc_2__; } unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            4 => {
                let out_6__: *mut *mut t__::C::logos_logos_NS_runtime_control_Route_continuation_t = unsafe { *params[6].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Route_continuation_t>() };
                if out_6__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_7__: *mut usize = unsafe { *params[7].cast::<*mut usize>() };
                if out_7__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_8__: *mut bool = unsafe { *params[8].cast::<*mut bool>() };
                if out_8__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_9__: *mut *mut t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { *params[9].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Route_record_t>() };
                if out_9__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_10__: *mut usize = unsafe { *params[10].cast::<*mut usize>() };
                if out_10__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_control_Route_access_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_control_Route_access_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_access_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("access"), v__));
                    let ptr__: *const t__::C::logos_logos_NS_runtime_control_Provider_requirement_cardinality_t = unsafe { *params[1].cast::<*const t__::C::logos_logos_NS_runtime_control_Provider_requirement_cardinality_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Provider_requirement_cardinality_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("cardinality"), v__));
                    let ptr__: *const sdk__::abi::c::logos_schema_commitment_t = unsafe { *params[2].cast::<*const sdk__::abi::c::logos_schema_commitment_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_schema_commitment_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("contract"), v__));
                    let pres__ = unsafe { *params[3].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[4].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    let val__: t__::C::logos_tstr_size_1_128_t = unsafe { *params[5].cast::<t__::C::logos_tstr_size_1_128_t>() }; entries__.push((sdk__::cbor::Value::text("request_key"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::EstablishRouteRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.establish_route(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::EstablishRouteResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_6__: *mut t__::C::logos_logos_NS_runtime_control_Route_continuation_t = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_8__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_9__: *mut t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { ::core::mem::zeroed() };
                let mut loc_10__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("continuations").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Route_continuation_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_continuation_t, x__, buf__.add(i__).cast(), 2))? }; } loc_6__ = buf__; loc_7__ = xs__.len();
                    }
                    { let fv__ = resp_val__.get("partial").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_8__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("routes").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Route_record_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_record_t, x__, buf__.add(i__).cast(), 2))? }; } loc_9__ = buf__; loc_10__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_6__ = loc_6__; } unsafe { *out_7__ = loc_7__; } unsafe { *out_8__ = loc_8__; } unsafe { *out_9__ = loc_9__; } unsafe { *out_10__ = loc_10__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            5 => {
                let out_1__: *mut t__::C::logos_logos_NS_module_configuration_Configuration_state_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_module_configuration_Configuration_state_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_2__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetConfigurationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_configuration(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetConfigurationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_module_configuration_Configuration_state_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Configuration_state_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("target").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_2__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; } unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            6 => {
                let out_1__: *mut t__::C::logos_logos_NS_module_configuration_Schema_binding_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_module_configuration_Schema_binding_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_2__: *mut u64 = unsafe { *params[2].cast::<*mut u64>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_3__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[3].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetConfigurationSchemaRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_configuration_schema(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetConfigurationSchemaResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_module_configuration_Schema_binding_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("schema").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Schema_binding_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("state_revision").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_2__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("target").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_3__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; } unsafe { *out_2__ = loc_2__; } unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            7 => {
                let out_1__: *mut t__::C::logos_logos_NS_module_configuration_Configuration_state_summary_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_module_configuration_Configuration_state_summary_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_2__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetConfigurationSummaryRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_configuration_summary(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetConfigurationSummaryResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_module_configuration_Configuration_state_summary_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Configuration_state_summary_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("target").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_2__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; } unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            8 => {
                let out_0__: *mut t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetExecutionPermissionsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_execution_permissions(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetExecutionPermissionsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Get_execution_permissions_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            9 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_control_Execution_state_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_control_Execution_state_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_2__: *mut bool = unsafe { *params[2].cast::<*mut bool>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_3__: *mut t__::C::logos_logos_NS_runtime_control_Failure_code_t = unsafe { *params[3].cast::<*mut t__::C::logos_logos_NS_runtime_control_Failure_code_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_4__: *mut t__::C::logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t = unsafe { *params[4].cast::<*mut t__::C::logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_5__: *mut bool = unsafe { *params[5].cast::<*mut bool>() };
                if out_5__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_6__: *mut t__::C::logos_logos_NS_runtime_control_Execution_selection_t = unsafe { *params[6].cast::<*mut t__::C::logos_logos_NS_runtime_control_Execution_selection_t>() };
                if out_6__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_7__: *mut t__::C::logos_logos_NS_runtime_control_State_t = unsafe { *params[7].cast::<*mut t__::C::logos_logos_NS_runtime_control_State_t>() };
                if out_7__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_8__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[8].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_8__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetExecutionSummaryRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_execution_summary(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetExecutionSummaryResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_control_Execution_state_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: t__::C::logos_logos_NS_runtime_control_Failure_code_t = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: t__::C::logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: t__::C::logos_logos_NS_runtime_control_Execution_selection_t = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: t__::C::logos_logos_NS_runtime_control_State_t = unsafe { ::core::mem::zeroed() };
                let mut loc_8__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("execution").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_state_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("failure") { loc_2__ = true;
                        loc_3__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("realization").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t, fv__, (&raw mut loc_4__).cast(), 1))? };
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("selection") { loc_5__ = true;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_selection_t, fv__, (&raw mut loc_6__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_State_t, fv__, (&raw mut loc_7__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("target").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_8__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; } unsafe { *out_2__ = loc_2__; } unsafe { *out_3__ = loc_3__; } unsafe { *out_4__ = loc_4__; } unsafe { *out_5__ = loc_5__; } unsafe { *out_6__ = loc_6__; } unsafe { *out_7__ = loc_7__; } unsafe { *out_8__ = loc_8__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            10 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_control_Permission_settings_state_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_control_Permission_settings_state_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_2__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetPermissionSettingsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_permission_settings(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetPermissionSettingsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_control_Permission_settings_state_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Permission_settings_state_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("target").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_2__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; } unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            11 => {
                let out_5__: *mut bool = unsafe { *params[5].cast::<*mut bool>() };
                if out_5__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_6__: *mut t__::C::logos_logos_NS_runtime_control_Execution_state_t = unsafe { *params[6].cast::<*mut t__::C::logos_logos_NS_runtime_control_Execution_state_t>() };
                if out_6__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_7__: *mut bool = unsafe { *params[7].cast::<*mut bool>() };
                if out_7__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_8__: *mut t__::C::logos_logos_NS_runtime_control_Failure_code_t = unsafe { *params[8].cast::<*mut t__::C::logos_logos_NS_runtime_control_Failure_code_t>() };
                if out_8__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_9__: *mut bool = unsafe { *params[9].cast::<*mut bool>() };
                if out_9__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_10__: *mut t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[10].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_id_t>() };
                if out_10__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_11__: *mut t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[11].cast::<*mut t__::C::logos_logos_NS_runtime_Module_name_t>() };
                if out_11__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_12__: *mut bool = unsafe { *params[12].cast::<*mut bool>() };
                if out_12__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_13__: *mut t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[13].cast::<*mut t__::C::logos_logos_NS_runtime_Module_provider_address_t>() };
                if out_13__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_14__: *mut bool = unsafe { *params[14].cast::<*mut bool>() };
                if out_14__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_15__: *mut t__::C::logos_logos_NS_runtime_control_Reason_t = unsafe { *params[15].cast::<*mut t__::C::logos_logos_NS_runtime_control_Reason_t>() };
                if out_15__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_16__: *mut t__::C::logos_logos_NS_runtime_control_State_t = unsafe { *params[16].cast::<*mut t__::C::logos_logos_NS_runtime_control_State_t>() };
                if out_16__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_Module_instance_id_t>() }; entries__.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[2].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? }));
                    let pres__ = unsafe { *params[3].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[4].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetReadinessRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_readiness(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetReadinessResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_5__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: t__::C::logos_logos_NS_runtime_control_Execution_state_t = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_8__: t__::C::logos_logos_NS_runtime_control_Failure_code_t = unsafe { ::core::mem::zeroed() };
                let mut loc_9__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_10__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { ::core::mem::zeroed() };
                let mut loc_11__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { ::core::mem::zeroed() };
                let mut loc_12__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_13__: t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { ::core::mem::zeroed() };
                let mut loc_14__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_15__: t__::C::logos_logos_NS_runtime_control_Reason_t = unsafe { ::core::mem::zeroed() };
                let mut loc_16__: t__::C::logos_logos_NS_runtime_control_State_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("execution") { loc_5__ = true;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_state_t, fv__, (&raw mut loc_6__).cast(), 1))? };
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("failure") { loc_7__ = true;
                        loc_8__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("instance") { loc_9__ = true;
                        loc_10__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("module").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_11__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("provider") { loc_12__ = true;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut loc_13__).cast(), 1))? };
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("reason") { loc_14__ = true;
                        loc_15__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_State_t, fv__, (&raw mut loc_16__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_5__ = loc_5__; } unsafe { *out_6__ = loc_6__; } unsafe { *out_7__ = loc_7__; } unsafe { *out_8__ = loc_8__; } unsafe { *out_9__ = loc_9__; } unsafe { *out_10__ = loc_10__; } unsafe { *out_11__ = loc_11__; } unsafe { *out_12__ = loc_12__; } unsafe { *out_13__ = loc_13__; } unsafe { *out_14__ = loc_14__; } unsafe { *out_15__ = loc_15__; } unsafe { *out_16__ = loc_16__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            12 => {
                let out_0__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetSelfRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_self(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetSelfResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("consumer").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_0__).cast(), 1))? };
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
            13 => {
                let out_8__: *mut *mut t__::C::logos_logos_NS_runtime_control_Module_record_t = unsafe { *params[8].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Module_record_t>() };
                if out_8__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_9__: *mut usize = unsafe { *params[9].cast::<*mut usize>() };
                if out_9__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_10__: *mut bool = unsafe { *params[10].cast::<*mut bool>() };
                if out_10__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_11__: *mut t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[11].cast::<*mut t__::C::logos_logos_NS_runtime_control_Cursor_t>() };
                if out_11__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Cursor_t>() }; entries__.push((sdk__::cbor::Value::text("cursor"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[3].cast::<t__::C::logos_logos_NS_runtime_Module_instance_id_t>() }; entries__.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[4].cast::<bool>() }; if pres__ { let val__: u16 = unsafe { *params[5].cast::<u16>() }; entries__.push((sdk__::cbor::Value::text("limit"), sdk__::cbor::Value::Uint(u64::from(val__)))); }
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[7].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? })); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ListModulesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.list_modules(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ListModulesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_8__: *mut t__::C::logos_logos_NS_runtime_control_Module_record_t = unsafe { ::core::mem::zeroed() };
                let mut loc_9__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_10__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_11__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("modules").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Module_record_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Module_record_t, x__, buf__.add(i__).cast(), 2))? }; } loc_8__ = buf__; loc_9__ = xs__.len();
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("next_cursor") { loc_10__ = true;
                        loc_11__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_8__ = loc_8__; } unsafe { *out_9__ = loc_9__; } unsafe { *out_10__ = loc_10__; } unsafe { *out_11__ = loc_11__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            14 => {
                let out_8__: *mut *mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t = unsafe { *params[8].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t>() };
                if out_8__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_9__: *mut usize = unsafe { *params[9].cast::<*mut usize>() };
                if out_9__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_10__: *mut bool = unsafe { *params[10].cast::<*mut bool>() };
                if out_10__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_11__: *mut t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[11].cast::<*mut t__::C::logos_logos_NS_runtime_control_Cursor_t>() };
                if out_11__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Cursor_t>() }; entries__.push((sdk__::cbor::Value::text("cursor"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: u16 = unsafe { *params[3].cast::<u16>() }; entries__.push((sdk__::cbor::Value::text("limit"), sdk__::cbor::Value::Uint(u64::from(val__)))); }
                    let pres__ = unsafe { *params[4].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_control_Remote_listener_address_t = unsafe { *params[5].cast::<*const t__::C::logos_logos_NS_runtime_control_Remote_listener_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Remote_listener_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("listener"), v__)); }
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[7].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ListProviderExportsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.list_provider_exports(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ListProviderExportsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_8__: *mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t = unsafe { ::core::mem::zeroed() };
                let mut loc_9__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_10__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_11__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("exports").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Provider_export_record_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Provider_export_record_t, x__, buf__.add(i__).cast(), 2))? }; } loc_8__ = buf__; loc_9__ = xs__.len();
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("next_cursor") { loc_10__ = true;
                        loc_11__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_8__ = loc_8__; } unsafe { *out_9__ = loc_9__; } unsafe { *out_10__ = loc_10__; } unsafe { *out_11__ = loc_11__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            15 => {
                let out_4__: *mut *mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t = unsafe { *params[4].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_5__: *mut usize = unsafe { *params[5].cast::<*mut usize>() };
                if out_5__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_6__: *mut bool = unsafe { *params[6].cast::<*mut bool>() };
                if out_6__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_7__: *mut t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[7].cast::<*mut t__::C::logos_logos_NS_runtime_control_Cursor_t>() };
                if out_7__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Cursor_t>() }; entries__.push((sdk__::cbor::Value::text("cursor"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: u16 = unsafe { *params[3].cast::<u16>() }; entries__.push((sdk__::cbor::Value::text("limit"), sdk__::cbor::Value::Uint(u64::from(val__)))); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ListRemoteListenersRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.list_remote_listeners(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ListRemoteListenersResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: *mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("listeners").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Remote_listener_record_t, x__, buf__.add(i__).cast(), 2))? }; } loc_4__ = buf__; loc_5__ = xs__.len();
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("next_cursor") { loc_6__ = true;
                        loc_7__ = sdk__::convert::out_text(a__, fv__)?;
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
            16 => {
                let out_8__: *mut bool = unsafe { *params[8].cast::<*mut bool>() };
                if out_8__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_9__: *mut t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[9].cast::<*mut t__::C::logos_logos_NS_runtime_control_Cursor_t>() };
                if out_9__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_10__: *mut *mut t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { *params[10].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Route_record_t>() };
                if out_10__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_11__: *mut usize = unsafe { *params[11].cast::<*mut usize>() };
                if out_11__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Cursor_t>() }; entries__.push((sdk__::cbor::Value::text("cursor"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: u16 = unsafe { *params[3].cast::<u16>() }; entries__.push((sdk__::cbor::Value::text("limit"), sdk__::cbor::Value::Uint(u64::from(val__)))); }
                    let pres__ = unsafe { *params[4].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[5].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[7].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ListRoutesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.list_routes(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ListRoutesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_8__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_9__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { ::core::mem::zeroed() };
                let mut loc_10__: *mut t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { ::core::mem::zeroed() };
                let mut loc_11__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("next_cursor") { loc_8__ = true;
                        loc_9__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("routes").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Route_record_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_record_t, x__, buf__.add(i__).cast(), 2))? }; } loc_10__ = buf__; loc_11__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_8__ = loc_8__; } unsafe { *out_9__ = loc_9__; } unsafe { *out_10__ = loc_10__; } unsafe { *out_11__ = loc_11__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            17 => {
                let out_3__: *mut t__::C::logos_logos_NS_runtime_control_Recover_module_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_logos_NS_runtime_control_Recover_module_response_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_execution_revision"), sdk__::cbor::Value::Uint(val__)));
                    let val__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_Module_instance_id_t>() }; entries__.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(val__)? }));
                    let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[2].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::RecoverModuleRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.recover_module(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::RecoverModuleResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_logos_NS_runtime_control_Recover_module_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Recover_module_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            18 => {
                let out_2__: *mut t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_control_Route_record_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: t__::C::logos_tstr_size_1_128_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_128_t>() }; entries__.push((sdk__::cbor::Value::text("request_key"), unsafe { sdk__::arena::in_text(val__)? }));
                    let val__: t__::C::logos_logos_NS_runtime_Route_id_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_Route_id_t>() }; entries__.push((sdk__::cbor::Value::text("route"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::RenewRouteRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.renew_route(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::RenewRouteResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("route").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_record_t, fv__, (&raw mut loc_2__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            19 => {
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Reason_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Reason_t>() }; entries__.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(val__)? })); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ReportFailureRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.report_failure(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ReportFailureResponse>(&resp__, false) {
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
            20 => {
                let out_2__: *mut t__::C::logos_logos_NS_runtime_control_Retire_module_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_control_Retire_module_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_execution_revision"), sdk__::cbor::Value::Uint(val__)));
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[1].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::RetireModuleRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.retire_module(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::RetireModuleResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_logos_NS_runtime_control_Retire_module_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Retire_module_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            21 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_control_Provider_export_record_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_control_Provider_export_record_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Provider_export_record_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("export"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::SetProviderExportRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.set_provider_export(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::SetProviderExportResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_control_Provider_export_record_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("export").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Provider_export_record_t, fv__, (&raw mut loc_1__).cast(), 1))? };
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
            22 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Remote_listener_record_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("listener"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::SetRemoteListenerRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.set_remote_listener(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::SetRemoteListenerResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("listener").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Remote_listener_record_t, fv__, (&raw mut loc_1__).cast(), 1))? };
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
            23 => {
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ShutdownRuntimeRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.shutdown_runtime(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ShutdownRuntimeResponse>(&resp__, false) {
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
            24 => {
                let out_7__: *mut t__::C::logos_logos_NS_runtime_control_Start_module_response_t = unsafe { *params[7].cast::<*mut t__::C::logos_logos_NS_runtime_control_Start_module_response_t>() };
                if out_7__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[1].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_execution_revision"), sdk__::cbor::Value::Uint(val__))); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[3].cast::<t__::C::logos_logos_NS_runtime_Module_instance_id_t>() }; entries__.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[4].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? }));
                    let pres__ = unsafe { *params[5].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[6].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::StartModuleRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.start_module(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::StartModuleResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_7__: t__::C::logos_logos_NS_runtime_control_Start_module_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Start_module_response_t, &resp_val__, (&raw mut loc_7__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_7__ = loc_7__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            25 => {
                let out_7__: *mut t__::C::logos_logos_NS_runtime_control_Stop_module_response_t = unsafe { *params[7].cast::<*mut t__::C::logos_logos_NS_runtime_control_Stop_module_response_t>() };
                if out_7__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[1].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_execution_revision"), sdk__::cbor::Value::Uint(val__))); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[3].cast::<t__::C::logos_logos_NS_runtime_Module_instance_id_t>() }; entries__.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[4].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? }));
                    let pres__ = unsafe { *params[5].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[6].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::StopModuleRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.stop_module(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::StopModuleResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_7__: t__::C::logos_logos_NS_runtime_control_Stop_module_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Stop_module_response_t, &resp_val__, (&raw mut loc_7__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_7__ = loc_7__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            26 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_control_Update_configuration_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_control_Update_configuration_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let ptr__: *const t__::C::logos_logos_NS_runtime_control_Update_configuration_request_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_control_Update_configuration_request_t>() };
                    let ptr__ = sdk__::arena::present(ptr__)?;
                    unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Update_configuration_request_t, ptr__.cast(), 0)) }
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::UpdateConfigurationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.update_configuration(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::UpdateConfigurationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_control_Update_configuration_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Update_configuration_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            27 => {
                let out_4__: *mut t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_t = unsafe { *params[4].cast::<*mut t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_t>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_revision"), sdk__::cbor::Value::Uint(val__)));
                    let lp__: *const t__::C::logos_logos_NS_runtime_control_Permission_setting_t = unsafe { *params[1].cast::<*const t__::C::logos_logos_NS_runtime_control_Permission_setting_t>() }; let lc__: usize = unsafe { *params[2].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Permission_setting_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.push((sdk__::cbor::Value::text("permissions"), sdk__::cbor::Value::Array(xs__)));
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[3].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::UpdatePermissionSettingsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.update_permission_settings(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::UpdatePermissionSettingsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Update_permission_settings_response_t, &resp_val__, (&raw mut loc_4__).cast(), 0)) }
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
                "apply_configuration" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ApplyConfigurationRequest>(&params, false)?;
                    let resp__ = M::apply_configuration(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ApplyConfigurationResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "close_route" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::CloseRouteRequest>(&params, false)?;
                    let resp__ = M::close_route(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::CloseRouteResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "create_module" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::CreateModuleRequest>(&params, false)?;
                    let resp__ = M::create_module(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::CreateModuleResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "describe_provider" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::DescribeProviderRequest>(&params, false)?;
                    let resp__ = M::describe_provider(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::DescribeProviderResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "establish_route" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::EstablishRouteRequest>(&params, false)?;
                    let resp__ = M::establish_route(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::EstablishRouteResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_configuration" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetConfigurationRequest>(&params, false)?;
                    let resp__ = M::get_configuration(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetConfigurationResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_configuration_schema" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetConfigurationSchemaRequest>(&params, false)?;
                    let resp__ = M::get_configuration_schema(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetConfigurationSchemaResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_configuration_summary" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetConfigurationSummaryRequest>(&params, false)?;
                    let resp__ = M::get_configuration_summary(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetConfigurationSummaryResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_execution_permissions" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetExecutionPermissionsRequest>(&params, false)?;
                    let resp__ = M::get_execution_permissions(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetExecutionPermissionsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_execution_summary" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetExecutionSummaryRequest>(&params, false)?;
                    let resp__ = M::get_execution_summary(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetExecutionSummaryResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_permission_settings" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetPermissionSettingsRequest>(&params, false)?;
                    let resp__ = M::get_permission_settings(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetPermissionSettingsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_readiness" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetReadinessRequest>(&params, false)?;
                    let resp__ = M::get_readiness(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetReadinessResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_self" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::GetSelfRequest>(&params, false)?;
                    let resp__ = M::get_self(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::GetSelfResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "list_modules" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ListModulesRequest>(&params, false)?;
                    let resp__ = M::list_modules(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ListModulesResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "list_provider_exports" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ListProviderExportsRequest>(&params, false)?;
                    let resp__ = M::list_provider_exports(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ListProviderExportsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "list_remote_listeners" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ListRemoteListenersRequest>(&params, false)?;
                    let resp__ = M::list_remote_listeners(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ListRemoteListenersResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "list_routes" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ListRoutesRequest>(&params, false)?;
                    let resp__ = M::list_routes(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ListRoutesResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "recover_module" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::RecoverModuleRequest>(&params, false)?;
                    let resp__ = M::recover_module(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::RecoverModuleResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "renew_route" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::RenewRouteRequest>(&params, false)?;
                    let resp__ = M::renew_route(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::RenewRouteResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "report_failure" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ReportFailureRequest>(&params, false)?;
                    let resp__ = M::report_failure(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ReportFailureResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "retire_module" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::RetireModuleRequest>(&params, false)?;
                    let resp__ = M::retire_module(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::RetireModuleResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "set_provider_export" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::SetProviderExportRequest>(&params, false)?;
                    let resp__ = M::set_provider_export(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::SetProviderExportResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "set_remote_listener" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::SetRemoteListenerRequest>(&params, false)?;
                    let resp__ = M::set_remote_listener(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::SetRemoteListenerResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "shutdown_runtime" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::ShutdownRuntimeRequest>(&params, false)?;
                    let resp__ = M::shutdown_runtime(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::ShutdownRuntimeResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "start_module" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::StartModuleRequest>(&params, false)?;
                    let resp__ = M::start_module(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::StartModuleResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "stop_module" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::StopModuleRequest>(&params, false)?;
                    let resp__ = M::stop_module(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::StopModuleResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "update_configuration" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::UpdateConfigurationRequest>(&params, false)?;
                    let resp__ = M::update_configuration(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::UpdateConfigurationResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "update_permission_settings" => {
                    let req__ = sdk__::provider::decode_request::<t__::logos::runtime_control::UpdatePermissionSettingsRequest>(&params, false)?;
                    let resp__ = M::update_permission_settings(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::logos::runtime_control::UpdatePermissionSettingsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_2__: *mut t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_state_revision"), sdk__::cbor::Value::Uint(val__)));
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[1].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ApplyConfigurationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::apply_configuration(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ApplyConfigurationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Apply_configuration_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Apply_configuration_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            1 => {
                let out_3__: *mut t__::C::logos_logos_NS_runtime_Route_id_t = unsafe { *params[3].cast::<*mut t__::C::logos_logos_NS_runtime_Route_id_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_4__: *mut t__::C::logos_logos_NS_runtime_control_Route_state_t = unsafe { *params[4].cast::<*mut t__::C::logos_logos_NS_runtime_control_Route_state_t>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Reason_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Reason_t>() }; entries__.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let val__: t__::C::logos_logos_NS_runtime_Route_id_t = unsafe { *params[2].cast::<t__::C::logos_logos_NS_runtime_Route_id_t>() }; entries__.push((sdk__::cbor::Value::text("route"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::CloseRouteRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let out_4_addr__ = out_4__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::close_route(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::CloseRouteResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_logos_NS_runtime_Route_id_t = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: t__::C::logos_logos_NS_runtime_control_Route_state_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("route").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_state_t, fv__, (&raw mut loc_4__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut t__::C::logos_logos_NS_runtime_Route_id_t) = loc_3__; } unsafe { *(out_4_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Route_state_t) = loc_4__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            2 => {
                let out_2__: *mut t__::C::logos_logos_NS_runtime_control_Create_module_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_control_Create_module_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[0].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? }));
                    let val__: t__::C::logos_tstr_size_1_128_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_1_128_t>() }; entries__.push((sdk__::cbor::Value::text("request_key"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::CreateModuleRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::create_module(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::CreateModuleResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_logos_NS_runtime_control_Create_module_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Create_module_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Create_module_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            3 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_Module_provider_address_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_2__: *mut t__::C::logos_bstr_size_1_8388608_t = unsafe { *params[2].cast::<*mut t__::C::logos_bstr_size_1_8388608_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_3__: *mut usize = unsafe { *params[3].cast::<*mut usize>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::DescribeProviderRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let out_2_addr__ = out_2__ as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::describe_provider(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::DescribeProviderResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: t__::C::logos_bstr_size_1_8388608_t = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("provider").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("surface").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; loc_2__ = p__; loc_3__ = n__;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_logos_NS_runtime_Module_provider_address_t) = loc_1__; } unsafe { *(out_2_addr__ as *mut t__::C::logos_bstr_size_1_8388608_t) = loc_2__; } unsafe { *(out_3_addr__ as *mut usize) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            4 => {
                let out_6__: *mut *mut t__::C::logos_logos_NS_runtime_control_Route_continuation_t = unsafe { *params[6].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Route_continuation_t>() };
                if out_6__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_7__: *mut usize = unsafe { *params[7].cast::<*mut usize>() };
                if out_7__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_8__: *mut bool = unsafe { *params[8].cast::<*mut bool>() };
                if out_8__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_9__: *mut *mut t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { *params[9].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Route_record_t>() };
                if out_9__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_10__: *mut usize = unsafe { *params[10].cast::<*mut usize>() };
                if out_10__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_control_Route_access_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_control_Route_access_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Route_access_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("access"), v__));
                    let ptr__: *const t__::C::logos_logos_NS_runtime_control_Provider_requirement_cardinality_t = unsafe { *params[1].cast::<*const t__::C::logos_logos_NS_runtime_control_Provider_requirement_cardinality_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Provider_requirement_cardinality_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("cardinality"), v__));
                    let ptr__: *const sdk__::abi::c::logos_schema_commitment_t = unsafe { *params[2].cast::<*const sdk__::abi::c::logos_schema_commitment_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(sdk__::convert::c_in_logos_schema_commitment_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("contract"), v__));
                    let pres__ = unsafe { *params[3].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[4].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    let val__: t__::C::logos_tstr_size_1_128_t = unsafe { *params[5].cast::<t__::C::logos_tstr_size_1_128_t>() }; entries__.push((sdk__::cbor::Value::text("request_key"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::EstablishRouteRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_6_addr__ = out_6__ as usize;
                let out_7_addr__ = out_7__ as usize;
                let out_8_addr__ = out_8__ as usize;
                let out_9_addr__ = out_9__ as usize;
                let out_10_addr__ = out_10__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::establish_route(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::EstablishRouteResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_6__: *mut t__::C::logos_logos_NS_runtime_control_Route_continuation_t = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_8__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_9__: *mut t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { ::core::mem::zeroed() };
                let mut loc_10__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("continuations").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Route_continuation_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_continuation_t, x__, buf__.add(i__).cast(), 2))? }; } loc_6__ = buf__; loc_7__ = xs__.len();
                    }
                    { let fv__ = resp_val__.get("partial").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_8__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("routes").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Route_record_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_record_t, x__, buf__.add(i__).cast(), 2))? }; } loc_9__ = buf__; loc_10__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_6_addr__ as *mut *mut t__::C::logos_logos_NS_runtime_control_Route_continuation_t) = loc_6__; } unsafe { *(out_7_addr__ as *mut usize) = loc_7__; } unsafe { *(out_8_addr__ as *mut bool) = loc_8__; } unsafe { *(out_9_addr__ as *mut *mut t__::C::logos_logos_NS_runtime_control_Route_record_t) = loc_9__; } unsafe { *(out_10_addr__ as *mut usize) = loc_10__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            5 => {
                let out_1__: *mut t__::C::logos_logos_NS_module_configuration_Configuration_state_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_module_configuration_Configuration_state_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_2__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetConfigurationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_configuration(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetConfigurationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_module_configuration_Configuration_state_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Configuration_state_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("target").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_2__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_logos_NS_module_configuration_Configuration_state_t) = loc_1__; } unsafe { *(out_2_addr__ as *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            6 => {
                let out_1__: *mut t__::C::logos_logos_NS_module_configuration_Schema_binding_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_module_configuration_Schema_binding_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_2__: *mut u64 = unsafe { *params[2].cast::<*mut u64>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_3__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[3].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetConfigurationSchemaRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let out_2_addr__ = out_2__ as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_configuration_schema(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetConfigurationSchemaResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_module_configuration_Schema_binding_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: u64 = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("schema").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Schema_binding_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("state_revision").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_2__ = sdk__::convert::out_u64(fv__)?;
                    }
                    { let fv__ = resp_val__.get("target").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_3__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_logos_NS_module_configuration_Schema_binding_t) = loc_1__; } unsafe { *(out_2_addr__ as *mut u64) = loc_2__; } unsafe { *(out_3_addr__ as *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            7 => {
                let out_1__: *mut t__::C::logos_logos_NS_module_configuration_Configuration_state_summary_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_module_configuration_Configuration_state_summary_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_2__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetConfigurationSummaryRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_configuration_summary(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetConfigurationSummaryResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_module_configuration_Configuration_state_summary_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_module_configuration_Configuration_state_summary_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("target").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_2__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_logos_NS_module_configuration_Configuration_state_summary_t) = loc_1__; } unsafe { *(out_2_addr__ as *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            8 => {
                let out_0__: *mut t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetExecutionPermissionsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_execution_permissions(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetExecutionPermissionsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Get_execution_permissions_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Get_execution_permissions_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            9 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_control_Execution_state_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_control_Execution_state_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_2__: *mut bool = unsafe { *params[2].cast::<*mut bool>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_3__: *mut t__::C::logos_logos_NS_runtime_control_Failure_code_t = unsafe { *params[3].cast::<*mut t__::C::logos_logos_NS_runtime_control_Failure_code_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_4__: *mut t__::C::logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t = unsafe { *params[4].cast::<*mut t__::C::logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_5__: *mut bool = unsafe { *params[5].cast::<*mut bool>() };
                if out_5__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_6__: *mut t__::C::logos_logos_NS_runtime_control_Execution_selection_t = unsafe { *params[6].cast::<*mut t__::C::logos_logos_NS_runtime_control_Execution_selection_t>() };
                if out_6__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_7__: *mut t__::C::logos_logos_NS_runtime_control_State_t = unsafe { *params[7].cast::<*mut t__::C::logos_logos_NS_runtime_control_State_t>() };
                if out_7__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_8__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[8].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_8__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetExecutionSummaryRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let out_2_addr__ = out_2__ as usize;
                let out_3_addr__ = out_3__ as usize;
                let out_4_addr__ = out_4__ as usize;
                let out_5_addr__ = out_5__ as usize;
                let out_6_addr__ = out_6__ as usize;
                let out_7_addr__ = out_7__ as usize;
                let out_8_addr__ = out_8__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_execution_summary(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetExecutionSummaryResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_control_Execution_state_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: t__::C::logos_logos_NS_runtime_control_Failure_code_t = unsafe { ::core::mem::zeroed() };
                let mut loc_4__: t__::C::logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: t__::C::logos_logos_NS_runtime_control_Execution_selection_t = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: t__::C::logos_logos_NS_runtime_control_State_t = unsafe { ::core::mem::zeroed() };
                let mut loc_8__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("execution").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_state_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("failure") { loc_2__ = true;
                        loc_3__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("realization").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t, fv__, (&raw mut loc_4__).cast(), 1))? };
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("selection") { loc_5__ = true;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_selection_t, fv__, (&raw mut loc_6__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_State_t, fv__, (&raw mut loc_7__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("target").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_8__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Execution_state_t) = loc_1__; } unsafe { *(out_2_addr__ as *mut bool) = loc_2__; } unsafe { *(out_3_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Failure_code_t) = loc_3__; } unsafe { *(out_4_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t) = loc_4__; } unsafe { *(out_5_addr__ as *mut bool) = loc_5__; } unsafe { *(out_6_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Execution_selection_t) = loc_6__; } unsafe { *(out_7_addr__ as *mut t__::C::logos_logos_NS_runtime_control_State_t) = loc_7__; } unsafe { *(out_8_addr__ as *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t) = loc_8__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            10 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_control_Permission_settings_state_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_control_Permission_settings_state_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_2__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetPermissionSettingsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_permission_settings(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetPermissionSettingsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_control_Permission_settings_state_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Permission_settings_state_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("target").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_2__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Permission_settings_state_t) = loc_1__; } unsafe { *(out_2_addr__ as *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            11 => {
                let out_5__: *mut bool = unsafe { *params[5].cast::<*mut bool>() };
                if out_5__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_6__: *mut t__::C::logos_logos_NS_runtime_control_Execution_state_t = unsafe { *params[6].cast::<*mut t__::C::logos_logos_NS_runtime_control_Execution_state_t>() };
                if out_6__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_7__: *mut bool = unsafe { *params[7].cast::<*mut bool>() };
                if out_7__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_8__: *mut t__::C::logos_logos_NS_runtime_control_Failure_code_t = unsafe { *params[8].cast::<*mut t__::C::logos_logos_NS_runtime_control_Failure_code_t>() };
                if out_8__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_9__: *mut bool = unsafe { *params[9].cast::<*mut bool>() };
                if out_9__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_10__: *mut t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[10].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_id_t>() };
                if out_10__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_11__: *mut t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[11].cast::<*mut t__::C::logos_logos_NS_runtime_Module_name_t>() };
                if out_11__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_12__: *mut bool = unsafe { *params[12].cast::<*mut bool>() };
                if out_12__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_13__: *mut t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[13].cast::<*mut t__::C::logos_logos_NS_runtime_Module_provider_address_t>() };
                if out_13__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_14__: *mut bool = unsafe { *params[14].cast::<*mut bool>() };
                if out_14__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_15__: *mut t__::C::logos_logos_NS_runtime_control_Reason_t = unsafe { *params[15].cast::<*mut t__::C::logos_logos_NS_runtime_control_Reason_t>() };
                if out_15__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_16__: *mut t__::C::logos_logos_NS_runtime_control_State_t = unsafe { *params[16].cast::<*mut t__::C::logos_logos_NS_runtime_control_State_t>() };
                if out_16__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_Module_instance_id_t>() }; entries__.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[2].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? }));
                    let pres__ = unsafe { *params[3].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[4].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetReadinessRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_5_addr__ = out_5__ as usize;
                let out_6_addr__ = out_6__ as usize;
                let out_7_addr__ = out_7__ as usize;
                let out_8_addr__ = out_8__ as usize;
                let out_9_addr__ = out_9__ as usize;
                let out_10_addr__ = out_10__ as usize;
                let out_11_addr__ = out_11__ as usize;
                let out_12_addr__ = out_12__ as usize;
                let out_13_addr__ = out_13__ as usize;
                let out_14_addr__ = out_14__ as usize;
                let out_15_addr__ = out_15__ as usize;
                let out_16_addr__ = out_16__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_readiness(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetReadinessResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_5__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: t__::C::logos_logos_NS_runtime_control_Execution_state_t = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_8__: t__::C::logos_logos_NS_runtime_control_Failure_code_t = unsafe { ::core::mem::zeroed() };
                let mut loc_9__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_10__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { ::core::mem::zeroed() };
                let mut loc_11__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { ::core::mem::zeroed() };
                let mut loc_12__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_13__: t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { ::core::mem::zeroed() };
                let mut loc_14__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_15__: t__::C::logos_logos_NS_runtime_control_Reason_t = unsafe { ::core::mem::zeroed() };
                let mut loc_16__: t__::C::logos_logos_NS_runtime_control_State_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("execution") { loc_5__ = true;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Execution_state_t, fv__, (&raw mut loc_6__).cast(), 1))? };
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("failure") { loc_7__ = true;
                        loc_8__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("instance") { loc_9__ = true;
                        loc_10__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("module").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_11__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("provider") { loc_12__ = true;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_provider_address_t, fv__, (&raw mut loc_13__).cast(), 1))? };
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("reason") { loc_14__ = true;
                        loc_15__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_State_t, fv__, (&raw mut loc_16__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_5_addr__ as *mut bool) = loc_5__; } unsafe { *(out_6_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Execution_state_t) = loc_6__; } unsafe { *(out_7_addr__ as *mut bool) = loc_7__; } unsafe { *(out_8_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Failure_code_t) = loc_8__; } unsafe { *(out_9_addr__ as *mut bool) = loc_9__; } unsafe { *(out_10_addr__ as *mut t__::C::logos_logos_NS_runtime_Module_instance_id_t) = loc_10__; } unsafe { *(out_11_addr__ as *mut t__::C::logos_logos_NS_runtime_Module_name_t) = loc_11__; } unsafe { *(out_12_addr__ as *mut bool) = loc_12__; } unsafe { *(out_13_addr__ as *mut t__::C::logos_logos_NS_runtime_Module_provider_address_t) = loc_13__; } unsafe { *(out_14_addr__ as *mut bool) = loc_14__; } unsafe { *(out_15_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Reason_t) = loc_15__; } unsafe { *(out_16_addr__ as *mut t__::C::logos_logos_NS_runtime_control_State_t) = loc_16__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            12 => {
                let out_0__: *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[0].cast::<*mut t__::C::logos_logos_NS_runtime_Module_instance_address_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::GetSelfRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_self(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::GetSelfResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("consumer").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_Module_instance_address_t, fv__, (&raw mut loc_0__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_logos_NS_runtime_Module_instance_address_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            13 => {
                let out_8__: *mut *mut t__::C::logos_logos_NS_runtime_control_Module_record_t = unsafe { *params[8].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Module_record_t>() };
                if out_8__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_9__: *mut usize = unsafe { *params[9].cast::<*mut usize>() };
                if out_9__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_10__: *mut bool = unsafe { *params[10].cast::<*mut bool>() };
                if out_10__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_11__: *mut t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[11].cast::<*mut t__::C::logos_logos_NS_runtime_control_Cursor_t>() };
                if out_11__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Cursor_t>() }; entries__.push((sdk__::cbor::Value::text("cursor"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[3].cast::<t__::C::logos_logos_NS_runtime_Module_instance_id_t>() }; entries__.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[4].cast::<bool>() }; if pres__ { let val__: u16 = unsafe { *params[5].cast::<u16>() }; entries__.push((sdk__::cbor::Value::text("limit"), sdk__::cbor::Value::Uint(u64::from(val__)))); }
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[7].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? })); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ListModulesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_8_addr__ = out_8__ as usize;
                let out_9_addr__ = out_9__ as usize;
                let out_10_addr__ = out_10__ as usize;
                let out_11_addr__ = out_11__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::list_modules(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ListModulesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_8__: *mut t__::C::logos_logos_NS_runtime_control_Module_record_t = unsafe { ::core::mem::zeroed() };
                let mut loc_9__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_10__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_11__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("modules").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Module_record_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Module_record_t, x__, buf__.add(i__).cast(), 2))? }; } loc_8__ = buf__; loc_9__ = xs__.len();
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("next_cursor") { loc_10__ = true;
                        loc_11__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_8_addr__ as *mut *mut t__::C::logos_logos_NS_runtime_control_Module_record_t) = loc_8__; } unsafe { *(out_9_addr__ as *mut usize) = loc_9__; } unsafe { *(out_10_addr__ as *mut bool) = loc_10__; } unsafe { *(out_11_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Cursor_t) = loc_11__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            14 => {
                let out_8__: *mut *mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t = unsafe { *params[8].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t>() };
                if out_8__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_9__: *mut usize = unsafe { *params[9].cast::<*mut usize>() };
                if out_9__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_10__: *mut bool = unsafe { *params[10].cast::<*mut bool>() };
                if out_10__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_11__: *mut t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[11].cast::<*mut t__::C::logos_logos_NS_runtime_control_Cursor_t>() };
                if out_11__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Cursor_t>() }; entries__.push((sdk__::cbor::Value::text("cursor"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: u16 = unsafe { *params[3].cast::<u16>() }; entries__.push((sdk__::cbor::Value::text("limit"), sdk__::cbor::Value::Uint(u64::from(val__)))); }
                    let pres__ = unsafe { *params[4].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_control_Remote_listener_address_t = unsafe { *params[5].cast::<*const t__::C::logos_logos_NS_runtime_control_Remote_listener_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Remote_listener_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("listener"), v__)); }
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[7].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ListProviderExportsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_8_addr__ = out_8__ as usize;
                let out_9_addr__ = out_9__ as usize;
                let out_10_addr__ = out_10__ as usize;
                let out_11_addr__ = out_11__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::list_provider_exports(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ListProviderExportsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_8__: *mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t = unsafe { ::core::mem::zeroed() };
                let mut loc_9__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_10__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_11__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("exports").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Provider_export_record_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Provider_export_record_t, x__, buf__.add(i__).cast(), 2))? }; } loc_8__ = buf__; loc_9__ = xs__.len();
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("next_cursor") { loc_10__ = true;
                        loc_11__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_8_addr__ as *mut *mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t) = loc_8__; } unsafe { *(out_9_addr__ as *mut usize) = loc_9__; } unsafe { *(out_10_addr__ as *mut bool) = loc_10__; } unsafe { *(out_11_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Cursor_t) = loc_11__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            15 => {
                let out_4__: *mut *mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t = unsafe { *params[4].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_5__: *mut usize = unsafe { *params[5].cast::<*mut usize>() };
                if out_5__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_6__: *mut bool = unsafe { *params[6].cast::<*mut bool>() };
                if out_6__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_7__: *mut t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[7].cast::<*mut t__::C::logos_logos_NS_runtime_control_Cursor_t>() };
                if out_7__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Cursor_t>() }; entries__.push((sdk__::cbor::Value::text("cursor"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: u16 = unsafe { *params[3].cast::<u16>() }; entries__.push((sdk__::cbor::Value::text("limit"), sdk__::cbor::Value::Uint(u64::from(val__)))); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ListRemoteListenersRequest>(&mut req_val__, false) {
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
                let resp__ = match M::list_remote_listeners(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ListRemoteListenersResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: *mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t = unsafe { ::core::mem::zeroed() };
                let mut loc_5__: usize = unsafe { ::core::mem::zeroed() };
                let mut loc_6__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_7__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("listeners").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Remote_listener_record_t, x__, buf__.add(i__).cast(), 2))? }; } loc_4__ = buf__; loc_5__ = xs__.len();
                    }
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("next_cursor") { loc_6__ = true;
                        loc_7__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_4_addr__ as *mut *mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t) = loc_4__; } unsafe { *(out_5_addr__ as *mut usize) = loc_5__; } unsafe { *(out_6_addr__ as *mut bool) = loc_6__; } unsafe { *(out_7_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Cursor_t) = loc_7__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            16 => {
                let out_8__: *mut bool = unsafe { *params[8].cast::<*mut bool>() };
                if out_8__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_9__: *mut t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[9].cast::<*mut t__::C::logos_logos_NS_runtime_control_Cursor_t>() };
                if out_9__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_10__: *mut *mut t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { *params[10].cast::<*mut *mut t__::C::logos_logos_NS_runtime_control_Route_record_t>() };
                if out_10__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_11__: *mut usize = unsafe { *params[11].cast::<*mut usize>() };
                if out_11__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Cursor_t>() }; entries__.push((sdk__::cbor::Value::text("cursor"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: u16 = unsafe { *params[3].cast::<u16>() }; entries__.push((sdk__::cbor::Value::text("limit"), sdk__::cbor::Value::Uint(u64::from(val__)))); }
                    let pres__ = unsafe { *params[4].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[5].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[7].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ListRoutesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_8_addr__ = out_8__ as usize;
                let out_9_addr__ = out_9__ as usize;
                let out_10_addr__ = out_10__ as usize;
                let out_11_addr__ = out_11__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::list_routes(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ListRoutesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_8__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_9__: t__::C::logos_logos_NS_runtime_control_Cursor_t = unsafe { ::core::mem::zeroed() };
                let mut loc_10__: *mut t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { ::core::mem::zeroed() };
                let mut loc_11__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    if let ::core::option::Option::Some(fv__) = resp_val__.get("next_cursor") { loc_8__ = true;
                        loc_9__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("routes").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_logos_NS_runtime_control_Route_record_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_record_t, x__, buf__.add(i__).cast(), 2))? }; } loc_10__ = buf__; loc_11__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_8_addr__ as *mut bool) = loc_8__; } unsafe { *(out_9_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Cursor_t) = loc_9__; } unsafe { *(out_10_addr__ as *mut *mut t__::C::logos_logos_NS_runtime_control_Route_record_t) = loc_10__; } unsafe { *(out_11_addr__ as *mut usize) = loc_11__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            17 => {
                let out_3__: *mut t__::C::logos_logos_NS_runtime_control_Recover_module_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_logos_NS_runtime_control_Recover_module_response_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_execution_revision"), sdk__::cbor::Value::Uint(val__)));
                    let val__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_Module_instance_id_t>() }; entries__.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(val__)? }));
                    let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[2].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::RecoverModuleRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::recover_module(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::RecoverModuleResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_logos_NS_runtime_control_Recover_module_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Recover_module_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Recover_module_response_t) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            18 => {
                let out_2__: *mut t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_control_Route_record_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: t__::C::logos_tstr_size_1_128_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_128_t>() }; entries__.push((sdk__::cbor::Value::text("request_key"), unsafe { sdk__::arena::in_text(val__)? }));
                    let val__: t__::C::logos_logos_NS_runtime_Route_id_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_Route_id_t>() }; entries__.push((sdk__::cbor::Value::text("route"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::RenewRouteRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::renew_route(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::RenewRouteResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_logos_NS_runtime_control_Route_record_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("route").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Route_record_t, fv__, (&raw mut loc_2__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Route_record_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            19 => {
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_control_Reason_t = unsafe { *params[1].cast::<t__::C::logos_logos_NS_runtime_control_Reason_t>() }; entries__.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(val__)? })); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ReportFailureRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::report_failure(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ReportFailureResponse>(&resp__, false) {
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
            20 => {
                let out_2__: *mut t__::C::logos_logos_NS_runtime_control_Retire_module_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_logos_NS_runtime_control_Retire_module_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_execution_revision"), sdk__::cbor::Value::Uint(val__)));
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[1].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::RetireModuleRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::retire_module(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::RetireModuleResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_logos_NS_runtime_control_Retire_module_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Retire_module_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Retire_module_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            21 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_control_Provider_export_record_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_control_Provider_export_record_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Provider_export_record_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("export"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::SetProviderExportRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::set_provider_export(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::SetProviderExportResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_control_Provider_export_record_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("export").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Provider_export_record_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Provider_export_record_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            22 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let ptr__: *const t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Remote_listener_record_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("listener"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::SetRemoteListenerRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::set_remote_listener(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::SetRemoteListenerResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("listener").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Remote_listener_record_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Remote_listener_record_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            23 => {
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::ShutdownRuntimeRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::shutdown_runtime(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::ShutdownRuntimeResponse>(&resp__, false) {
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
            24 => {
                let out_7__: *mut t__::C::logos_logos_NS_runtime_control_Start_module_response_t = unsafe { *params[7].cast::<*mut t__::C::logos_logos_NS_runtime_control_Start_module_response_t>() };
                if out_7__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[1].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_execution_revision"), sdk__::cbor::Value::Uint(val__))); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[3].cast::<t__::C::logos_logos_NS_runtime_Module_instance_id_t>() }; entries__.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[4].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? }));
                    let pres__ = unsafe { *params[5].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[6].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::StartModuleRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_7_addr__ = out_7__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::start_module(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::StartModuleResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_7__: t__::C::logos_logos_NS_runtime_control_Start_module_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Start_module_response_t, &resp_val__, (&raw mut loc_7__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_7_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Start_module_response_t) = loc_7__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            25 => {
                let out_7__: *mut t__::C::logos_logos_NS_runtime_control_Stop_module_response_t = unsafe { *params[7].cast::<*mut t__::C::logos_logos_NS_runtime_control_Stop_module_response_t>() };
                if out_7__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[1].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_execution_revision"), sdk__::cbor::Value::Uint(val__))); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: t__::C::logos_logos_NS_runtime_Module_instance_id_t = unsafe { *params[3].cast::<t__::C::logos_logos_NS_runtime_Module_instance_id_t>() }; entries__.push((sdk__::cbor::Value::text("instance"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let val__: t__::C::logos_logos_NS_runtime_Module_name_t = unsafe { *params[4].cast::<t__::C::logos_logos_NS_runtime_Module_name_t>() }; entries__.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(val__)? }));
                    let pres__ = unsafe { *params[5].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_logos_NS_runtime_Module_provider_address_t = unsafe { *params[6].cast::<*const t__::C::logos_logos_NS_runtime_Module_provider_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_provider_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("provider"), v__)); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::StopModuleRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_7_addr__ = out_7__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::stop_module(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::StopModuleResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_7__: t__::C::logos_logos_NS_runtime_control_Stop_module_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Stop_module_response_t, &resp_val__, (&raw mut loc_7__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_7_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Stop_module_response_t) = loc_7__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            26 => {
                let out_1__: *mut t__::C::logos_logos_NS_runtime_control_Update_configuration_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_logos_NS_runtime_control_Update_configuration_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let ptr__: *const t__::C::logos_logos_NS_runtime_control_Update_configuration_request_t = unsafe { *params[0].cast::<*const t__::C::logos_logos_NS_runtime_control_Update_configuration_request_t>() };
                    let ptr__ = sdk__::arena::present(ptr__)?;
                    unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Update_configuration_request_t, ptr__.cast(), 0)) }
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::UpdateConfigurationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::update_configuration(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::UpdateConfigurationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_logos_NS_runtime_control_Update_configuration_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Update_configuration_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Update_configuration_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            27 => {
                let out_4__: *mut t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_t = unsafe { *params[4].cast::<*mut t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_t>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("expected_revision"), sdk__::cbor::Value::Uint(val__)));
                    let lp__: *const t__::C::logos_logos_NS_runtime_control_Permission_setting_t = unsafe { *params[1].cast::<*const t__::C::logos_logos_NS_runtime_control_Permission_setting_t>() }; let lc__: usize = unsafe { *params[2].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_control_Permission_setting_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.push((sdk__::cbor::Value::text("permissions"), sdk__::cbor::Value::Array(xs__)));
                    let ptr__: *const t__::C::logos_logos_NS_runtime_Module_instance_address_t = unsafe { *params[3].cast::<*const t__::C::logos_logos_NS_runtime_Module_instance_address_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_logos_NS_runtime_Module_instance_address_t, ptr__.cast(), 1))? }; entries__.push((sdk__::cbor::Value::text("target"), v__));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::logos::runtime_control::UpdatePermissionSettingsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_4_addr__ = out_4__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::update_permission_settings(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::logos::runtime_control::UpdatePermissionSettingsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_logos_NS_runtime_control_Update_permission_settings_response_t, &resp_val__, (&raw mut loc_4__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_4_addr__ as *mut t__::C::logos_logos_NS_runtime_control_Update_permission_settings_response_t) = loc_4__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
