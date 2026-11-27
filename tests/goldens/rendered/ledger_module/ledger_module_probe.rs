// ledger_module_probe.rs: the Rust side of the ledger_module layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of ledger_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::ledger_module_types as t__;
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
    w__(&mut o__, format!("typedef {} {} {}", "logos_bstr_size_1_256_t", size_of::<t__::C::logos_bstr_size_1_256_t>(), align_of::<t__::C::logos_bstr_size_1_256_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_0_256_t", size_of::<t__::C::logos_tstr_size_0_256_t>(), align_of::<t__::C::logos_tstr_size_0_256_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_64_t", size_of::<t__::C::logos_tstr_size_1_64_t>(), align_of::<t__::C::logos_tstr_size_1_64_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_ledger_Posted_event_t", size_of::<t__::C::logos_ledger_Posted_event_t>(), align_of::<t__::C::logos_ledger_Posted_event_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_ledger_Posted_event_t", "key", offset_of!(t__::C::logos_ledger_Posted_event_t, key), size_of::<t__::C::logos_tstr_size_1_64_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_ledger_Posted_event_t", "total", offset_of!(t__::C::logos_ledger_Posted_event_t, total), size_of::<u64>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("ledger.post_request", &t__::ledger::S__PostRequest, sdk__::typed::round_trip::<t__::ledger::PostRequest>),
    ("ledger.post_response", &t__::ledger::S__PostResponse, sdk__::typed::round_trip::<t__::ledger::PostResponse>),
    ("ledger.posted_event", &t__::ledger::S__PostedEvent, sdk__::typed::round_trip::<t__::ledger::PostedEvent>),
    ("ledger.probe_request", &t__::ledger::S__ProbeRequest, sdk__::typed::round_trip::<t__::ledger::ProbeRequest>),
    ("ledger.probe_response", &t__::ledger::S__ProbeResponse, sdk__::typed::round_trip::<t__::ledger::ProbeResponse>),
    ("ledger.seal_request", &t__::ledger::S__SealRequest, sdk__::typed::round_trip::<t__::ledger::SealRequest>),
    ("ledger.seal_response", &t__::ledger::S__SealResponse, sdk__::typed::round_trip::<t__::ledger::SealResponse>),
    ("ledger.wait_request", &t__::ledger::S__WaitRequest, sdk__::typed::round_trip::<t__::ledger::WaitRequest>),
    ("ledger.wait_response", &t__::ledger::S__WaitResponse, sdk__::typed::round_trip::<t__::ledger::WaitResponse>),
];
