// tuner_module_types.rs: the Rust types, codec and schema of the tuner_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module tuner_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_tuner_module_MODULE_name"), ("init", "logos_tuner_module_MODULE_init"), ("destroy", "logos_tuner_module_MODULE_destroy"), ("apply_configuration", "logos_tuner_module_MODULE_apply_configuration"), ("call_surface", "logos_tuner_module_MODULE_call_surface"), ("free", "logos_tuner_module_MODULE_free"), ("dispatch", "logos_tuner_module_MODULE_dispatch"), ("call", "logos_tuner_module_CALL_radio_Now")];

#[rustfmt::skip]
pub mod radio {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Band {
    Am,
    Fm,
}
impl sdk__::typed::Encode for Band { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Am => { sdk__::cbor::write_text(s__, "am"); } Self::Fm => { sdk__::cbor::write_text(s__, "fm"); } } } }
impl sdk__::typed::FromValid for Band { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Band, v__)? { 0 => ::core::option::Option::Some(Self::Am), 1 => ::core::option::Option::Some(Self::Fm), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Band { fn wipe(&mut self) { match self { Self::Am => {} Self::Fm => {} }} }
impl sdk__::typed::Typed for Band { fn schema() -> &'static sdk__::schema::Node { &S__Band } }
pub static S__Band: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__3, &P__7);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NowRequest {
    pub verbose: ::core::option::Option<bool>,
}
impl sdk__::typed::Encode for NowRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.verbose.is_some())); if let ::core::option::Option::Some(x1__) = &self.verbose { sdk__::cbor::write_text(s__, "verbose"); sdk__::cbor::write_bool(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for NowRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { verbose: match v__.get("verbose") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bool()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for NowRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.verbose { sdk__::wipe::Wipe::wipe(x1__); } self.verbose = ::core::option::Option::None; } }
impl sdk__::typed::Typed for NowRequest { fn schema() -> &'static sdk__::schema::Node { &S__NowRequest } }
pub static S__NowRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__8);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NowResponse {
    pub applied: u64,
    pub band: ::core::option::Option<Band>,
    pub revision: u64,
    pub station: ::std::string::String,
    pub volume: u32,
}
impl sdk__::typed::Encode for NowResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize + usize::from(self.band.is_some())); if let ::core::option::Option::Some(x1__) = &self.band { sdk__::cbor::write_text(s__, "band"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "volume"); sdk__::cbor::write_uint(s__, u64::from(*(&self.volume))); sdk__::cbor::write_text(s__, "applied"); sdk__::cbor::write_uint(s__, *(&self.applied)); sdk__::cbor::write_text(s__, "station"); sdk__::cbor::write_text(s__, &self.station); sdk__::cbor::write_text(s__, "revision"); sdk__::cbor::write_uint(s__, *(&self.revision));  } }
impl sdk__::typed::FromValid for NowResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { applied: (v__.get("applied")?).as_u64()?, band: match v__.get("band") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Band as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, revision: (v__.get("revision")?).as_u64()?, station: ::std::string::String::from((v__.get("station")?).as_str()?), volume: <u32>::try_from((v__.get("volume")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for NowResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.applied); if let ::core::option::Option::Some(x1__) = &mut self.band { sdk__::wipe::Wipe::wipe(x1__); } self.band = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.revision); sdk__::wipe::Wipe::wipe(&mut self.station); sdk__::wipe::Wipe::wipe(&mut self.volume); } }
impl sdk__::typed::Typed for NowResponse { fn schema() -> &'static sdk__::schema::Node { &S__NowResponse } }
pub static S__NowResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__9);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("am"));
static N__2: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("fm"));
static I__3: [&sdk__::schema::Node; 2] = [&N__1, &N__2];
static P__4: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__5: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__6: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("am")), next: ::core::option::Option::Some(&P__4) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("fm")), next: ::core::option::Option::Some(&P__5) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__7: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__6);
static F__8: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "verbose", optional: true, node: &sdk__::schema::BOOL }];
static F__9: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "applied", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "band", optional: true, node: &S__Band }, sdk__::schema::Field { name: "revision", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "station", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "volume", optional: false, node: &sdk__::schema::UINT32 }];
}
/// The module's configuration types and commitment roots (CONFIG §2, §6).
#[rustfmt::skip]
pub mod configuration {
pub static ROOTS: ::logos_sdk::provider::ConfigurationRoots = ::logos_sdk::provider::ConfigurationRoots { schema_root: [0xca, 0x66, 0x81, 0xb6, 0x45, 0x7f, 0x66, 0xaf, 0x60, 0xaf, 0x32, 0x28, 0x15, 0xca, 0x0e, 0xda, 0x02, 0x56, 0xb7, 0x13, 0x8b, 0x63, 0x2d, 0x7f, 0xbb, 0x7d, 0x5f, 0x40, 0x5e, 0x92, 0x53, 0xdc], subtree_root: [0x2d, 0xe5, 0x38, 0x4d, 0x79, 0xf5, 0x51, 0x54, 0x00, 0xe6, 0xca, 0xc6, 0x3b, 0x89, 0x94, 0xfb, 0x97, 0x9a, 0x61, 0xb3, 0x6c, 0xfd, 0xd7, 0xb4, 0xd4, 0x23, 0x99, 0x24, 0x0d, 0xa5, 0x4f, 0x1c] };
#[rustfmt::skip]
pub mod tuner {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub pad: ::core::option::Option<::std::vec::Vec<u8>>,
    pub presets: ::core::option::Option<::std::vec::Vec<Station>>,
    pub station: Station,
    pub volume: u32,
}
impl sdk__::typed::Encode for Config { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.pad.is_some()) + usize::from(self.presets.is_some())); if let ::core::option::Option::Some(x1__) = &self.pad { sdk__::cbor::write_text(s__, "pad"); sdk__::cbor::write_bytes(s__, x1__); } sdk__::cbor::write_text(s__, "volume"); sdk__::cbor::write_uint(s__, u64::from(*(&self.volume))); if let ::core::option::Option::Some(x1__) = &self.presets { sdk__::cbor::write_text(s__, "presets"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::typed::Encode::encode(x2__, s__); } } } sdk__::cbor::write_text(s__, "station"); sdk__::typed::Encode::encode(&self.station, s__);  } }
impl sdk__::typed::FromValid for Config { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { pad: match v__.get("pad") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bytes()?.to_vec()), ::core::option::Option::None => ::core::option::Option::None }, presets: match v__.get("presets") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<Station> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<Station as sdk__::typed::FromValid>::from_valid(x2__)?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, station: <Station as sdk__::typed::FromValid>::from_valid(v__.get("station")?)?, volume: <u32>::try_from((v__.get("volume")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Config { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.pad { sdk__::wipe::Wipe::wipe(x1__); } self.pad = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.presets { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.presets = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.station); sdk__::wipe::Wipe::wipe(&mut self.volume); } }
impl sdk__::typed::Typed for Config { fn schema() -> &'static sdk__::schema::Node { &S__Config } }
pub static S__Config: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Station(pub sdk__::typed::BoundedText<1, 64>);
impl sdk__::typed::Encode for Station { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Station { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 64>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Station { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Station { fn schema() -> &'static sdk__::schema::Node { &S__Station } }
pub static S__Station: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static N__1: sdk__::schema::Node = sdk__::schema::Node::List(&S__Station);
static F__2: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "pad", optional: true, node: &sdk__::schema::BSTR }, sdk__::schema::Field { name: "presets", optional: true, node: &N__1 }, sdk__::schema::Field { name: "station", optional: false, node: &S__Station }, sdk__::schema::Field { name: "volume", optional: false, node: &sdk__::schema::UINT32 }];
}
}
/// The C mirror of tuner_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_radio_Band_KIND_t = u32;
pub const LOGOS_ARM_radio_Band_CASE_Am: logos_radio_Band_KIND_t = 0;
pub const LOGOS_ARM_radio_Band_CASE_Fm: logos_radio_Band_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_radio_Band_t {
    pub kind: logos_radio_Band_KIND_t,
}
pub type logos_radio_Now_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, bool, *mut u64, *mut bool, *mut logos_radio_Band_t, *mut u64, *mut *const ::std::ffi::c_char, *mut u32) -> sdk__::abi::c::logos_result_t;
}
