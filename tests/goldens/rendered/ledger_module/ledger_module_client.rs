// ledger_module_client.rs: typed consumer client for module ledger_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of ledger_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::ledger_module_types as t__;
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

    /// Blocking call to `post` (`ledger.post`).
    pub fn post(&self, request: &t__::ledger::PostRequest) -> ::core::result::Result<t__::ledger::PostResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::ledger::PostRequest, t__::ledger::PostResponse>("post", request, false, false)
    }

    /// Asynchronous future call to `post` (`ledger.post`).
    pub fn post_async(&self, request: &t__::ledger::PostRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::ledger::PostResponse> {
        self.route.call_async_typed::<t__::ledger::PostRequest, t__::ledger::PostResponse>("post", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `post` (`ledger.post`).
    pub fn prepare_post(&self, request: &t__::ledger::PostRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::ledger::PostResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::ledger::PostRequest, t__::ledger::PostResponse>("post", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `probe` (`ledger.probe`).
    pub fn probe(&self, request: &t__::ledger::ProbeRequest) -> ::core::result::Result<t__::ledger::ProbeResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::ledger::ProbeRequest, t__::ledger::ProbeResponse>("probe", request, false, false)
    }

    /// Asynchronous future call to `probe` (`ledger.probe`).
    pub fn probe_async(&self, request: &t__::ledger::ProbeRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::ledger::ProbeResponse> {
        self.route.call_async_typed::<t__::ledger::ProbeRequest, t__::ledger::ProbeResponse>("probe", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `probe` (`ledger.probe`).
    pub fn prepare_probe(&self, request: &t__::ledger::ProbeRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::ledger::ProbeResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::ledger::ProbeRequest, t__::ledger::ProbeResponse>("probe", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `seal` (`ledger.seal`).
    pub fn seal(&self, request: &sdk__::wipe::Sensitive<t__::ledger::SealRequest>) -> ::core::result::Result<sdk__::wipe::Sensitive<t__::ledger::SealResponse>, sdk__::failure::Failure> {
        self.route.call_typed::<t__::ledger::SealRequest, t__::ledger::SealResponse>("seal", request.expose(), true, true).map(sdk__::wipe::Sensitive::new)
    }

    /// Asynchronous future call to `seal` (`ledger.seal`).
    pub fn seal_async(&self, request: &sdk__::wipe::Sensitive<t__::ledger::SealRequest>, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<sdk__::wipe::Sensitive<t__::ledger::SealResponse>> {
        self.route.call_async_sensitive::<t__::ledger::SealRequest, t__::ledger::SealResponse>("seal", request.expose(), timeout_ms, true)
    }

    /// Prepares an asynchronous callback call to `seal` (`ledger.seal`).
    pub fn prepare_seal(&self, request: &sdk__::wipe::Sensitive<t__::ledger::SealRequest>, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<sdk__::wipe::Sensitive<t__::ledger::SealResponse>, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::ledger::SealRequest, t__::ledger::SealResponse>("seal", request.expose(), timeout_ms, true, true, move |r__| on_done(r__.map(sdk__::wipe::Sensitive::new)))
    }

    /// Blocking call to `wait` (`ledger.wait`).
    pub fn wait(&self, request: &t__::ledger::WaitRequest) -> ::core::result::Result<t__::ledger::WaitResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::ledger::WaitRequest, t__::ledger::WaitResponse>("wait", request, false, false)
    }

    /// Asynchronous future call to `wait` (`ledger.wait`).
    pub fn wait_async(&self, request: &t__::ledger::WaitRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::ledger::WaitResponse> {
        self.route.call_async_typed::<t__::ledger::WaitRequest, t__::ledger::WaitResponse>("wait", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `wait` (`ledger.wait`).
    pub fn prepare_wait(&self, request: &t__::ledger::WaitRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::ledger::WaitResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::ledger::WaitRequest, t__::ledger::WaitResponse>("wait", request, timeout_ms, false, false, on_done)
    }

    /// Subscribes to event `ledger.posted_event` (G339 1024 delivery bound).
    pub fn subscribe_posted_event(&self, on_event: impl ::core::ops::Fn(t__::ledger::PostedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::ledger::PostedEvent>(on_event, on_end)
    }

}
