// fetch_fake_module_types.rs: the Rust types, codec and schema of the fetch_fake_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module fetch_fake_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_fetch_fake_module_MODULE_name"), ("init", "logos_fetch_fake_module_MODULE_init"), ("destroy", "logos_fetch_fake_module_MODULE_destroy"), ("call_surface", "logos_fetch_fake_module_MODULE_call_surface"), ("free", "logos_fetch_fake_module_MODULE_free"), ("dispatch", "logos_fetch_fake_module_MODULE_dispatch"), ("call", "logos_fetch_fake_module_CALL_fetch_fake_Set_fault"), ("call", "logos_fetch_fake_module_CALL_fetch_fake_Set_readiness"), ("call", "logos_fetch_fake_module_CALL_lcn_NS_storage_fetch_Fetch_readiness"), ("call", "logos_fetch_fake_module_CALL_lcn_NS_storage_fetch_Read_object"), ("call", "logos_fetch_fake_module_CALL_lcn_NS_storage_fetch_Stat_object")];

#[rustfmt::skip]
pub mod fetch_fake {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetFaultRequest {
    pub delay_ms: u32,
    pub object: sdk__::typed::BoundedBytes<1, 4096>,
    pub unavailable: u32,
}
impl sdk__::typed::Encode for SetFaultRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "object"); sdk__::cbor::write_bytes(s__, (&self.object).as_bytes()); sdk__::cbor::write_text(s__, "delay_ms"); sdk__::cbor::write_uint(s__, u64::from(*(&self.delay_ms))); sdk__::cbor::write_text(s__, "unavailable"); sdk__::cbor::write_uint(s__, u64::from(*(&self.unavailable)));  } }
impl sdk__::typed::FromValid for SetFaultRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { delay_ms: <u32>::try_from((v__.get("delay_ms")?).as_u64()?).ok()?, object: <sdk__::typed::BoundedBytes<1, 4096>>::new((v__.get("object")?).as_bytes()?).ok()?, unavailable: <u32>::try_from((v__.get("unavailable")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SetFaultRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.delay_ms); sdk__::wipe::Wipe::wipe(&mut self.object); sdk__::wipe::Wipe::wipe(&mut self.unavailable); } }
impl sdk__::typed::Typed for SetFaultRequest { fn schema() -> &'static sdk__::schema::Node { &S__SetFaultRequest } }
pub static S__SetFaultRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetFaultResponse {
}
impl sdk__::typed::Encode for SetFaultResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for SetFaultResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for SetFaultResponse { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SetFaultResponse { fn schema() -> &'static sdk__::schema::Node { &S__SetFaultResponse } }
pub static S__SetFaultResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__3);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetReadinessRequest {
    pub held: ::std::vec::Vec<sdk__::typed::BoundedBytes<1, 4096>>,
    pub readiness: SetReadinessRequest_Readiness,
}
impl sdk__::typed::Encode for SetReadinessRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "held"); { let l1__ = &self.held; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_bytes(s__, (x1__).as_bytes()); } } sdk__::cbor::write_text(s__, "readiness"); sdk__::typed::Encode::encode(&self.readiness, s__);  } }
impl sdk__::typed::FromValid for SetReadinessRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { held: { let xs1__ = (v__.get("held")?).as_array()?; let mut o1__: ::std::vec::Vec<sdk__::typed::BoundedBytes<1, 4096>> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<sdk__::typed::BoundedBytes<1, 4096>>::new((x1__).as_bytes()?).ok()?); } o1__ }, readiness: <SetReadinessRequest_Readiness as sdk__::typed::FromValid>::from_valid(v__.get("readiness")?)?, }) } }
impl sdk__::wipe::Wipe for SetReadinessRequest { fn wipe(&mut self) { { let l1__ = &mut self.held; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.readiness); } }
impl sdk__::typed::Typed for SetReadinessRequest { fn schema() -> &'static sdk__::schema::Node { &S__SetReadinessRequest } }
pub static S__SetReadinessRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__6);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetReadinessRequest_Readiness {
    Ready,
    Offline,
    Starting,
}
impl sdk__::typed::Encode for SetReadinessRequest_Readiness { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Ready => { sdk__::cbor::write_text(s__, "ready"); } Self::Offline => { sdk__::cbor::write_text(s__, "offline"); } Self::Starting => { sdk__::cbor::write_text(s__, "starting"); } } } }
impl sdk__::typed::FromValid for SetReadinessRequest_Readiness { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__SetReadinessRequest_Readiness, v__)? { 0 => ::core::option::Option::Some(Self::Ready), 1 => ::core::option::Option::Some(Self::Offline), 2 => ::core::option::Option::Some(Self::Starting), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for SetReadinessRequest_Readiness { fn wipe(&mut self) { match self { Self::Ready => {} Self::Offline => {} Self::Starting => {} }} }
impl sdk__::typed::Typed for SetReadinessRequest_Readiness { fn schema() -> &'static sdk__::schema::Node { &S__SetReadinessRequest_Readiness } }
static S__SetReadinessRequest_Readiness: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__10, &P__15);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetReadinessResponse {
}
impl sdk__::typed::Encode for SetReadinessResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for SetReadinessResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for SetReadinessResponse { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SetReadinessResponse { fn schema() -> &'static sdk__::schema::Node { &S__SetReadinessResponse } }
pub static S__SetReadinessResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__16);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 1, max: 4096 });
static F__2: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "delay_ms", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "object", optional: false, node: &N__1 }, sdk__::schema::Field { name: "unavailable", optional: false, node: &sdk__::schema::UINT32 }];
static F__3: [sdk__::schema::Field; 0] = [];
static N__4: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 1, max: 4096 });
static N__5: sdk__::schema::Node = sdk__::schema::Node::List(&N__4);
static F__6: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "held", optional: false, node: &N__5 }, sdk__::schema::Field { name: "readiness", optional: false, node: &S__SetReadinessRequest_Readiness }];
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ready"));
static N__8: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("offline"));
static N__9: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("starting"));
static I__10: [&sdk__::schema::Node; 3] = [&N__7, &N__8, &N__9];
static P__11: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__12: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__13: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__14: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("ready")), next: ::core::option::Option::Some(&P__11) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("offline")), next: ::core::option::Option::Some(&P__12) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("starting")), next: ::core::option::Option::Some(&P__13) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__14);
static F__16: [sdk__::schema::Field; 0] = [];
}
#[rustfmt::skip]
pub mod lcn {
#[rustfmt::skip]
pub mod storage_fetch {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub code: Failure_Code,
    pub detail: ::core::option::Option<sdk__::typed::BoundedText<1, 256>>,
}
impl sdk__::typed::Encode for Failure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.detail.is_some())); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); if let ::core::option::Option::Some(x1__) = &self.detail { sdk__::cbor::write_text(s__, "detail"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for Failure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Failure_Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, detail: match v__.get("detail") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Failure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); if let ::core::option::Option::Some(x1__) = &mut self.detail { sdk__::wipe::Wipe::wipe(x1__); } self.detail = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Failure { fn schema() -> &'static sdk__::schema::Node { &S__Failure } }
pub static S__Failure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure_Code {
    NotReady,
    Unavailable,
    OutOfRange,
    InvalidLength,
    InvalidLocator,
}
impl sdk__::typed::Encode for Failure_Code { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotReady => { sdk__::cbor::write_text(s__, "not-ready"); } Self::Unavailable => { sdk__::cbor::write_text(s__, "unavailable"); } Self::OutOfRange => { sdk__::cbor::write_text(s__, "out-of-range"); } Self::InvalidLength => { sdk__::cbor::write_text(s__, "invalid-length"); } Self::InvalidLocator => { sdk__::cbor::write_text(s__, "invalid-locator"); } } } }
impl sdk__::typed::FromValid for Failure_Code { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Failure_Code, v__)? { 0 => ::core::option::Option::Some(Self::NotReady), 1 => ::core::option::Option::Some(Self::Unavailable), 2 => ::core::option::Option::Some(Self::OutOfRange), 3 => ::core::option::Option::Some(Self::InvalidLength), 4 => ::core::option::Option::Some(Self::InvalidLocator), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Failure_Code { fn wipe(&mut self) { match self { Self::NotReady => {} Self::Unavailable => {} Self::OutOfRange => {} Self::InvalidLength => {} Self::InvalidLocator => {} }} }
impl sdk__::typed::Typed for Failure_Code { fn schema() -> &'static sdk__::schema::Node { &S__Failure_Code } }
static S__Failure_Code: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__8, &P__15);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchReadinessChangedEvent {
    pub readiness: Readiness,
}
impl sdk__::typed::Encode for FetchReadinessChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "readiness"); sdk__::typed::Encode::encode(&self.readiness, s__);  } }
impl sdk__::typed::FromValid for FetchReadinessChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { readiness: <Readiness as sdk__::typed::FromValid>::from_valid(v__.get("readiness")?)?, }) } }
impl sdk__::wipe::Wipe for FetchReadinessChangedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.readiness); } }
impl sdk__::typed::Typed for FetchReadinessChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__FetchReadinessChangedEvent } }
impl sdk__::provider::Event for FetchReadinessChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"lcn.storage_fetch.fetch_readiness_changed_event"; }
pub static S__FetchReadinessChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__16);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchReadinessRequest {
}
impl sdk__::typed::Encode for FetchReadinessRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for FetchReadinessRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for FetchReadinessRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for FetchReadinessRequest { fn schema() -> &'static sdk__::schema::Node { &S__FetchReadinessRequest } }
pub static S__FetchReadinessRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__17);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchReadinessResponse {
    pub readiness: Readiness,
}
impl sdk__::typed::Encode for FetchReadinessResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "readiness"); sdk__::typed::Encode::encode(&self.readiness, s__);  } }
impl sdk__::typed::FromValid for FetchReadinessResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { readiness: <Readiness as sdk__::typed::FromValid>::from_valid(v__.get("readiness")?)?, }) } }
impl sdk__::wipe::Wipe for FetchReadinessResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.readiness); } }
impl sdk__::typed::Typed for FetchReadinessResponse { fn schema() -> &'static sdk__::schema::Node { &S__FetchReadinessResponse } }
pub static S__FetchReadinessResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__18);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locator(pub sdk__::typed::BoundedBytes<1, 4096>);
impl sdk__::typed::Encode for Locator { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, (&self.0).as_bytes()); } }
impl sdk__::typed::FromValid for Locator { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedBytes<1, 4096>>::new((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for Locator { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Locator { fn schema() -> &'static sdk__::schema::Node { &S__Locator } }
pub static S__Locator: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 1, max: 4096 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadObjectRequest {
    pub length: u32,
    pub object: Locator,
    pub offset: u64,
}
impl sdk__::typed::Encode for ReadObjectRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "length"); sdk__::cbor::write_uint(s__, u64::from(*(&self.length))); sdk__::cbor::write_text(s__, "object"); sdk__::typed::Encode::encode(&self.object, s__); sdk__::cbor::write_text(s__, "offset"); sdk__::cbor::write_uint(s__, *(&self.offset));  } }
impl sdk__::typed::FromValid for ReadObjectRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { length: <u32>::try_from((v__.get("length")?).as_u64()?).ok()?, object: <Locator as sdk__::typed::FromValid>::from_valid(v__.get("object")?)?, offset: (v__.get("offset")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ReadObjectRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.length); sdk__::wipe::Wipe::wipe(&mut self.object); sdk__::wipe::Wipe::wipe(&mut self.offset); } }
impl sdk__::typed::Typed for ReadObjectRequest { fn schema() -> &'static sdk__::schema::Node { &S__ReadObjectRequest } }
pub static S__ReadObjectRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__19);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadObjectResponse {
    MapData(ReadObjectResponse_MapData),
    MapFailure(ReadObjectResponse_MapFailure),
}
impl sdk__::typed::Encode for ReadObjectResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapData(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ReadObjectResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ReadObjectResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapData(<ReadObjectResponse_MapData as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<ReadObjectResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ReadObjectResponse { fn wipe(&mut self) { match self { Self::MapData(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ReadObjectResponse { fn schema() -> &'static sdk__::schema::Node { &S__ReadObjectResponse } }
pub static S__ReadObjectResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__20, &P__24);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadObjectResponse_MapData {
    pub data: sdk__::typed::BoundedBytes<0, 1048576>,
}
impl sdk__::typed::Encode for ReadObjectResponse_MapData { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "data"); sdk__::cbor::write_bytes(s__, (&self.data).as_bytes());  } }
impl sdk__::typed::FromValid for ReadObjectResponse_MapData { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { data: <sdk__::typed::BoundedBytes<0, 1048576>>::new((v__.get("data")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ReadObjectResponse_MapData { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.data); } }
impl sdk__::typed::Typed for ReadObjectResponse_MapData { fn schema() -> &'static sdk__::schema::Node { &S__ReadObjectResponse_MapData } }
static S__ReadObjectResponse_MapData: sdk__::schema::Node = sdk__::schema::Node::Map(&F__26);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadObjectResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for ReadObjectResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for ReadObjectResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for ReadObjectResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for ReadObjectResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__ReadObjectResponse_MapFailure } }
static S__ReadObjectResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__27);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Readiness {
    Ready,
    Offline,
    Starting,
}
impl sdk__::typed::Encode for Readiness { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Ready => { sdk__::cbor::write_text(s__, "ready"); } Self::Offline => { sdk__::cbor::write_text(s__, "offline"); } Self::Starting => { sdk__::cbor::write_text(s__, "starting"); } } } }
impl sdk__::typed::FromValid for Readiness { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Readiness, v__)? { 0 => ::core::option::Option::Some(Self::Ready), 1 => ::core::option::Option::Some(Self::Offline), 2 => ::core::option::Option::Some(Self::Starting), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Readiness { fn wipe(&mut self) { match self { Self::Ready => {} Self::Offline => {} Self::Starting => {} }} }
impl sdk__::typed::Typed for Readiness { fn schema() -> &'static sdk__::schema::Node { &S__Readiness } }
pub static S__Readiness: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__31, &P__36);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatObjectRequest {
    pub object: Locator,
}
impl sdk__::typed::Encode for StatObjectRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "object"); sdk__::typed::Encode::encode(&self.object, s__);  } }
impl sdk__::typed::FromValid for StatObjectRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { object: <Locator as sdk__::typed::FromValid>::from_valid(v__.get("object")?)?, }) } }
impl sdk__::wipe::Wipe for StatObjectRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.object); } }
impl sdk__::typed::Typed for StatObjectRequest { fn schema() -> &'static sdk__::schema::Node { &S__StatObjectRequest } }
pub static S__StatObjectRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__37);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatObjectResponse {
    MapSize(StatObjectResponse_MapSize),
    MapFailure(StatObjectResponse_MapFailure),
}
impl sdk__::typed::Encode for StatObjectResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapSize(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for StatObjectResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__StatObjectResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapSize(<StatObjectResponse_MapSize as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<StatObjectResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for StatObjectResponse { fn wipe(&mut self) { match self { Self::MapSize(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for StatObjectResponse { fn schema() -> &'static sdk__::schema::Node { &S__StatObjectResponse } }
pub static S__StatObjectResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__38, &P__42);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatObjectResponse_MapSize {
    pub size: u64,
}
impl sdk__::typed::Encode for StatObjectResponse_MapSize { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "size"); sdk__::cbor::write_uint(s__, *(&self.size));  } }
impl sdk__::typed::FromValid for StatObjectResponse_MapSize { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { size: (v__.get("size")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for StatObjectResponse_MapSize { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.size); } }
impl sdk__::typed::Typed for StatObjectResponse_MapSize { fn schema() -> &'static sdk__::schema::Node { &S__StatObjectResponse_MapSize } }
static S__StatObjectResponse_MapSize: sdk__::schema::Node = sdk__::schema::Node::Map(&F__43);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatObjectResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for StatObjectResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for StatObjectResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for StatObjectResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for StatObjectResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__StatObjectResponse_MapFailure } }
static S__StatObjectResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__44);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__2: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Failure_Code }, sdk__::schema::Field { name: "detail", optional: true, node: &N__1 }];
static N__3: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-ready"));
static N__4: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static N__5: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("out-of-range"));
static N__6: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("invalid-length"));
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("invalid-locator"));
static I__8: [&sdk__::schema::Node; 5] = [&N__3, &N__4, &N__5, &N__6, &N__7];
static P__9: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__10: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__11: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__12: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__13: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static B__14: [sdk__::schema::Branch; 7] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not-ready")), next: ::core::option::Option::Some(&P__9) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("unavailable")), next: ::core::option::Option::Some(&P__10) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("out-of-range")), next: ::core::option::Option::Some(&P__11) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("invalid-length")), next: ::core::option::Option::Some(&P__12) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("invalid-locator")), next: ::core::option::Option::Some(&P__13) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__14);
static F__16: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "readiness", optional: false, node: &S__Readiness }];
static F__17: [sdk__::schema::Field; 0] = [];
static F__18: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "readiness", optional: false, node: &S__Readiness }];
static F__19: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "length", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "object", optional: false, node: &S__Locator }, sdk__::schema::Field { name: "offset", optional: false, node: &sdk__::schema::UINT64 }];
static I__20: [&sdk__::schema::Node; 2] = [&S__ReadObjectResponse_MapData, &S__ReadObjectResponse_MapFailure];
static P__21: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__22: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__23: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__21) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__22) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__24: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "data", &B__23);
static N__25: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 0, max: 1048576 });
static F__26: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "data", optional: false, node: &N__25 }];
static F__27: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__28: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ready"));
static N__29: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("offline"));
static N__30: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("starting"));
static I__31: [&sdk__::schema::Node; 3] = [&N__28, &N__29, &N__30];
static P__32: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__33: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__34: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__35: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("ready")), next: ::core::option::Option::Some(&P__32) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("offline")), next: ::core::option::Option::Some(&P__33) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("starting")), next: ::core::option::Option::Some(&P__34) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__36: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__35);
static F__37: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "object", optional: false, node: &S__Locator }];
static I__38: [&sdk__::schema::Node; 2] = [&S__StatObjectResponse_MapSize, &S__StatObjectResponse_MapFailure];
static P__39: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__40: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__41: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__39) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__40) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__42: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__41);
static F__43: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "size", optional: false, node: &sdk__::schema::UINT64 }];
static F__44: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
}
}
/// The C mirror of fetch_fake_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_bstr_size_0_1048576_t = *const u8;
pub type logos_tstr_size_1_256_t = *const ::std::ffi::c_char;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_fetch_fake_Set_readiness_request_Held_LI_t {
    pub data: sdk__::abi::c::logos_bstr_size_1_4096_t,
    pub len: usize,
}
pub type logos_fetch_fake_Set_readiness_request_Readiness_KIND_t = u32;
pub const LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Offline: logos_fetch_fake_Set_readiness_request_Readiness_KIND_t = 0;
pub const LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Ready: logos_fetch_fake_Set_readiness_request_Readiness_KIND_t = 1;
pub const LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Starting: logos_fetch_fake_Set_readiness_request_Readiness_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_fetch_fake_Set_readiness_request_Readiness_t {
    pub kind: logos_fetch_fake_Set_readiness_request_Readiness_KIND_t,
}
pub type logos_lcn_NS_storage_fetch_Failure_Code_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Invalid_length: logos_lcn_NS_storage_fetch_Failure_Code_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Invalid_locator: logos_lcn_NS_storage_fetch_Failure_Code_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Not_ready: logos_lcn_NS_storage_fetch_Failure_Code_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Out_of_range: logos_lcn_NS_storage_fetch_Failure_Code_KIND_t = 3;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Unavailable: logos_lcn_NS_storage_fetch_Failure_Code_KIND_t = 4;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_storage_fetch_Failure_Code_t {
    pub kind: logos_lcn_NS_storage_fetch_Failure_Code_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_storage_fetch_Locator_t {
    pub data: sdk__::abi::c::logos_bstr_size_1_4096_t,
    pub len: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t {
    pub data: logos_bstr_size_0_1048576_t,
    pub data_len: usize,
}
pub type logos_lcn_NS_storage_fetch_Readiness_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Offline: logos_lcn_NS_storage_fetch_Readiness_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Ready: logos_lcn_NS_storage_fetch_Readiness_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Starting: logos_lcn_NS_storage_fetch_Readiness_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_storage_fetch_Readiness_t {
    pub kind: logos_lcn_NS_storage_fetch_Readiness_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t {
    pub size: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_storage_fetch_Failure_t {
    pub code: logos_lcn_NS_storage_fetch_Failure_Code_t,
    pub has_detail: bool,
    pub detail: logos_tstr_size_1_256_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t {
    pub readiness: logos_lcn_NS_storage_fetch_Readiness_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t {
    pub failure: logos_lcn_NS_storage_fetch_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t {
    pub failure: logos_lcn_NS_storage_fetch_Failure_t,
}
pub type logos_lcn_NS_storage_fetch_Read_object_response_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Read_object_response_CASE_Map_data: logos_lcn_NS_storage_fetch_Read_object_response_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Read_object_response_CASE_Map_failure: logos_lcn_NS_storage_fetch_Read_object_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_storage_fetch_Read_object_response_t_value {
    pub arm_Map_data: logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t,
    pub arm_Map_failure: logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_storage_fetch_Read_object_response_t {
    pub kind: logos_lcn_NS_storage_fetch_Read_object_response_KIND_t,
    pub value: logos_lcn_NS_storage_fetch_Read_object_response_t_value,
}
pub type logos_lcn_NS_storage_fetch_Stat_object_response_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Stat_object_response_CASE_Map_failure: logos_lcn_NS_storage_fetch_Stat_object_response_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_storage_fetch_Stat_object_response_CASE_Map_size: logos_lcn_NS_storage_fetch_Stat_object_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_storage_fetch_Stat_object_response_t_value {
    pub arm_Map_failure: logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t,
    pub arm_Map_size: logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_storage_fetch_Stat_object_response_t {
    pub kind: logos_lcn_NS_storage_fetch_Stat_object_response_KIND_t,
    pub value: logos_lcn_NS_storage_fetch_Stat_object_response_t_value,
}
pub type logos_fetch_fake_Set_fault_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u32, sdk__::abi::c::logos_bstr_size_1_4096_t, usize, u32) -> sdk__::abi::c::logos_result_t;
pub type logos_fetch_fake_Set_readiness_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_fetch_fake_Set_readiness_request_Held_LI_t, usize, *const logos_fetch_fake_Set_readiness_request_Readiness_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lcn_NS_storage_fetch_Fetch_readiness_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_lcn_NS_storage_fetch_Readiness_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lcn_NS_storage_fetch_Read_object_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u32, *const logos_lcn_NS_storage_fetch_Locator_t, u64, *mut logos_lcn_NS_storage_fetch_Read_object_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lcn_NS_storage_fetch_Stat_object_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_lcn_NS_storage_fetch_Locator_t, *mut logos_lcn_NS_storage_fetch_Stat_object_response_t) -> sdk__::abi::c::logos_result_t;
}
