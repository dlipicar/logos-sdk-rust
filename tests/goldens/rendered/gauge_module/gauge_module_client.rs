// gauge_module_client.rs: typed consumer client for module gauge_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of gauge_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::gauge_module_types as t__;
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

    /// Subscribes to event `gauge.alarm_event` (G339 1024 delivery bound).
    pub fn subscribe_alarm_event(&self, on_event: impl ::core::ops::Fn(t__::gauge::AlarmEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::gauge::AlarmEvent>(on_event, on_end)
    }

    /// Subscribes to event `gauge.level_event` (G339 1024 delivery bound).
    pub fn subscribe_level_event(&self, on_event: impl ::core::ops::Fn(t__::gauge::LevelEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::gauge::LevelEvent>(on_event, on_end)
    }

}
