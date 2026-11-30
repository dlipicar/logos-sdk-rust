// meter_module_client.rs: typed consumer client for module meter_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of meter_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::meter_module_types as t__;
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

    /// Blocking call to `read` (`meter.read`).
    pub fn read(&self, request: &t__::meter::ReadRequest) -> ::core::result::Result<t__::meter::ReadResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::meter::ReadRequest, t__::meter::ReadResponse>("read", request, false, false)
    }

    /// Asynchronous future call to `read` (`meter.read`).
    pub fn read_async(&self, request: &t__::meter::ReadRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::meter::ReadResponse> {
        self.route.call_async_typed::<t__::meter::ReadRequest, t__::meter::ReadResponse>("read", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `read` (`meter.read`).
    pub fn prepare_read(&self, request: &t__::meter::ReadRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::meter::ReadResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::meter::ReadRequest, t__::meter::ReadResponse>("read", request, timeout_ms, false, false, on_done)
    }

    /// Subscribes to event `meter.changed_event` (G339 1024 delivery bound).
    pub fn subscribe_changed_event(&self, on_event: impl ::core::ops::Fn(t__::meter::ChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::meter::ChangedEvent>(on_event, on_end)
    }

}
