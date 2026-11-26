// gauge_module_probe.rs: the Rust side of the gauge_module layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of gauge_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::gauge_module_types as t__;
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
    w__(&mut o__, format!("struct {} {} {}", "logos_gauge_Alarm_event_t", size_of::<t__::C::logos_gauge_Alarm_event_t>(), align_of::<t__::C::logos_gauge_Alarm_event_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_gauge_Alarm_event_t", "bound", offset_of!(t__::C::logos_gauge_Alarm_event_t, bound), size_of::<u64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_gauge_Alarm_event_t", "level", offset_of!(t__::C::logos_gauge_Alarm_event_t, level), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_gauge_Level_event_t", size_of::<t__::C::logos_gauge_Level_event_t>(), align_of::<t__::C::logos_gauge_Level_event_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_gauge_Level_event_t", "level", offset_of!(t__::C::logos_gauge_Level_event_t, level), size_of::<u64>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("gauge.alarm_event", &t__::gauge::S__AlarmEvent, sdk__::typed::round_trip::<t__::gauge::AlarmEvent>),
    ("gauge.level_event", &t__::gauge::S__LevelEvent, sdk__::typed::round_trip::<t__::gauge::LevelEvent>),
];
