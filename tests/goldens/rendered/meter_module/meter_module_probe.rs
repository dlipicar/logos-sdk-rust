// meter_module_probe.rs: the Rust side of the meter_module layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of meter_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::meter_module_types as t__;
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
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_64_t", size_of::<t__::C::logos_tstr_size_1_64_t>(), align_of::<t__::C::logos_tstr_size_1_64_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_meter_Changed_event_t", size_of::<t__::C::logos_meter_Changed_event_t>(), align_of::<t__::C::logos_meter_Changed_event_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_meter_Changed_event_t", "value", offset_of!(t__::C::logos_meter_Changed_event_t, value), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_meter_Reading_t", size_of::<t__::C::logos_meter_Reading_t>(), align_of::<t__::C::logos_meter_Reading_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_meter_Reading_t", "has_label", offset_of!(t__::C::logos_meter_Reading_t, has_label), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_meter_Reading_t", "label", offset_of!(t__::C::logos_meter_Reading_t, label), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_meter_Reading_t", "value", offset_of!(t__::C::logos_meter_Reading_t, value), size_of::<u64>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("meter.changed_event", &t__::meter::S__ChangedEvent, sdk__::typed::round_trip::<t__::meter::ChangedEvent>),
    ("meter.read_request", &t__::meter::S__ReadRequest, sdk__::typed::round_trip::<t__::meter::ReadRequest>),
    ("meter.read_response", &t__::meter::S__ReadResponse, sdk__::typed::round_trip::<t__::meter::ReadResponse>),
    ("meter.reading", &t__::meter::S__Reading, sdk__::typed::round_trip::<t__::meter::Reading>),
];
