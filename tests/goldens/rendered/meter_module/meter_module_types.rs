// meter_module_types.rs: the Rust types, codec and schema of the meter_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module meter_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_meter_module_MODULE_name"), ("init", "logos_meter_module_MODULE_init"), ("destroy", "logos_meter_module_MODULE_destroy"), ("call_surface", "logos_meter_module_MODULE_call_surface"), ("free", "logos_meter_module_MODULE_free"), ("dispatch", "logos_meter_module_MODULE_dispatch"), ("call", "logos_meter_module_CALL_meter_Read")];

#[rustfmt::skip]
pub mod meter {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedEvent {
    pub value: u64,
}
impl sdk__::typed::Encode for ChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value));  } }
impl sdk__::typed::FromValid for ChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ChangedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for ChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__ChangedEvent } }
impl sdk__::provider::Event for ChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"meter.changed_event"; }
pub static S__ChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadRequest {
    pub channel: u32,
}
impl sdk__::typed::Encode for ReadRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "channel"); sdk__::cbor::write_uint(s__, u64::from(*(&self.channel)));  } }
impl sdk__::typed::FromValid for ReadRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel: <u32>::try_from((v__.get("channel")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ReadRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.channel); } }
impl sdk__::typed::Typed for ReadRequest { fn schema() -> &'static sdk__::schema::Node { &S__ReadRequest } }
pub static S__ReadRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadResponse {
    pub label: sdk__::typed::BoundedText<1, 64>,
    pub reading: Reading,
}
impl sdk__::typed::Encode for ReadResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "label"); sdk__::cbor::write_text(s__, (&self.label).as_str()); sdk__::cbor::write_text(s__, "reading"); sdk__::typed::Encode::encode(&self.reading, s__);  } }
impl sdk__::typed::FromValid for ReadResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { label: <sdk__::typed::BoundedText<1, 64>>::new((v__.get("label")?).as_str()?).ok()?, reading: <Reading as sdk__::typed::FromValid>::from_valid(v__.get("reading")?)?, }) } }
impl sdk__::wipe::Wipe for ReadResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.label); sdk__::wipe::Wipe::wipe(&mut self.reading); } }
impl sdk__::typed::Typed for ReadResponse { fn schema() -> &'static sdk__::schema::Node { &S__ReadResponse } }
pub static S__ReadResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__4);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub label: ::core::option::Option<::std::string::String>,
    pub value: u64,
}
impl sdk__::typed::Encode for Reading { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.label.is_some())); if let ::core::option::Option::Some(x1__) = &self.label { sdk__::cbor::write_text(s__, "label"); sdk__::cbor::write_text(s__, x1__); } sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value));  } }
impl sdk__::typed::FromValid for Reading { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { label: match v__.get("label") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::string::String::from((x1__).as_str()?)), ::core::option::Option::None => ::core::option::Option::None }, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for Reading { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.label { sdk__::wipe::Wipe::wipe(x1__); } self.label = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for Reading { fn schema() -> &'static sdk__::schema::Node { &S__Reading } }
pub static S__Reading: sdk__::schema::Node = sdk__::schema::Node::Map(&F__5);
static F__1: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
static F__2: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "channel", optional: false, node: &sdk__::schema::UINT32 }];
static N__3: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static F__4: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "label", optional: false, node: &N__3 }, sdk__::schema::Field { name: "reading", optional: false, node: &S__Reading }];
static F__5: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "label", optional: true, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
}
/// The C mirror of meter_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_tstr_size_1_64_t = *const ::std::ffi::c_char;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_meter_Changed_event_t {
    pub value: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_meter_Reading_t {
    pub has_label: bool,
    pub label: *const ::std::ffi::c_char,
    pub value: u64,
}
pub type logos_meter_Read_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u32, *mut logos_tstr_size_1_64_t, *mut logos_meter_Reading_t) -> sdk__::abi::c::logos_result_t;
}
