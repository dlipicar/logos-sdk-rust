// coverage_module_types.rs: the Rust types, codec and schema of the coverage_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module coverage_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_coverage_module_MODULE_name"), ("init", "logos_coverage_module_MODULE_init"), ("destroy", "logos_coverage_module_MODULE_destroy"), ("call_surface", "logos_coverage_module_MODULE_call_surface"), ("free", "logos_coverage_module_MODULE_free"), ("dispatch", "logos_coverage_module_MODULE_dispatch"), ("call", "logos_coverage_module_CALL_coverage_Mark")];

#[rustfmt::skip]
pub mod coverage {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Flag {
    False(Flag_False),
    True(Flag_True),
}
impl sdk__::typed::Encode for Flag { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::False(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::True(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for Flag { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Flag, v__)? { 0 => ::core::option::Option::Some(Self::False(<Flag_False as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::True(<Flag_True as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Flag { fn wipe(&mut self) { match self { Self::False(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::True(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Flag { fn schema() -> &'static sdk__::schema::Node { &S__Flag } }
pub static S__Flag: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__1, &P__5);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flag_False {
    pub n: u8,
}
impl sdk__::typed::Encode for Flag_False { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "n"); sdk__::cbor::write_uint(s__, u64::from(*(&self.n))); sdk__::cbor::write_text(s__, "on"); sdk__::cbor::write_bool(s__, false);  } }
impl sdk__::typed::FromValid for Flag_False { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { n: <u8>::try_from((v__.get("n")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Flag_False { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.n); } }
impl sdk__::typed::Typed for Flag_False { fn schema() -> &'static sdk__::schema::Node { &S__Flag_False } }
static S__Flag_False: sdk__::schema::Node = sdk__::schema::Node::Map(&F__7);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flag_True {
    pub n: u8,
}
impl sdk__::typed::Encode for Flag_True { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "n"); sdk__::cbor::write_uint(s__, u64::from(*(&self.n))); sdk__::cbor::write_text(s__, "on"); sdk__::cbor::write_bool(s__, true);  } }
impl sdk__::typed::FromValid for Flag_True { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { n: <u8>::try_from((v__.get("n")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Flag_True { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.n); } }
impl sdk__::typed::Typed for Flag_True { fn schema() -> &'static sdk__::schema::Node { &S__Flag_True } }
static S__Flag_True: sdk__::schema::Node = sdk__::schema::Node::Map(&F__9);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Level {
    Neg1,
    Neg2,
    Num0,
}
impl sdk__::typed::Encode for Level { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Neg1 => { sdk__::cbor::write_int(s__, -1); } Self::Neg2 => { sdk__::cbor::write_int(s__, -2); } Self::Num0 => { sdk__::cbor::write_uint(s__, 0); } } } }
impl sdk__::typed::FromValid for Level { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Level, v__)? { 0 => ::core::option::Option::Some(Self::Neg1), 1 => ::core::option::Option::Some(Self::Neg2), 2 => ::core::option::Option::Some(Self::Num0), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Level { fn wipe(&mut self) { match self { Self::Neg1 => {} Self::Neg2 => {} Self::Num0 => {} }} }
impl sdk__::typed::Typed for Level { fn schema() -> &'static sdk__::schema::Node { &S__Level } }
pub static S__Level: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__13, &P__20);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkRequest {
    pub flag: Flag,
    pub level: Level,
    pub sign: Sign,
    pub widths: Widths,
}
impl sdk__::typed::Encode for MarkRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "flag"); sdk__::typed::Encode::encode(&self.flag, s__); sdk__::cbor::write_text(s__, "sign"); sdk__::typed::Encode::encode(&self.sign, s__); sdk__::cbor::write_text(s__, "level"); sdk__::typed::Encode::encode(&self.level, s__); sdk__::cbor::write_text(s__, "widths"); sdk__::typed::Encode::encode(&self.widths, s__);  } }
impl sdk__::typed::FromValid for MarkRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { flag: <Flag as sdk__::typed::FromValid>::from_valid(v__.get("flag")?)?, level: <Level as sdk__::typed::FromValid>::from_valid(v__.get("level")?)?, sign: <Sign as sdk__::typed::FromValid>::from_valid(v__.get("sign")?)?, widths: <Widths as sdk__::typed::FromValid>::from_valid(v__.get("widths")?)?, }) } }
impl sdk__::wipe::Wipe for MarkRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.flag); sdk__::wipe::Wipe::wipe(&mut self.level); sdk__::wipe::Wipe::wipe(&mut self.sign); sdk__::wipe::Wipe::wipe(&mut self.widths); } }
impl sdk__::typed::Typed for MarkRequest { fn schema() -> &'static sdk__::schema::Node { &S__MarkRequest } }
pub static S__MarkRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__21);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkResponse {
    pub accepted: bool,
}
impl sdk__::typed::Encode for MarkResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "accepted"); sdk__::cbor::write_bool(s__, *(&self.accepted));  } }
impl sdk__::typed::FromValid for MarkResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { accepted: (v__.get("accepted")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for MarkResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.accepted); } }
impl sdk__::typed::Typed for MarkResponse { fn schema() -> &'static sdk__::schema::Node { &S__MarkResponse } }
pub static S__MarkResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__22);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sign {
    Neg1(Sign_Neg1),
    Num1(Sign_Num1),
}
impl sdk__::typed::Encode for Sign { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Neg1(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Num1(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for Sign { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Sign, v__)? { 0 => ::core::option::Option::Some(Self::Neg1(<Sign_Neg1 as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Num1(<Sign_Num1 as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Sign { fn wipe(&mut self) { match self { Self::Neg1(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Num1(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Sign { fn schema() -> &'static sdk__::schema::Node { &S__Sign } }
pub static S__Sign: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__23, &P__27);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sign_Neg1 {
    pub v: i16,
}
impl sdk__::typed::Encode for Sign_Neg1 { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "v"); sdk__::cbor::write_int(s__, i64::from(*(&self.v))); sdk__::cbor::write_text(s__, "sign"); sdk__::cbor::write_int(s__, -1);  } }
impl sdk__::typed::FromValid for Sign_Neg1 { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { v: <i16>::try_from((v__.get("v")?).as_i64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Sign_Neg1 { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.v); } }
impl sdk__::typed::Typed for Sign_Neg1 { fn schema() -> &'static sdk__::schema::Node { &S__Sign_Neg1 } }
static S__Sign_Neg1: sdk__::schema::Node = sdk__::schema::Node::Map(&F__29);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sign_Num1 {
    pub v: i16,
}
impl sdk__::typed::Encode for Sign_Num1 { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "v"); sdk__::cbor::write_int(s__, i64::from(*(&self.v))); sdk__::cbor::write_text(s__, "sign"); sdk__::cbor::write_uint(s__, 1);  } }
impl sdk__::typed::FromValid for Sign_Num1 { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { v: <i16>::try_from((v__.get("v")?).as_i64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Sign_Num1 { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.v); } }
impl sdk__::typed::Typed for Sign_Num1 { fn schema() -> &'static sdk__::schema::Node { &S__Sign_Num1 } }
static S__Sign_Num1: sdk__::schema::Node = sdk__::schema::Node::Map(&F__31);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Widths {
    pub code: sdk__::typed::BoundedText<8, 8>,
    pub short: i16,
    pub small: u8,
    pub word: i32,
}
impl sdk__::typed::Encode for Widths { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "code"); sdk__::cbor::write_text(s__, (&self.code).as_str()); sdk__::cbor::write_text(s__, "word"); sdk__::cbor::write_int(s__, i64::from(*(&self.word))); sdk__::cbor::write_text(s__, "short"); sdk__::cbor::write_int(s__, i64::from(*(&self.short))); sdk__::cbor::write_text(s__, "small"); sdk__::cbor::write_uint(s__, u64::from(*(&self.small)));  } }
impl sdk__::typed::FromValid for Widths { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <sdk__::typed::BoundedText<8, 8>>::new((v__.get("code")?).as_str()?).ok()?, short: <i16>::try_from((v__.get("short")?).as_i64()?).ok()?, small: <u8>::try_from((v__.get("small")?).as_u64()?).ok()?, word: <i32>::try_from((v__.get("word")?).as_i64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Widths { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.short); sdk__::wipe::Wipe::wipe(&mut self.small); sdk__::wipe::Wipe::wipe(&mut self.word); } }
impl sdk__::typed::Typed for Widths { fn schema() -> &'static sdk__::schema::Node { &S__Widths } }
pub static S__Widths: sdk__::schema::Node = sdk__::schema::Node::Map(&F__33);
static I__1: [&sdk__::schema::Node; 2] = [&S__Flag_False, &S__Flag_True];
static P__2: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__3: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__4: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Bool(false)), next: ::core::option::Option::Some(&P__2) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Bool(true)), next: ::core::option::Option::Some(&P__3) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__5: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "on", &B__4);
static N__6: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Bool(false));
static F__7: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "n", optional: false, node: &sdk__::schema::UINT8 }, sdk__::schema::Field { name: "on", optional: false, node: &N__6 }];
static N__8: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Bool(true));
static F__9: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "n", optional: false, node: &sdk__::schema::UINT8 }, sdk__::schema::Field { name: "on", optional: false, node: &N__8 }];
static N__10: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Nint(0));
static N__11: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Nint(1));
static N__12: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(0));
static I__13: [&sdk__::schema::Node; 3] = [&N__10, &N__11, &N__12];
static P__14: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__16: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__17: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Nint(0)), next: ::core::option::Option::Some(&P__15) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Nint(1)), next: ::core::option::Option::Some(&P__16) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__18: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__17);
static B__19: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(0), next: ::core::option::Option::Some(&P__14) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(1), next: ::core::option::Option::Some(&P__18) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(2), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(3), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(4), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(5), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(6), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(7), next: ::core::option::Option::None }];
static P__20: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::MajorType, "", &B__19);
static F__21: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "flag", optional: false, node: &S__Flag }, sdk__::schema::Field { name: "level", optional: false, node: &S__Level }, sdk__::schema::Field { name: "sign", optional: false, node: &S__Sign }, sdk__::schema::Field { name: "widths", optional: false, node: &S__Widths }];
static F__22: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "accepted", optional: false, node: &sdk__::schema::BOOL }];
static I__23: [&sdk__::schema::Node; 2] = [&S__Sign_Neg1, &S__Sign_Num1];
static P__24: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__25: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__26: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Uint(1)), next: ::core::option::Option::Some(&P__24) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Nint(0)), next: ::core::option::Option::Some(&P__25) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__27: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "sign", &B__26);
static N__28: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Nint(0));
static F__29: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "sign", optional: false, node: &N__28 }, sdk__::schema::Field { name: "v", optional: false, node: &sdk__::schema::INT16 }];
static N__30: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(1));
static F__31: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "sign", optional: false, node: &N__30 }, sdk__::schema::Field { name: "v", optional: false, node: &sdk__::schema::INT16 }];
static N__32: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 8, max: 8 });
static F__33: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "code", optional: false, node: &N__32 }, sdk__::schema::Field { name: "short", optional: false, node: &sdk__::schema::INT16 }, sdk__::schema::Field { name: "small", optional: false, node: &sdk__::schema::UINT8 }, sdk__::schema::Field { name: "word", optional: false, node: &sdk__::schema::INT32 }];
}
/// The C mirror of coverage_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_tstr_size_8_t = *const ::std::ffi::c_char;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_coverage_Flag_AR_False_t {
    pub n: u8,
    pub on: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_coverage_Flag_AR_True_t {
    pub n: u8,
    pub on: bool,
}
pub type logos_coverage_Level_KIND_t = u32;
pub const LOGOS_ARM_coverage_Level_CASE_Neg1: logos_coverage_Level_KIND_t = 0;
pub const LOGOS_ARM_coverage_Level_CASE_Neg2: logos_coverage_Level_KIND_t = 1;
pub const LOGOS_ARM_coverage_Level_CASE_Num0: logos_coverage_Level_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_coverage_Level_t {
    pub kind: logos_coverage_Level_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_coverage_Sign_AR_Neg1_t {
    pub sign: i64,
    pub v: i16,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_coverage_Sign_AR_Num1_t {
    pub sign: u64,
    pub v: i16,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_coverage_Widths_t {
    pub code: logos_tstr_size_8_t,
    pub short_: i16,
    pub small: u8,
    pub word: i32,
}
pub type logos_coverage_Flag_KIND_t = u32;
pub const LOGOS_ARM_coverage_Flag_CASE_False: logos_coverage_Flag_KIND_t = 0;
pub const LOGOS_ARM_coverage_Flag_CASE_True: logos_coverage_Flag_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_coverage_Flag_t_value {
    pub arm_False: logos_coverage_Flag_AR_False_t,
    pub arm_True: logos_coverage_Flag_AR_True_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_coverage_Flag_t {
    pub kind: logos_coverage_Flag_KIND_t,
    pub value: logos_coverage_Flag_t_value,
}
pub type logos_coverage_Sign_KIND_t = u32;
pub const LOGOS_ARM_coverage_Sign_CASE_Neg1: logos_coverage_Sign_KIND_t = 0;
pub const LOGOS_ARM_coverage_Sign_CASE_Num1: logos_coverage_Sign_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_coverage_Sign_t_value {
    pub arm_Neg1: logos_coverage_Sign_AR_Neg1_t,
    pub arm_Num1: logos_coverage_Sign_AR_Num1_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_coverage_Sign_t {
    pub kind: logos_coverage_Sign_KIND_t,
    pub value: logos_coverage_Sign_t_value,
}
pub type logos_coverage_Mark_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_coverage_Flag_t, *const logos_coverage_Level_t, *const logos_coverage_Sign_t, *const logos_coverage_Widths_t, *mut bool) -> sdk__::abi::c::logos_result_t;
}
