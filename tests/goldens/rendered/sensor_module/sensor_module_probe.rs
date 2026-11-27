// sensor_module_probe.rs: the Rust side of the sensor_module layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of sensor_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::sensor_module_types as t__;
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
    w__(&mut o__, format!("typedef {} {} {}", "logos_metrics_types_Counter_t", size_of::<t__::C::logos_metrics_types_Counter_t>(), align_of::<t__::C::logos_metrics_types_Counter_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_sensor_NS_control_Settings_t", size_of::<t__::C::logos_sensor_NS_control_Settings_t>(), align_of::<t__::C::logos_sensor_NS_control_Settings_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_sensor_NS_control_Settings_t", "kind", offset_of!(t__::C::logos_sensor_NS_control_Settings_t, kind), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_sensor_NS_control_Settings_t", "limit", offset_of!(t__::C::logos_sensor_NS_control_Settings_t, limit), size_of::<t__::C::logos_metrics_types_Counter_t>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("sensor.control.configure_request", &t__::sensor::control::S__ConfigureRequest, sdk__::typed::round_trip::<t__::sensor::control::ConfigureRequest>),
    ("sensor.control.configure_response", &t__::sensor::control::S__ConfigureResponse, sdk__::typed::round_trip::<t__::sensor::control::ConfigureResponse>),
    ("sensor.control.settings", &t__::sensor::control::S__Settings, sdk__::typed::round_trip::<t__::sensor::control::Settings>),
    ("metrics_provider.snapshot_request", &t__::metrics_provider::S__SnapshotRequest, sdk__::typed::round_trip::<t__::metrics_provider::SnapshotRequest>),
    ("metrics_provider.snapshot_response", &t__::metrics_provider::S__SnapshotResponse, sdk__::typed::round_trip::<t__::metrics_provider::SnapshotResponse>),
    ("metrics_types.counter", &t__::metrics_types::S__Counter, sdk__::typed::round_trip::<t__::metrics_types::Counter>),
];
