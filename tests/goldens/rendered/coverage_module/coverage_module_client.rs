// coverage_module_client.rs: typed consumer client for module coverage_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of coverage_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::coverage_module_types as t__;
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

    /// Blocking call to `mark` (`coverage.mark`).
    pub fn mark(&self, request: &sdk__::wipe::Sensitive<t__::coverage::MarkRequest>) -> ::core::result::Result<t__::coverage::MarkResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::coverage::MarkRequest, t__::coverage::MarkResponse>("mark", request.expose(), true, false)
    }

    /// Asynchronous future call to `mark` (`coverage.mark`).
    pub fn mark_async(&self, request: &sdk__::wipe::Sensitive<t__::coverage::MarkRequest>, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::coverage::MarkResponse> {
        self.route.call_async_typed::<t__::coverage::MarkRequest, t__::coverage::MarkResponse>("mark", request.expose(), timeout_ms, true, false)
    }

    /// Prepares an asynchronous callback call to `mark` (`coverage.mark`).
    pub fn prepare_mark(&self, request: &sdk__::wipe::Sensitive<t__::coverage::MarkRequest>, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::coverage::MarkResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::coverage::MarkRequest, t__::coverage::MarkResponse>("mark", request.expose(), timeout_ms, true, false, on_done)
    }

}
