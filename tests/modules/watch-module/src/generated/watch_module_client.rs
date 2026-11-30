// watch_module_client.rs: typed consumer client for module watch_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of watch_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::watch_module_types as t__;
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

    /// Blocking call to `probe` (`watch.probe`).
    pub fn probe(&self, request: &t__::watch::ProbeRequest) -> ::core::result::Result<t__::watch::ProbeResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::watch::ProbeRequest, t__::watch::ProbeResponse>("probe", request, false, false)
    }

    /// Asynchronous future call to `probe` (`watch.probe`).
    pub fn probe_async(&self, request: &t__::watch::ProbeRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::watch::ProbeResponse> {
        self.route.call_async_typed::<t__::watch::ProbeRequest, t__::watch::ProbeResponse>("probe", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `probe` (`watch.probe`).
    pub fn prepare_probe(&self, request: &t__::watch::ProbeRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::watch::ProbeResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::watch::ProbeRequest, t__::watch::ProbeResponse>("probe", request, timeout_ms, false, false, on_done)
    }

}
