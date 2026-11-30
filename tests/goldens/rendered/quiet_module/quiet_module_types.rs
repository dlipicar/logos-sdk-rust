// quiet_module_types.rs: the Rust types, codec and schema of the quiet_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module quiet_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_quiet_module_MODULE_name"), ("init", "logos_quiet_module_MODULE_init"), ("destroy", "logos_quiet_module_MODULE_destroy")];

#[rustfmt::skip]
pub mod hush {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level(pub u32);
impl sdk__::typed::Encode for Level { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_uint(s__, u64::from(*(&self.0))); } }
impl sdk__::typed::FromValid for Level { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<u32>::try_from((v__).as_u64()?).ok()?)) } }
impl sdk__::wipe::Wipe for Level { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Level { fn schema() -> &'static sdk__::schema::Node { &S__Level } }
pub static S__Level: sdk__::schema::Node = sdk__::schema::Node::Uint(4294967295);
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
/// The C mirror of quiet_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_hush_Level_t = u32;
}
