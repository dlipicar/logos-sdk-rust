// ledger_module_types.rs: the Rust types, codec and schema of the ledger_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module ledger_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_ledger_module_MODULE_name"), ("init", "logos_ledger_module_MODULE_init"), ("destroy", "logos_ledger_module_MODULE_destroy"), ("call_surface", "logos_ledger_module_MODULE_call_surface"), ("free", "logos_ledger_module_MODULE_free"), ("dispatch", "logos_ledger_module_MODULE_dispatch"), ("call", "logos_ledger_module_CALL_ledger_Post"), ("call", "logos_ledger_module_CALL_ledger_Probe"), ("call", "logos_ledger_module_CALL_ledger_Seal"), ("call", "logos_ledger_module_CALL_ledger_Wait")];

#[rustfmt::skip]
pub mod ledger {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostRequest {
    pub amount: u64,
    pub key: sdk__::typed::BoundedText<1, 64>,
}
impl sdk__::typed::Encode for PostRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "key"); sdk__::cbor::write_text(s__, (&self.key).as_str()); sdk__::cbor::write_text(s__, "amount"); sdk__::cbor::write_uint(s__, *(&self.amount));  } }
impl sdk__::typed::FromValid for PostRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { amount: (v__.get("amount")?).as_u64()?, key: <sdk__::typed::BoundedText<1, 64>>::new((v__.get("key")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for PostRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.amount); sdk__::wipe::Wipe::wipe(&mut self.key); } }
impl sdk__::typed::Typed for PostRequest { fn schema() -> &'static sdk__::schema::Node { &S__PostRequest } }
pub static S__PostRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostResponse {
    pub thread: u64,
    pub total: u64,
}
impl sdk__::typed::Encode for PostResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "total"); sdk__::cbor::write_uint(s__, *(&self.total)); sdk__::cbor::write_text(s__, "thread"); sdk__::cbor::write_uint(s__, *(&self.thread));  } }
impl sdk__::typed::FromValid for PostResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { thread: (v__.get("thread")?).as_u64()?, total: (v__.get("total")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for PostResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.thread); sdk__::wipe::Wipe::wipe(&mut self.total); } }
impl sdk__::typed::Typed for PostResponse { fn schema() -> &'static sdk__::schema::Node { &S__PostResponse } }
pub static S__PostResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__3);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostedEvent {
    pub key: sdk__::typed::BoundedText<1, 64>,
    pub total: u64,
}
impl sdk__::typed::Encode for PostedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "key"); sdk__::cbor::write_text(s__, (&self.key).as_str()); sdk__::cbor::write_text(s__, "total"); sdk__::cbor::write_uint(s__, *(&self.total));  } }
impl sdk__::typed::FromValid for PostedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { key: <sdk__::typed::BoundedText<1, 64>>::new((v__.get("key")?).as_str()?).ok()?, total: (v__.get("total")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for PostedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.key); sdk__::wipe::Wipe::wipe(&mut self.total); } }
impl sdk__::typed::Typed for PostedEvent { fn schema() -> &'static sdk__::schema::Node { &S__PostedEvent } }
impl sdk__::provider::Event for PostedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"ledger.posted_event"; }
pub static S__PostedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__5);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeRequest {
    pub channel: u32,
    pub value: u64,
}
impl sdk__::typed::Encode for ProbeRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value)); sdk__::cbor::write_text(s__, "channel"); sdk__::cbor::write_uint(s__, u64::from(*(&self.channel)));  } }
impl sdk__::typed::FromValid for ProbeRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel: <u32>::try_from((v__.get("channel")?).as_u64()?).ok()?, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ProbeRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.channel); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for ProbeRequest { fn schema() -> &'static sdk__::schema::Node { &S__ProbeRequest } }
pub static S__ProbeRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__6);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeResponse {
    pub note: sdk__::typed::BoundedText<0, 256>,
    pub thread: u64,
    pub value: u64,
}
impl sdk__::typed::Encode for ProbeResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "note"); sdk__::cbor::write_text(s__, (&self.note).as_str()); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value)); sdk__::cbor::write_text(s__, "thread"); sdk__::cbor::write_uint(s__, *(&self.thread));  } }
impl sdk__::typed::FromValid for ProbeResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { note: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("note")?).as_str()?).ok()?, thread: (v__.get("thread")?).as_u64()?, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ProbeResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.note); sdk__::wipe::Wipe::wipe(&mut self.thread); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for ProbeResponse { fn schema() -> &'static sdk__::schema::Node { &S__ProbeResponse } }
pub static S__ProbeResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__8);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealRequest {
    pub secret: sdk__::typed::BoundedBytes<1, 256>,
}
impl sdk__::typed::Encode for SealRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "secret"); sdk__::cbor::write_bytes(s__, (&self.secret).as_bytes());  } }
impl sdk__::typed::FromValid for SealRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { secret: <sdk__::typed::BoundedBytes<1, 256>>::new((v__.get("secret")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SealRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.secret); } }
impl sdk__::typed::Typed for SealRequest { fn schema() -> &'static sdk__::schema::Node { &S__SealRequest } }
pub static S__SealRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__10);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealResponse {
    pub sealed: sdk__::typed::BoundedBytes<1, 256>,
}
impl sdk__::typed::Encode for SealResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "sealed"); sdk__::cbor::write_bytes(s__, (&self.sealed).as_bytes());  } }
impl sdk__::typed::FromValid for SealResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { sealed: <sdk__::typed::BoundedBytes<1, 256>>::new((v__.get("sealed")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SealResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.sealed); } }
impl sdk__::typed::Typed for SealResponse { fn schema() -> &'static sdk__::schema::Node { &S__SealResponse } }
pub static S__SealResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__12);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitRequest {
    pub channel: u32,
    pub millis: u32,
    pub value: u64,
}
impl sdk__::typed::Encode for WaitRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value)); sdk__::cbor::write_text(s__, "millis"); sdk__::cbor::write_uint(s__, u64::from(*(&self.millis))); sdk__::cbor::write_text(s__, "channel"); sdk__::cbor::write_uint(s__, u64::from(*(&self.channel)));  } }
impl sdk__::typed::FromValid for WaitRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel: <u32>::try_from((v__.get("channel")?).as_u64()?).ok()?, millis: <u32>::try_from((v__.get("millis")?).as_u64()?).ok()?, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for WaitRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.channel); sdk__::wipe::Wipe::wipe(&mut self.millis); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for WaitRequest { fn schema() -> &'static sdk__::schema::Node { &S__WaitRequest } }
pub static S__WaitRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__13);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitResponse {
    pub note: sdk__::typed::BoundedText<0, 256>,
    pub thread: u64,
    pub value: u64,
}
impl sdk__::typed::Encode for WaitResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "note"); sdk__::cbor::write_text(s__, (&self.note).as_str()); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value)); sdk__::cbor::write_text(s__, "thread"); sdk__::cbor::write_uint(s__, *(&self.thread));  } }
impl sdk__::typed::FromValid for WaitResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { note: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("note")?).as_str()?).ok()?, thread: (v__.get("thread")?).as_u64()?, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for WaitResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.note); sdk__::wipe::Wipe::wipe(&mut self.thread); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for WaitResponse { fn schema() -> &'static sdk__::schema::Node { &S__WaitResponse } }
pub static S__WaitResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__15);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static F__2: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "amount", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "key", optional: false, node: &N__1 }];
static F__3: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "thread", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "total", optional: false, node: &sdk__::schema::UINT64 }];
static N__4: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static F__5: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "key", optional: false, node: &N__4 }, sdk__::schema::Field { name: "total", optional: false, node: &sdk__::schema::UINT64 }];
static F__6: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "channel", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
static N__7: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__8: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "note", optional: false, node: &N__7 }, sdk__::schema::Field { name: "thread", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
static N__9: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 1, max: 256 });
static F__10: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "secret", optional: false, node: &N__9 }];
static N__11: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 1, max: 256 });
static F__12: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "sealed", optional: false, node: &N__11 }];
static F__13: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "channel", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "millis", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
static N__14: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__15: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "note", optional: false, node: &N__14 }, sdk__::schema::Field { name: "thread", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
}
/// The C mirror of ledger_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_bstr_size_1_256_t = *const u8;
pub type logos_tstr_size_0_256_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_64_t = *const ::std::ffi::c_char;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_ledger_Posted_event_t {
    pub key: logos_tstr_size_1_64_t,
    pub total: u64,
}
pub type logos_ledger_Post_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u64, logos_tstr_size_1_64_t, *mut u64, *mut u64) -> sdk__::abi::c::logos_result_t;
pub type logos_ledger_Probe_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u32, u64, *mut logos_tstr_size_0_256_t, *mut u64, *mut u64) -> sdk__::abi::c::logos_result_t;
pub type logos_ledger_Seal_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_bstr_size_1_256_t, usize, *mut logos_bstr_size_1_256_t, *mut usize) -> sdk__::abi::c::logos_result_t;
pub type logos_ledger_Wait_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u32, u32, u64, *mut logos_tstr_size_0_256_t, *mut u64, *mut u64) -> sdk__::abi::c::logos_result_t;
}
