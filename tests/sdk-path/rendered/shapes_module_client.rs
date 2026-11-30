// shapes_module_client.rs: typed consumer client for module shapes_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of shapes_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::shapes_module_types as t__;
use ::sdk_reexport::sdk as sdk__;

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

    /// Blocking call to `pick` (`shapes.pick`).
    pub fn pick(&self, request: &t__::shapes::PickRequest) -> ::core::result::Result<t__::shapes::PickResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::shapes::PickRequest, t__::shapes::PickResponse>("pick", request, false, false)
    }

    /// Asynchronous future call to `pick` (`shapes.pick`).
    pub fn pick_async(&self, request: &t__::shapes::PickRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::shapes::PickResponse> {
        self.route.call_async_typed::<t__::shapes::PickRequest, t__::shapes::PickResponse>("pick", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `pick` (`shapes.pick`).
    pub fn prepare_pick(&self, request: &t__::shapes::PickRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::shapes::PickResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::shapes::PickRequest, t__::shapes::PickResponse>("pick", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `ping` (`shapes.ping`).
    pub fn ping(&self, request: &t__::shapes::PingRequest) -> ::core::result::Result<t__::shapes::PingResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::shapes::PingRequest, t__::shapes::PingResponse>("ping", request, false, false)
    }

    /// Asynchronous future call to `ping` (`shapes.ping`).
    pub fn ping_async(&self, request: &t__::shapes::PingRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::shapes::PingResponse> {
        self.route.call_async_typed::<t__::shapes::PingRequest, t__::shapes::PingResponse>("ping", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `ping` (`shapes.ping`).
    pub fn prepare_ping(&self, request: &t__::shapes::PingRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::shapes::PingResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::shapes::PingRequest, t__::shapes::PingResponse>("ping", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `reflect` (`shapes.reflect`).
    pub fn reflect(&self, request: &t__::shapes::ReflectRequest) -> ::core::result::Result<t__::shapes::ReflectResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::shapes::ReflectRequest, t__::shapes::ReflectResponse>("reflect", request, false, false)
    }

    /// Asynchronous future call to `reflect` (`shapes.reflect`).
    pub fn reflect_async(&self, request: &t__::shapes::ReflectRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::shapes::ReflectResponse> {
        self.route.call_async_typed::<t__::shapes::ReflectRequest, t__::shapes::ReflectResponse>("reflect", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `reflect` (`shapes.reflect`).
    pub fn prepare_reflect(&self, request: &t__::shapes::ReflectRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::shapes::ReflectResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::shapes::ReflectRequest, t__::shapes::ReflectResponse>("reflect", request, timeout_ms, false, false, on_done)
    }

}
