// logos_runtime_control_client.rs: typed consumer client for module logos_runtime_control, rendered by logos-sdk-gen
// from description format version 1. A sibling of logos_runtime_control_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::logos_runtime_control_types as t__;
use ::logos_sdk as sdk__;

/// Typed consumer client over a materialized [`sdk__::consumer::Route`].
#[derive(Clone, Debug)]
pub struct Client {
    route: sdk__::consumer::Route,
}

#[rustfmt::skip]
impl Client {
    /// Wraps a materialized route.
    pub fn new(route: sdk__::consumer::Route) -> Self { Self { route } }

    /// Borrows the underlying route handle.
    pub fn route(&self) -> &sdk__::consumer::Route { &self.route }

    /// Blocking call to `apply_configuration` (`logos.runtime_control.apply_configuration`).
    pub fn apply_configuration(&self, request: &t__::logos::runtime_control::ApplyConfigurationRequest) -> ::core::result::Result<t__::logos::runtime_control::ApplyConfigurationResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::ApplyConfigurationRequest, t__::logos::runtime_control::ApplyConfigurationResponse>("apply_configuration", request, false, false)
    }

    /// Asynchronous future call to `apply_configuration` (`logos.runtime_control.apply_configuration`).
    pub fn apply_configuration_async(&self, request: &t__::logos::runtime_control::ApplyConfigurationRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::ApplyConfigurationResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::ApplyConfigurationRequest, t__::logos::runtime_control::ApplyConfigurationResponse>("apply_configuration", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `apply_configuration` (`logos.runtime_control.apply_configuration`).
    pub fn prepare_apply_configuration(&self, request: &t__::logos::runtime_control::ApplyConfigurationRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::ApplyConfigurationResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::ApplyConfigurationRequest, t__::logos::runtime_control::ApplyConfigurationResponse>("apply_configuration", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `close_route` (`logos.runtime_control.close_route`).
    pub fn close_route(&self, request: &t__::logos::runtime_control::CloseRouteRequest) -> ::core::result::Result<t__::logos::runtime_control::CloseRouteResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::CloseRouteRequest, t__::logos::runtime_control::CloseRouteResponse>("close_route", request, false, false)
    }

    /// Asynchronous future call to `close_route` (`logos.runtime_control.close_route`).
    pub fn close_route_async(&self, request: &t__::logos::runtime_control::CloseRouteRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::CloseRouteResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::CloseRouteRequest, t__::logos::runtime_control::CloseRouteResponse>("close_route", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `close_route` (`logos.runtime_control.close_route`).
    pub fn prepare_close_route(&self, request: &t__::logos::runtime_control::CloseRouteRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::CloseRouteResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::CloseRouteRequest, t__::logos::runtime_control::CloseRouteResponse>("close_route", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `create_module` (`logos.runtime_control.create_module`).
    pub fn create_module(&self, request: &t__::logos::runtime_control::CreateModuleRequest) -> ::core::result::Result<t__::logos::runtime_control::CreateModuleResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::CreateModuleRequest, t__::logos::runtime_control::CreateModuleResponse>("create_module", request, false, false)
    }

    /// Asynchronous future call to `create_module` (`logos.runtime_control.create_module`).
    pub fn create_module_async(&self, request: &t__::logos::runtime_control::CreateModuleRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::CreateModuleResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::CreateModuleRequest, t__::logos::runtime_control::CreateModuleResponse>("create_module", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `create_module` (`logos.runtime_control.create_module`).
    pub fn prepare_create_module(&self, request: &t__::logos::runtime_control::CreateModuleRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::CreateModuleResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::CreateModuleRequest, t__::logos::runtime_control::CreateModuleResponse>("create_module", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `describe_provider` (`logos.runtime_control.describe_provider`).
    pub fn describe_provider(&self, request: &t__::logos::runtime_control::DescribeProviderRequest) -> ::core::result::Result<t__::logos::runtime_control::DescribeProviderResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::DescribeProviderRequest, t__::logos::runtime_control::DescribeProviderResponse>("describe_provider", request, false, false)
    }

    /// Asynchronous future call to `describe_provider` (`logos.runtime_control.describe_provider`).
    pub fn describe_provider_async(&self, request: &t__::logos::runtime_control::DescribeProviderRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::DescribeProviderResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::DescribeProviderRequest, t__::logos::runtime_control::DescribeProviderResponse>("describe_provider", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `describe_provider` (`logos.runtime_control.describe_provider`).
    pub fn prepare_describe_provider(&self, request: &t__::logos::runtime_control::DescribeProviderRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::DescribeProviderResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::DescribeProviderRequest, t__::logos::runtime_control::DescribeProviderResponse>("describe_provider", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `establish_route` (`logos.runtime_control.establish_route`).
    pub fn establish_route(&self, request: &t__::logos::runtime_control::EstablishRouteRequest) -> ::core::result::Result<t__::logos::runtime_control::EstablishRouteResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::EstablishRouteRequest, t__::logos::runtime_control::EstablishRouteResponse>("establish_route", request, false, false)
    }

    /// Asynchronous future call to `establish_route` (`logos.runtime_control.establish_route`).
    pub fn establish_route_async(&self, request: &t__::logos::runtime_control::EstablishRouteRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::EstablishRouteResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::EstablishRouteRequest, t__::logos::runtime_control::EstablishRouteResponse>("establish_route", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `establish_route` (`logos.runtime_control.establish_route`).
    pub fn prepare_establish_route(&self, request: &t__::logos::runtime_control::EstablishRouteRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::EstablishRouteResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::EstablishRouteRequest, t__::logos::runtime_control::EstablishRouteResponse>("establish_route", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_configuration` (`logos.runtime_control.get_configuration`).
    pub fn get_configuration(&self, request: &t__::logos::runtime_control::GetConfigurationRequest) -> ::core::result::Result<t__::logos::runtime_control::GetConfigurationResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::GetConfigurationRequest, t__::logos::runtime_control::GetConfigurationResponse>("get_configuration", request, false, false)
    }

    /// Asynchronous future call to `get_configuration` (`logos.runtime_control.get_configuration`).
    pub fn get_configuration_async(&self, request: &t__::logos::runtime_control::GetConfigurationRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::GetConfigurationResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::GetConfigurationRequest, t__::logos::runtime_control::GetConfigurationResponse>("get_configuration", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_configuration` (`logos.runtime_control.get_configuration`).
    pub fn prepare_get_configuration(&self, request: &t__::logos::runtime_control::GetConfigurationRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::GetConfigurationResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::GetConfigurationRequest, t__::logos::runtime_control::GetConfigurationResponse>("get_configuration", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_configuration_schema` (`logos.runtime_control.get_configuration_schema`).
    pub fn get_configuration_schema(&self, request: &t__::logos::runtime_control::GetConfigurationSchemaRequest) -> ::core::result::Result<t__::logos::runtime_control::GetConfigurationSchemaResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::GetConfigurationSchemaRequest, t__::logos::runtime_control::GetConfigurationSchemaResponse>("get_configuration_schema", request, false, false)
    }

    /// Asynchronous future call to `get_configuration_schema` (`logos.runtime_control.get_configuration_schema`).
    pub fn get_configuration_schema_async(&self, request: &t__::logos::runtime_control::GetConfigurationSchemaRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::GetConfigurationSchemaResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::GetConfigurationSchemaRequest, t__::logos::runtime_control::GetConfigurationSchemaResponse>("get_configuration_schema", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_configuration_schema` (`logos.runtime_control.get_configuration_schema`).
    pub fn prepare_get_configuration_schema(&self, request: &t__::logos::runtime_control::GetConfigurationSchemaRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::GetConfigurationSchemaResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::GetConfigurationSchemaRequest, t__::logos::runtime_control::GetConfigurationSchemaResponse>("get_configuration_schema", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_configuration_summary` (`logos.runtime_control.get_configuration_summary`).
    pub fn get_configuration_summary(&self, request: &t__::logos::runtime_control::GetConfigurationSummaryRequest) -> ::core::result::Result<t__::logos::runtime_control::GetConfigurationSummaryResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::GetConfigurationSummaryRequest, t__::logos::runtime_control::GetConfigurationSummaryResponse>("get_configuration_summary", request, false, false)
    }

    /// Asynchronous future call to `get_configuration_summary` (`logos.runtime_control.get_configuration_summary`).
    pub fn get_configuration_summary_async(&self, request: &t__::logos::runtime_control::GetConfigurationSummaryRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::GetConfigurationSummaryResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::GetConfigurationSummaryRequest, t__::logos::runtime_control::GetConfigurationSummaryResponse>("get_configuration_summary", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_configuration_summary` (`logos.runtime_control.get_configuration_summary`).
    pub fn prepare_get_configuration_summary(&self, request: &t__::logos::runtime_control::GetConfigurationSummaryRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::GetConfigurationSummaryResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::GetConfigurationSummaryRequest, t__::logos::runtime_control::GetConfigurationSummaryResponse>("get_configuration_summary", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_execution_permissions` (`logos.runtime_control.get_execution_permissions`).
    pub fn get_execution_permissions(&self, request: &t__::logos::runtime_control::GetExecutionPermissionsRequest) -> ::core::result::Result<t__::logos::runtime_control::GetExecutionPermissionsResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::GetExecutionPermissionsRequest, t__::logos::runtime_control::GetExecutionPermissionsResponse>("get_execution_permissions", request, false, false)
    }

    /// Asynchronous future call to `get_execution_permissions` (`logos.runtime_control.get_execution_permissions`).
    pub fn get_execution_permissions_async(&self, request: &t__::logos::runtime_control::GetExecutionPermissionsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::GetExecutionPermissionsResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::GetExecutionPermissionsRequest, t__::logos::runtime_control::GetExecutionPermissionsResponse>("get_execution_permissions", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_execution_permissions` (`logos.runtime_control.get_execution_permissions`).
    pub fn prepare_get_execution_permissions(&self, request: &t__::logos::runtime_control::GetExecutionPermissionsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::GetExecutionPermissionsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::GetExecutionPermissionsRequest, t__::logos::runtime_control::GetExecutionPermissionsResponse>("get_execution_permissions", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_execution_summary` (`logos.runtime_control.get_execution_summary`).
    pub fn get_execution_summary(&self, request: &t__::logos::runtime_control::GetExecutionSummaryRequest) -> ::core::result::Result<t__::logos::runtime_control::GetExecutionSummaryResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::GetExecutionSummaryRequest, t__::logos::runtime_control::GetExecutionSummaryResponse>("get_execution_summary", request, false, false)
    }

    /// Asynchronous future call to `get_execution_summary` (`logos.runtime_control.get_execution_summary`).
    pub fn get_execution_summary_async(&self, request: &t__::logos::runtime_control::GetExecutionSummaryRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::GetExecutionSummaryResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::GetExecutionSummaryRequest, t__::logos::runtime_control::GetExecutionSummaryResponse>("get_execution_summary", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_execution_summary` (`logos.runtime_control.get_execution_summary`).
    pub fn prepare_get_execution_summary(&self, request: &t__::logos::runtime_control::GetExecutionSummaryRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::GetExecutionSummaryResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::GetExecutionSummaryRequest, t__::logos::runtime_control::GetExecutionSummaryResponse>("get_execution_summary", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_permission_settings` (`logos.runtime_control.get_permission_settings`).
    pub fn get_permission_settings(&self, request: &t__::logos::runtime_control::GetPermissionSettingsRequest) -> ::core::result::Result<t__::logos::runtime_control::GetPermissionSettingsResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::GetPermissionSettingsRequest, t__::logos::runtime_control::GetPermissionSettingsResponse>("get_permission_settings", request, false, false)
    }

    /// Asynchronous future call to `get_permission_settings` (`logos.runtime_control.get_permission_settings`).
    pub fn get_permission_settings_async(&self, request: &t__::logos::runtime_control::GetPermissionSettingsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::GetPermissionSettingsResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::GetPermissionSettingsRequest, t__::logos::runtime_control::GetPermissionSettingsResponse>("get_permission_settings", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_permission_settings` (`logos.runtime_control.get_permission_settings`).
    pub fn prepare_get_permission_settings(&self, request: &t__::logos::runtime_control::GetPermissionSettingsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::GetPermissionSettingsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::GetPermissionSettingsRequest, t__::logos::runtime_control::GetPermissionSettingsResponse>("get_permission_settings", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_readiness` (`logos.runtime_control.get_readiness`).
    pub fn get_readiness(&self, request: &t__::logos::runtime_control::GetReadinessRequest) -> ::core::result::Result<t__::logos::runtime_control::GetReadinessResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::GetReadinessRequest, t__::logos::runtime_control::GetReadinessResponse>("get_readiness", request, false, false)
    }

    /// Asynchronous future call to `get_readiness` (`logos.runtime_control.get_readiness`).
    pub fn get_readiness_async(&self, request: &t__::logos::runtime_control::GetReadinessRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::GetReadinessResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::GetReadinessRequest, t__::logos::runtime_control::GetReadinessResponse>("get_readiness", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_readiness` (`logos.runtime_control.get_readiness`).
    pub fn prepare_get_readiness(&self, request: &t__::logos::runtime_control::GetReadinessRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::GetReadinessResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::GetReadinessRequest, t__::logos::runtime_control::GetReadinessResponse>("get_readiness", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_self` (`logos.runtime_control.get_self`).
    pub fn get_self(&self, request: &t__::logos::runtime_control::GetSelfRequest) -> ::core::result::Result<t__::logos::runtime_control::GetSelfResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::GetSelfRequest, t__::logos::runtime_control::GetSelfResponse>("get_self", request, false, false)
    }

    /// Asynchronous future call to `get_self` (`logos.runtime_control.get_self`).
    pub fn get_self_async(&self, request: &t__::logos::runtime_control::GetSelfRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::GetSelfResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::GetSelfRequest, t__::logos::runtime_control::GetSelfResponse>("get_self", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_self` (`logos.runtime_control.get_self`).
    pub fn prepare_get_self(&self, request: &t__::logos::runtime_control::GetSelfRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::GetSelfResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::GetSelfRequest, t__::logos::runtime_control::GetSelfResponse>("get_self", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `list_modules` (`logos.runtime_control.list_modules`).
    pub fn list_modules(&self, request: &t__::logos::runtime_control::ListModulesRequest) -> ::core::result::Result<t__::logos::runtime_control::ListModulesResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::ListModulesRequest, t__::logos::runtime_control::ListModulesResponse>("list_modules", request, false, false)
    }

    /// Asynchronous future call to `list_modules` (`logos.runtime_control.list_modules`).
    pub fn list_modules_async(&self, request: &t__::logos::runtime_control::ListModulesRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::ListModulesResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::ListModulesRequest, t__::logos::runtime_control::ListModulesResponse>("list_modules", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `list_modules` (`logos.runtime_control.list_modules`).
    pub fn prepare_list_modules(&self, request: &t__::logos::runtime_control::ListModulesRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::ListModulesResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::ListModulesRequest, t__::logos::runtime_control::ListModulesResponse>("list_modules", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `list_provider_exports` (`logos.runtime_control.list_provider_exports`).
    pub fn list_provider_exports(&self, request: &t__::logos::runtime_control::ListProviderExportsRequest) -> ::core::result::Result<t__::logos::runtime_control::ListProviderExportsResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::ListProviderExportsRequest, t__::logos::runtime_control::ListProviderExportsResponse>("list_provider_exports", request, false, false)
    }

    /// Asynchronous future call to `list_provider_exports` (`logos.runtime_control.list_provider_exports`).
    pub fn list_provider_exports_async(&self, request: &t__::logos::runtime_control::ListProviderExportsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::ListProviderExportsResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::ListProviderExportsRequest, t__::logos::runtime_control::ListProviderExportsResponse>("list_provider_exports", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `list_provider_exports` (`logos.runtime_control.list_provider_exports`).
    pub fn prepare_list_provider_exports(&self, request: &t__::logos::runtime_control::ListProviderExportsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::ListProviderExportsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::ListProviderExportsRequest, t__::logos::runtime_control::ListProviderExportsResponse>("list_provider_exports", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `list_remote_listeners` (`logos.runtime_control.list_remote_listeners`).
    pub fn list_remote_listeners(&self, request: &t__::logos::runtime_control::ListRemoteListenersRequest) -> ::core::result::Result<t__::logos::runtime_control::ListRemoteListenersResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::ListRemoteListenersRequest, t__::logos::runtime_control::ListRemoteListenersResponse>("list_remote_listeners", request, false, false)
    }

    /// Asynchronous future call to `list_remote_listeners` (`logos.runtime_control.list_remote_listeners`).
    pub fn list_remote_listeners_async(&self, request: &t__::logos::runtime_control::ListRemoteListenersRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::ListRemoteListenersResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::ListRemoteListenersRequest, t__::logos::runtime_control::ListRemoteListenersResponse>("list_remote_listeners", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `list_remote_listeners` (`logos.runtime_control.list_remote_listeners`).
    pub fn prepare_list_remote_listeners(&self, request: &t__::logos::runtime_control::ListRemoteListenersRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::ListRemoteListenersResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::ListRemoteListenersRequest, t__::logos::runtime_control::ListRemoteListenersResponse>("list_remote_listeners", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `list_routes` (`logos.runtime_control.list_routes`).
    pub fn list_routes(&self, request: &t__::logos::runtime_control::ListRoutesRequest) -> ::core::result::Result<t__::logos::runtime_control::ListRoutesResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::ListRoutesRequest, t__::logos::runtime_control::ListRoutesResponse>("list_routes", request, false, false)
    }

    /// Asynchronous future call to `list_routes` (`logos.runtime_control.list_routes`).
    pub fn list_routes_async(&self, request: &t__::logos::runtime_control::ListRoutesRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::ListRoutesResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::ListRoutesRequest, t__::logos::runtime_control::ListRoutesResponse>("list_routes", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `list_routes` (`logos.runtime_control.list_routes`).
    pub fn prepare_list_routes(&self, request: &t__::logos::runtime_control::ListRoutesRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::ListRoutesResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::ListRoutesRequest, t__::logos::runtime_control::ListRoutesResponse>("list_routes", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `recover_module` (`logos.runtime_control.recover_module`).
    pub fn recover_module(&self, request: &t__::logos::runtime_control::RecoverModuleRequest) -> ::core::result::Result<t__::logos::runtime_control::RecoverModuleResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::RecoverModuleRequest, t__::logos::runtime_control::RecoverModuleResponse>("recover_module", request, false, false)
    }

    /// Asynchronous future call to `recover_module` (`logos.runtime_control.recover_module`).
    pub fn recover_module_async(&self, request: &t__::logos::runtime_control::RecoverModuleRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::RecoverModuleResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::RecoverModuleRequest, t__::logos::runtime_control::RecoverModuleResponse>("recover_module", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `recover_module` (`logos.runtime_control.recover_module`).
    pub fn prepare_recover_module(&self, request: &t__::logos::runtime_control::RecoverModuleRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::RecoverModuleResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::RecoverModuleRequest, t__::logos::runtime_control::RecoverModuleResponse>("recover_module", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `renew_route` (`logos.runtime_control.renew_route`).
    pub fn renew_route(&self, request: &t__::logos::runtime_control::RenewRouteRequest) -> ::core::result::Result<t__::logos::runtime_control::RenewRouteResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::RenewRouteRequest, t__::logos::runtime_control::RenewRouteResponse>("renew_route", request, false, false)
    }

    /// Asynchronous future call to `renew_route` (`logos.runtime_control.renew_route`).
    pub fn renew_route_async(&self, request: &t__::logos::runtime_control::RenewRouteRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::RenewRouteResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::RenewRouteRequest, t__::logos::runtime_control::RenewRouteResponse>("renew_route", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `renew_route` (`logos.runtime_control.renew_route`).
    pub fn prepare_renew_route(&self, request: &t__::logos::runtime_control::RenewRouteRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::RenewRouteResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::RenewRouteRequest, t__::logos::runtime_control::RenewRouteResponse>("renew_route", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `report_failure` (`logos.runtime_control.report_failure`).
    pub fn report_failure(&self, request: &t__::logos::runtime_control::ReportFailureRequest) -> ::core::result::Result<t__::logos::runtime_control::ReportFailureResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::ReportFailureRequest, t__::logos::runtime_control::ReportFailureResponse>("report_failure", request, false, false)
    }

    /// Asynchronous future call to `report_failure` (`logos.runtime_control.report_failure`).
    pub fn report_failure_async(&self, request: &t__::logos::runtime_control::ReportFailureRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::ReportFailureResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::ReportFailureRequest, t__::logos::runtime_control::ReportFailureResponse>("report_failure", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `report_failure` (`logos.runtime_control.report_failure`).
    pub fn prepare_report_failure(&self, request: &t__::logos::runtime_control::ReportFailureRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::ReportFailureResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::ReportFailureRequest, t__::logos::runtime_control::ReportFailureResponse>("report_failure", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `retire_module` (`logos.runtime_control.retire_module`).
    pub fn retire_module(&self, request: &t__::logos::runtime_control::RetireModuleRequest) -> ::core::result::Result<t__::logos::runtime_control::RetireModuleResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::RetireModuleRequest, t__::logos::runtime_control::RetireModuleResponse>("retire_module", request, false, false)
    }

    /// Asynchronous future call to `retire_module` (`logos.runtime_control.retire_module`).
    pub fn retire_module_async(&self, request: &t__::logos::runtime_control::RetireModuleRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::RetireModuleResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::RetireModuleRequest, t__::logos::runtime_control::RetireModuleResponse>("retire_module", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `retire_module` (`logos.runtime_control.retire_module`).
    pub fn prepare_retire_module(&self, request: &t__::logos::runtime_control::RetireModuleRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::RetireModuleResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::RetireModuleRequest, t__::logos::runtime_control::RetireModuleResponse>("retire_module", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `set_provider_export` (`logos.runtime_control.set_provider_export`).
    pub fn set_provider_export(&self, request: &t__::logos::runtime_control::SetProviderExportRequest) -> ::core::result::Result<t__::logos::runtime_control::SetProviderExportResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::SetProviderExportRequest, t__::logos::runtime_control::SetProviderExportResponse>("set_provider_export", request, false, false)
    }

    /// Asynchronous future call to `set_provider_export` (`logos.runtime_control.set_provider_export`).
    pub fn set_provider_export_async(&self, request: &t__::logos::runtime_control::SetProviderExportRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::SetProviderExportResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::SetProviderExportRequest, t__::logos::runtime_control::SetProviderExportResponse>("set_provider_export", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `set_provider_export` (`logos.runtime_control.set_provider_export`).
    pub fn prepare_set_provider_export(&self, request: &t__::logos::runtime_control::SetProviderExportRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::SetProviderExportResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::SetProviderExportRequest, t__::logos::runtime_control::SetProviderExportResponse>("set_provider_export", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `set_remote_listener` (`logos.runtime_control.set_remote_listener`).
    pub fn set_remote_listener(&self, request: &t__::logos::runtime_control::SetRemoteListenerRequest) -> ::core::result::Result<t__::logos::runtime_control::SetRemoteListenerResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::SetRemoteListenerRequest, t__::logos::runtime_control::SetRemoteListenerResponse>("set_remote_listener", request, false, false)
    }

    /// Asynchronous future call to `set_remote_listener` (`logos.runtime_control.set_remote_listener`).
    pub fn set_remote_listener_async(&self, request: &t__::logos::runtime_control::SetRemoteListenerRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::SetRemoteListenerResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::SetRemoteListenerRequest, t__::logos::runtime_control::SetRemoteListenerResponse>("set_remote_listener", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `set_remote_listener` (`logos.runtime_control.set_remote_listener`).
    pub fn prepare_set_remote_listener(&self, request: &t__::logos::runtime_control::SetRemoteListenerRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::SetRemoteListenerResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::SetRemoteListenerRequest, t__::logos::runtime_control::SetRemoteListenerResponse>("set_remote_listener", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `shutdown_runtime` (`logos.runtime_control.shutdown_runtime`).
    pub fn shutdown_runtime(&self, request: &t__::logos::runtime_control::ShutdownRuntimeRequest) -> ::core::result::Result<t__::logos::runtime_control::ShutdownRuntimeResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::ShutdownRuntimeRequest, t__::logos::runtime_control::ShutdownRuntimeResponse>("shutdown_runtime", request, false, false)
    }

    /// Asynchronous future call to `shutdown_runtime` (`logos.runtime_control.shutdown_runtime`).
    pub fn shutdown_runtime_async(&self, request: &t__::logos::runtime_control::ShutdownRuntimeRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::ShutdownRuntimeResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::ShutdownRuntimeRequest, t__::logos::runtime_control::ShutdownRuntimeResponse>("shutdown_runtime", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `shutdown_runtime` (`logos.runtime_control.shutdown_runtime`).
    pub fn prepare_shutdown_runtime(&self, request: &t__::logos::runtime_control::ShutdownRuntimeRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::ShutdownRuntimeResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::ShutdownRuntimeRequest, t__::logos::runtime_control::ShutdownRuntimeResponse>("shutdown_runtime", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `start_module` (`logos.runtime_control.start_module`).
    pub fn start_module(&self, request: &t__::logos::runtime_control::StartModuleRequest) -> ::core::result::Result<t__::logos::runtime_control::StartModuleResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::StartModuleRequest, t__::logos::runtime_control::StartModuleResponse>("start_module", request, false, false)
    }

    /// Asynchronous future call to `start_module` (`logos.runtime_control.start_module`).
    pub fn start_module_async(&self, request: &t__::logos::runtime_control::StartModuleRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::StartModuleResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::StartModuleRequest, t__::logos::runtime_control::StartModuleResponse>("start_module", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `start_module` (`logos.runtime_control.start_module`).
    pub fn prepare_start_module(&self, request: &t__::logos::runtime_control::StartModuleRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::StartModuleResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::StartModuleRequest, t__::logos::runtime_control::StartModuleResponse>("start_module", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `stop_module` (`logos.runtime_control.stop_module`).
    pub fn stop_module(&self, request: &t__::logos::runtime_control::StopModuleRequest) -> ::core::result::Result<t__::logos::runtime_control::StopModuleResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::StopModuleRequest, t__::logos::runtime_control::StopModuleResponse>("stop_module", request, false, false)
    }

    /// Asynchronous future call to `stop_module` (`logos.runtime_control.stop_module`).
    pub fn stop_module_async(&self, request: &t__::logos::runtime_control::StopModuleRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::StopModuleResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::StopModuleRequest, t__::logos::runtime_control::StopModuleResponse>("stop_module", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `stop_module` (`logos.runtime_control.stop_module`).
    pub fn prepare_stop_module(&self, request: &t__::logos::runtime_control::StopModuleRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::StopModuleResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::StopModuleRequest, t__::logos::runtime_control::StopModuleResponse>("stop_module", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `update_configuration` (`logos.runtime_control.update_configuration`).
    pub fn update_configuration(&self, request: &t__::logos::runtime_control::UpdateConfigurationRequest) -> ::core::result::Result<t__::logos::runtime_control::UpdateConfigurationResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::UpdateConfigurationRequest, t__::logos::runtime_control::UpdateConfigurationResponse>("update_configuration", request, false, false)
    }

    /// Asynchronous future call to `update_configuration` (`logos.runtime_control.update_configuration`).
    pub fn update_configuration_async(&self, request: &t__::logos::runtime_control::UpdateConfigurationRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::UpdateConfigurationResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::UpdateConfigurationRequest, t__::logos::runtime_control::UpdateConfigurationResponse>("update_configuration", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `update_configuration` (`logos.runtime_control.update_configuration`).
    pub fn prepare_update_configuration(&self, request: &t__::logos::runtime_control::UpdateConfigurationRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::UpdateConfigurationResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::UpdateConfigurationRequest, t__::logos::runtime_control::UpdateConfigurationResponse>("update_configuration", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `update_permission_settings` (`logos.runtime_control.update_permission_settings`).
    pub fn update_permission_settings(&self, request: &t__::logos::runtime_control::UpdatePermissionSettingsRequest) -> ::core::result::Result<t__::logos::runtime_control::UpdatePermissionSettingsResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::logos::runtime_control::UpdatePermissionSettingsRequest, t__::logos::runtime_control::UpdatePermissionSettingsResponse>("update_permission_settings", request, false, false)
    }

    /// Asynchronous future call to `update_permission_settings` (`logos.runtime_control.update_permission_settings`).
    pub fn update_permission_settings_async(&self, request: &t__::logos::runtime_control::UpdatePermissionSettingsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::logos::runtime_control::UpdatePermissionSettingsResponse> {
        self.route.call_async_typed::<t__::logos::runtime_control::UpdatePermissionSettingsRequest, t__::logos::runtime_control::UpdatePermissionSettingsResponse>("update_permission_settings", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `update_permission_settings` (`logos.runtime_control.update_permission_settings`).
    pub fn prepare_update_permission_settings(&self, request: &t__::logos::runtime_control::UpdatePermissionSettingsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::logos::runtime_control::UpdatePermissionSettingsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::logos::runtime_control::UpdatePermissionSettingsRequest, t__::logos::runtime_control::UpdatePermissionSettingsResponse>("update_permission_settings", request, timeout_ms, false, false, on_done)
    }

    /// Subscribes to event `logos.runtime_control.configuration_state_changed_event` (G339 1024 delivery bound).
    pub fn subscribe_configuration_state_changed_event(&self, on_event: impl ::core::ops::Fn(t__::logos::runtime_control::ConfigurationStateChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::logos::runtime_control::ConfigurationStateChangedEvent>(on_event, on_end)
    }

    /// Subscribes to event `logos.runtime_control.execution_state_changed_event` (G339 1024 delivery bound).
    pub fn subscribe_execution_state_changed_event(&self, on_event: impl ::core::ops::Fn(t__::logos::runtime_control::ExecutionStateChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::logos::runtime_control::ExecutionStateChangedEvent>(on_event, on_end)
    }

    /// Subscribes to event `logos.runtime_control.inventory_changed_event` (G339 1024 delivery bound).
    pub fn subscribe_inventory_changed_event(&self, on_event: impl ::core::ops::Fn(t__::logos::runtime_control::InventoryChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::logos::runtime_control::InventoryChangedEvent>(on_event, on_end)
    }

    /// Subscribes to event `logos.runtime_control.module_state_changed_event` (G339 1024 delivery bound).
    pub fn subscribe_module_state_changed_event(&self, on_event: impl ::core::ops::Fn(t__::logos::runtime_control::ModuleStateChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::logos::runtime_control::ModuleStateChangedEvent>(on_event, on_end)
    }

    /// Subscribes to event `logos.runtime_control.permission_settings_changed_event` (G339 1024 delivery bound).
    pub fn subscribe_permission_settings_changed_event(&self, on_event: impl ::core::ops::Fn(t__::logos::runtime_control::PermissionSettingsChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::logos::runtime_control::PermissionSettingsChangedEvent>(on_event, on_end)
    }

    /// Subscribes to event `logos.runtime_control.route_state_changed_event` (G339 1024 delivery bound).
    pub fn subscribe_route_state_changed_event(&self, on_event: impl ::core::ops::Fn(t__::logos::runtime_control::RouteStateChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::logos::runtime_control::RouteStateChangedEvent>(on_event, on_end)
    }

}
