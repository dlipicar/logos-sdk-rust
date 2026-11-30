// sensor_module_client.rs: typed consumer client for module sensor_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of sensor_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::sensor_module_types as t__;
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

    /// Blocking call to `configure` (`sensor.control.configure`).
    pub fn configure(&self, request: &t__::sensor::control::ConfigureRequest) -> ::core::result::Result<t__::sensor::control::ConfigureResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::sensor::control::ConfigureRequest, t__::sensor::control::ConfigureResponse>("configure", request, false, false)
    }

    /// Asynchronous future call to `configure` (`sensor.control.configure`).
    pub fn configure_async(&self, request: &t__::sensor::control::ConfigureRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::sensor::control::ConfigureResponse> {
        self.route.call_async_typed::<t__::sensor::control::ConfigureRequest, t__::sensor::control::ConfigureResponse>("configure", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `configure` (`sensor.control.configure`).
    pub fn prepare_configure(&self, request: &t__::sensor::control::ConfigureRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::sensor::control::ConfigureResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::sensor::control::ConfigureRequest, t__::sensor::control::ConfigureResponse>("configure", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `snapshot` (`metrics_provider.snapshot`).
    pub fn snapshot(&self, request: &t__::metrics_provider::SnapshotRequest) -> ::core::result::Result<t__::metrics_provider::SnapshotResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::metrics_provider::SnapshotRequest, t__::metrics_provider::SnapshotResponse>("snapshot", request, false, false)
    }

    /// Asynchronous future call to `snapshot` (`metrics_provider.snapshot`).
    pub fn snapshot_async(&self, request: &t__::metrics_provider::SnapshotRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::metrics_provider::SnapshotResponse> {
        self.route.call_async_typed::<t__::metrics_provider::SnapshotRequest, t__::metrics_provider::SnapshotResponse>("snapshot", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `snapshot` (`metrics_provider.snapshot`).
    pub fn prepare_snapshot(&self, request: &t__::metrics_provider::SnapshotRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::metrics_provider::SnapshotResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::metrics_provider::SnapshotRequest, t__::metrics_provider::SnapshotResponse>("snapshot", request, timeout_ms, false, false, on_done)
    }

}
