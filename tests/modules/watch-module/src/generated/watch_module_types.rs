// watch_module_types.rs: the Rust types, codec and schema of the watch_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module watch_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_watch_module_MODULE_name"), ("init", "logos_watch_module_MODULE_init"), ("destroy", "logos_watch_module_MODULE_destroy"), ("call_surface", "logos_watch_module_MODULE_call_surface"), ("free", "logos_watch_module_MODULE_free"), ("dispatch", "logos_watch_module_MODULE_dispatch"), ("call", "logos_watch_module_CALL_watch_Probe")];

#[rustfmt::skip]
pub mod watch {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeRequest {
    pub channel: u32,
    pub op: u32,
    pub route: u32,
    pub slot: u32,
    pub value: u64,
}
impl sdk__::typed::Encode for ProbeRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "op"); sdk__::cbor::write_uint(s__, u64::from(*(&self.op))); sdk__::cbor::write_text(s__, "slot"); sdk__::cbor::write_uint(s__, u64::from(*(&self.slot))); sdk__::cbor::write_text(s__, "route"); sdk__::cbor::write_uint(s__, u64::from(*(&self.route))); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value)); sdk__::cbor::write_text(s__, "channel"); sdk__::cbor::write_uint(s__, u64::from(*(&self.channel)));  } }
impl sdk__::typed::FromValid for ProbeRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel: <u32>::try_from((v__.get("channel")?).as_u64()?).ok()?, op: <u32>::try_from((v__.get("op")?).as_u64()?).ok()?, route: <u32>::try_from((v__.get("route")?).as_u64()?).ok()?, slot: <u32>::try_from((v__.get("slot")?).as_u64()?).ok()?, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ProbeRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.channel); sdk__::wipe::Wipe::wipe(&mut self.op); sdk__::wipe::Wipe::wipe(&mut self.route); sdk__::wipe::Wipe::wipe(&mut self.slot); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for ProbeRequest { fn schema() -> &'static sdk__::schema::Node { &S__ProbeRequest } }
pub static S__ProbeRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeResponse {
    pub code: u32,
    pub note: sdk__::typed::BoundedText<0, 512>,
    pub value: u64,
}
impl sdk__::typed::Encode for ProbeResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::cbor::write_uint(s__, u64::from(*(&self.code))); sdk__::cbor::write_text(s__, "note"); sdk__::cbor::write_text(s__, (&self.note).as_str()); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value));  } }
impl sdk__::typed::FromValid for ProbeResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <u32>::try_from((v__.get("code")?).as_u64()?).ok()?, note: <sdk__::typed::BoundedText<0, 512>>::new((v__.get("note")?).as_str()?).ok()?, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ProbeResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.note); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for ProbeResponse { fn schema() -> &'static sdk__::schema::Node { &S__ProbeResponse } }
pub static S__ProbeResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__3);
static F__1: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "channel", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "op", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "route", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "slot", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
static N__2: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 512 });
static F__3: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "note", optional: false, node: &N__2 }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
}
/// The C mirror of watch_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_tstr_size_0_512_t = *const ::std::ffi::c_char;
pub type logos_watch_Probe_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u32, u32, u32, u32, u64, *mut u32, *mut logos_tstr_size_0_512_t, *mut u64) -> sdk__::abi::c::logos_result_t;
}
