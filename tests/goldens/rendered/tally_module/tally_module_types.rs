// tally_module_types.rs: the Rust types, codec and schema of the tally_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module tally_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_tally_module_MODULE_name"), ("init", "logos_tally_module_MODULE_init"), ("destroy", "logos_tally_module_MODULE_destroy"), ("call_surface", "logos_tally_module_MODULE_call_surface"), ("free", "logos_tally_module_MODULE_free"), ("dispatch", "logos_tally_module_MODULE_dispatch"), ("call", "logos_tally_module_CALL_metrics_provider_Snapshot")];

#[rustfmt::skip]
pub mod metrics_provider {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotRequest {
}
impl sdk__::typed::Encode for SnapshotRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for SnapshotRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for SnapshotRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SnapshotRequest { fn schema() -> &'static sdk__::schema::Node { &S__SnapshotRequest } }
pub static S__SnapshotRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotResponse {
    pub count: u64,
}
impl sdk__::typed::Encode for SnapshotResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "count"); sdk__::cbor::write_uint(s__, *(&self.count));  } }
impl sdk__::typed::FromValid for SnapshotResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { count: (v__.get("count")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for SnapshotResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.count); } }
impl sdk__::typed::Typed for SnapshotResponse { fn schema() -> &'static sdk__::schema::Node { &S__SnapshotResponse } }
pub static S__SnapshotResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
static F__1: [sdk__::schema::Field; 0] = [];
static F__2: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "count", optional: false, node: &sdk__::schema::UINT64 }];
}
#[rustfmt::skip]
pub mod tally {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step(pub u64);
impl sdk__::typed::Encode for Step { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_uint(s__, *(&self.0)); } }
impl sdk__::typed::FromValid for Step { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self((v__).as_u64()?)) } }
impl sdk__::wipe::Wipe for Step { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Step { fn schema() -> &'static sdk__::schema::Node { &S__Step } }
pub static S__Step: sdk__::schema::Node = sdk__::schema::Node::Uint(18446744073709551615);
}
/// The C mirror of tally_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_tally_Step_t = u64;
pub type logos_metrics_provider_Snapshot_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut u64) -> sdk__::abi::c::logos_result_t;
}
