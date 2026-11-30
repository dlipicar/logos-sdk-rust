// fetch_fake_module_client.rs: typed consumer client for module fetch_fake_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of fetch_fake_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::fetch_fake_module_types as t__;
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

    /// Blocking call to `fetch_readiness` (`lcn.storage_fetch.fetch_readiness`).
    pub fn fetch_readiness(&self, request: &t__::lcn::storage_fetch::FetchReadinessRequest) -> ::core::result::Result<t__::lcn::storage_fetch::FetchReadinessResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lcn::storage_fetch::FetchReadinessRequest, t__::lcn::storage_fetch::FetchReadinessResponse>("fetch_readiness", request, false, false)
    }

    /// Asynchronous future call to `fetch_readiness` (`lcn.storage_fetch.fetch_readiness`).
    pub fn fetch_readiness_async(&self, request: &t__::lcn::storage_fetch::FetchReadinessRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lcn::storage_fetch::FetchReadinessResponse> {
        self.route.call_async_typed::<t__::lcn::storage_fetch::FetchReadinessRequest, t__::lcn::storage_fetch::FetchReadinessResponse>("fetch_readiness", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `fetch_readiness` (`lcn.storage_fetch.fetch_readiness`).
    pub fn prepare_fetch_readiness(&self, request: &t__::lcn::storage_fetch::FetchReadinessRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lcn::storage_fetch::FetchReadinessResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lcn::storage_fetch::FetchReadinessRequest, t__::lcn::storage_fetch::FetchReadinessResponse>("fetch_readiness", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `read_object` (`lcn.storage_fetch.read_object`).
    pub fn read_object(&self, request: &t__::lcn::storage_fetch::ReadObjectRequest) -> ::core::result::Result<t__::lcn::storage_fetch::ReadObjectResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lcn::storage_fetch::ReadObjectRequest, t__::lcn::storage_fetch::ReadObjectResponse>("read_object", request, false, false)
    }

    /// Asynchronous future call to `read_object` (`lcn.storage_fetch.read_object`).
    pub fn read_object_async(&self, request: &t__::lcn::storage_fetch::ReadObjectRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lcn::storage_fetch::ReadObjectResponse> {
        self.route.call_async_typed::<t__::lcn::storage_fetch::ReadObjectRequest, t__::lcn::storage_fetch::ReadObjectResponse>("read_object", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `read_object` (`lcn.storage_fetch.read_object`).
    pub fn prepare_read_object(&self, request: &t__::lcn::storage_fetch::ReadObjectRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lcn::storage_fetch::ReadObjectResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lcn::storage_fetch::ReadObjectRequest, t__::lcn::storage_fetch::ReadObjectResponse>("read_object", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `set_fault` (`fetch_fake.set_fault`).
    pub fn set_fault(&self, request: &t__::fetch_fake::SetFaultRequest) -> ::core::result::Result<t__::fetch_fake::SetFaultResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::fetch_fake::SetFaultRequest, t__::fetch_fake::SetFaultResponse>("set_fault", request, false, false)
    }

    /// Asynchronous future call to `set_fault` (`fetch_fake.set_fault`).
    pub fn set_fault_async(&self, request: &t__::fetch_fake::SetFaultRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::fetch_fake::SetFaultResponse> {
        self.route.call_async_typed::<t__::fetch_fake::SetFaultRequest, t__::fetch_fake::SetFaultResponse>("set_fault", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `set_fault` (`fetch_fake.set_fault`).
    pub fn prepare_set_fault(&self, request: &t__::fetch_fake::SetFaultRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::fetch_fake::SetFaultResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::fetch_fake::SetFaultRequest, t__::fetch_fake::SetFaultResponse>("set_fault", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `set_readiness` (`fetch_fake.set_readiness`).
    pub fn set_readiness(&self, request: &t__::fetch_fake::SetReadinessRequest) -> ::core::result::Result<t__::fetch_fake::SetReadinessResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::fetch_fake::SetReadinessRequest, t__::fetch_fake::SetReadinessResponse>("set_readiness", request, false, false)
    }

    /// Asynchronous future call to `set_readiness` (`fetch_fake.set_readiness`).
    pub fn set_readiness_async(&self, request: &t__::fetch_fake::SetReadinessRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::fetch_fake::SetReadinessResponse> {
        self.route.call_async_typed::<t__::fetch_fake::SetReadinessRequest, t__::fetch_fake::SetReadinessResponse>("set_readiness", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `set_readiness` (`fetch_fake.set_readiness`).
    pub fn prepare_set_readiness(&self, request: &t__::fetch_fake::SetReadinessRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::fetch_fake::SetReadinessResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::fetch_fake::SetReadinessRequest, t__::fetch_fake::SetReadinessResponse>("set_readiness", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `stat_object` (`lcn.storage_fetch.stat_object`).
    pub fn stat_object(&self, request: &t__::lcn::storage_fetch::StatObjectRequest) -> ::core::result::Result<t__::lcn::storage_fetch::StatObjectResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lcn::storage_fetch::StatObjectRequest, t__::lcn::storage_fetch::StatObjectResponse>("stat_object", request, false, false)
    }

    /// Asynchronous future call to `stat_object` (`lcn.storage_fetch.stat_object`).
    pub fn stat_object_async(&self, request: &t__::lcn::storage_fetch::StatObjectRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lcn::storage_fetch::StatObjectResponse> {
        self.route.call_async_typed::<t__::lcn::storage_fetch::StatObjectRequest, t__::lcn::storage_fetch::StatObjectResponse>("stat_object", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `stat_object` (`lcn.storage_fetch.stat_object`).
    pub fn prepare_stat_object(&self, request: &t__::lcn::storage_fetch::StatObjectRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lcn::storage_fetch::StatObjectResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lcn::storage_fetch::StatObjectRequest, t__::lcn::storage_fetch::StatObjectResponse>("stat_object", request, timeout_ms, false, false, on_done)
    }

    /// Subscribes to event `lcn.storage_fetch.fetch_readiness_changed_event` (G339 1024 delivery bound).
    pub fn subscribe_fetch_readiness_changed_event(&self, on_event: impl ::core::ops::Fn(t__::lcn::storage_fetch::FetchReadinessChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::lcn::storage_fetch::FetchReadinessChangedEvent>(on_event, on_end)
    }

}
