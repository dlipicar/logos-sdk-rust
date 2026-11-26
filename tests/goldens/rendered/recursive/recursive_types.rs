// recursive_types.rs: the Rust types, codec and schema of the recursive description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

#[rustfmt::skip]
pub mod recursive {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Branch {
    pub node: Node,
}
impl sdk__::typed::Encode for Branch { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "node"); sdk__::typed::Encode::encode(&self.node, s__);  } }
impl sdk__::typed::FromValid for Branch { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { node: <Node as sdk__::typed::FromValid>::from_valid(v__.get("node")?)?, }) } }
impl sdk__::wipe::Wipe for Branch { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.node); } }
impl sdk__::typed::Typed for Branch { fn schema() -> &'static sdk__::schema::Node { &S__Branch } }
pub static S__Branch: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Left {
    pub right: ::core::option::Option<::std::boxed::Box<Right>>,
}
impl sdk__::typed::Encode for Left { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.right.is_some())); if let ::core::option::Option::Some(x1__) = &self.right { sdk__::cbor::write_text(s__, "right"); sdk__::typed::Encode::encode(&**(x1__), s__); }  } }
impl sdk__::typed::FromValid for Left { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { right: match v__.get("right") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::boxed::Box::new(<Right as sdk__::typed::FromValid>::from_valid(x1__)?)), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Left { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.right { sdk__::wipe::Wipe::wipe(x1__); } self.right = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Left { fn schema() -> &'static sdk__::schema::Node { &S__Left } }
pub static S__Left: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub next: ::core::option::Option<::std::boxed::Box<Node>>,
    pub value: u64,
}
impl sdk__::typed::Encode for Node { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.next.is_some())); if let ::core::option::Option::Some(x1__) = &self.next { sdk__::cbor::write_text(s__, "next"); sdk__::typed::Encode::encode(&**(x1__), s__); } sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value));  } }
impl sdk__::typed::FromValid for Node { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { next: match v__.get("next") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::boxed::Box::new(<Node as sdk__::typed::FromValid>::from_valid(x1__)?)), ::core::option::Option::None => ::core::option::Option::None }, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for Node { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.next { sdk__::wipe::Wipe::wipe(x1__); } self.next = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for Node { fn schema() -> &'static sdk__::schema::Node { &S__Node } }
pub static S__Node: sdk__::schema::Node = sdk__::schema::Node::Map(&F__3);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Right {
    pub left: ::core::option::Option<::std::boxed::Box<Left>>,
}
impl sdk__::typed::Encode for Right { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.left.is_some())); if let ::core::option::Option::Some(x1__) = &self.left { sdk__::cbor::write_text(s__, "left"); sdk__::typed::Encode::encode(&**(x1__), s__); }  } }
impl sdk__::typed::FromValid for Right { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { left: match v__.get("left") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::boxed::Box::new(<Left as sdk__::typed::FromValid>::from_valid(x1__)?)), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Right { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.left { sdk__::wipe::Wipe::wipe(x1__); } self.left = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Right { fn schema() -> &'static sdk__::schema::Node { &S__Right } }
pub static S__Right: sdk__::schema::Node = sdk__::schema::Node::Map(&F__4);
static F__1: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "node", optional: false, node: &S__Node }];
static F__2: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "right", optional: true, node: &S__Right }];
static F__3: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "next", optional: true, node: &S__Node }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
static F__4: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "left", optional: true, node: &S__Left }];
}
/// The C mirror of recursive_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_recursive_Left_t {
    pub has_right: bool,
    pub right: *const logos_recursive_Right_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_recursive_Node_t {
    pub has_next: bool,
    pub next: *const logos_recursive_Node_t,
    pub value: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_recursive_Right_t {
    pub has_left: bool,
    pub left: *const logos_recursive_Left_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_recursive_Branch_t {
    pub node: logos_recursive_Node_t,
}
}
