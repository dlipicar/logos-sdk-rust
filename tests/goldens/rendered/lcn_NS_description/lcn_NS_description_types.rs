// lcn_NS_description_types.rs: the Rust types, codec and schema of the lcn_NS_description description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

#[rustfmt::skip]
pub mod lcn {
#[rustfmt::skip]
pub mod description {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub async_api: ::core::option::Option<::std::string::String>,
    pub call_surface: ::core::option::Option<::std::vec::Vec<u8>>,
    pub exports: ::std::vec::Vec<Symbol>,
    pub module: sdk__::typed::BoundedText<1, 64>,
    pub module_c: ::std::string::String,
    pub provider: bool,
}
impl sdk__::typed::Encode for Binding { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize + usize::from(self.async_api.is_some()) + usize::from(self.call_surface.is_some())); sdk__::cbor::write_text(s__, "module"); sdk__::cbor::write_text(s__, (&self.module).as_str()); sdk__::cbor::write_text(s__, "exports"); { let l1__ = &self.exports; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "module_c"); sdk__::cbor::write_text(s__, &self.module_c); sdk__::cbor::write_text(s__, "provider"); sdk__::cbor::write_bool(s__, *(&self.provider)); if let ::core::option::Option::Some(x1__) = &self.async_api { sdk__::cbor::write_text(s__, "async_api"); sdk__::cbor::write_text(s__, x1__); } if let ::core::option::Option::Some(x1__) = &self.call_surface { sdk__::cbor::write_text(s__, "call_surface"); sdk__::cbor::write_bytes(s__, x1__); }  } }
impl sdk__::typed::FromValid for Binding { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { async_api: match v__.get("async_api") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::string::String::from((x1__).as_str()?)), ::core::option::Option::None => ::core::option::Option::None }, call_surface: match v__.get("call_surface") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bytes()?.to_vec()), ::core::option::Option::None => ::core::option::Option::None }, exports: { let xs1__ = (v__.get("exports")?).as_array()?; let mut o1__: ::std::vec::Vec<Symbol> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Symbol as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, module: <sdk__::typed::BoundedText<1, 64>>::new((v__.get("module")?).as_str()?).ok()?, module_c: ::std::string::String::from((v__.get("module_c")?).as_str()?), provider: (v__.get("provider")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for Binding { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.async_api { sdk__::wipe::Wipe::wipe(x1__); } self.async_api = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.call_surface { sdk__::wipe::Wipe::wipe(x1__); } self.call_surface = ::core::option::Option::None; { let l1__ = &mut self.exports; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.module); sdk__::wipe::Wipe::wipe(&mut self.module_c); sdk__::wipe::Wipe::wipe(&mut self.provider); } }
impl sdk__::typed::Typed for Binding { fn schema() -> &'static sdk__::schema::Node { &S__Binding } }
pub static S__Binding: sdk__::schema::Node = sdk__::schema::Node::Map(&F__3);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BodyDeclaration {
    pub body: Node,
    pub kind: BodyDeclaration_Kind,
    pub name: ::std::string::String,
    pub subtree: [u8; 32],
}
impl sdk__::typed::Encode for BodyDeclaration { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "body"); sdk__::typed::Encode::encode(&self.body, s__); sdk__::cbor::write_text(s__, "kind"); sdk__::typed::Encode::encode(&self.kind, s__); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "subtree"); sdk__::cbor::write_bytes(s__, &self.subtree);  } }
impl sdk__::typed::FromValid for BodyDeclaration { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { body: <Node as sdk__::typed::FromValid>::from_valid(v__.get("body")?)?, kind: <BodyDeclaration_Kind as sdk__::typed::FromValid>::from_valid(v__.get("kind")?)?, name: ::std::string::String::from((v__.get("name")?).as_str()?), subtree: <[u8; 32]>::try_from((v__.get("subtree")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for BodyDeclaration { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.body); sdk__::wipe::Wipe::wipe(&mut self.kind); sdk__::wipe::Wipe::wipe(&mut self.name); sdk__::wipe::Wipe::wipe(&mut self.subtree); } }
impl sdk__::typed::Typed for BodyDeclaration { fn schema() -> &'static sdk__::schema::Node { &S__BodyDeclaration } }
pub static S__BodyDeclaration: sdk__::schema::Node = sdk__::schema::Node::Map(&F__5);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BodyDeclaration_Kind {
    Type,
    Event,
    MethodRequest,
    MethodResponse,
}
impl sdk__::typed::Encode for BodyDeclaration_Kind { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Type => { sdk__::cbor::write_text(s__, "type"); } Self::Event => { sdk__::cbor::write_text(s__, "event"); } Self::MethodRequest => { sdk__::cbor::write_text(s__, "method-request"); } Self::MethodResponse => { sdk__::cbor::write_text(s__, "method-response"); } } } }
impl sdk__::typed::FromValid for BodyDeclaration_Kind { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BodyDeclaration_Kind, v__)? { 0 => ::core::option::Option::Some(Self::Type), 1 => ::core::option::Option::Some(Self::Event), 2 => ::core::option::Option::Some(Self::MethodRequest), 3 => ::core::option::Option::Some(Self::MethodResponse), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BodyDeclaration_Kind { fn wipe(&mut self) { match self { Self::Type => {} Self::Event => {} Self::MethodRequest => {} Self::MethodResponse => {} }} }
impl sdk__::typed::Typed for BodyDeclaration_Kind { fn schema() -> &'static sdk__::schema::Node { &S__BodyDeclaration_Kind } }
static S__BodyDeclaration_Kind: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__10, &P__16);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoolLiteral {
    pub value_bool: bool,
}
impl sdk__::typed::Encode for BoolLiteral { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "scalar"); sdk__::cbor::write_text(s__, "bool"); sdk__::cbor::write_text(s__, "value_bool"); sdk__::cbor::write_bool(s__, *(&self.value_bool));  } }
impl sdk__::typed::FromValid for BoolLiteral { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value_bool: (v__.get("value_bool")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for BoolLiteral { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value_bool); } }
impl sdk__::typed::Typed for BoolLiteral { fn schema() -> &'static sdk__::schema::Node { &S__BoolLiteral } }
pub static S__BoolLiteral: sdk__::schema::Node = sdk__::schema::Node::Map(&F__18);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Branch {
    pub next: ::core::option::Option<Plan>,
    pub outcome: Outcome,
}
impl sdk__::typed::Encode for Branch { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.next.is_some())); if let ::core::option::Option::Some(x1__) = &self.next { sdk__::cbor::write_text(s__, "next"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "outcome"); sdk__::typed::Encode::encode(&self.outcome, s__);  } }
impl sdk__::typed::FromValid for Branch { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { next: match v__.get("next") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Plan as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, outcome: <Outcome as sdk__::typed::FromValid>::from_valid(v__.get("outcome")?)?, }) } }
impl sdk__::wipe::Wipe for Branch { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.next { sdk__::wipe::Wipe::wipe(x1__); } self.next = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.outcome); } }
impl sdk__::typed::Typed for Branch { fn schema() -> &'static sdk__::schema::Node { &S__Branch } }
pub static S__Branch: sdk__::schema::Node = sdk__::schema::Node::Map(&F__19);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CCase {
    pub arm: u32,
    pub label: ::std::string::String,
    pub name: ::std::string::String,
    pub value: u32,
}
impl sdk__::typed::Encode for CCase { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "arm"); sdk__::cbor::write_uint(s__, u64::from(*(&self.arm))); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "label"); sdk__::cbor::write_text(s__, &self.label); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, u64::from(*(&self.value)));  } }
impl sdk__::typed::FromValid for CCase { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { arm: <u32>::try_from((v__.get("arm")?).as_u64()?).ok()?, label: ::std::string::String::from((v__.get("label")?).as_str()?), name: ::std::string::String::from((v__.get("name")?).as_str()?), value: <u32>::try_from((v__.get("value")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for CCase { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.arm); sdk__::wipe::Wipe::wipe(&mut self.label); sdk__::wipe::Wipe::wipe(&mut self.name); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for CCase { fn schema() -> &'static sdk__::schema::Node { &S__CCase } }
pub static S__CCase: sdk__::schema::Node = sdk__::schema::Node::Map(&F__20);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CConstraint {
    pub aliased: ::std::string::String,
    pub name: ::std::string::String,
}
impl sdk__::typed::Encode for CConstraint { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "aliased"); sdk__::cbor::write_text(s__, &self.aliased);  } }
impl sdk__::typed::FromValid for CConstraint { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { aliased: ::std::string::String::from((v__.get("aliased")?).as_str()?), name: ::std::string::String::from((v__.get("name")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for CConstraint { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.aliased); sdk__::wipe::Wipe::wipe(&mut self.name); } }
impl sdk__::typed::Typed for CConstraint { fn schema() -> &'static sdk__::schema::Node { &S__CConstraint } }
pub static S__CConstraint: sdk__::schema::Node = sdk__::schema::Node::Map(&F__21);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CDef {
    Enum(CDef_Enum),
    Alias(CDef_Alias),
    Struct(CDef_Struct),
    Choice(CDef_Choice),
}
impl sdk__::typed::Encode for CDef { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Enum(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Alias(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Struct(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Choice(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for CDef { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__CDef, v__)? { 0 => ::core::option::Option::Some(Self::Enum(<CDef_Enum as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Alias(<CDef_Alias as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Struct(<CDef_Struct as sdk__::typed::FromValid>::from_valid(v__)?)), 3 => ::core::option::Option::Some(Self::Choice(<CDef_Choice as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for CDef { fn wipe(&mut self) { match self { Self::Enum(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Alias(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Struct(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Choice(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for CDef { fn schema() -> &'static sdk__::schema::Node { &S__CDef } }
pub static S__CDef: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__22, &P__32);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CDef_Enum {
    pub cases: ::std::vec::Vec<CCase>,
    pub doc: u32,
    pub key: ::std::string::String,
    pub local_stem: ::std::string::String,
    pub path: ::std::vec::Vec<Segment>,
    pub type_name: ::std::string::String,
}
impl sdk__::typed::Encode for CDef_Enum { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 7usize); sdk__::cbor::write_text(s__, "def"); sdk__::cbor::write_text(s__, "enum"); sdk__::cbor::write_text(s__, "doc"); sdk__::cbor::write_uint(s__, u64::from(*(&self.doc))); sdk__::cbor::write_text(s__, "key"); sdk__::cbor::write_text(s__, &self.key); sdk__::cbor::write_text(s__, "path"); { let l1__ = &self.path; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "cases"); { let l1__ = &self.cases; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "type_name"); sdk__::cbor::write_text(s__, &self.type_name); sdk__::cbor::write_text(s__, "local_stem"); sdk__::cbor::write_text(s__, &self.local_stem);  } }
impl sdk__::typed::FromValid for CDef_Enum { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { cases: { let xs1__ = (v__.get("cases")?).as_array()?; let mut o1__: ::std::vec::Vec<CCase> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CCase as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, doc: <u32>::try_from((v__.get("doc")?).as_u64()?).ok()?, key: ::std::string::String::from((v__.get("key")?).as_str()?), local_stem: ::std::string::String::from((v__.get("local_stem")?).as_str()?), path: { let xs1__ = (v__.get("path")?).as_array()?; let mut o1__: ::std::vec::Vec<Segment> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Segment as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, type_name: ::std::string::String::from((v__.get("type_name")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for CDef_Enum { fn wipe(&mut self) { { let l1__ = &mut self.cases; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.doc); sdk__::wipe::Wipe::wipe(&mut self.key); sdk__::wipe::Wipe::wipe(&mut self.local_stem); { let l1__ = &mut self.path; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.type_name); } }
impl sdk__::typed::Typed for CDef_Enum { fn schema() -> &'static sdk__::schema::Node { &S__CDef_Enum } }
static S__CDef_Enum: sdk__::schema::Node = sdk__::schema::Node::Map(&F__36);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CDef_Alias {
    pub aliased: ::std::string::String,
    pub doc: u32,
    pub key: ::std::string::String,
    pub local_stem: ::std::string::String,
    pub needs: ::std::vec::Vec<::std::string::String>,
    pub type_name: ::std::string::String,
}
impl sdk__::typed::Encode for CDef_Alias { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 7usize); sdk__::cbor::write_text(s__, "def"); sdk__::cbor::write_text(s__, "alias"); sdk__::cbor::write_text(s__, "doc"); sdk__::cbor::write_uint(s__, u64::from(*(&self.doc))); sdk__::cbor::write_text(s__, "key"); sdk__::cbor::write_text(s__, &self.key); sdk__::cbor::write_text(s__, "needs"); { let l1__ = &self.needs; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_text(s__, x1__); } } sdk__::cbor::write_text(s__, "aliased"); sdk__::cbor::write_text(s__, &self.aliased); sdk__::cbor::write_text(s__, "type_name"); sdk__::cbor::write_text(s__, &self.type_name); sdk__::cbor::write_text(s__, "local_stem"); sdk__::cbor::write_text(s__, &self.local_stem);  } }
impl sdk__::typed::FromValid for CDef_Alias { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { aliased: ::std::string::String::from((v__.get("aliased")?).as_str()?), doc: <u32>::try_from((v__.get("doc")?).as_u64()?).ok()?, key: ::std::string::String::from((v__.get("key")?).as_str()?), local_stem: ::std::string::String::from((v__.get("local_stem")?).as_str()?), needs: { let xs1__ = (v__.get("needs")?).as_array()?; let mut o1__: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(::std::string::String::from((x1__).as_str()?)); } o1__ }, type_name: ::std::string::String::from((v__.get("type_name")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for CDef_Alias { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.aliased); sdk__::wipe::Wipe::wipe(&mut self.doc); sdk__::wipe::Wipe::wipe(&mut self.key); sdk__::wipe::Wipe::wipe(&mut self.local_stem); { let l1__ = &mut self.needs; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.type_name); } }
impl sdk__::typed::Typed for CDef_Alias { fn schema() -> &'static sdk__::schema::Node { &S__CDef_Alias } }
static S__CDef_Alias: sdk__::schema::Node = sdk__::schema::Node::Map(&F__39);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CDef_Struct {
    pub doc: u32,
    pub forward: bool,
    pub key: ::std::string::String,
    pub local_stem: ::std::string::String,
    pub members: ::std::vec::Vec<CMember>,
    pub path: ::std::vec::Vec<Segment>,
    pub tag: ::std::string::String,
    pub type_name: ::std::string::String,
}
impl sdk__::typed::Encode for CDef_Struct { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 9usize); sdk__::cbor::write_text(s__, "def"); sdk__::cbor::write_text(s__, "struct"); sdk__::cbor::write_text(s__, "doc"); sdk__::cbor::write_uint(s__, u64::from(*(&self.doc))); sdk__::cbor::write_text(s__, "key"); sdk__::cbor::write_text(s__, &self.key); sdk__::cbor::write_text(s__, "tag"); sdk__::cbor::write_text(s__, &self.tag); sdk__::cbor::write_text(s__, "path"); { let l1__ = &self.path; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "forward"); sdk__::cbor::write_bool(s__, *(&self.forward)); sdk__::cbor::write_text(s__, "members"); { let l1__ = &self.members; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "type_name"); sdk__::cbor::write_text(s__, &self.type_name); sdk__::cbor::write_text(s__, "local_stem"); sdk__::cbor::write_text(s__, &self.local_stem);  } }
impl sdk__::typed::FromValid for CDef_Struct { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { doc: <u32>::try_from((v__.get("doc")?).as_u64()?).ok()?, forward: (v__.get("forward")?).as_bool()?, key: ::std::string::String::from((v__.get("key")?).as_str()?), local_stem: ::std::string::String::from((v__.get("local_stem")?).as_str()?), members: { let xs1__ = (v__.get("members")?).as_array()?; let mut o1__: ::std::vec::Vec<CMember> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CMember as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, path: { let xs1__ = (v__.get("path")?).as_array()?; let mut o1__: ::std::vec::Vec<Segment> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Segment as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, tag: ::std::string::String::from((v__.get("tag")?).as_str()?), type_name: ::std::string::String::from((v__.get("type_name")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for CDef_Struct { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.doc); sdk__::wipe::Wipe::wipe(&mut self.forward); sdk__::wipe::Wipe::wipe(&mut self.key); sdk__::wipe::Wipe::wipe(&mut self.local_stem); { let l1__ = &mut self.members; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.path; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.tag); sdk__::wipe::Wipe::wipe(&mut self.type_name); } }
impl sdk__::typed::Typed for CDef_Struct { fn schema() -> &'static sdk__::schema::Node { &S__CDef_Struct } }
static S__CDef_Struct: sdk__::schema::Node = sdk__::schema::Node::Map(&F__43);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CDef_Choice {
    pub cases: ::std::vec::Vec<CCase>,
    pub doc: u32,
    pub forward: bool,
    pub key: ::std::string::String,
    pub kind_name: ::std::string::String,
    pub local_stem: ::std::string::String,
    pub members: ::std::vec::Vec<CMember>,
    pub path: ::std::vec::Vec<Segment>,
    pub tag: ::std::string::String,
    pub type_name: ::std::string::String,
}
impl sdk__::typed::Encode for CDef_Choice { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 11usize); sdk__::cbor::write_text(s__, "def"); sdk__::cbor::write_text(s__, "choice"); sdk__::cbor::write_text(s__, "doc"); sdk__::cbor::write_uint(s__, u64::from(*(&self.doc))); sdk__::cbor::write_text(s__, "key"); sdk__::cbor::write_text(s__, &self.key); sdk__::cbor::write_text(s__, "tag"); sdk__::cbor::write_text(s__, &self.tag); sdk__::cbor::write_text(s__, "path"); { let l1__ = &self.path; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "cases"); { let l1__ = &self.cases; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "forward"); sdk__::cbor::write_bool(s__, *(&self.forward)); sdk__::cbor::write_text(s__, "members"); { let l1__ = &self.members; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "kind_name"); sdk__::cbor::write_text(s__, &self.kind_name); sdk__::cbor::write_text(s__, "type_name"); sdk__::cbor::write_text(s__, &self.type_name); sdk__::cbor::write_text(s__, "local_stem"); sdk__::cbor::write_text(s__, &self.local_stem);  } }
impl sdk__::typed::FromValid for CDef_Choice { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { cases: { let xs1__ = (v__.get("cases")?).as_array()?; let mut o1__: ::std::vec::Vec<CCase> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CCase as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, doc: <u32>::try_from((v__.get("doc")?).as_u64()?).ok()?, forward: (v__.get("forward")?).as_bool()?, key: ::std::string::String::from((v__.get("key")?).as_str()?), kind_name: ::std::string::String::from((v__.get("kind_name")?).as_str()?), local_stem: ::std::string::String::from((v__.get("local_stem")?).as_str()?), members: { let xs1__ = (v__.get("members")?).as_array()?; let mut o1__: ::std::vec::Vec<CMember> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CMember as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, path: { let xs1__ = (v__.get("path")?).as_array()?; let mut o1__: ::std::vec::Vec<Segment> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Segment as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, tag: ::std::string::String::from((v__.get("tag")?).as_str()?), type_name: ::std::string::String::from((v__.get("type_name")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for CDef_Choice { fn wipe(&mut self) { { let l1__ = &mut self.cases; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.doc); sdk__::wipe::Wipe::wipe(&mut self.forward); sdk__::wipe::Wipe::wipe(&mut self.key); sdk__::wipe::Wipe::wipe(&mut self.kind_name); sdk__::wipe::Wipe::wipe(&mut self.local_stem); { let l1__ = &mut self.members; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.path; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.tag); sdk__::wipe::Wipe::wipe(&mut self.type_name); } }
impl sdk__::typed::Typed for CDef_Choice { fn schema() -> &'static sdk__::schema::Node { &S__CDef_Choice } }
static S__CDef_Choice: sdk__::schema::Node = sdk__::schema::Node::Map(&F__48);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CDocMacro {
    pub doc: u32,
    pub name: ::std::string::String,
    pub value: ::std::string::String,
}
impl sdk__::typed::Encode for CDocMacro { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "doc"); sdk__::cbor::write_uint(s__, u64::from(*(&self.doc))); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, &self.value);  } }
impl sdk__::typed::FromValid for CDocMacro { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { doc: <u32>::try_from((v__.get("doc")?).as_u64()?).ok()?, name: ::std::string::String::from((v__.get("name")?).as_str()?), value: ::std::string::String::from((v__.get("value")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for CDocMacro { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.doc); sdk__::wipe::Wipe::wipe(&mut self.name); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for CDocMacro { fn schema() -> &'static sdk__::schema::Node { &S__CDocMacro } }
pub static S__CDocMacro: sdk__::schema::Node = sdk__::schema::Node::Map(&F__49);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CHalf {
    pub doc: u32,
    pub local_stem: ::std::string::String,
    pub members: ::std::vec::Vec<CMember>,
    pub name: ::std::string::String,
}
impl sdk__::typed::Encode for CHalf { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "doc"); sdk__::cbor::write_uint(s__, u64::from(*(&self.doc))); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "members"); { let l1__ = &self.members; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "local_stem"); sdk__::cbor::write_text(s__, &self.local_stem);  } }
impl sdk__::typed::FromValid for CHalf { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { doc: <u32>::try_from((v__.get("doc")?).as_u64()?).ok()?, local_stem: ::std::string::String::from((v__.get("local_stem")?).as_str()?), members: { let xs1__ = (v__.get("members")?).as_array()?; let mut o1__: ::std::vec::Vec<CMember> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CMember as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, name: ::std::string::String::from((v__.get("name")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for CHalf { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.doc); sdk__::wipe::Wipe::wipe(&mut self.local_stem); { let l1__ = &mut self.members; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.name); } }
impl sdk__::typed::Typed for CHalf { fn schema() -> &'static sdk__::schema::Node { &S__CHalf } }
pub static S__CHalf: sdk__::schema::Node = sdk__::schema::Node::Map(&F__51);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CLayout {
    pub constraints: ::std::vec::Vec<CConstraint>,
    pub defs: ::std::vec::Vec<CDef>,
    pub halves: ::std::vec::Vec<CHalf>,
    pub headers: ::std::vec::Vec<::std::string::String>,
    pub macros: ::std::vec::Vec<CDocMacro>,
    pub methods: ::std::vec::Vec<CMethod>,
    pub module_constants: ::std::vec::Vec<CMacro>,
    pub module_symbols: ::std::vec::Vec<Symbol>,
    pub stem: ::std::string::String,
}
impl sdk__::typed::Encode for CLayout { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 9usize); sdk__::cbor::write_text(s__, "defs"); { let l1__ = &self.defs; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "stem"); sdk__::cbor::write_text(s__, &self.stem); sdk__::cbor::write_text(s__, "halves"); { let l1__ = &self.halves; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "macros"); { let l1__ = &self.macros; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "headers"); { let l1__ = &self.headers; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_text(s__, x1__); } } sdk__::cbor::write_text(s__, "methods"); { let l1__ = &self.methods; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "constraints"); { let l1__ = &self.constraints; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "module_symbols"); { let l1__ = &self.module_symbols; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "module_constants"); { let l1__ = &self.module_constants; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for CLayout { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { constraints: { let xs1__ = (v__.get("constraints")?).as_array()?; let mut o1__: ::std::vec::Vec<CConstraint> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CConstraint as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, defs: { let xs1__ = (v__.get("defs")?).as_array()?; let mut o1__: ::std::vec::Vec<CDef> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CDef as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, halves: { let xs1__ = (v__.get("halves")?).as_array()?; let mut o1__: ::std::vec::Vec<CHalf> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CHalf as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, headers: { let xs1__ = (v__.get("headers")?).as_array()?; let mut o1__: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(::std::string::String::from((x1__).as_str()?)); } o1__ }, macros: { let xs1__ = (v__.get("macros")?).as_array()?; let mut o1__: ::std::vec::Vec<CDocMacro> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CDocMacro as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, methods: { let xs1__ = (v__.get("methods")?).as_array()?; let mut o1__: ::std::vec::Vec<CMethod> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CMethod as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, module_constants: { let xs1__ = (v__.get("module_constants")?).as_array()?; let mut o1__: ::std::vec::Vec<CMacro> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CMacro as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, module_symbols: { let xs1__ = (v__.get("module_symbols")?).as_array()?; let mut o1__: ::std::vec::Vec<Symbol> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Symbol as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, stem: ::std::string::String::from((v__.get("stem")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for CLayout { fn wipe(&mut self) { { let l1__ = &mut self.constraints; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.defs; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.halves; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.headers; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.macros; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.methods; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.module_constants; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.module_symbols; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.stem); } }
impl sdk__::typed::Typed for CLayout { fn schema() -> &'static sdk__::schema::Node { &S__CLayout } }
pub static S__CLayout: sdk__::schema::Node = sdk__::schema::Node::Map(&F__60);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CMacro {
    pub name: ::std::string::String,
    pub value: ::std::string::String,
}
impl sdk__::typed::Encode for CMacro { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, &self.value);  } }
impl sdk__::typed::FromValid for CMacro { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { name: ::std::string::String::from((v__.get("name")?).as_str()?), value: ::std::string::String::from((v__.get("value")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for CMacro { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.name); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for CMacro { fn schema() -> &'static sdk__::schema::Node { &S__CMacro } }
pub static S__CMacro: sdk__::schema::Node = sdk__::schema::Node::Map(&F__61);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CMember {
    pub array_size: ::core::option::Option<u64>,
    pub by_pointer: bool,
    pub ctype: ::std::string::String,
    pub element: ::core::option::Option<::std::string::String>,
    pub list_target: ::core::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    pub path: ::std::vec::Vec<Segment>,
    pub raw: ::std::string::String,
    pub recursive: bool,
    pub role: CMember_Role,
    pub target: ::core::option::Option<::std::string::String>,
}
impl sdk__::typed::Encode for CMember { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 7usize + usize::from(self.array_size.is_some()) + usize::from(self.element.is_some()) + usize::from(self.list_target.is_some()) + usize::from(self.target.is_some())); sdk__::cbor::write_text(s__, "raw"); sdk__::cbor::write_text(s__, &self.raw); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "path"); { let l1__ = &self.path; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "role"); sdk__::typed::Encode::encode(&self.role, s__); sdk__::cbor::write_text(s__, "ctype"); sdk__::cbor::write_text(s__, &self.ctype); if let ::core::option::Option::Some(x1__) = &self.target { sdk__::cbor::write_text(s__, "target"); sdk__::cbor::write_text(s__, x1__); } if let ::core::option::Option::Some(x1__) = &self.element { sdk__::cbor::write_text(s__, "element"); sdk__::cbor::write_text(s__, x1__); } sdk__::cbor::write_text(s__, "recursive"); sdk__::cbor::write_bool(s__, *(&self.recursive)); if let ::core::option::Option::Some(x1__) = &self.array_size { sdk__::cbor::write_text(s__, "array_size"); sdk__::cbor::write_uint(s__, *(x1__)); } sdk__::cbor::write_text(s__, "by_pointer"); sdk__::cbor::write_bool(s__, *(&self.by_pointer)); if let ::core::option::Option::Some(x1__) = &self.list_target { sdk__::cbor::write_text(s__, "list_target"); sdk__::cbor::write_text(s__, x1__); }  } }
impl sdk__::typed::FromValid for CMember { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { array_size: match v__.get("array_size") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, by_pointer: (v__.get("by_pointer")?).as_bool()?, ctype: ::std::string::String::from((v__.get("ctype")?).as_str()?), element: match v__.get("element") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::string::String::from((x1__).as_str()?)), ::core::option::Option::None => ::core::option::Option::None }, list_target: match v__.get("list_target") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::string::String::from((x1__).as_str()?)), ::core::option::Option::None => ::core::option::Option::None }, name: ::std::string::String::from((v__.get("name")?).as_str()?), path: { let xs1__ = (v__.get("path")?).as_array()?; let mut o1__: ::std::vec::Vec<Segment> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Segment as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, raw: ::std::string::String::from((v__.get("raw")?).as_str()?), recursive: (v__.get("recursive")?).as_bool()?, role: <CMember_Role as sdk__::typed::FromValid>::from_valid(v__.get("role")?)?, target: match v__.get("target") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::string::String::from((x1__).as_str()?)), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for CMember { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.array_size { sdk__::wipe::Wipe::wipe(x1__); } self.array_size = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.by_pointer); sdk__::wipe::Wipe::wipe(&mut self.ctype); if let ::core::option::Option::Some(x1__) = &mut self.element { sdk__::wipe::Wipe::wipe(x1__); } self.element = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.list_target { sdk__::wipe::Wipe::wipe(x1__); } self.list_target = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.name); { let l1__ = &mut self.path; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.raw); sdk__::wipe::Wipe::wipe(&mut self.recursive); sdk__::wipe::Wipe::wipe(&mut self.role); if let ::core::option::Option::Some(x1__) = &mut self.target { sdk__::wipe::Wipe::wipe(x1__); } self.target = ::core::option::Option::None; } }
impl sdk__::typed::Typed for CMember { fn schema() -> &'static sdk__::schema::Node { &S__CMember } }
pub static S__CMember: sdk__::schema::Node = sdk__::schema::Node::Map(&F__63);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CMember_Role {
    Len,
    List,
    Array,
    Bytes,
    Count,
    Empty,
    Value,
    Presence,
}
impl sdk__::typed::Encode for CMember_Role { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Len => { sdk__::cbor::write_text(s__, "len"); } Self::List => { sdk__::cbor::write_text(s__, "list"); } Self::Array => { sdk__::cbor::write_text(s__, "array"); } Self::Bytes => { sdk__::cbor::write_text(s__, "bytes"); } Self::Count => { sdk__::cbor::write_text(s__, "count"); } Self::Empty => { sdk__::cbor::write_text(s__, "empty"); } Self::Value => { sdk__::cbor::write_text(s__, "value"); } Self::Presence => { sdk__::cbor::write_text(s__, "presence"); } } } }
impl sdk__::typed::FromValid for CMember_Role { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__CMember_Role, v__)? { 0 => ::core::option::Option::Some(Self::Len), 1 => ::core::option::Option::Some(Self::List), 2 => ::core::option::Option::Some(Self::Array), 3 => ::core::option::Option::Some(Self::Bytes), 4 => ::core::option::Option::Some(Self::Count), 5 => ::core::option::Option::Some(Self::Empty), 6 => ::core::option::Option::Some(Self::Value), 7 => ::core::option::Option::Some(Self::Presence), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for CMember_Role { fn wipe(&mut self) { match self { Self::Len => {} Self::List => {} Self::Array => {} Self::Bytes => {} Self::Count => {} Self::Empty => {} Self::Value => {} Self::Presence => {} }} }
impl sdk__::typed::Typed for CMember_Role { fn schema() -> &'static sdk__::schema::Node { &S__CMember_Role } }
static S__CMember_Role: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__72, &P__82);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CMethod {
    pub bare: ::std::string::String,
    pub call: ::core::option::Option<::std::string::String>,
    pub component: ::std::string::String,
    pub doc: u32,
    pub fn_typedef: ::std::string::String,
    pub name: ::std::string::String,
    pub params: ::std::vec::Vec<CParam>,
    pub request: ::std::string::String,
    pub response: ::std::string::String,
}
impl sdk__::typed::Encode for CMethod { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 8usize + usize::from(self.call.is_some())); sdk__::cbor::write_text(s__, "doc"); sdk__::cbor::write_uint(s__, u64::from(*(&self.doc))); sdk__::cbor::write_text(s__, "bare"); sdk__::cbor::write_text(s__, &self.bare); if let ::core::option::Option::Some(x1__) = &self.call { sdk__::cbor::write_text(s__, "call"); sdk__::cbor::write_text(s__, x1__); } sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "params"); { let l1__ = &self.params; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "request"); sdk__::cbor::write_text(s__, &self.request); sdk__::cbor::write_text(s__, "response"); sdk__::cbor::write_text(s__, &self.response); sdk__::cbor::write_text(s__, "component"); sdk__::cbor::write_text(s__, &self.component); sdk__::cbor::write_text(s__, "fn_typedef"); sdk__::cbor::write_text(s__, &self.fn_typedef);  } }
impl sdk__::typed::FromValid for CMethod { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { bare: ::std::string::String::from((v__.get("bare")?).as_str()?), call: match v__.get("call") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::string::String::from((x1__).as_str()?)), ::core::option::Option::None => ::core::option::Option::None }, component: ::std::string::String::from((v__.get("component")?).as_str()?), doc: <u32>::try_from((v__.get("doc")?).as_u64()?).ok()?, fn_typedef: ::std::string::String::from((v__.get("fn_typedef")?).as_str()?), name: ::std::string::String::from((v__.get("name")?).as_str()?), params: { let xs1__ = (v__.get("params")?).as_array()?; let mut o1__: ::std::vec::Vec<CParam> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CParam as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, request: ::std::string::String::from((v__.get("request")?).as_str()?), response: ::std::string::String::from((v__.get("response")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for CMethod { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.bare); if let ::core::option::Option::Some(x1__) = &mut self.call { sdk__::wipe::Wipe::wipe(x1__); } self.call = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.component); sdk__::wipe::Wipe::wipe(&mut self.doc); sdk__::wipe::Wipe::wipe(&mut self.fn_typedef); sdk__::wipe::Wipe::wipe(&mut self.name); { let l1__ = &mut self.params; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.request); sdk__::wipe::Wipe::wipe(&mut self.response); } }
impl sdk__::typed::Typed for CMethod { fn schema() -> &'static sdk__::schema::Node { &S__CMethod } }
pub static S__CMethod: sdk__::schema::Node = sdk__::schema::Node::Map(&F__84);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CParam {
    pub array_size: ::core::option::Option<u64>,
    pub ctype: ::std::string::String,
    pub member: ::core::option::Option<u32>,
    pub name: ::std::string::String,
    pub role: CParam_Role,
}
impl sdk__::typed::Encode for CParam { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.array_size.is_some()) + usize::from(self.member.is_some())); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "role"); sdk__::typed::Encode::encode(&self.role, s__); sdk__::cbor::write_text(s__, "ctype"); sdk__::cbor::write_text(s__, &self.ctype); if let ::core::option::Option::Some(x1__) = &self.member { sdk__::cbor::write_text(s__, "member"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } if let ::core::option::Option::Some(x1__) = &self.array_size { sdk__::cbor::write_text(s__, "array_size"); sdk__::cbor::write_uint(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for CParam { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { array_size: match v__.get("array_size") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, ctype: ::std::string::String::from((v__.get("ctype")?).as_str()?), member: match v__.get("member") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, name: ::std::string::String::from((v__.get("name")?).as_str()?), role: <CParam_Role as sdk__::typed::FromValid>::from_valid(v__.get("role")?)?, }) } }
impl sdk__::wipe::Wipe for CParam { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.array_size { sdk__::wipe::Wipe::wipe(x1__); } self.array_size = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.ctype); if let ::core::option::Option::Some(x1__) = &mut self.member { sdk__::wipe::Wipe::wipe(x1__); } self.member = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.name); sdk__::wipe::Wipe::wipe(&mut self.role); } }
impl sdk__::typed::Typed for CParam { fn schema() -> &'static sdk__::schema::Node { &S__CParam } }
pub static S__CParam: sdk__::schema::Node = sdk__::schema::Node::Map(&F__85);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CParam_Role {
    Module,
    Request,
    Response,
    RequestMember,
    ResponseOwner,
    ResponseMember,
}
impl sdk__::typed::Encode for CParam_Role { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Module => { sdk__::cbor::write_text(s__, "module"); } Self::Request => { sdk__::cbor::write_text(s__, "request"); } Self::Response => { sdk__::cbor::write_text(s__, "response"); } Self::RequestMember => { sdk__::cbor::write_text(s__, "request-member"); } Self::ResponseOwner => { sdk__::cbor::write_text(s__, "response-owner"); } Self::ResponseMember => { sdk__::cbor::write_text(s__, "response-member"); } } } }
impl sdk__::typed::FromValid for CParam_Role { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__CParam_Role, v__)? { 0 => ::core::option::Option::Some(Self::Module), 1 => ::core::option::Option::Some(Self::Request), 2 => ::core::option::Option::Some(Self::Response), 3 => ::core::option::Option::Some(Self::RequestMember), 4 => ::core::option::Option::Some(Self::ResponseOwner), 5 => ::core::option::Option::Some(Self::ResponseMember), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for CParam_Role { fn wipe(&mut self) { match self { Self::Module => {} Self::Request => {} Self::Response => {} Self::RequestMember => {} Self::ResponseOwner => {} Self::ResponseMember => {} }} }
impl sdk__::typed::Typed for CParam_Role { fn schema() -> &'static sdk__::schema::Node { &S__CParam_Role } }
static S__CParam_Role: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__92, &P__100);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    pub document: Document,
    pub live: bool,
    pub root: ::std::string::String,
}
impl sdk__::typed::Encode for Configuration { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "live"); sdk__::cbor::write_bool(s__, *(&self.live)); sdk__::cbor::write_text(s__, "root"); sdk__::cbor::write_text(s__, &self.root); sdk__::cbor::write_text(s__, "document"); sdk__::typed::Encode::encode(&self.document, s__);  } }
impl sdk__::typed::FromValid for Configuration { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { document: <Document as sdk__::typed::FromValid>::from_valid(v__.get("document")?)?, live: (v__.get("live")?).as_bool()?, root: ::std::string::String::from((v__.get("root")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for Configuration { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.document); sdk__::wipe::Wipe::wipe(&mut self.live); sdk__::wipe::Wipe::wipe(&mut self.root); } }
impl sdk__::typed::Typed for Configuration { fn schema() -> &'static sdk__::schema::Node { &S__Configuration } }
pub static S__Configuration: sdk__::schema::Node = sdk__::schema::Node::Map(&F__101);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub c_context_markers: ::std::vec::Vec<::std::string::String>,
    pub c_mapping_revision: u32,
    pub commitment_model: ::std::string::String,
    pub common_root: [u8; 32],
    pub hash_profile: ::std::string::String,
    pub hash_suite: ::std::string::String,
    pub spec_revision: ::std::string::String,
}
impl sdk__::typed::Encode for Context { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 7usize); sdk__::cbor::write_text(s__, "hash_suite"); sdk__::cbor::write_text(s__, &self.hash_suite); sdk__::cbor::write_text(s__, "common_root"); sdk__::cbor::write_bytes(s__, &self.common_root); sdk__::cbor::write_text(s__, "hash_profile"); sdk__::cbor::write_text(s__, &self.hash_profile); sdk__::cbor::write_text(s__, "spec_revision"); sdk__::cbor::write_text(s__, &self.spec_revision); sdk__::cbor::write_text(s__, "commitment_model"); sdk__::cbor::write_text(s__, &self.commitment_model); sdk__::cbor::write_text(s__, "c_context_markers"); { let l1__ = &self.c_context_markers; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_text(s__, x1__); } } sdk__::cbor::write_text(s__, "c_mapping_revision"); sdk__::cbor::write_uint(s__, u64::from(*(&self.c_mapping_revision)));  } }
impl sdk__::typed::FromValid for Context { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { c_context_markers: { let xs1__ = (v__.get("c_context_markers")?).as_array()?; let mut o1__: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(::std::string::String::from((x1__).as_str()?)); } o1__ }, c_mapping_revision: <u32>::try_from((v__.get("c_mapping_revision")?).as_u64()?).ok()?, commitment_model: ::std::string::String::from((v__.get("commitment_model")?).as_str()?), common_root: <[u8; 32]>::try_from((v__.get("common_root")?).as_bytes()?).ok()?, hash_profile: ::std::string::String::from((v__.get("hash_profile")?).as_str()?), hash_suite: ::std::string::String::from((v__.get("hash_suite")?).as_str()?), spec_revision: ::std::string::String::from((v__.get("spec_revision")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for Context { fn wipe(&mut self) { { let l1__ = &mut self.c_context_markers; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.c_mapping_revision); sdk__::wipe::Wipe::wipe(&mut self.commitment_model); sdk__::wipe::Wipe::wipe(&mut self.common_root); sdk__::wipe::Wipe::wipe(&mut self.hash_profile); sdk__::wipe::Wipe::wipe(&mut self.hash_suite); sdk__::wipe::Wipe::wipe(&mut self.spec_revision); } }
impl sdk__::typed::Typed for Context { fn schema() -> &'static sdk__::schema::Node { &S__Context } }
pub static S__Context: sdk__::schema::Node = sdk__::schema::Node::Map(&F__104);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Declaration {
    LcnNsDescriptionBodyDeclaration(BodyDeclaration),
    LcnNsDescriptionMethodDeclaration(MethodDeclaration),
}
impl sdk__::typed::Encode for Declaration { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::LcnNsDescriptionBodyDeclaration(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::LcnNsDescriptionMethodDeclaration(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for Declaration { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Declaration, v__)? { 0 => ::core::option::Option::Some(Self::LcnNsDescriptionBodyDeclaration(<BodyDeclaration as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::LcnNsDescriptionMethodDeclaration(<MethodDeclaration as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Declaration { fn wipe(&mut self) { match self { Self::LcnNsDescriptionBodyDeclaration(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::LcnNsDescriptionMethodDeclaration(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Declaration { fn schema() -> &'static sdk__::schema::Node { &S__Declaration } }
pub static S__Declaration: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__105, &P__109);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Description {
    pub binding: ::core::option::Option<Binding>,
    pub c: CLayout,
    pub configuration: ::core::option::Option<Configuration>,
    pub context: Context,
    pub documents: ::std::vec::Vec<Document>,
    pub surface: Surface,
    pub system: bool,
}
impl sdk__::typed::Encode for Description { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 7usize + usize::from(self.binding.is_some()) + usize::from(self.configuration.is_some())); sdk__::cbor::write_text(s__, "c"); sdk__::typed::Encode::encode(&self.c, s__); sdk__::cbor::write_text(s__, "format"); sdk__::cbor::write_text(s__, "logos-binding-description"); sdk__::cbor::write_text(s__, "system"); sdk__::cbor::write_bool(s__, *(&self.system)); if let ::core::option::Option::Some(x1__) = &self.binding { sdk__::cbor::write_text(s__, "binding"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "context"); sdk__::typed::Encode::encode(&self.context, s__); sdk__::cbor::write_text(s__, "surface"); sdk__::typed::Encode::encode(&self.surface, s__); sdk__::cbor::write_text(s__, "version"); sdk__::cbor::write_uint(s__, 1); sdk__::cbor::write_text(s__, "documents"); { let l1__ = &self.documents; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } if let ::core::option::Option::Some(x1__) = &self.configuration { sdk__::cbor::write_text(s__, "configuration"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for Description { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { binding: match v__.get("binding") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Binding as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, c: <CLayout as sdk__::typed::FromValid>::from_valid(v__.get("c")?)?, configuration: match v__.get("configuration") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Configuration as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, context: <Context as sdk__::typed::FromValid>::from_valid(v__.get("context")?)?, documents: { let xs1__ = (v__.get("documents")?).as_array()?; let mut o1__: ::std::vec::Vec<Document> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Document as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, surface: <Surface as sdk__::typed::FromValid>::from_valid(v__.get("surface")?)?, system: (v__.get("system")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for Description { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.binding { sdk__::wipe::Wipe::wipe(x1__); } self.binding = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.c); if let ::core::option::Option::Some(x1__) = &mut self.configuration { sdk__::wipe::Wipe::wipe(x1__); } self.configuration = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.context); { let l1__ = &mut self.documents; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.surface); sdk__::wipe::Wipe::wipe(&mut self.system); } }
impl sdk__::typed::Typed for Description { fn schema() -> &'static sdk__::schema::Node { &S__Description } }
pub static S__Description: sdk__::schema::Node = sdk__::schema::Node::Map(&F__113);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub c_constants: ::std::vec::Vec<CMacro>,
    pub c_namespace: ::std::string::String,
    pub declarations: ::std::vec::Vec<Declaration>,
    pub implements: ::std::vec::Vec<[u8; 32]>,
    pub model_id: ::std::string::String,
    pub module_name: ::core::option::Option<::std::string::String>,
    pub namespace: ::std::string::String,
    pub place: Document_Place,
    pub role: Document_Role,
    pub root: [u8; 32],
    pub source: ::std::string::String,
}
impl sdk__::typed::Encode for Document { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 10usize + usize::from(self.module_name.is_some())); sdk__::cbor::write_text(s__, "role"); sdk__::typed::Encode::encode(&self.role, s__); sdk__::cbor::write_text(s__, "root"); sdk__::cbor::write_bytes(s__, &self.root); sdk__::cbor::write_text(s__, "place"); sdk__::typed::Encode::encode(&self.place, s__); sdk__::cbor::write_text(s__, "source"); sdk__::cbor::write_text(s__, &self.source); sdk__::cbor::write_text(s__, "model_id"); sdk__::cbor::write_text(s__, &self.model_id); sdk__::cbor::write_text(s__, "namespace"); sdk__::cbor::write_text(s__, &self.namespace); sdk__::cbor::write_text(s__, "implements"); { let l1__ = &self.implements; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_bytes(s__, x1__); } } sdk__::cbor::write_text(s__, "c_constants"); { let l1__ = &self.c_constants; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "c_namespace"); sdk__::cbor::write_text(s__, &self.c_namespace); if let ::core::option::Option::Some(x1__) = &self.module_name { sdk__::cbor::write_text(s__, "module_name"); sdk__::cbor::write_text(s__, x1__); } sdk__::cbor::write_text(s__, "declarations"); { let l1__ = &self.declarations; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for Document { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { c_constants: { let xs1__ = (v__.get("c_constants")?).as_array()?; let mut o1__: ::std::vec::Vec<CMacro> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<CMacro as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, c_namespace: ::std::string::String::from((v__.get("c_namespace")?).as_str()?), declarations: { let xs1__ = (v__.get("declarations")?).as_array()?; let mut o1__: ::std::vec::Vec<Declaration> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Declaration as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, implements: { let xs1__ = (v__.get("implements")?).as_array()?; let mut o1__: ::std::vec::Vec<[u8; 32]> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<[u8; 32]>::try_from((x1__).as_bytes()?).ok()?); } o1__ }, model_id: ::std::string::String::from((v__.get("model_id")?).as_str()?), module_name: match v__.get("module_name") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::string::String::from((x1__).as_str()?)), ::core::option::Option::None => ::core::option::Option::None }, namespace: ::std::string::String::from((v__.get("namespace")?).as_str()?), place: <Document_Place as sdk__::typed::FromValid>::from_valid(v__.get("place")?)?, role: <Document_Role as sdk__::typed::FromValid>::from_valid(v__.get("role")?)?, root: <[u8; 32]>::try_from((v__.get("root")?).as_bytes()?).ok()?, source: ::std::string::String::from((v__.get("source")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for Document { fn wipe(&mut self) { { let l1__ = &mut self.c_constants; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.c_namespace); { let l1__ = &mut self.declarations; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.implements; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.model_id); if let ::core::option::Option::Some(x1__) = &mut self.module_name { sdk__::wipe::Wipe::wipe(x1__); } self.module_name = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.namespace); sdk__::wipe::Wipe::wipe(&mut self.place); sdk__::wipe::Wipe::wipe(&mut self.role); sdk__::wipe::Wipe::wipe(&mut self.root); sdk__::wipe::Wipe::wipe(&mut self.source); } }
impl sdk__::typed::Typed for Document { fn schema() -> &'static sdk__::schema::Node { &S__Document } }
pub static S__Document: sdk__::schema::Node = sdk__::schema::Node::Map(&F__119);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Document_Place {
    Extends,
    Primary,
    Interface,
    Supporting,
}
impl sdk__::typed::Encode for Document_Place { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Extends => { sdk__::cbor::write_text(s__, "extends"); } Self::Primary => { sdk__::cbor::write_text(s__, "primary"); } Self::Interface => { sdk__::cbor::write_text(s__, "interface"); } Self::Supporting => { sdk__::cbor::write_text(s__, "supporting"); } } } }
impl sdk__::typed::FromValid for Document_Place { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Document_Place, v__)? { 0 => ::core::option::Option::Some(Self::Extends), 1 => ::core::option::Option::Some(Self::Primary), 2 => ::core::option::Option::Some(Self::Interface), 3 => ::core::option::Option::Some(Self::Supporting), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Document_Place { fn wipe(&mut self) { match self { Self::Extends => {} Self::Primary => {} Self::Interface => {} Self::Supporting => {} }} }
impl sdk__::typed::Typed for Document_Place { fn schema() -> &'static sdk__::schema::Node { &S__Document_Place } }
static S__Document_Place: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__124, &P__130);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Document_Role {
    Common,
    Module,
    Interface,
    Supporting,
}
impl sdk__::typed::Encode for Document_Role { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Common => { sdk__::cbor::write_text(s__, "common"); } Self::Module => { sdk__::cbor::write_text(s__, "module"); } Self::Interface => { sdk__::cbor::write_text(s__, "interface"); } Self::Supporting => { sdk__::cbor::write_text(s__, "supporting"); } } } }
impl sdk__::typed::FromValid for Document_Role { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Document_Role, v__)? { 0 => ::core::option::Option::Some(Self::Common), 1 => ::core::option::Option::Some(Self::Module), 2 => ::core::option::Option::Some(Self::Interface), 3 => ::core::option::Option::Some(Self::Supporting), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Document_Role { fn wipe(&mut self) { match self { Self::Common => {} Self::Module => {} Self::Interface => {} Self::Supporting => {} }} }
impl sdk__::typed::Typed for Document_Role { fn schema() -> &'static sdk__::schema::Node { &S__Document_Role } }
static S__Document_Role: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__135, &P__141);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub name: ::std::string::String,
    pub node: Node,
    pub optional: bool,
}
impl sdk__::typed::Encode for Field { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "node"); sdk__::typed::Encode::encode(&self.node, s__); sdk__::cbor::write_text(s__, "optional"); sdk__::cbor::write_bool(s__, *(&self.optional));  } }
impl sdk__::typed::FromValid for Field { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { name: ::std::string::String::from((v__.get("name")?).as_str()?), node: <Node as sdk__::typed::FromValid>::from_valid(v__.get("node")?)?, optional: (v__.get("optional")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for Field { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.name); sdk__::wipe::Wipe::wipe(&mut self.node); sdk__::wipe::Wipe::wipe(&mut self.optional); } }
impl sdk__::typed::Typed for Field { fn schema() -> &'static sdk__::schema::Node { &S__Field } }
pub static S__Field: sdk__::schema::Node = sdk__::schema::Node::Map(&F__142);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Literal {
    LcnNsDescriptionBoolLiteral(BoolLiteral),
    LcnNsDescriptionTextLiteral(TextLiteral),
    LcnNsDescriptionSignedLiteral(SignedLiteral),
    LcnNsDescriptionUnsignedLiteral(UnsignedLiteral),
}
impl sdk__::typed::Encode for Literal { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::LcnNsDescriptionBoolLiteral(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::LcnNsDescriptionTextLiteral(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::LcnNsDescriptionSignedLiteral(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::LcnNsDescriptionUnsignedLiteral(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for Literal { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Literal, v__)? { 0 => ::core::option::Option::Some(Self::LcnNsDescriptionBoolLiteral(<BoolLiteral as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::LcnNsDescriptionTextLiteral(<TextLiteral as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::LcnNsDescriptionSignedLiteral(<SignedLiteral as sdk__::typed::FromValid>::from_valid(v__)?)), 3 => ::core::option::Option::Some(Self::LcnNsDescriptionUnsignedLiteral(<UnsignedLiteral as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Literal { fn wipe(&mut self) { match self { Self::LcnNsDescriptionBoolLiteral(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::LcnNsDescriptionTextLiteral(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::LcnNsDescriptionSignedLiteral(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::LcnNsDescriptionUnsignedLiteral(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Literal { fn schema() -> &'static sdk__::schema::Node { &S__Literal } }
pub static S__Literal: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__143, &P__149);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodDeclaration {
    pub name: ::std::string::String,
    pub request: ::std::string::String,
    pub response: ::std::string::String,
    pub sensitive_request: bool,
    pub sensitive_response: bool,
    pub subtree: [u8; 32],
}
impl sdk__::typed::Encode for MethodDeclaration { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 7usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "method"); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "request"); sdk__::cbor::write_text(s__, &self.request); sdk__::cbor::write_text(s__, "subtree"); sdk__::cbor::write_bytes(s__, &self.subtree); sdk__::cbor::write_text(s__, "response"); sdk__::cbor::write_text(s__, &self.response); sdk__::cbor::write_text(s__, "sensitive_request"); sdk__::cbor::write_bool(s__, *(&self.sensitive_request)); sdk__::cbor::write_text(s__, "sensitive_response"); sdk__::cbor::write_bool(s__, *(&self.sensitive_response));  } }
impl sdk__::typed::FromValid for MethodDeclaration { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { name: ::std::string::String::from((v__.get("name")?).as_str()?), request: ::std::string::String::from((v__.get("request")?).as_str()?), response: ::std::string::String::from((v__.get("response")?).as_str()?), sensitive_request: (v__.get("sensitive_request")?).as_bool()?, sensitive_response: (v__.get("sensitive_response")?).as_bool()?, subtree: <[u8; 32]>::try_from((v__.get("subtree")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for MethodDeclaration { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.name); sdk__::wipe::Wipe::wipe(&mut self.request); sdk__::wipe::Wipe::wipe(&mut self.response); sdk__::wipe::Wipe::wipe(&mut self.sensitive_request); sdk__::wipe::Wipe::wipe(&mut self.sensitive_response); sdk__::wipe::Wipe::wipe(&mut self.subtree); } }
impl sdk__::typed::Typed for MethodDeclaration { fn schema() -> &'static sdk__::schema::Node { &S__MethodDeclaration } }
pub static S__MethodDeclaration: sdk__::schema::Node = sdk__::schema::Node::Map(&F__152);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    LocalReference(Node_LocalReference),
    Tuple(Node_Tuple),
    List(::std::boxed::Box<Node_List>),
    Literal(Node_Literal),
    Choice(Node_Choice),
    Primitive(Node_Primitive),
    Map(Node_Map),
    ImportedReference(Node_ImportedReference),
}
impl sdk__::typed::Encode for Node { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::LocalReference(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Tuple(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::List(x1__) => { sdk__::typed::Encode::encode(&**(x1__), s__); } Self::Literal(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Choice(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Primitive(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Map(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::ImportedReference(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for Node { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Node, v__)? { 0 => ::core::option::Option::Some(Self::LocalReference(<Node_LocalReference as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Tuple(<Node_Tuple as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::List(::std::boxed::Box::new(<Node_List as sdk__::typed::FromValid>::from_valid(v__)?))), 3 => ::core::option::Option::Some(Self::Literal(<Node_Literal as sdk__::typed::FromValid>::from_valid(v__)?)), 4 => ::core::option::Option::Some(Self::Choice(<Node_Choice as sdk__::typed::FromValid>::from_valid(v__)?)), 5 => ::core::option::Option::Some(Self::Primitive(<Node_Primitive as sdk__::typed::FromValid>::from_valid(v__)?)), 6 => ::core::option::Option::Some(Self::Map(<Node_Map as sdk__::typed::FromValid>::from_valid(v__)?)), 7 => ::core::option::Option::Some(Self::ImportedReference(<Node_ImportedReference as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Node { fn wipe(&mut self) { match self { Self::LocalReference(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Tuple(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::List(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Literal(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Choice(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Primitive(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Map(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::ImportedReference(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Node { fn schema() -> &'static sdk__::schema::Node { &S__Node } }
pub static S__Node: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__153, &P__176);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node_LocalReference {
    pub target: ::std::string::String,
}
impl sdk__::typed::Encode for Node_LocalReference { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "node"); sdk__::cbor::write_text(s__, "local-reference"); sdk__::cbor::write_text(s__, "target"); sdk__::cbor::write_text(s__, &self.target);  } }
impl sdk__::typed::FromValid for Node_LocalReference { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { target: ::std::string::String::from((v__.get("target")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for Node_LocalReference { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for Node_LocalReference { fn schema() -> &'static sdk__::schema::Node { &S__Node_LocalReference } }
static S__Node_LocalReference: sdk__::schema::Node = sdk__::schema::Node::Map(&F__178);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node_Tuple {
    pub items: ::std::vec::Vec<Node>,
}
impl sdk__::typed::Encode for Node_Tuple { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "node"); sdk__::cbor::write_text(s__, "tuple"); sdk__::cbor::write_text(s__, "items"); { let l1__ = &self.items; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for Node_Tuple { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { items: { let xs1__ = (v__.get("items")?).as_array()?; let mut o1__: ::std::vec::Vec<Node> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Node as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for Node_Tuple { fn wipe(&mut self) { { let l1__ = &mut self.items; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for Node_Tuple { fn schema() -> &'static sdk__::schema::Node { &S__Node_Tuple } }
static S__Node_Tuple: sdk__::schema::Node = sdk__::schema::Node::Map(&F__181);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node_List {
    pub element: ::std::boxed::Box<Node>,
}
impl sdk__::typed::Encode for Node_List { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "node"); sdk__::cbor::write_text(s__, "list"); sdk__::cbor::write_text(s__, "element"); sdk__::typed::Encode::encode(&**(&self.element), s__);  } }
impl sdk__::typed::FromValid for Node_List { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { element: ::std::boxed::Box::new(<Node as sdk__::typed::FromValid>::from_valid(v__.get("element")?)?), }) } }
impl sdk__::wipe::Wipe for Node_List { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.element); } }
impl sdk__::typed::Typed for Node_List { fn schema() -> &'static sdk__::schema::Node { &S__Node_List } }
static S__Node_List: sdk__::schema::Node = sdk__::schema::Node::Map(&F__183);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node_Literal {
    pub literal: Literal,
}
impl sdk__::typed::Encode for Node_Literal { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "node"); sdk__::cbor::write_text(s__, "literal"); sdk__::cbor::write_text(s__, "literal"); sdk__::typed::Encode::encode(&self.literal, s__);  } }
impl sdk__::typed::FromValid for Node_Literal { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { literal: <Literal as sdk__::typed::FromValid>::from_valid(v__.get("literal")?)?, }) } }
impl sdk__::wipe::Wipe for Node_Literal { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.literal); } }
impl sdk__::typed::Typed for Node_Literal { fn schema() -> &'static sdk__::schema::Node { &S__Node_Literal } }
static S__Node_Literal: sdk__::schema::Node = sdk__::schema::Node::Map(&F__185);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node_Choice {
    pub arms: ::std::vec::Vec<Node>,
    pub plan: Plan,
}
impl sdk__::typed::Encode for Node_Choice { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "arms"); { let l1__ = &self.arms; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "node"); sdk__::cbor::write_text(s__, "choice"); sdk__::cbor::write_text(s__, "plan"); sdk__::typed::Encode::encode(&self.plan, s__);  } }
impl sdk__::typed::FromValid for Node_Choice { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { arms: { let xs1__ = (v__.get("arms")?).as_array()?; let mut o1__: ::std::vec::Vec<Node> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Node as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, plan: <Plan as sdk__::typed::FromValid>::from_valid(v__.get("plan")?)?, }) } }
impl sdk__::wipe::Wipe for Node_Choice { fn wipe(&mut self) { { let l1__ = &mut self.arms; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.plan); } }
impl sdk__::typed::Typed for Node_Choice { fn schema() -> &'static sdk__::schema::Node { &S__Node_Choice } }
static S__Node_Choice: sdk__::schema::Node = sdk__::schema::Node::Map(&F__188);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node_Primitive {
    pub scalar: Scalar,
    pub size: ::core::option::Option<Size>,
}
impl sdk__::typed::Encode for Node_Primitive { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.size.is_some())); sdk__::cbor::write_text(s__, "node"); sdk__::cbor::write_text(s__, "primitive"); if let ::core::option::Option::Some(x1__) = &self.size { sdk__::cbor::write_text(s__, "size"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "scalar"); sdk__::typed::Encode::encode(&self.scalar, s__);  } }
impl sdk__::typed::FromValid for Node_Primitive { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { scalar: <Scalar as sdk__::typed::FromValid>::from_valid(v__.get("scalar")?)?, size: match v__.get("size") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Size as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Node_Primitive { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.scalar); if let ::core::option::Option::Some(x1__) = &mut self.size { sdk__::wipe::Wipe::wipe(x1__); } self.size = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Node_Primitive { fn schema() -> &'static sdk__::schema::Node { &S__Node_Primitive } }
static S__Node_Primitive: sdk__::schema::Node = sdk__::schema::Node::Map(&F__190);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node_Map {
    pub fields: ::std::vec::Vec<Field>,
    pub order: ::std::vec::Vec<u32>,
}
impl sdk__::typed::Encode for Node_Map { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "node"); sdk__::cbor::write_text(s__, "map"); sdk__::cbor::write_text(s__, "order"); { let l1__ = &self.order; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } } sdk__::cbor::write_text(s__, "fields"); { let l1__ = &self.fields; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for Node_Map { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { fields: { let xs1__ = (v__.get("fields")?).as_array()?; let mut o1__: ::std::vec::Vec<Field> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Field as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, order: { let xs1__ = (v__.get("order")?).as_array()?; let mut o1__: ::std::vec::Vec<u32> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<u32>::try_from((x1__).as_u64()?).ok()?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for Node_Map { fn wipe(&mut self) { { let l1__ = &mut self.fields; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.order; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for Node_Map { fn schema() -> &'static sdk__::schema::Node { &S__Node_Map } }
static S__Node_Map: sdk__::schema::Node = sdk__::schema::Node::Map(&F__194);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node_ImportedReference {
    pub document: Node_ImportedReference_Document,
    pub root: [u8; 32],
    pub subtree: [u8; 32],
    pub target: ::std::string::String,
}
impl sdk__::typed::Encode for Node_ImportedReference { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "node"); sdk__::cbor::write_text(s__, "imported-reference"); sdk__::cbor::write_text(s__, "root"); sdk__::cbor::write_bytes(s__, &self.root); sdk__::cbor::write_text(s__, "target"); sdk__::cbor::write_text(s__, &self.target); sdk__::cbor::write_text(s__, "subtree"); sdk__::cbor::write_bytes(s__, &self.subtree); sdk__::cbor::write_text(s__, "document"); sdk__::typed::Encode::encode(&self.document, s__);  } }
impl sdk__::typed::FromValid for Node_ImportedReference { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { document: <Node_ImportedReference_Document as sdk__::typed::FromValid>::from_valid(v__.get("document")?)?, root: <[u8; 32]>::try_from((v__.get("root")?).as_bytes()?).ok()?, subtree: <[u8; 32]>::try_from((v__.get("subtree")?).as_bytes()?).ok()?, target: ::std::string::String::from((v__.get("target")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for Node_ImportedReference { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.document); sdk__::wipe::Wipe::wipe(&mut self.root); sdk__::wipe::Wipe::wipe(&mut self.subtree); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for Node_ImportedReference { fn schema() -> &'static sdk__::schema::Node { &S__Node_ImportedReference } }
static S__Node_ImportedReference: sdk__::schema::Node = sdk__::schema::Node::Map(&F__198);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node_ImportedReference_Document {
    Uint32(u32),
    Common,
}
impl sdk__::typed::Encode for Node_ImportedReference_Document { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Uint32(x1__) => { sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } Self::Common => { sdk__::cbor::write_text(s__, "common"); } } } }
impl sdk__::typed::FromValid for Node_ImportedReference_Document { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Node_ImportedReference_Document, v__)? { 0 => ::core::option::Option::Some(Self::Uint32(<u32>::try_from((v__).as_u64()?).ok()?)), 1 => ::core::option::Option::Some(Self::Common), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Node_ImportedReference_Document { fn wipe(&mut self) { match self { Self::Uint32(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Common => {} }} }
impl sdk__::typed::Typed for Node_ImportedReference_Document { fn schema() -> &'static sdk__::schema::Node { &S__Node_ImportedReference_Document } }
static S__Node_ImportedReference_Document: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__200, &P__204);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Other(Outcome_Other),
    Absent(Outcome_Absent),
    NotApplicable(Outcome_NotApplicable),
    Major(Outcome_Major),
    Length(Outcome_Length),
    Literal(Outcome_Literal),
}
impl sdk__::typed::Encode for Outcome { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Other(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Absent(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::NotApplicable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Major(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Length(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Literal(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for Outcome { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Outcome, v__)? { 0 => ::core::option::Option::Some(Self::Other(<Outcome_Other as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Absent(<Outcome_Absent as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::NotApplicable(<Outcome_NotApplicable as sdk__::typed::FromValid>::from_valid(v__)?)), 3 => ::core::option::Option::Some(Self::Major(<Outcome_Major as sdk__::typed::FromValid>::from_valid(v__)?)), 4 => ::core::option::Option::Some(Self::Length(<Outcome_Length as sdk__::typed::FromValid>::from_valid(v__)?)), 5 => ::core::option::Option::Some(Self::Literal(<Outcome_Literal as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Outcome { fn wipe(&mut self) { match self { Self::Other(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Absent(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::NotApplicable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Major(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Length(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Literal(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Outcome { fn schema() -> &'static sdk__::schema::Node { &S__Outcome } }
pub static S__Outcome: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__205, &P__219);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome_Other {
}
impl sdk__::typed::Encode for Outcome_Other { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "outcome"); sdk__::cbor::write_text(s__, "other");  } }
impl sdk__::typed::FromValid for Outcome_Other { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for Outcome_Other { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for Outcome_Other { fn schema() -> &'static sdk__::schema::Node { &S__Outcome_Other } }
static S__Outcome_Other: sdk__::schema::Node = sdk__::schema::Node::Map(&F__221);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome_Absent {
}
impl sdk__::typed::Encode for Outcome_Absent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "outcome"); sdk__::cbor::write_text(s__, "absent");  } }
impl sdk__::typed::FromValid for Outcome_Absent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for Outcome_Absent { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for Outcome_Absent { fn schema() -> &'static sdk__::schema::Node { &S__Outcome_Absent } }
static S__Outcome_Absent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__223);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome_NotApplicable {
}
impl sdk__::typed::Encode for Outcome_NotApplicable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "outcome"); sdk__::cbor::write_text(s__, "not-applicable");  } }
impl sdk__::typed::FromValid for Outcome_NotApplicable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for Outcome_NotApplicable { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for Outcome_NotApplicable { fn schema() -> &'static sdk__::schema::Node { &S__Outcome_NotApplicable } }
static S__Outcome_NotApplicable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__225);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome_Major {
    pub major: u8,
}
impl sdk__::typed::Encode for Outcome_Major { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "major"); sdk__::cbor::write_uint(s__, u64::from(*(&self.major))); sdk__::cbor::write_text(s__, "outcome"); sdk__::cbor::write_text(s__, "major");  } }
impl sdk__::typed::FromValid for Outcome_Major { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { major: <u8>::try_from((v__.get("major")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Outcome_Major { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.major); } }
impl sdk__::typed::Typed for Outcome_Major { fn schema() -> &'static sdk__::schema::Node { &S__Outcome_Major } }
static S__Outcome_Major: sdk__::schema::Node = sdk__::schema::Node::Map(&F__227);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome_Length {
    pub length: u64,
}
impl sdk__::typed::Encode for Outcome_Length { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "length"); sdk__::cbor::write_uint(s__, *(&self.length)); sdk__::cbor::write_text(s__, "outcome"); sdk__::cbor::write_text(s__, "length");  } }
impl sdk__::typed::FromValid for Outcome_Length { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { length: (v__.get("length")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for Outcome_Length { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.length); } }
impl sdk__::typed::Typed for Outcome_Length { fn schema() -> &'static sdk__::schema::Node { &S__Outcome_Length } }
static S__Outcome_Length: sdk__::schema::Node = sdk__::schema::Node::Map(&F__229);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome_Literal {
    pub literal: PlanLiteral,
}
impl sdk__::typed::Encode for Outcome_Literal { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "literal"); sdk__::typed::Encode::encode(&self.literal, s__); sdk__::cbor::write_text(s__, "outcome"); sdk__::cbor::write_text(s__, "literal");  } }
impl sdk__::typed::FromValid for Outcome_Literal { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { literal: <PlanLiteral as sdk__::typed::FromValid>::from_valid(v__.get("literal")?)?, }) } }
impl sdk__::wipe::Wipe for Outcome_Literal { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.literal); } }
impl sdk__::typed::Typed for Outcome_Literal { fn schema() -> &'static sdk__::schema::Node { &S__Outcome_Literal } }
static S__Outcome_Literal: sdk__::schema::Node = sdk__::schema::Node::Map(&F__231);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    Leaf(Plan_Leaf),
    Test(Plan_Test),
}
impl sdk__::typed::Encode for Plan { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Leaf(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Test(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for Plan { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Plan, v__)? { 0 => ::core::option::Option::Some(Self::Leaf(<Plan_Leaf as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Test(<Plan_Test as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Plan { fn wipe(&mut self) { match self { Self::Leaf(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Test(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Plan { fn schema() -> &'static sdk__::schema::Node { &S__Plan } }
pub static S__Plan: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__232, &P__236);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan_Leaf {
    pub arm: u32,
}
impl sdk__::typed::Encode for Plan_Leaf { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "arm"); sdk__::cbor::write_uint(s__, u64::from(*(&self.arm))); sdk__::cbor::write_text(s__, "plan"); sdk__::cbor::write_text(s__, "leaf");  } }
impl sdk__::typed::FromValid for Plan_Leaf { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { arm: <u32>::try_from((v__.get("arm")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Plan_Leaf { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.arm); } }
impl sdk__::typed::Typed for Plan_Leaf { fn schema() -> &'static sdk__::schema::Node { &S__Plan_Leaf } }
static S__Plan_Leaf: sdk__::schema::Node = sdk__::schema::Node::Map(&F__238);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan_Test {
    pub branches: ::std::vec::Vec<Branch>,
    pub field: ::core::option::Option<::std::string::String>,
    pub test: Plan_Test_Test,
}
impl sdk__::typed::Encode for Plan_Test { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.field.is_some())); sdk__::cbor::write_text(s__, "plan"); sdk__::cbor::write_text(s__, "test"); sdk__::cbor::write_text(s__, "test"); sdk__::typed::Encode::encode(&self.test, s__); if let ::core::option::Option::Some(x1__) = &self.field { sdk__::cbor::write_text(s__, "field"); sdk__::cbor::write_text(s__, x1__); } sdk__::cbor::write_text(s__, "branches"); { let l1__ = &self.branches; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for Plan_Test { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { branches: { let xs1__ = (v__.get("branches")?).as_array()?; let mut o1__: ::std::vec::Vec<Branch> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Branch as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, field: match v__.get("field") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::string::String::from((x1__).as_str()?)), ::core::option::Option::None => ::core::option::Option::None }, test: <Plan_Test_Test as sdk__::typed::FromValid>::from_valid(v__.get("test")?)?, }) } }
impl sdk__::wipe::Wipe for Plan_Test { fn wipe(&mut self) { { let l1__ = &mut self.branches; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } if let ::core::option::Option::Some(x1__) = &mut self.field { sdk__::wipe::Wipe::wipe(x1__); } self.field = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.test); } }
impl sdk__::typed::Typed for Plan_Test { fn schema() -> &'static sdk__::schema::Node { &S__Plan_Test } }
static S__Plan_Test: sdk__::schema::Node = sdk__::schema::Node::Map(&F__241);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan_Test_Test {
    Arm0,
    Arm1,
    Arm2,
    Arm3,
}
impl sdk__::typed::Encode for Plan_Test_Test { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Arm0 => { sdk__::cbor::write_text(s__, "major type"); } Self::Arm1 => { sdk__::cbor::write_text(s__, "tuple length"); } Self::Arm2 => { sdk__::cbor::write_text(s__, "scalar literal"); } Self::Arm3 => { sdk__::cbor::write_text(s__, "map-field literal"); } } } }
impl sdk__::typed::FromValid for Plan_Test_Test { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Plan_Test_Test, v__)? { 0 => ::core::option::Option::Some(Self::Arm0), 1 => ::core::option::Option::Some(Self::Arm1), 2 => ::core::option::Option::Some(Self::Arm2), 3 => ::core::option::Option::Some(Self::Arm3), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Plan_Test_Test { fn wipe(&mut self) { match self { Self::Arm0 => {} Self::Arm1 => {} Self::Arm2 => {} Self::Arm3 => {} }} }
impl sdk__::typed::Typed for Plan_Test_Test { fn schema() -> &'static sdk__::schema::Node { &S__Plan_Test_Test } }
static S__Plan_Test_Test: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__246, &P__252);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanLiteral {
    Bool(PlanLiteral_Bool),
    Nint(PlanLiteral_Nint),
    Tstr(PlanLiteral_Tstr),
    Uint(PlanLiteral_Uint),
}
impl sdk__::typed::Encode for PlanLiteral { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Bool(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Nint(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Tstr(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Uint(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for PlanLiteral { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PlanLiteral, v__)? { 0 => ::core::option::Option::Some(Self::Bool(<PlanLiteral_Bool as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Nint(<PlanLiteral_Nint as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Tstr(<PlanLiteral_Tstr as sdk__::typed::FromValid>::from_valid(v__)?)), 3 => ::core::option::Option::Some(Self::Uint(<PlanLiteral_Uint as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PlanLiteral { fn wipe(&mut self) { match self { Self::Bool(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Nint(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Tstr(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Uint(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for PlanLiteral { fn schema() -> &'static sdk__::schema::Node { &S__PlanLiteral } }
pub static S__PlanLiteral: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__253, &P__259);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanLiteral_Bool {
    pub value_bool: bool,
}
impl sdk__::typed::Encode for PlanLiteral_Bool { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "cbor"); sdk__::cbor::write_text(s__, "bool"); sdk__::cbor::write_text(s__, "value_bool"); sdk__::cbor::write_bool(s__, *(&self.value_bool));  } }
impl sdk__::typed::FromValid for PlanLiteral_Bool { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value_bool: (v__.get("value_bool")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for PlanLiteral_Bool { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value_bool); } }
impl sdk__::typed::Typed for PlanLiteral_Bool { fn schema() -> &'static sdk__::schema::Node { &S__PlanLiteral_Bool } }
static S__PlanLiteral_Bool: sdk__::schema::Node = sdk__::schema::Node::Map(&F__261);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanLiteral_Nint {
    pub value_negative: u64,
}
impl sdk__::typed::Encode for PlanLiteral_Nint { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "cbor"); sdk__::cbor::write_text(s__, "nint"); sdk__::cbor::write_text(s__, "value_negative"); sdk__::cbor::write_uint(s__, *(&self.value_negative));  } }
impl sdk__::typed::FromValid for PlanLiteral_Nint { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value_negative: (v__.get("value_negative")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for PlanLiteral_Nint { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value_negative); } }
impl sdk__::typed::Typed for PlanLiteral_Nint { fn schema() -> &'static sdk__::schema::Node { &S__PlanLiteral_Nint } }
static S__PlanLiteral_Nint: sdk__::schema::Node = sdk__::schema::Node::Map(&F__263);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanLiteral_Tstr {
    pub value_text: ::std::string::String,
}
impl sdk__::typed::Encode for PlanLiteral_Tstr { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "cbor"); sdk__::cbor::write_text(s__, "tstr"); sdk__::cbor::write_text(s__, "value_text"); sdk__::cbor::write_text(s__, &self.value_text);  } }
impl sdk__::typed::FromValid for PlanLiteral_Tstr { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value_text: ::std::string::String::from((v__.get("value_text")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for PlanLiteral_Tstr { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value_text); } }
impl sdk__::typed::Typed for PlanLiteral_Tstr { fn schema() -> &'static sdk__::schema::Node { &S__PlanLiteral_Tstr } }
static S__PlanLiteral_Tstr: sdk__::schema::Node = sdk__::schema::Node::Map(&F__265);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanLiteral_Uint {
    pub value_unsigned: u64,
}
impl sdk__::typed::Encode for PlanLiteral_Uint { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "cbor"); sdk__::cbor::write_text(s__, "uint"); sdk__::cbor::write_text(s__, "value_unsigned"); sdk__::cbor::write_uint(s__, *(&self.value_unsigned));  } }
impl sdk__::typed::FromValid for PlanLiteral_Uint { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value_unsigned: (v__.get("value_unsigned")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for PlanLiteral_Uint { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value_unsigned); } }
impl sdk__::typed::Typed for PlanLiteral_Uint { fn schema() -> &'static sdk__::schema::Node { &S__PlanLiteral_Uint } }
static S__PlanLiteral_Uint: sdk__::schema::Node = sdk__::schema::Node::Map(&F__267);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scalar {
    Bool,
    Bstr,
    Int8,
    Tstr,
    Int16,
    Int32,
    Int64,
    Uint8,
    Uint16,
    Uint32,
    Uint64,
}
impl sdk__::typed::Encode for Scalar { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Bool => { sdk__::cbor::write_text(s__, "bool"); } Self::Bstr => { sdk__::cbor::write_text(s__, "bstr"); } Self::Int8 => { sdk__::cbor::write_text(s__, "int8"); } Self::Tstr => { sdk__::cbor::write_text(s__, "tstr"); } Self::Int16 => { sdk__::cbor::write_text(s__, "int16"); } Self::Int32 => { sdk__::cbor::write_text(s__, "int32"); } Self::Int64 => { sdk__::cbor::write_text(s__, "int64"); } Self::Uint8 => { sdk__::cbor::write_text(s__, "uint8"); } Self::Uint16 => { sdk__::cbor::write_text(s__, "uint16"); } Self::Uint32 => { sdk__::cbor::write_text(s__, "uint32"); } Self::Uint64 => { sdk__::cbor::write_text(s__, "uint64"); } } } }
impl sdk__::typed::FromValid for Scalar { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Scalar, v__)? { 0 => ::core::option::Option::Some(Self::Bool), 1 => ::core::option::Option::Some(Self::Bstr), 2 => ::core::option::Option::Some(Self::Int8), 3 => ::core::option::Option::Some(Self::Tstr), 4 => ::core::option::Option::Some(Self::Int16), 5 => ::core::option::Option::Some(Self::Int32), 6 => ::core::option::Option::Some(Self::Int64), 7 => ::core::option::Option::Some(Self::Uint8), 8 => ::core::option::Option::Some(Self::Uint16), 9 => ::core::option::Option::Some(Self::Uint32), 10 => ::core::option::Option::Some(Self::Uint64), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Scalar { fn wipe(&mut self) { match self { Self::Bool => {} Self::Bstr => {} Self::Int8 => {} Self::Tstr => {} Self::Int16 => {} Self::Int32 => {} Self::Int64 => {} Self::Uint8 => {} Self::Uint16 => {} Self::Uint32 => {} Self::Uint64 => {} }} }
impl sdk__::typed::Typed for Scalar { fn schema() -> &'static sdk__::schema::Node { &S__Scalar } }
pub static S__Scalar: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__279, &P__292);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Segment {
    ListElement(Segment_ListElement),
    Field(Segment_Field),
    ChoiceArm(Segment_ChoiceArm),
    TuplePosition(Segment_TuplePosition),
}
impl sdk__::typed::Encode for Segment { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::ListElement(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Field(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::ChoiceArm(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::TuplePosition(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for Segment { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Segment, v__)? { 0 => ::core::option::Option::Some(Self::ListElement(<Segment_ListElement as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Field(<Segment_Field as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::ChoiceArm(<Segment_ChoiceArm as sdk__::typed::FromValid>::from_valid(v__)?)), 3 => ::core::option::Option::Some(Self::TuplePosition(<Segment_TuplePosition as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Segment { fn wipe(&mut self) { match self { Self::ListElement(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Field(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::ChoiceArm(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::TuplePosition(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Segment { fn schema() -> &'static sdk__::schema::Node { &S__Segment } }
pub static S__Segment: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__293, &P__303);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment_ListElement {
}
impl sdk__::typed::Encode for Segment_ListElement { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "segment"); sdk__::cbor::write_text(s__, "list-element");  } }
impl sdk__::typed::FromValid for Segment_ListElement { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for Segment_ListElement { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for Segment_ListElement { fn schema() -> &'static sdk__::schema::Node { &S__Segment_ListElement } }
static S__Segment_ListElement: sdk__::schema::Node = sdk__::schema::Node::Map(&F__305);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment_Field {
    pub field: ::std::string::String,
}
impl sdk__::typed::Encode for Segment_Field { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "field"); sdk__::cbor::write_text(s__, &self.field); sdk__::cbor::write_text(s__, "segment"); sdk__::cbor::write_text(s__, "field");  } }
impl sdk__::typed::FromValid for Segment_Field { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { field: ::std::string::String::from((v__.get("field")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for Segment_Field { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.field); } }
impl sdk__::typed::Typed for Segment_Field { fn schema() -> &'static sdk__::schema::Node { &S__Segment_Field } }
static S__Segment_Field: sdk__::schema::Node = sdk__::schema::Node::Map(&F__307);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment_ChoiceArm {
    pub index: u32,
}
impl sdk__::typed::Encode for Segment_ChoiceArm { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "index"); sdk__::cbor::write_uint(s__, u64::from(*(&self.index))); sdk__::cbor::write_text(s__, "segment"); sdk__::cbor::write_text(s__, "choice-arm");  } }
impl sdk__::typed::FromValid for Segment_ChoiceArm { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { index: <u32>::try_from((v__.get("index")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Segment_ChoiceArm { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.index); } }
impl sdk__::typed::Typed for Segment_ChoiceArm { fn schema() -> &'static sdk__::schema::Node { &S__Segment_ChoiceArm } }
static S__Segment_ChoiceArm: sdk__::schema::Node = sdk__::schema::Node::Map(&F__309);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment_TuplePosition {
    pub index: u32,
}
impl sdk__::typed::Encode for Segment_TuplePosition { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "index"); sdk__::cbor::write_uint(s__, u64::from(*(&self.index))); sdk__::cbor::write_text(s__, "segment"); sdk__::cbor::write_text(s__, "tuple-position");  } }
impl sdk__::typed::FromValid for Segment_TuplePosition { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { index: <u32>::try_from((v__.get("index")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Segment_TuplePosition { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.index); } }
impl sdk__::typed::Typed for Segment_TuplePosition { fn schema() -> &'static sdk__::schema::Node { &S__Segment_TuplePosition } }
static S__Segment_TuplePosition: sdk__::schema::Node = sdk__::schema::Node::Map(&F__311);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedLiteral {
    pub value_signed: i64,
}
impl sdk__::typed::Encode for SignedLiteral { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "scalar"); sdk__::cbor::write_text(s__, "int64"); sdk__::cbor::write_text(s__, "value_signed"); sdk__::cbor::write_int(s__, *(&self.value_signed));  } }
impl sdk__::typed::FromValid for SignedLiteral { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value_signed: (v__.get("value_signed")?).as_i64()?, }) } }
impl sdk__::wipe::Wipe for SignedLiteral { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value_signed); } }
impl sdk__::typed::Typed for SignedLiteral { fn schema() -> &'static sdk__::schema::Node { &S__SignedLiteral } }
pub static S__SignedLiteral: sdk__::schema::Node = sdk__::schema::Node::Map(&F__313);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Size {
    pub max: u64,
    pub min: u64,
}
impl sdk__::typed::Encode for Size { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "max"); sdk__::cbor::write_uint(s__, *(&self.max)); sdk__::cbor::write_text(s__, "min"); sdk__::cbor::write_uint(s__, *(&self.min));  } }
impl sdk__::typed::FromValid for Size { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { max: (v__.get("max")?).as_u64()?, min: (v__.get("min")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for Size { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.max); sdk__::wipe::Wipe::wipe(&mut self.min); } }
impl sdk__::typed::Typed for Size { fn schema() -> &'static sdk__::schema::Node { &S__Size } }
pub static S__Size: sdk__::schema::Node = sdk__::schema::Node::Map(&F__314);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surface {
    pub events: ::std::vec::Vec<SurfaceEmit>,
    pub methods: ::std::vec::Vec<SurfaceCall>,
}
impl sdk__::typed::Encode for Surface { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "events"); { let l1__ = &self.events; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "methods"); { let l1__ = &self.methods; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for Surface { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { events: { let xs1__ = (v__.get("events")?).as_array()?; let mut o1__: ::std::vec::Vec<SurfaceEmit> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<SurfaceEmit as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, methods: { let xs1__ = (v__.get("methods")?).as_array()?; let mut o1__: ::std::vec::Vec<SurfaceCall> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<SurfaceCall as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for Surface { fn wipe(&mut self) { { let l1__ = &mut self.events; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.methods; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for Surface { fn schema() -> &'static sdk__::schema::Node { &S__Surface } }
pub static S__Surface: sdk__::schema::Node = sdk__::schema::Node::Map(&F__317);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceCall {
    pub bare: ::std::string::String,
    pub contract: [u8; 32],
    pub doc: u32,
    pub name: ::std::string::String,
    pub namespace: ::std::string::String,
    pub request: ::std::string::String,
    pub response: ::std::string::String,
    pub sensitive_request: bool,
    pub sensitive_response: bool,
}
impl sdk__::typed::Encode for SurfaceCall { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 9usize); sdk__::cbor::write_text(s__, "doc"); sdk__::cbor::write_uint(s__, u64::from(*(&self.doc))); sdk__::cbor::write_text(s__, "bare"); sdk__::cbor::write_text(s__, &self.bare); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name); sdk__::cbor::write_text(s__, "request"); sdk__::cbor::write_text(s__, &self.request); sdk__::cbor::write_text(s__, "contract"); sdk__::cbor::write_bytes(s__, &self.contract); sdk__::cbor::write_text(s__, "response"); sdk__::cbor::write_text(s__, &self.response); sdk__::cbor::write_text(s__, "namespace"); sdk__::cbor::write_text(s__, &self.namespace); sdk__::cbor::write_text(s__, "sensitive_request"); sdk__::cbor::write_bool(s__, *(&self.sensitive_request)); sdk__::cbor::write_text(s__, "sensitive_response"); sdk__::cbor::write_bool(s__, *(&self.sensitive_response));  } }
impl sdk__::typed::FromValid for SurfaceCall { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { bare: ::std::string::String::from((v__.get("bare")?).as_str()?), contract: <[u8; 32]>::try_from((v__.get("contract")?).as_bytes()?).ok()?, doc: <u32>::try_from((v__.get("doc")?).as_u64()?).ok()?, name: ::std::string::String::from((v__.get("name")?).as_str()?), namespace: ::std::string::String::from((v__.get("namespace")?).as_str()?), request: ::std::string::String::from((v__.get("request")?).as_str()?), response: ::std::string::String::from((v__.get("response")?).as_str()?), sensitive_request: (v__.get("sensitive_request")?).as_bool()?, sensitive_response: (v__.get("sensitive_response")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for SurfaceCall { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.bare); sdk__::wipe::Wipe::wipe(&mut self.contract); sdk__::wipe::Wipe::wipe(&mut self.doc); sdk__::wipe::Wipe::wipe(&mut self.name); sdk__::wipe::Wipe::wipe(&mut self.namespace); sdk__::wipe::Wipe::wipe(&mut self.request); sdk__::wipe::Wipe::wipe(&mut self.response); sdk__::wipe::Wipe::wipe(&mut self.sensitive_request); sdk__::wipe::Wipe::wipe(&mut self.sensitive_response); } }
impl sdk__::typed::Typed for SurfaceCall { fn schema() -> &'static sdk__::schema::Node { &S__SurfaceCall } }
pub static S__SurfaceCall: sdk__::schema::Node = sdk__::schema::Node::Map(&F__319);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceEmit {
    pub contract: [u8; 32],
    pub doc: u32,
    pub id: ::std::string::String,
    pub namespace: ::std::string::String,
}
impl sdk__::typed::Encode for SurfaceEmit { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "id"); sdk__::cbor::write_text(s__, &self.id); sdk__::cbor::write_text(s__, "doc"); sdk__::cbor::write_uint(s__, u64::from(*(&self.doc))); sdk__::cbor::write_text(s__, "contract"); sdk__::cbor::write_bytes(s__, &self.contract); sdk__::cbor::write_text(s__, "namespace"); sdk__::cbor::write_text(s__, &self.namespace);  } }
impl sdk__::typed::FromValid for SurfaceEmit { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { contract: <[u8; 32]>::try_from((v__.get("contract")?).as_bytes()?).ok()?, doc: <u32>::try_from((v__.get("doc")?).as_u64()?).ok()?, id: ::std::string::String::from((v__.get("id")?).as_str()?), namespace: ::std::string::String::from((v__.get("namespace")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for SurfaceEmit { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.contract); sdk__::wipe::Wipe::wipe(&mut self.doc); sdk__::wipe::Wipe::wipe(&mut self.id); sdk__::wipe::Wipe::wipe(&mut self.namespace); } }
impl sdk__::typed::Typed for SurfaceEmit { fn schema() -> &'static sdk__::schema::Node { &S__SurfaceEmit } }
pub static S__SurfaceEmit: sdk__::schema::Node = sdk__::schema::Node::Map(&F__321);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    pub kind: Symbol_Kind,
    pub name: ::std::string::String,
}
impl sdk__::typed::Encode for Symbol { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "kind"); sdk__::typed::Encode::encode(&self.kind, s__); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name);  } }
impl sdk__::typed::FromValid for Symbol { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { kind: <Symbol_Kind as sdk__::typed::FromValid>::from_valid(v__.get("kind")?)?, name: ::std::string::String::from((v__.get("name")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for Symbol { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.kind); sdk__::wipe::Wipe::wipe(&mut self.name); } }
impl sdk__::typed::Typed for Symbol { fn schema() -> &'static sdk__::schema::Node { &S__Symbol } }
pub static S__Symbol: sdk__::schema::Node = sdk__::schema::Node::Map(&F__322);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Symbol_Kind {
    Call,
    Free,
    Init,
    Name,
    Destroy,
    Dispatch,
    CallSurface,
    ApplyConfiguration,
}
impl sdk__::typed::Encode for Symbol_Kind { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Call => { sdk__::cbor::write_text(s__, "call"); } Self::Free => { sdk__::cbor::write_text(s__, "free"); } Self::Init => { sdk__::cbor::write_text(s__, "init"); } Self::Name => { sdk__::cbor::write_text(s__, "name"); } Self::Destroy => { sdk__::cbor::write_text(s__, "destroy"); } Self::Dispatch => { sdk__::cbor::write_text(s__, "dispatch"); } Self::CallSurface => { sdk__::cbor::write_text(s__, "call_surface"); } Self::ApplyConfiguration => { sdk__::cbor::write_text(s__, "apply_configuration"); } } } }
impl sdk__::typed::FromValid for Symbol_Kind { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Symbol_Kind, v__)? { 0 => ::core::option::Option::Some(Self::Call), 1 => ::core::option::Option::Some(Self::Free), 2 => ::core::option::Option::Some(Self::Init), 3 => ::core::option::Option::Some(Self::Name), 4 => ::core::option::Option::Some(Self::Destroy), 5 => ::core::option::Option::Some(Self::Dispatch), 6 => ::core::option::Option::Some(Self::CallSurface), 7 => ::core::option::Option::Some(Self::ApplyConfiguration), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Symbol_Kind { fn wipe(&mut self) { match self { Self::Call => {} Self::Free => {} Self::Init => {} Self::Name => {} Self::Destroy => {} Self::Dispatch => {} Self::CallSurface => {} Self::ApplyConfiguration => {} }} }
impl sdk__::typed::Typed for Symbol_Kind { fn schema() -> &'static sdk__::schema::Node { &S__Symbol_Kind } }
static S__Symbol_Kind: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__331, &P__341);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextLiteral {
    pub value_text: ::std::string::String,
}
impl sdk__::typed::Encode for TextLiteral { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "scalar"); sdk__::cbor::write_text(s__, "tstr"); sdk__::cbor::write_text(s__, "value_text"); sdk__::cbor::write_text(s__, &self.value_text);  } }
impl sdk__::typed::FromValid for TextLiteral { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value_text: ::std::string::String::from((v__.get("value_text")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for TextLiteral { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value_text); } }
impl sdk__::typed::Typed for TextLiteral { fn schema() -> &'static sdk__::schema::Node { &S__TextLiteral } }
pub static S__TextLiteral: sdk__::schema::Node = sdk__::schema::Node::Map(&F__343);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsignedLiteral {
    pub value_unsigned: u64,
}
impl sdk__::typed::Encode for UnsignedLiteral { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "scalar"); sdk__::cbor::write_text(s__, "uint64"); sdk__::cbor::write_text(s__, "value_unsigned"); sdk__::cbor::write_uint(s__, *(&self.value_unsigned));  } }
impl sdk__::typed::FromValid for UnsignedLiteral { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value_unsigned: (v__.get("value_unsigned")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for UnsignedLiteral { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value_unsigned); } }
impl sdk__::typed::Typed for UnsignedLiteral { fn schema() -> &'static sdk__::schema::Node { &S__UnsignedLiteral } }
pub static S__UnsignedLiteral: sdk__::schema::Node = sdk__::schema::Node::Map(&F__345);
static N__1: sdk__::schema::Node = sdk__::schema::Node::List(&S__Symbol);
static N__2: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static F__3: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "async_api", optional: true, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "call_surface", optional: true, node: &sdk__::schema::BSTR }, sdk__::schema::Field { name: "exports", optional: false, node: &N__1 }, sdk__::schema::Field { name: "module", optional: false, node: &N__2 }, sdk__::schema::Field { name: "module_c", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "provider", optional: false, node: &sdk__::schema::BOOL }];
static N__4: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__5: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "body", optional: false, node: &S__Node }, sdk__::schema::Field { name: "kind", optional: false, node: &S__BodyDeclaration_Kind }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "subtree", optional: false, node: &N__4 }];
static N__6: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("type"));
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("event"));
static N__8: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("method-request"));
static N__9: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("method-response"));
static I__10: [&sdk__::schema::Node; 4] = [&N__6, &N__7, &N__8, &N__9];
static P__11: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__12: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__13: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__14: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__15: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("type")), next: ::core::option::Option::Some(&P__11) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("event")), next: ::core::option::Option::Some(&P__12) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("method-request")), next: ::core::option::Option::Some(&P__13) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("method-response")), next: ::core::option::Option::Some(&P__14) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__16: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__15);
static N__17: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("bool"));
static F__18: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "scalar", optional: false, node: &N__17 }, sdk__::schema::Field { name: "value_bool", optional: false, node: &sdk__::schema::BOOL }];
static F__19: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "next", optional: true, node: &S__Plan }, sdk__::schema::Field { name: "outcome", optional: false, node: &S__Outcome }];
static F__20: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "arm", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "label", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT32 }];
static F__21: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "aliased", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }];
static I__22: [&sdk__::schema::Node; 4] = [&S__CDef_Enum, &S__CDef_Alias, &S__CDef_Struct, &S__CDef_Choice];
static P__23: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__24: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__25: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__26: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("enum")), next: ::core::option::Option::Some(&P__24) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("choice")), next: ::core::option::Option::Some(&P__25) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__27: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "def", &B__26);
static B__28: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__23) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__27) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__29: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "cases", &B__28);
static P__30: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__31: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__29) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__30) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__32: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "aliased", &B__31);
static N__33: sdk__::schema::Node = sdk__::schema::Node::List(&S__CCase);
static N__34: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("enum"));
static N__35: sdk__::schema::Node = sdk__::schema::Node::List(&S__Segment);
static F__36: [sdk__::schema::Field; 7] = [sdk__::schema::Field { name: "cases", optional: false, node: &N__33 }, sdk__::schema::Field { name: "def", optional: false, node: &N__34 }, sdk__::schema::Field { name: "doc", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "key", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "local_stem", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "path", optional: false, node: &N__35 }, sdk__::schema::Field { name: "type_name", optional: false, node: &sdk__::schema::TSTR }];
static N__37: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("alias"));
static N__38: sdk__::schema::Node = sdk__::schema::Node::List(&sdk__::schema::TSTR);
static F__39: [sdk__::schema::Field; 7] = [sdk__::schema::Field { name: "aliased", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "def", optional: false, node: &N__37 }, sdk__::schema::Field { name: "doc", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "key", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "local_stem", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "needs", optional: false, node: &N__38 }, sdk__::schema::Field { name: "type_name", optional: false, node: &sdk__::schema::TSTR }];
static N__40: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("struct"));
static N__41: sdk__::schema::Node = sdk__::schema::Node::List(&S__CMember);
static N__42: sdk__::schema::Node = sdk__::schema::Node::List(&S__Segment);
static F__43: [sdk__::schema::Field; 9] = [sdk__::schema::Field { name: "def", optional: false, node: &N__40 }, sdk__::schema::Field { name: "doc", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "forward", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "key", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "local_stem", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "members", optional: false, node: &N__41 }, sdk__::schema::Field { name: "path", optional: false, node: &N__42 }, sdk__::schema::Field { name: "tag", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "type_name", optional: false, node: &sdk__::schema::TSTR }];
static N__44: sdk__::schema::Node = sdk__::schema::Node::List(&S__CCase);
static N__45: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("choice"));
static N__46: sdk__::schema::Node = sdk__::schema::Node::List(&S__CMember);
static N__47: sdk__::schema::Node = sdk__::schema::Node::List(&S__Segment);
static F__48: [sdk__::schema::Field; 11] = [sdk__::schema::Field { name: "cases", optional: false, node: &N__44 }, sdk__::schema::Field { name: "def", optional: false, node: &N__45 }, sdk__::schema::Field { name: "doc", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "forward", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "key", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "kind_name", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "local_stem", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "members", optional: false, node: &N__46 }, sdk__::schema::Field { name: "path", optional: false, node: &N__47 }, sdk__::schema::Field { name: "tag", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "type_name", optional: false, node: &sdk__::schema::TSTR }];
static F__49: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "doc", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::TSTR }];
static N__50: sdk__::schema::Node = sdk__::schema::Node::List(&S__CMember);
static F__51: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "doc", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "local_stem", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "members", optional: false, node: &N__50 }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }];
static N__52: sdk__::schema::Node = sdk__::schema::Node::List(&S__CConstraint);
static N__53: sdk__::schema::Node = sdk__::schema::Node::List(&S__CDef);
static N__54: sdk__::schema::Node = sdk__::schema::Node::List(&S__CHalf);
static N__55: sdk__::schema::Node = sdk__::schema::Node::List(&sdk__::schema::TSTR);
static N__56: sdk__::schema::Node = sdk__::schema::Node::List(&S__CDocMacro);
static N__57: sdk__::schema::Node = sdk__::schema::Node::List(&S__CMethod);
static N__58: sdk__::schema::Node = sdk__::schema::Node::List(&S__CMacro);
static N__59: sdk__::schema::Node = sdk__::schema::Node::List(&S__Symbol);
static F__60: [sdk__::schema::Field; 9] = [sdk__::schema::Field { name: "constraints", optional: false, node: &N__52 }, sdk__::schema::Field { name: "defs", optional: false, node: &N__53 }, sdk__::schema::Field { name: "halves", optional: false, node: &N__54 }, sdk__::schema::Field { name: "headers", optional: false, node: &N__55 }, sdk__::schema::Field { name: "macros", optional: false, node: &N__56 }, sdk__::schema::Field { name: "methods", optional: false, node: &N__57 }, sdk__::schema::Field { name: "module_constants", optional: false, node: &N__58 }, sdk__::schema::Field { name: "module_symbols", optional: false, node: &N__59 }, sdk__::schema::Field { name: "stem", optional: false, node: &sdk__::schema::TSTR }];
static F__61: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::TSTR }];
static N__62: sdk__::schema::Node = sdk__::schema::Node::List(&S__Segment);
static F__63: [sdk__::schema::Field; 11] = [sdk__::schema::Field { name: "array_size", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "by_pointer", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "ctype", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "element", optional: true, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "list_target", optional: true, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "path", optional: false, node: &N__62 }, sdk__::schema::Field { name: "raw", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "recursive", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "role", optional: false, node: &S__CMember_Role }, sdk__::schema::Field { name: "target", optional: true, node: &sdk__::schema::TSTR }];
static N__64: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("len"));
static N__65: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("list"));
static N__66: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("array"));
static N__67: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("bytes"));
static N__68: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("count"));
static N__69: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("empty"));
static N__70: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("value"));
static N__71: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("presence"));
static I__72: [&sdk__::schema::Node; 8] = [&N__64, &N__65, &N__66, &N__67, &N__68, &N__69, &N__70, &N__71];
static P__73: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__74: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__75: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__76: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__77: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__78: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__79: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static P__80: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static B__81: [sdk__::schema::Branch; 10] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("len")), next: ::core::option::Option::Some(&P__73) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("list")), next: ::core::option::Option::Some(&P__74) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("array")), next: ::core::option::Option::Some(&P__75) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("bytes")), next: ::core::option::Option::Some(&P__76) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("count")), next: ::core::option::Option::Some(&P__77) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("empty")), next: ::core::option::Option::Some(&P__78) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("value")), next: ::core::option::Option::Some(&P__79) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("presence")), next: ::core::option::Option::Some(&P__80) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__82: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__81);
static N__83: sdk__::schema::Node = sdk__::schema::Node::List(&S__CParam);
static F__84: [sdk__::schema::Field; 9] = [sdk__::schema::Field { name: "bare", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "call", optional: true, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "component", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "doc", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "fn_typedef", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "params", optional: false, node: &N__83 }, sdk__::schema::Field { name: "request", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "response", optional: false, node: &sdk__::schema::TSTR }];
static F__85: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "array_size", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "ctype", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "member", optional: true, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "role", optional: false, node: &S__CParam_Role }];
static N__86: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("module"));
static N__87: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("request"));
static N__88: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("response"));
static N__89: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("request-member"));
static N__90: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("response-owner"));
static N__91: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("response-member"));
static I__92: [&sdk__::schema::Node; 6] = [&N__86, &N__87, &N__88, &N__89, &N__90, &N__91];
static P__93: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__94: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__95: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__96: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__97: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__98: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static B__99: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("module")), next: ::core::option::Option::Some(&P__93) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("request")), next: ::core::option::Option::Some(&P__94) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("response")), next: ::core::option::Option::Some(&P__95) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("request-member")), next: ::core::option::Option::Some(&P__96) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("response-owner")), next: ::core::option::Option::Some(&P__97) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("response-member")), next: ::core::option::Option::Some(&P__98) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__100: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__99);
static F__101: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "document", optional: false, node: &S__Document }, sdk__::schema::Field { name: "live", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "root", optional: false, node: &sdk__::schema::TSTR }];
static N__102: sdk__::schema::Node = sdk__::schema::Node::List(&sdk__::schema::TSTR);
static N__103: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__104: [sdk__::schema::Field; 7] = [sdk__::schema::Field { name: "c_context_markers", optional: false, node: &N__102 }, sdk__::schema::Field { name: "c_mapping_revision", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "commitment_model", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "common_root", optional: false, node: &N__103 }, sdk__::schema::Field { name: "hash_profile", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "hash_suite", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "spec_revision", optional: false, node: &sdk__::schema::TSTR }];
static I__105: [&sdk__::schema::Node; 2] = [&S__BodyDeclaration, &S__MethodDeclaration];
static P__106: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__107: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__108: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__106) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__107) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__109: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "body", &B__108);
static N__110: sdk__::schema::Node = sdk__::schema::Node::List(&S__Document);
static N__111: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("logos-binding-description"));
static N__112: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(1));
static F__113: [sdk__::schema::Field; 9] = [sdk__::schema::Field { name: "binding", optional: true, node: &S__Binding }, sdk__::schema::Field { name: "c", optional: false, node: &S__CLayout }, sdk__::schema::Field { name: "configuration", optional: true, node: &S__Configuration }, sdk__::schema::Field { name: "context", optional: false, node: &S__Context }, sdk__::schema::Field { name: "documents", optional: false, node: &N__110 }, sdk__::schema::Field { name: "format", optional: false, node: &N__111 }, sdk__::schema::Field { name: "surface", optional: false, node: &S__Surface }, sdk__::schema::Field { name: "system", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "version", optional: false, node: &N__112 }];
static N__114: sdk__::schema::Node = sdk__::schema::Node::List(&S__CMacro);
static N__115: sdk__::schema::Node = sdk__::schema::Node::List(&S__Declaration);
static N__116: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__117: sdk__::schema::Node = sdk__::schema::Node::List(&N__116);
static N__118: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__119: [sdk__::schema::Field; 11] = [sdk__::schema::Field { name: "c_constants", optional: false, node: &N__114 }, sdk__::schema::Field { name: "c_namespace", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "declarations", optional: false, node: &N__115 }, sdk__::schema::Field { name: "implements", optional: false, node: &N__117 }, sdk__::schema::Field { name: "model_id", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "module_name", optional: true, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "namespace", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "place", optional: false, node: &S__Document_Place }, sdk__::schema::Field { name: "role", optional: false, node: &S__Document_Role }, sdk__::schema::Field { name: "root", optional: false, node: &N__118 }, sdk__::schema::Field { name: "source", optional: false, node: &sdk__::schema::TSTR }];
static N__120: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("extends"));
static N__121: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("primary"));
static N__122: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("interface"));
static N__123: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("supporting"));
static I__124: [&sdk__::schema::Node; 4] = [&N__120, &N__121, &N__122, &N__123];
static P__125: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__126: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__127: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__128: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__129: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("extends")), next: ::core::option::Option::Some(&P__125) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("primary")), next: ::core::option::Option::Some(&P__126) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("interface")), next: ::core::option::Option::Some(&P__127) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("supporting")), next: ::core::option::Option::Some(&P__128) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__130: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__129);
static N__131: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("common"));
static N__132: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("module"));
static N__133: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("interface"));
static N__134: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("supporting"));
static I__135: [&sdk__::schema::Node; 4] = [&N__131, &N__132, &N__133, &N__134];
static P__136: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__137: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__138: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__139: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__140: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("common")), next: ::core::option::Option::Some(&P__136) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("module")), next: ::core::option::Option::Some(&P__137) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("interface")), next: ::core::option::Option::Some(&P__138) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("supporting")), next: ::core::option::Option::Some(&P__139) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__141: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__140);
static F__142: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "node", optional: false, node: &S__Node }, sdk__::schema::Field { name: "optional", optional: false, node: &sdk__::schema::BOOL }];
static I__143: [&sdk__::schema::Node; 4] = [&S__BoolLiteral, &S__TextLiteral, &S__SignedLiteral, &S__UnsignedLiteral];
static P__144: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__145: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__146: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__147: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__148: [sdk__::schema::Branch; 7] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("bool")), next: ::core::option::Option::Some(&P__144) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("tstr")), next: ::core::option::Option::Some(&P__145) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("int64")), next: ::core::option::Option::Some(&P__146) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("uint64")), next: ::core::option::Option::Some(&P__147) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__149: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "scalar", &B__148);
static N__150: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("method"));
static N__151: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__152: [sdk__::schema::Field; 7] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__150 }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "request", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "response", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "sensitive_request", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "sensitive_response", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "subtree", optional: false, node: &N__151 }];
static I__153: [&sdk__::schema::Node; 8] = [&S__Node_LocalReference, &S__Node_Tuple, &S__Node_List, &S__Node_Literal, &S__Node_Choice, &S__Node_Primitive, &S__Node_Map, &S__Node_ImportedReference];
static P__154: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__155: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__156: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("primitive")), next: ::core::option::Option::Some(&P__154) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("local-reference")), next: ::core::option::Option::Some(&P__155) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__157: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "node", &B__156);
static P__158: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__159: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__157) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__158) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__160: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "literal", &B__159);
static P__161: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__162: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__160) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__161) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__163: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "items", &B__162);
static P__164: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static B__165: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__163) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__164) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__166: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "fields", &B__165);
static P__167: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__168: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__166) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__167) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__169: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "element", &B__168);
static P__170: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static P__171: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static B__172: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__169) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("common")), next: ::core::option::Option::Some(&P__170) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__171) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__173: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "document", &B__172);
static P__174: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static B__175: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__173) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__174) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__176: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "arms", &B__175);
static N__177: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("local-reference"));
static F__178: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "node", optional: false, node: &N__177 }, sdk__::schema::Field { name: "target", optional: false, node: &sdk__::schema::TSTR }];
static N__179: sdk__::schema::Node = sdk__::schema::Node::List(&S__Node);
static N__180: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("tuple"));
static F__181: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "items", optional: false, node: &N__179 }, sdk__::schema::Field { name: "node", optional: false, node: &N__180 }];
static N__182: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("list"));
static F__183: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "element", optional: false, node: &S__Node }, sdk__::schema::Field { name: "node", optional: false, node: &N__182 }];
static N__184: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("literal"));
static F__185: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "literal", optional: false, node: &S__Literal }, sdk__::schema::Field { name: "node", optional: false, node: &N__184 }];
static N__186: sdk__::schema::Node = sdk__::schema::Node::List(&S__Node);
static N__187: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("choice"));
static F__188: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "arms", optional: false, node: &N__186 }, sdk__::schema::Field { name: "node", optional: false, node: &N__187 }, sdk__::schema::Field { name: "plan", optional: false, node: &S__Plan }];
static N__189: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("primitive"));
static F__190: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "node", optional: false, node: &N__189 }, sdk__::schema::Field { name: "scalar", optional: false, node: &S__Scalar }, sdk__::schema::Field { name: "size", optional: true, node: &S__Size }];
static N__191: sdk__::schema::Node = sdk__::schema::Node::List(&S__Field);
static N__192: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("map"));
static N__193: sdk__::schema::Node = sdk__::schema::Node::List(&sdk__::schema::UINT32);
static F__194: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "fields", optional: false, node: &N__191 }, sdk__::schema::Field { name: "node", optional: false, node: &N__192 }, sdk__::schema::Field { name: "order", optional: false, node: &N__193 }];
static N__195: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("imported-reference"));
static N__196: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__197: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__198: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "document", optional: false, node: &S__Node_ImportedReference_Document }, sdk__::schema::Field { name: "node", optional: false, node: &N__195 }, sdk__::schema::Field { name: "root", optional: false, node: &N__196 }, sdk__::schema::Field { name: "subtree", optional: false, node: &N__197 }, sdk__::schema::Field { name: "target", optional: false, node: &sdk__::schema::TSTR }];
static N__199: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("common"));
static I__200: [&sdk__::schema::Node; 2] = [&sdk__::schema::UINT32, &N__199];
static P__201: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__202: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__203: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(0), next: ::core::option::Option::Some(&P__201) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(1), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(2), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(3), next: ::core::option::Option::Some(&P__202) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(4), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(5), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(6), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(7), next: ::core::option::Option::None }];
static P__204: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::MajorType, "", &B__203);
static I__205: [&sdk__::schema::Node; 6] = [&S__Outcome_Other, &S__Outcome_Absent, &S__Outcome_NotApplicable, &S__Outcome_Major, &S__Outcome_Length, &S__Outcome_Literal];
static P__206: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__207: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__208: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__209: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("other")), next: ::core::option::Option::Some(&P__206) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("absent")), next: ::core::option::Option::Some(&P__207) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not-applicable")), next: ::core::option::Option::Some(&P__208) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__210: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "outcome", &B__209);
static P__211: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__212: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__210) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__211) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__213: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "major", &B__212);
static P__214: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static B__215: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__213) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__214) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__216: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "literal", &B__215);
static P__217: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static B__218: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__216) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__217) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__219: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "length", &B__218);
static N__220: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("other"));
static F__221: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "outcome", optional: false, node: &N__220 }];
static N__222: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("absent"));
static F__223: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "outcome", optional: false, node: &N__222 }];
static N__224: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-applicable"));
static F__225: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "outcome", optional: false, node: &N__224 }];
static N__226: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("major"));
static F__227: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "major", optional: false, node: &sdk__::schema::UINT8 }, sdk__::schema::Field { name: "outcome", optional: false, node: &N__226 }];
static N__228: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("length"));
static F__229: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "length", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "outcome", optional: false, node: &N__228 }];
static N__230: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("literal"));
static F__231: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "literal", optional: false, node: &S__PlanLiteral }, sdk__::schema::Field { name: "outcome", optional: false, node: &N__230 }];
static I__232: [&sdk__::schema::Node; 2] = [&S__Plan_Leaf, &S__Plan_Test];
static P__233: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__234: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__235: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__233) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__234) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__236: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "arm", &B__235);
static N__237: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("leaf"));
static F__238: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "arm", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "plan", optional: false, node: &N__237 }];
static N__239: sdk__::schema::Node = sdk__::schema::Node::List(&S__Branch);
static N__240: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("test"));
static F__241: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "branches", optional: false, node: &N__239 }, sdk__::schema::Field { name: "field", optional: true, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "plan", optional: false, node: &N__240 }, sdk__::schema::Field { name: "test", optional: false, node: &S__Plan_Test_Test }];
static N__242: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("major type"));
static N__243: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("tuple length"));
static N__244: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("scalar literal"));
static N__245: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("map-field literal"));
static I__246: [&sdk__::schema::Node; 4] = [&N__242, &N__243, &N__244, &N__245];
static P__247: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__248: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__249: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__250: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__251: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("major type")), next: ::core::option::Option::Some(&P__247) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("tuple length")), next: ::core::option::Option::Some(&P__248) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("scalar literal")), next: ::core::option::Option::Some(&P__249) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("map-field literal")), next: ::core::option::Option::Some(&P__250) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__252: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__251);
static I__253: [&sdk__::schema::Node; 4] = [&S__PlanLiteral_Bool, &S__PlanLiteral_Nint, &S__PlanLiteral_Tstr, &S__PlanLiteral_Uint];
static P__254: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__255: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__256: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__257: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__258: [sdk__::schema::Branch; 7] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("bool")), next: ::core::option::Option::Some(&P__254) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("nint")), next: ::core::option::Option::Some(&P__255) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("tstr")), next: ::core::option::Option::Some(&P__256) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("uint")), next: ::core::option::Option::Some(&P__257) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__259: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "cbor", &B__258);
static N__260: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("bool"));
static F__261: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "cbor", optional: false, node: &N__260 }, sdk__::schema::Field { name: "value_bool", optional: false, node: &sdk__::schema::BOOL }];
static N__262: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("nint"));
static F__263: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "cbor", optional: false, node: &N__262 }, sdk__::schema::Field { name: "value_negative", optional: false, node: &sdk__::schema::UINT64 }];
static N__264: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("tstr"));
static F__265: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "cbor", optional: false, node: &N__264 }, sdk__::schema::Field { name: "value_text", optional: false, node: &sdk__::schema::TSTR }];
static N__266: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("uint"));
static F__267: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "cbor", optional: false, node: &N__266 }, sdk__::schema::Field { name: "value_unsigned", optional: false, node: &sdk__::schema::UINT64 }];
static N__268: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("bool"));
static N__269: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("bstr"));
static N__270: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("int8"));
static N__271: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("tstr"));
static N__272: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("int16"));
static N__273: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("int32"));
static N__274: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("int64"));
static N__275: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("uint8"));
static N__276: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("uint16"));
static N__277: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("uint32"));
static N__278: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("uint64"));
static I__279: [&sdk__::schema::Node; 11] = [&N__268, &N__269, &N__270, &N__271, &N__272, &N__273, &N__274, &N__275, &N__276, &N__277, &N__278];
static P__280: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__281: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__282: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__283: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__284: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__285: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__286: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static P__287: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static P__288: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(8);
static P__289: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(9);
static P__290: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(10);
static B__291: [sdk__::schema::Branch; 13] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("bool")), next: ::core::option::Option::Some(&P__280) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("bstr")), next: ::core::option::Option::Some(&P__281) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("int8")), next: ::core::option::Option::Some(&P__282) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("tstr")), next: ::core::option::Option::Some(&P__283) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("int16")), next: ::core::option::Option::Some(&P__284) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("int32")), next: ::core::option::Option::Some(&P__285) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("int64")), next: ::core::option::Option::Some(&P__286) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("uint8")), next: ::core::option::Option::Some(&P__287) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("uint16")), next: ::core::option::Option::Some(&P__288) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("uint32")), next: ::core::option::Option::Some(&P__289) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("uint64")), next: ::core::option::Option::Some(&P__290) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__292: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__291);
static I__293: [&sdk__::schema::Node; 4] = [&S__Segment_ListElement, &S__Segment_Field, &S__Segment_ChoiceArm, &S__Segment_TuplePosition];
static P__294: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__295: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__296: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__297: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("choice-arm")), next: ::core::option::Option::Some(&P__295) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("tuple-position")), next: ::core::option::Option::Some(&P__296) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__298: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "segment", &B__297);
static B__299: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__294) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__298) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__300: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "index", &B__299);
static P__301: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__302: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__300) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__301) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__303: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "field", &B__302);
static N__304: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("list-element"));
static F__305: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "segment", optional: false, node: &N__304 }];
static N__306: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("field"));
static F__307: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "field", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "segment", optional: false, node: &N__306 }];
static N__308: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("choice-arm"));
static F__309: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "index", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "segment", optional: false, node: &N__308 }];
static N__310: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("tuple-position"));
static F__311: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "index", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "segment", optional: false, node: &N__310 }];
static N__312: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("int64"));
static F__313: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "scalar", optional: false, node: &N__312 }, sdk__::schema::Field { name: "value_signed", optional: false, node: &sdk__::schema::INT64 }];
static F__314: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "max", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "min", optional: false, node: &sdk__::schema::UINT64 }];
static N__315: sdk__::schema::Node = sdk__::schema::Node::List(&S__SurfaceEmit);
static N__316: sdk__::schema::Node = sdk__::schema::Node::List(&S__SurfaceCall);
static F__317: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "events", optional: false, node: &N__315 }, sdk__::schema::Field { name: "methods", optional: false, node: &N__316 }];
static N__318: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__319: [sdk__::schema::Field; 9] = [sdk__::schema::Field { name: "bare", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "contract", optional: false, node: &N__318 }, sdk__::schema::Field { name: "doc", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "namespace", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "request", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "response", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "sensitive_request", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "sensitive_response", optional: false, node: &sdk__::schema::BOOL }];
static N__320: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__321: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "contract", optional: false, node: &N__320 }, sdk__::schema::Field { name: "doc", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "id", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "namespace", optional: false, node: &sdk__::schema::TSTR }];
static F__322: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "kind", optional: false, node: &S__Symbol_Kind }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }];
static N__323: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("call"));
static N__324: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("free"));
static N__325: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("init"));
static N__326: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("name"));
static N__327: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("destroy"));
static N__328: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("dispatch"));
static N__329: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("call_surface"));
static N__330: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("apply_configuration"));
static I__331: [&sdk__::schema::Node; 8] = [&N__323, &N__324, &N__325, &N__326, &N__327, &N__328, &N__329, &N__330];
static P__332: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__333: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__334: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__335: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__336: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__337: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__338: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static P__339: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static B__340: [sdk__::schema::Branch; 10] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("call")), next: ::core::option::Option::Some(&P__332) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("free")), next: ::core::option::Option::Some(&P__333) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("init")), next: ::core::option::Option::Some(&P__334) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("name")), next: ::core::option::Option::Some(&P__335) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("destroy")), next: ::core::option::Option::Some(&P__336) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("dispatch")), next: ::core::option::Option::Some(&P__337) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("call_surface")), next: ::core::option::Option::Some(&P__338) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("apply_configuration")), next: ::core::option::Option::Some(&P__339) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__341: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__340);
static N__342: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("tstr"));
static F__343: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "scalar", optional: false, node: &N__342 }, sdk__::schema::Field { name: "value_text", optional: false, node: &sdk__::schema::TSTR }];
static N__344: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("uint64"));
static F__345: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "scalar", optional: false, node: &N__344 }, sdk__::schema::Field { name: "value_unsigned", optional: false, node: &sdk__::schema::UINT64 }];
}
}
/// The C mirror of lcn_NS_description_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_tstr_size_1_64_t = *const ::std::ffi::c_char;
pub type logos_lcn_NS_description_Body_declaration_Kind_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Body_declaration_Kind_CASE_Event: logos_lcn_NS_description_Body_declaration_Kind_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Body_declaration_Kind_CASE_Method_request: logos_lcn_NS_description_Body_declaration_Kind_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_Body_declaration_Kind_CASE_Method_response: logos_lcn_NS_description_Body_declaration_Kind_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_Body_declaration_Kind_CASE_Type: logos_lcn_NS_description_Body_declaration_Kind_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Body_declaration_Kind_t {
    pub kind: logos_lcn_NS_description_Body_declaration_Kind_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Bool_literal_t {
    pub scalar: *const ::std::ffi::c_char,
    pub value_bool: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_case_t {
    pub arm: u32,
    pub label: *const ::std::ffi::c_char,
    pub name: *const ::std::ffi::c_char,
    pub value: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_constraint_t {
    pub aliased: *const ::std::ffi::c_char,
    pub name: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_def_AR_Alias_t {
    pub aliased: *const ::std::ffi::c_char,
    pub def: *const ::std::ffi::c_char,
    pub doc: u32,
    pub key: *const ::std::ffi::c_char,
    pub local_stem: *const ::std::ffi::c_char,
    pub needs: *const *const ::std::ffi::c_char,
    pub needs_count: usize,
    pub type_name: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_doc_macro_t {
    pub doc: u32,
    pub name: *const ::std::ffi::c_char,
    pub value: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_macro_t {
    pub name: *const ::std::ffi::c_char,
    pub value: *const ::std::ffi::c_char,
}
pub type logos_lcn_NS_description_C_member_Role_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_C_member_Role_CASE_Array: logos_lcn_NS_description_C_member_Role_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_C_member_Role_CASE_Bytes: logos_lcn_NS_description_C_member_Role_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_C_member_Role_CASE_Count: logos_lcn_NS_description_C_member_Role_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_C_member_Role_CASE_Empty: logos_lcn_NS_description_C_member_Role_KIND_t = 3;
pub const LOGOS_ARM_lcn_NS_description_C_member_Role_CASE_Len: logos_lcn_NS_description_C_member_Role_KIND_t = 4;
pub const LOGOS_ARM_lcn_NS_description_C_member_Role_CASE_List: logos_lcn_NS_description_C_member_Role_KIND_t = 5;
pub const LOGOS_ARM_lcn_NS_description_C_member_Role_CASE_Presence: logos_lcn_NS_description_C_member_Role_KIND_t = 6;
pub const LOGOS_ARM_lcn_NS_description_C_member_Role_CASE_Value: logos_lcn_NS_description_C_member_Role_KIND_t = 7;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_member_Role_t {
    pub kind: logos_lcn_NS_description_C_member_Role_KIND_t,
}
pub type logos_lcn_NS_description_C_param_Role_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_C_param_Role_CASE_Module: logos_lcn_NS_description_C_param_Role_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_C_param_Role_CASE_Request: logos_lcn_NS_description_C_param_Role_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_C_param_Role_CASE_Request_member: logos_lcn_NS_description_C_param_Role_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_C_param_Role_CASE_Response: logos_lcn_NS_description_C_param_Role_KIND_t = 3;
pub const LOGOS_ARM_lcn_NS_description_C_param_Role_CASE_Response_member: logos_lcn_NS_description_C_param_Role_KIND_t = 4;
pub const LOGOS_ARM_lcn_NS_description_C_param_Role_CASE_Response_owner: logos_lcn_NS_description_C_param_Role_KIND_t = 5;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_param_Role_t {
    pub kind: logos_lcn_NS_description_C_param_Role_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Context_t {
    pub c_context_markers: *const *const ::std::ffi::c_char,
    pub c_context_markers_count: usize,
    pub c_mapping_revision: u32,
    pub commitment_model: *const ::std::ffi::c_char,
    pub common_root: [u8; 32],
    pub hash_profile: *const ::std::ffi::c_char,
    pub hash_suite: *const ::std::ffi::c_char,
    pub spec_revision: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Document_Implements_LI_t {
    pub data: [u8; 32],
}
pub type logos_lcn_NS_description_Document_Place_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Document_Place_CASE_Extends: logos_lcn_NS_description_Document_Place_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Document_Place_CASE_Interface: logos_lcn_NS_description_Document_Place_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_Document_Place_CASE_Primary: logos_lcn_NS_description_Document_Place_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_Document_Place_CASE_Supporting: logos_lcn_NS_description_Document_Place_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Document_Place_t {
    pub kind: logos_lcn_NS_description_Document_Place_KIND_t,
}
pub type logos_lcn_NS_description_Document_Role_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Document_Role_CASE_Common: logos_lcn_NS_description_Document_Role_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Document_Role_CASE_Interface: logos_lcn_NS_description_Document_Role_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_Document_Role_CASE_Module: logos_lcn_NS_description_Document_Role_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_Document_Role_CASE_Supporting: logos_lcn_NS_description_Document_Role_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Document_Role_t {
    pub kind: logos_lcn_NS_description_Document_Role_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Method_declaration_t {
    pub kind: *const ::std::ffi::c_char,
    pub name: *const ::std::ffi::c_char,
    pub request: *const ::std::ffi::c_char,
    pub response: *const ::std::ffi::c_char,
    pub sensitive_request: bool,
    pub sensitive_response: bool,
    pub subtree: [u8; 32],
}
pub type logos_lcn_NS_description_Node_AR_Imported_reference_Document_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Node_AR_Imported_reference_Document_CASE_Common: logos_lcn_NS_description_Node_AR_Imported_reference_Document_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Node_AR_Imported_reference_Document_CASE_Uint32: logos_lcn_NS_description_Node_AR_Imported_reference_Document_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_description_Node_AR_Imported_reference_Document_t_value {
    pub arm_Uint32: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Node_AR_Imported_reference_Document_t {
    pub kind: logos_lcn_NS_description_Node_AR_Imported_reference_Document_KIND_t,
    pub value: logos_lcn_NS_description_Node_AR_Imported_reference_Document_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Node_AR_List_t {
    pub element: *const logos_lcn_NS_description_Node_t,
    pub node: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Node_AR_Local_reference_t {
    pub node: *const ::std::ffi::c_char,
    pub target: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Node_AR_Map_t {
    pub fields: *const logos_lcn_NS_description_Field_t,
    pub fields_count: usize,
    pub node: *const ::std::ffi::c_char,
    pub order: *const u32,
    pub order_count: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Node_AR_Tuple_t {
    pub items: *const logos_lcn_NS_description_Node_t,
    pub items_count: usize,
    pub node: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Outcome_AR_Absent_t {
    pub outcome: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Outcome_AR_Length_t {
    pub length: u64,
    pub outcome: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Outcome_AR_Major_t {
    pub major: u8,
    pub outcome: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Outcome_AR_Not_applicable_t {
    pub outcome: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Outcome_AR_Other_t {
    pub outcome: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Plan_AR_Leaf_t {
    pub arm: u32,
    pub plan: *const ::std::ffi::c_char,
}
pub type logos_lcn_NS_description_Plan_AR_Test_Test_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Plan_AR_Test_Test_CASE0: logos_lcn_NS_description_Plan_AR_Test_Test_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Plan_AR_Test_Test_CASE1: logos_lcn_NS_description_Plan_AR_Test_Test_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_Plan_AR_Test_Test_CASE2: logos_lcn_NS_description_Plan_AR_Test_Test_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_Plan_AR_Test_Test_CASE3: logos_lcn_NS_description_Plan_AR_Test_Test_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Plan_AR_Test_Test_t {
    pub kind: logos_lcn_NS_description_Plan_AR_Test_Test_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Plan_literal_AR_Bool_t {
    pub cbor: *const ::std::ffi::c_char,
    pub value_bool: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Plan_literal_AR_Nint_t {
    pub cbor: *const ::std::ffi::c_char,
    pub value_negative: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Plan_literal_AR_Tstr_t {
    pub cbor: *const ::std::ffi::c_char,
    pub value_text: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Plan_literal_AR_Uint_t {
    pub cbor: *const ::std::ffi::c_char,
    pub value_unsigned: u64,
}
pub type logos_lcn_NS_description_Scalar_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Scalar_CASE_Bool: logos_lcn_NS_description_Scalar_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Scalar_CASE_Bstr: logos_lcn_NS_description_Scalar_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_Scalar_CASE_Int16: logos_lcn_NS_description_Scalar_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_Scalar_CASE_Int32: logos_lcn_NS_description_Scalar_KIND_t = 3;
pub const LOGOS_ARM_lcn_NS_description_Scalar_CASE_Int64: logos_lcn_NS_description_Scalar_KIND_t = 4;
pub const LOGOS_ARM_lcn_NS_description_Scalar_CASE_Int8: logos_lcn_NS_description_Scalar_KIND_t = 5;
pub const LOGOS_ARM_lcn_NS_description_Scalar_CASE_Tstr: logos_lcn_NS_description_Scalar_KIND_t = 6;
pub const LOGOS_ARM_lcn_NS_description_Scalar_CASE_Uint16: logos_lcn_NS_description_Scalar_KIND_t = 7;
pub const LOGOS_ARM_lcn_NS_description_Scalar_CASE_Uint32: logos_lcn_NS_description_Scalar_KIND_t = 8;
pub const LOGOS_ARM_lcn_NS_description_Scalar_CASE_Uint64: logos_lcn_NS_description_Scalar_KIND_t = 9;
pub const LOGOS_ARM_lcn_NS_description_Scalar_CASE_Uint8: logos_lcn_NS_description_Scalar_KIND_t = 10;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Scalar_t {
    pub kind: logos_lcn_NS_description_Scalar_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Segment_AR_Choice_arm_t {
    pub index: u32,
    pub segment: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Segment_AR_Field_t {
    pub field: *const ::std::ffi::c_char,
    pub segment: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Segment_AR_List_element_t {
    pub segment: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Segment_AR_Tuple_position_t {
    pub index: u32,
    pub segment: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Signed_literal_t {
    pub scalar: *const ::std::ffi::c_char,
    pub value_signed: i64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Size_t {
    pub max: u64,
    pub min: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Surface_call_t {
    pub bare: *const ::std::ffi::c_char,
    pub contract: [u8; 32],
    pub doc: u32,
    pub name: *const ::std::ffi::c_char,
    pub namespace_: *const ::std::ffi::c_char,
    pub request: *const ::std::ffi::c_char,
    pub response: *const ::std::ffi::c_char,
    pub sensitive_request: bool,
    pub sensitive_response: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Surface_emit_t {
    pub contract: [u8; 32],
    pub doc: u32,
    pub id: *const ::std::ffi::c_char,
    pub namespace_: *const ::std::ffi::c_char,
}
pub type logos_lcn_NS_description_Symbol_Kind_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Symbol_Kind_CASE_Apply_configuration: logos_lcn_NS_description_Symbol_Kind_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Symbol_Kind_CASE_Call: logos_lcn_NS_description_Symbol_Kind_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_Symbol_Kind_CASE_Call_surface: logos_lcn_NS_description_Symbol_Kind_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_Symbol_Kind_CASE_Destroy: logos_lcn_NS_description_Symbol_Kind_KIND_t = 3;
pub const LOGOS_ARM_lcn_NS_description_Symbol_Kind_CASE_Dispatch: logos_lcn_NS_description_Symbol_Kind_KIND_t = 4;
pub const LOGOS_ARM_lcn_NS_description_Symbol_Kind_CASE_Free: logos_lcn_NS_description_Symbol_Kind_KIND_t = 5;
pub const LOGOS_ARM_lcn_NS_description_Symbol_Kind_CASE_Init: logos_lcn_NS_description_Symbol_Kind_KIND_t = 6;
pub const LOGOS_ARM_lcn_NS_description_Symbol_Kind_CASE_Name: logos_lcn_NS_description_Symbol_Kind_KIND_t = 7;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Symbol_Kind_t {
    pub kind: logos_lcn_NS_description_Symbol_Kind_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Text_literal_t {
    pub scalar: *const ::std::ffi::c_char,
    pub value_text: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Unsigned_literal_t {
    pub scalar: *const ::std::ffi::c_char,
    pub value_unsigned: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_param_t {
    pub has_array_size: bool,
    pub array_size: u64,
    pub ctype: *const ::std::ffi::c_char,
    pub has_member: bool,
    pub member: u32,
    pub name: *const ::std::ffi::c_char,
    pub role: logos_lcn_NS_description_C_param_Role_t,
}
pub type logos_lcn_NS_description_Literal_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Literal_CASE_lcn_NS_description_Bool_literal: logos_lcn_NS_description_Literal_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Literal_CASE_lcn_NS_description_Signed_literal: logos_lcn_NS_description_Literal_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_Literal_CASE_lcn_NS_description_Text_literal: logos_lcn_NS_description_Literal_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_Literal_CASE_lcn_NS_description_Unsigned_literal: logos_lcn_NS_description_Literal_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_description_Literal_t_value {
    pub arm_lcn_NS_description_Bool_literal: logos_lcn_NS_description_Bool_literal_t,
    pub arm_lcn_NS_description_Signed_literal: logos_lcn_NS_description_Signed_literal_t,
    pub arm_lcn_NS_description_Text_literal: logos_lcn_NS_description_Text_literal_t,
    pub arm_lcn_NS_description_Unsigned_literal: logos_lcn_NS_description_Unsigned_literal_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Literal_t {
    pub kind: logos_lcn_NS_description_Literal_KIND_t,
    pub value: logos_lcn_NS_description_Literal_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Node_AR_Imported_reference_t {
    pub document: logos_lcn_NS_description_Node_AR_Imported_reference_Document_t,
    pub node: *const ::std::ffi::c_char,
    pub root: [u8; 32],
    pub subtree: [u8; 32],
    pub target: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Node_AR_Primitive_t {
    pub node: *const ::std::ffi::c_char,
    pub scalar: logos_lcn_NS_description_Scalar_t,
    pub has_size: bool,
    pub size: logos_lcn_NS_description_Size_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Plan_AR_Test_t {
    pub branches: *const logos_lcn_NS_description_Branch_t,
    pub branches_count: usize,
    pub has_field: bool,
    pub field: *const ::std::ffi::c_char,
    pub plan: *const ::std::ffi::c_char,
    pub test: logos_lcn_NS_description_Plan_AR_Test_Test_t,
}
pub type logos_lcn_NS_description_Plan_literal_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Plan_literal_CASE_Bool: logos_lcn_NS_description_Plan_literal_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Plan_literal_CASE_Nint: logos_lcn_NS_description_Plan_literal_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_Plan_literal_CASE_Tstr: logos_lcn_NS_description_Plan_literal_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_Plan_literal_CASE_Uint: logos_lcn_NS_description_Plan_literal_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_description_Plan_literal_t_value {
    pub arm_Bool: logos_lcn_NS_description_Plan_literal_AR_Bool_t,
    pub arm_Nint: logos_lcn_NS_description_Plan_literal_AR_Nint_t,
    pub arm_Tstr: logos_lcn_NS_description_Plan_literal_AR_Tstr_t,
    pub arm_Uint: logos_lcn_NS_description_Plan_literal_AR_Uint_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Plan_literal_t {
    pub kind: logos_lcn_NS_description_Plan_literal_KIND_t,
    pub value: logos_lcn_NS_description_Plan_literal_t_value,
}
pub type logos_lcn_NS_description_Segment_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Segment_CASE_Choice_arm: logos_lcn_NS_description_Segment_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Segment_CASE_Field: logos_lcn_NS_description_Segment_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_Segment_CASE_List_element: logos_lcn_NS_description_Segment_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_Segment_CASE_Tuple_position: logos_lcn_NS_description_Segment_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_description_Segment_t_value {
    pub arm_Choice_arm: logos_lcn_NS_description_Segment_AR_Choice_arm_t,
    pub arm_Field: logos_lcn_NS_description_Segment_AR_Field_t,
    pub arm_List_element: logos_lcn_NS_description_Segment_AR_List_element_t,
    pub arm_Tuple_position: logos_lcn_NS_description_Segment_AR_Tuple_position_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Segment_t {
    pub kind: logos_lcn_NS_description_Segment_KIND_t,
    pub value: logos_lcn_NS_description_Segment_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Surface_t {
    pub events: *const logos_lcn_NS_description_Surface_emit_t,
    pub events_count: usize,
    pub methods: *const logos_lcn_NS_description_Surface_call_t,
    pub methods_count: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Symbol_t {
    pub kind: logos_lcn_NS_description_Symbol_Kind_t,
    pub name: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Binding_t {
    pub has_async_api: bool,
    pub async_api: *const ::std::ffi::c_char,
    pub has_call_surface: bool,
    pub call_surface: *const u8,
    pub call_surface_len: usize,
    pub exports: *const logos_lcn_NS_description_Symbol_t,
    pub exports_count: usize,
    pub module: logos_tstr_size_1_64_t,
    pub module_c: *const ::std::ffi::c_char,
    pub provider: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_def_AR_Enum_t {
    pub cases: *const logos_lcn_NS_description_C_case_t,
    pub cases_count: usize,
    pub def: *const ::std::ffi::c_char,
    pub doc: u32,
    pub key: *const ::std::ffi::c_char,
    pub local_stem: *const ::std::ffi::c_char,
    pub path: *const logos_lcn_NS_description_Segment_t,
    pub path_count: usize,
    pub type_name: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_member_t {
    pub has_array_size: bool,
    pub array_size: u64,
    pub by_pointer: bool,
    pub ctype: *const ::std::ffi::c_char,
    pub has_element: bool,
    pub element: *const ::std::ffi::c_char,
    pub has_list_target: bool,
    pub list_target: *const ::std::ffi::c_char,
    pub name: *const ::std::ffi::c_char,
    pub path: *const logos_lcn_NS_description_Segment_t,
    pub path_count: usize,
    pub raw: *const ::std::ffi::c_char,
    pub recursive: bool,
    pub role: logos_lcn_NS_description_C_member_Role_t,
    pub has_target: bool,
    pub target: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_method_t {
    pub bare: *const ::std::ffi::c_char,
    pub has_call: bool,
    pub call: *const ::std::ffi::c_char,
    pub component: *const ::std::ffi::c_char,
    pub doc: u32,
    pub fn_typedef: *const ::std::ffi::c_char,
    pub name: *const ::std::ffi::c_char,
    pub params: *const logos_lcn_NS_description_C_param_t,
    pub params_count: usize,
    pub request: *const ::std::ffi::c_char,
    pub response: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Node_AR_Literal_t {
    pub literal: logos_lcn_NS_description_Literal_t,
    pub node: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Outcome_AR_Literal_t {
    pub literal: logos_lcn_NS_description_Plan_literal_t,
    pub outcome: *const ::std::ffi::c_char,
}
pub type logos_lcn_NS_description_Plan_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Plan_CASE_Leaf: logos_lcn_NS_description_Plan_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Plan_CASE_Test: logos_lcn_NS_description_Plan_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_description_Plan_t_value {
    pub arm_Leaf: logos_lcn_NS_description_Plan_AR_Leaf_t,
    pub arm_Test: logos_lcn_NS_description_Plan_AR_Test_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Plan_t {
    pub kind: logos_lcn_NS_description_Plan_KIND_t,
    pub value: logos_lcn_NS_description_Plan_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_def_AR_Choice_t {
    pub cases: *const logos_lcn_NS_description_C_case_t,
    pub cases_count: usize,
    pub def: *const ::std::ffi::c_char,
    pub doc: u32,
    pub forward: bool,
    pub key: *const ::std::ffi::c_char,
    pub kind_name: *const ::std::ffi::c_char,
    pub local_stem: *const ::std::ffi::c_char,
    pub members: *const logos_lcn_NS_description_C_member_t,
    pub members_count: usize,
    pub path: *const logos_lcn_NS_description_Segment_t,
    pub path_count: usize,
    pub tag: *const ::std::ffi::c_char,
    pub type_name: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_def_AR_Struct_t {
    pub def: *const ::std::ffi::c_char,
    pub doc: u32,
    pub forward: bool,
    pub key: *const ::std::ffi::c_char,
    pub local_stem: *const ::std::ffi::c_char,
    pub members: *const logos_lcn_NS_description_C_member_t,
    pub members_count: usize,
    pub path: *const logos_lcn_NS_description_Segment_t,
    pub path_count: usize,
    pub tag: *const ::std::ffi::c_char,
    pub type_name: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_half_t {
    pub doc: u32,
    pub local_stem: *const ::std::ffi::c_char,
    pub members: *const logos_lcn_NS_description_C_member_t,
    pub members_count: usize,
    pub name: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Node_AR_Choice_t {
    pub arms: *const logos_lcn_NS_description_Node_t,
    pub arms_count: usize,
    pub node: *const ::std::ffi::c_char,
    pub plan: logos_lcn_NS_description_Plan_t,
}
pub type logos_lcn_NS_description_Outcome_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Outcome_CASE_Absent: logos_lcn_NS_description_Outcome_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Outcome_CASE_Length: logos_lcn_NS_description_Outcome_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_Outcome_CASE_Literal: logos_lcn_NS_description_Outcome_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_Outcome_CASE_Major: logos_lcn_NS_description_Outcome_KIND_t = 3;
pub const LOGOS_ARM_lcn_NS_description_Outcome_CASE_Not_applicable: logos_lcn_NS_description_Outcome_KIND_t = 4;
pub const LOGOS_ARM_lcn_NS_description_Outcome_CASE_Other: logos_lcn_NS_description_Outcome_KIND_t = 5;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_description_Outcome_t_value {
    pub arm_Absent: logos_lcn_NS_description_Outcome_AR_Absent_t,
    pub arm_Length: logos_lcn_NS_description_Outcome_AR_Length_t,
    pub arm_Literal: logos_lcn_NS_description_Outcome_AR_Literal_t,
    pub arm_Major: logos_lcn_NS_description_Outcome_AR_Major_t,
    pub arm_Not_applicable: logos_lcn_NS_description_Outcome_AR_Not_applicable_t,
    pub arm_Other: logos_lcn_NS_description_Outcome_AR_Other_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Outcome_t {
    pub kind: logos_lcn_NS_description_Outcome_KIND_t,
    pub value: logos_lcn_NS_description_Outcome_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Branch_t {
    pub has_next: bool,
    pub next: logos_lcn_NS_description_Plan_t,
    pub outcome: logos_lcn_NS_description_Outcome_t,
}
pub type logos_lcn_NS_description_C_def_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_C_def_CASE_Alias: logos_lcn_NS_description_C_def_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_C_def_CASE_Choice: logos_lcn_NS_description_C_def_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_C_def_CASE_Enum: logos_lcn_NS_description_C_def_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_C_def_CASE_Struct: logos_lcn_NS_description_C_def_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_description_C_def_t_value {
    pub arm_Alias: logos_lcn_NS_description_C_def_AR_Alias_t,
    pub arm_Choice: logos_lcn_NS_description_C_def_AR_Choice_t,
    pub arm_Enum: logos_lcn_NS_description_C_def_AR_Enum_t,
    pub arm_Struct: logos_lcn_NS_description_C_def_AR_Struct_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_def_t {
    pub kind: logos_lcn_NS_description_C_def_KIND_t,
    pub value: logos_lcn_NS_description_C_def_t_value,
}
pub type logos_lcn_NS_description_Node_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Node_CASE_Choice: logos_lcn_NS_description_Node_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Node_CASE_Imported_reference: logos_lcn_NS_description_Node_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_description_Node_CASE_List: logos_lcn_NS_description_Node_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_description_Node_CASE_Literal: logos_lcn_NS_description_Node_KIND_t = 3;
pub const LOGOS_ARM_lcn_NS_description_Node_CASE_Local_reference: logos_lcn_NS_description_Node_KIND_t = 4;
pub const LOGOS_ARM_lcn_NS_description_Node_CASE_Map: logos_lcn_NS_description_Node_KIND_t = 5;
pub const LOGOS_ARM_lcn_NS_description_Node_CASE_Primitive: logos_lcn_NS_description_Node_KIND_t = 6;
pub const LOGOS_ARM_lcn_NS_description_Node_CASE_Tuple: logos_lcn_NS_description_Node_KIND_t = 7;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_description_Node_t_value {
    pub arm_Choice: logos_lcn_NS_description_Node_AR_Choice_t,
    pub arm_Imported_reference: logos_lcn_NS_description_Node_AR_Imported_reference_t,
    pub arm_List: *const logos_lcn_NS_description_Node_AR_List_t,
    pub arm_Literal: logos_lcn_NS_description_Node_AR_Literal_t,
    pub arm_Local_reference: logos_lcn_NS_description_Node_AR_Local_reference_t,
    pub arm_Map: logos_lcn_NS_description_Node_AR_Map_t,
    pub arm_Primitive: logos_lcn_NS_description_Node_AR_Primitive_t,
    pub arm_Tuple: logos_lcn_NS_description_Node_AR_Tuple_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Node_t {
    pub kind: logos_lcn_NS_description_Node_KIND_t,
    pub value: logos_lcn_NS_description_Node_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Body_declaration_t {
    pub body: logos_lcn_NS_description_Node_t,
    pub kind: logos_lcn_NS_description_Body_declaration_Kind_t,
    pub name: *const ::std::ffi::c_char,
    pub subtree: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_C_layout_t {
    pub constraints: *const logos_lcn_NS_description_C_constraint_t,
    pub constraints_count: usize,
    pub defs: *const logos_lcn_NS_description_C_def_t,
    pub defs_count: usize,
    pub halves: *const logos_lcn_NS_description_C_half_t,
    pub halves_count: usize,
    pub headers: *const *const ::std::ffi::c_char,
    pub headers_count: usize,
    pub macros: *const logos_lcn_NS_description_C_doc_macro_t,
    pub macros_count: usize,
    pub methods: *const logos_lcn_NS_description_C_method_t,
    pub methods_count: usize,
    pub module_constants: *const logos_lcn_NS_description_C_macro_t,
    pub module_constants_count: usize,
    pub module_symbols: *const logos_lcn_NS_description_Symbol_t,
    pub module_symbols_count: usize,
    pub stem: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Field_t {
    pub name: *const ::std::ffi::c_char,
    pub node: logos_lcn_NS_description_Node_t,
    pub optional: bool,
}
pub type logos_lcn_NS_description_Declaration_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_description_Declaration_CASE_lcn_NS_description_Body_declaration: logos_lcn_NS_description_Declaration_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_description_Declaration_CASE_lcn_NS_description_Method_declaration: logos_lcn_NS_description_Declaration_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_description_Declaration_t_value {
    pub arm_lcn_NS_description_Body_declaration: logos_lcn_NS_description_Body_declaration_t,
    pub arm_lcn_NS_description_Method_declaration: logos_lcn_NS_description_Method_declaration_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Declaration_t {
    pub kind: logos_lcn_NS_description_Declaration_KIND_t,
    pub value: logos_lcn_NS_description_Declaration_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Document_t {
    pub c_constants: *const logos_lcn_NS_description_C_macro_t,
    pub c_constants_count: usize,
    pub c_namespace: *const ::std::ffi::c_char,
    pub declarations: *const logos_lcn_NS_description_Declaration_t,
    pub declarations_count: usize,
    pub implements: *const logos_lcn_NS_description_Document_Implements_LI_t,
    pub implements_count: usize,
    pub model_id: *const ::std::ffi::c_char,
    pub has_module_name: bool,
    pub module_name: *const ::std::ffi::c_char,
    pub namespace_: *const ::std::ffi::c_char,
    pub place: logos_lcn_NS_description_Document_Place_t,
    pub role: logos_lcn_NS_description_Document_Role_t,
    pub root: [u8; 32],
    pub source: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Configuration_t {
    pub document: logos_lcn_NS_description_Document_t,
    pub live: bool,
    pub root: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_description_Description_t {
    pub has_binding: bool,
    pub binding: logos_lcn_NS_description_Binding_t,
    pub c: logos_lcn_NS_description_C_layout_t,
    pub has_configuration: bool,
    pub configuration: logos_lcn_NS_description_Configuration_t,
    pub context: logos_lcn_NS_description_Context_t,
    pub documents: *const logos_lcn_NS_description_Document_t,
    pub documents_count: usize,
    pub format: *const ::std::ffi::c_char,
    pub surface: logos_lcn_NS_description_Surface_t,
    pub system: bool,
    pub version: u64,
}
}
