// conform_probe_module_client.rs: typed consumer client for module conform_probe_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of conform_probe_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::conform_probe_module_types as t__;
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

    /// Blocking call to `capabilities` (`conform_probe.capabilities`).
    pub fn capabilities(&self, request: &t__::conform_probe::CapabilitiesRequest) -> ::core::result::Result<t__::conform_probe::CapabilitiesResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::conform_probe::CapabilitiesRequest, t__::conform_probe::CapabilitiesResponse>("capabilities", request, false, false)
    }

    /// Asynchronous future call to `capabilities` (`conform_probe.capabilities`).
    pub fn capabilities_async(&self, request: &t__::conform_probe::CapabilitiesRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::conform_probe::CapabilitiesResponse> {
        self.route.call_async_typed::<t__::conform_probe::CapabilitiesRequest, t__::conform_probe::CapabilitiesResponse>("capabilities", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `capabilities` (`conform_probe.capabilities`).
    pub fn prepare_capabilities(&self, request: &t__::conform_probe::CapabilitiesRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::conform_probe::CapabilitiesResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::conform_probe::CapabilitiesRequest, t__::conform_probe::CapabilitiesResponse>("capabilities", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `counts` (`conform_probe.counts`).
    pub fn counts(&self, request: &t__::conform_probe::CountsRequest) -> ::core::result::Result<t__::conform_probe::CountsResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::conform_probe::CountsRequest, t__::conform_probe::CountsResponse>("counts", request, false, false)
    }

    /// Asynchronous future call to `counts` (`conform_probe.counts`).
    pub fn counts_async(&self, request: &t__::conform_probe::CountsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::conform_probe::CountsResponse> {
        self.route.call_async_typed::<t__::conform_probe::CountsRequest, t__::conform_probe::CountsResponse>("counts", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `counts` (`conform_probe.counts`).
    pub fn prepare_counts(&self, request: &t__::conform_probe::CountsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::conform_probe::CountsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::conform_probe::CountsRequest, t__::conform_probe::CountsResponse>("counts", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `hold_gate` (`conform_probe.hold_gate`).
    pub fn hold_gate(&self, request: &t__::conform_probe::HoldGateRequest) -> ::core::result::Result<t__::conform_probe::HoldGateResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::conform_probe::HoldGateRequest, t__::conform_probe::HoldGateResponse>("hold_gate", request, false, false)
    }

    /// Asynchronous future call to `hold_gate` (`conform_probe.hold_gate`).
    pub fn hold_gate_async(&self, request: &t__::conform_probe::HoldGateRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::conform_probe::HoldGateResponse> {
        self.route.call_async_typed::<t__::conform_probe::HoldGateRequest, t__::conform_probe::HoldGateResponse>("hold_gate", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `hold_gate` (`conform_probe.hold_gate`).
    pub fn prepare_hold_gate(&self, request: &t__::conform_probe::HoldGateRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::conform_probe::HoldGateResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::conform_probe::HoldGateRequest, t__::conform_probe::HoldGateResponse>("hold_gate", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `lane_job` (`conform_probe.lane_job`).
    pub fn lane_job(&self, request: &t__::conform_probe::LaneJobRequest) -> ::core::result::Result<t__::conform_probe::LaneJobResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::conform_probe::LaneJobRequest, t__::conform_probe::LaneJobResponse>("lane_job", request, false, false)
    }

    /// Asynchronous future call to `lane_job` (`conform_probe.lane_job`).
    pub fn lane_job_async(&self, request: &t__::conform_probe::LaneJobRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::conform_probe::LaneJobResponse> {
        self.route.call_async_typed::<t__::conform_probe::LaneJobRequest, t__::conform_probe::LaneJobResponse>("lane_job", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `lane_job` (`conform_probe.lane_job`).
    pub fn prepare_lane_job(&self, request: &t__::conform_probe::LaneJobRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::conform_probe::LaneJobResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::conform_probe::LaneJobRequest, t__::conform_probe::LaneJobResponse>("lane_job", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `publish_burst` (`conform_probe.publish_burst`).
    pub fn publish_burst(&self, request: &t__::conform_probe::PublishBurstRequest) -> ::core::result::Result<t__::conform_probe::PublishBurstResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::conform_probe::PublishBurstRequest, t__::conform_probe::PublishBurstResponse>("publish_burst", request, false, false)
    }

    /// Asynchronous future call to `publish_burst` (`conform_probe.publish_burst`).
    pub fn publish_burst_async(&self, request: &t__::conform_probe::PublishBurstRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::conform_probe::PublishBurstResponse> {
        self.route.call_async_typed::<t__::conform_probe::PublishBurstRequest, t__::conform_probe::PublishBurstResponse>("publish_burst", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `publish_burst` (`conform_probe.publish_burst`).
    pub fn prepare_publish_burst(&self, request: &t__::conform_probe::PublishBurstRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::conform_probe::PublishBurstResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::conform_probe::PublishBurstRequest, t__::conform_probe::PublishBurstResponse>("publish_burst", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `release_gate` (`conform_probe.release_gate`).
    pub fn release_gate(&self, request: &t__::conform_probe::ReleaseGateRequest) -> ::core::result::Result<t__::conform_probe::ReleaseGateResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::conform_probe::ReleaseGateRequest, t__::conform_probe::ReleaseGateResponse>("release_gate", request, false, false)
    }

    /// Asynchronous future call to `release_gate` (`conform_probe.release_gate`).
    pub fn release_gate_async(&self, request: &t__::conform_probe::ReleaseGateRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::conform_probe::ReleaseGateResponse> {
        self.route.call_async_typed::<t__::conform_probe::ReleaseGateRequest, t__::conform_probe::ReleaseGateResponse>("release_gate", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `release_gate` (`conform_probe.release_gate`).
    pub fn prepare_release_gate(&self, request: &t__::conform_probe::ReleaseGateRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::conform_probe::ReleaseGateResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::conform_probe::ReleaseGateRequest, t__::conform_probe::ReleaseGateResponse>("release_gate", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `trigger_panic` (`conform_probe.trigger_panic`).
    pub fn trigger_panic(&self, request: &t__::conform_probe::TriggerPanicRequest) -> ::core::result::Result<t__::conform_probe::TriggerPanicResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::conform_probe::TriggerPanicRequest, t__::conform_probe::TriggerPanicResponse>("trigger_panic", request, false, false)
    }

    /// Asynchronous future call to `trigger_panic` (`conform_probe.trigger_panic`).
    pub fn trigger_panic_async(&self, request: &t__::conform_probe::TriggerPanicRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::conform_probe::TriggerPanicResponse> {
        self.route.call_async_typed::<t__::conform_probe::TriggerPanicRequest, t__::conform_probe::TriggerPanicResponse>("trigger_panic", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `trigger_panic` (`conform_probe.trigger_panic`).
    pub fn prepare_trigger_panic(&self, request: &t__::conform_probe::TriggerPanicRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::conform_probe::TriggerPanicResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::conform_probe::TriggerPanicRequest, t__::conform_probe::TriggerPanicResponse>("trigger_panic", request, timeout_ms, false, false, on_done)
    }

    /// Subscribes to event `conform_probe.burst_event` (G339 1024 delivery bound).
    pub fn subscribe_burst_event(&self, on_event: impl ::core::ops::Fn(t__::conform_probe::BurstEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::conform_probe::BurstEvent>(on_event, on_end)
    }

}
