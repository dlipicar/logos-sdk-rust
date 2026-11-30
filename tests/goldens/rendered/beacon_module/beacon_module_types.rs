// beacon_module_types.rs: the Rust types, codec and schema of the beacon_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module beacon_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_beacon_module_MODULE_name"), ("init", "logos_beacon_module_MODULE_init"), ("destroy", "logos_beacon_module_MODULE_destroy"), ("call_surface", "logos_beacon_module_MODULE_call_surface"), ("free", "logos_beacon_module_MODULE_free"), ("dispatch", "logos_beacon_module_MODULE_dispatch")];

#[rustfmt::skip]
pub mod beacon {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlashedEvent {
    pub count: u64,
}
impl sdk__::typed::Encode for FlashedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "count"); sdk__::cbor::write_uint(s__, *(&self.count));  } }
impl sdk__::typed::FromValid for FlashedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { count: (v__.get("count")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for FlashedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.count); } }
impl sdk__::typed::Typed for FlashedEvent { fn schema() -> &'static sdk__::schema::Node { &S__FlashedEvent } }
impl sdk__::provider::Event for FlashedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"beacon.flashed_event"; }
pub static S__FlashedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
static F__1: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "count", optional: false, node: &sdk__::schema::UINT64 }];
}
/// The C mirror of beacon_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_beacon_Flashed_event_t {
    pub count: u64,
}
}
