// conform_probe_module_probe.rs: the Rust side of the conform_probe_module layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of conform_probe_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::conform_probe_module_types as t__;
use ::logos_sdk as sdk__;

fn w__(o: &mut ::std::string::String, line: ::std::string::String) {
    o.push_str(&line);
    o.push('\n');
}

/// The figures the C probe prints, in its order.
#[rustfmt::skip]
pub fn layout() -> ::std::string::String {
    use ::core::mem::{align_of, offset_of, size_of};
    let mut o__ = ::std::string::String::new();
    w__(&mut o__, format!("typedef {} {} {}", "logos_bstr_size_0_262144_t", size_of::<t__::C::logos_bstr_size_0_262144_t>(), align_of::<t__::C::logos_bstr_size_0_262144_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_conform_probe_Burst_event_t", size_of::<t__::C::logos_conform_probe_Burst_event_t>(), align_of::<t__::C::logos_conform_probe_Burst_event_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_conform_probe_Burst_event_t", "data", offset_of!(t__::C::logos_conform_probe_Burst_event_t, data), size_of::<t__::C::logos_bstr_size_0_262144_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_conform_probe_Burst_event_t", "data_len", offset_of!(t__::C::logos_conform_probe_Burst_event_t, data_len), size_of::<usize>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_conform_probe_Burst_event_t", "seq", offset_of!(t__::C::logos_conform_probe_Burst_event_t, seq), size_of::<u64>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_conform_probe_Lane_kind_KIND_t", size_of::<t__::C::logos_conform_probe_Lane_kind_KIND_t>(), align_of::<t__::C::logos_conform_probe_Lane_kind_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Lane_kind_CASE_Refuse", t__::C::LOGOS_ARM_conform_probe_Lane_kind_CASE_Refuse));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Lane_kind_CASE_Wait", t__::C::LOGOS_ARM_conform_probe_Lane_kind_CASE_Wait));
    w__(&mut o__, format!("struct {} {} {}", "logos_conform_probe_Lane_kind_t", size_of::<t__::C::logos_conform_probe_Lane_kind_t>(), align_of::<t__::C::logos_conform_probe_Lane_kind_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_conform_probe_Lane_kind_t", "kind", offset_of!(t__::C::logos_conform_probe_Lane_kind_t, kind), size_of::<t__::C::logos_conform_probe_Lane_kind_KIND_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_conform_probe_Mode_KIND_t", size_of::<t__::C::logos_conform_probe_Mode_KIND_t>(), align_of::<t__::C::logos_conform_probe_Mode_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Mode_CASE_Confined", t__::C::LOGOS_ARM_conform_probe_Mode_CASE_Confined));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Mode_CASE_Shared", t__::C::LOGOS_ARM_conform_probe_Mode_CASE_Shared));
    w__(&mut o__, format!("struct {} {} {}", "logos_conform_probe_Mode_t", size_of::<t__::C::logos_conform_probe_Mode_t>(), align_of::<t__::C::logos_conform_probe_Mode_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_conform_probe_Mode_t", "kind", offset_of!(t__::C::logos_conform_probe_Mode_t, kind), size_of::<t__::C::logos_conform_probe_Mode_KIND_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_conform_probe_Panic_where_KIND_t", size_of::<t__::C::logos_conform_probe_Panic_where_KIND_t>(), align_of::<t__::C::logos_conform_probe_Panic_where_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Panic_where_CASE_Async", t__::C::LOGOS_ARM_conform_probe_Panic_where_CASE_Async));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Panic_where_CASE_End_callback", t__::C::LOGOS_ARM_conform_probe_Panic_where_CASE_End_callback));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Panic_where_CASE_Handler", t__::C::LOGOS_ARM_conform_probe_Panic_where_CASE_Handler));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Panic_where_CASE_Lane", t__::C::LOGOS_ARM_conform_probe_Panic_where_CASE_Lane));
    w__(&mut o__, format!("struct {} {} {}", "logos_conform_probe_Panic_where_t", size_of::<t__::C::logos_conform_probe_Panic_where_t>(), align_of::<t__::C::logos_conform_probe_Panic_where_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_conform_probe_Panic_where_t", "kind", offset_of!(t__::C::logos_conform_probe_Panic_where_t, kind), size_of::<t__::C::logos_conform_probe_Panic_where_KIND_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_conform_probe_Probe_kind_KIND_t", size_of::<t__::C::logos_conform_probe_Probe_kind_KIND_t>(), align_of::<t__::C::logos_conform_probe_Probe_kind_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Consumer", t__::C::LOGOS_ARM_conform_probe_Probe_kind_CASE_Consumer));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Counts", t__::C::LOGOS_ARM_conform_probe_Probe_kind_CASE_Counts));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Fatal", t__::C::LOGOS_ARM_conform_probe_Probe_kind_CASE_Fatal));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Gate", t__::C::LOGOS_ARM_conform_probe_Probe_kind_CASE_Gate));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Lane", t__::C::LOGOS_ARM_conform_probe_Probe_kind_CASE_Lane));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Panic", t__::C::LOGOS_ARM_conform_probe_Probe_kind_CASE_Panic));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Publish", t__::C::LOGOS_ARM_conform_probe_Probe_kind_CASE_Publish));
    w__(&mut o__, format!("struct {} {} {}", "logos_conform_probe_Probe_kind_t", size_of::<t__::C::logos_conform_probe_Probe_kind_t>(), align_of::<t__::C::logos_conform_probe_Probe_kind_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_conform_probe_Probe_kind_t", "kind", offset_of!(t__::C::logos_conform_probe_Probe_kind_t, kind), size_of::<t__::C::logos_conform_probe_Probe_kind_KIND_t>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("conform_probe.burst_event", &t__::conform_probe::S__BurstEvent, sdk__::typed::round_trip::<t__::conform_probe::BurstEvent>),
    ("conform_probe.capabilities_request", &t__::conform_probe::S__CapabilitiesRequest, sdk__::typed::round_trip::<t__::conform_probe::CapabilitiesRequest>),
    ("conform_probe.capabilities_response", &t__::conform_probe::S__CapabilitiesResponse, sdk__::typed::round_trip::<t__::conform_probe::CapabilitiesResponse>),
    ("conform_probe.counts_request", &t__::conform_probe::S__CountsRequest, sdk__::typed::round_trip::<t__::conform_probe::CountsRequest>),
    ("conform_probe.counts_response", &t__::conform_probe::S__CountsResponse, sdk__::typed::round_trip::<t__::conform_probe::CountsResponse>),
    ("conform_probe.hold_gate_request", &t__::conform_probe::S__HoldGateRequest, sdk__::typed::round_trip::<t__::conform_probe::HoldGateRequest>),
    ("conform_probe.hold_gate_response", &t__::conform_probe::S__HoldGateResponse, sdk__::typed::round_trip::<t__::conform_probe::HoldGateResponse>),
    ("conform_probe.lane_job_request", &t__::conform_probe::S__LaneJobRequest, sdk__::typed::round_trip::<t__::conform_probe::LaneJobRequest>),
    ("conform_probe.lane_job_response", &t__::conform_probe::S__LaneJobResponse, sdk__::typed::round_trip::<t__::conform_probe::LaneJobResponse>),
    ("conform_probe.lane_kind", &t__::conform_probe::S__LaneKind, sdk__::typed::round_trip::<t__::conform_probe::LaneKind>),
    ("conform_probe.mode", &t__::conform_probe::S__Mode, sdk__::typed::round_trip::<t__::conform_probe::Mode>),
    ("conform_probe.panic_where", &t__::conform_probe::S__PanicWhere, sdk__::typed::round_trip::<t__::conform_probe::PanicWhere>),
    ("conform_probe.probe_kind", &t__::conform_probe::S__ProbeKind, sdk__::typed::round_trip::<t__::conform_probe::ProbeKind>),
    ("conform_probe.publish_burst_request", &t__::conform_probe::S__PublishBurstRequest, sdk__::typed::round_trip::<t__::conform_probe::PublishBurstRequest>),
    ("conform_probe.publish_burst_response", &t__::conform_probe::S__PublishBurstResponse, sdk__::typed::round_trip::<t__::conform_probe::PublishBurstResponse>),
    ("conform_probe.release_gate_request", &t__::conform_probe::S__ReleaseGateRequest, sdk__::typed::round_trip::<t__::conform_probe::ReleaseGateRequest>),
    ("conform_probe.release_gate_response", &t__::conform_probe::S__ReleaseGateResponse, sdk__::typed::round_trip::<t__::conform_probe::ReleaseGateResponse>),
    ("conform_probe.trigger_panic_request", &t__::conform_probe::S__TriggerPanicRequest, sdk__::typed::round_trip::<t__::conform_probe::TriggerPanicRequest>),
    ("conform_probe.trigger_panic_response", &t__::conform_probe::S__TriggerPanicResponse, sdk__::typed::round_trip::<t__::conform_probe::TriggerPanicResponse>),
];
