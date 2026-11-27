// shapes_module_types.rs: the Rust types, codec and schema of the shapes_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::sdk_reexport::sdk::schema::Context = ::sdk_reexport::sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module shapes_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_shapes_module_MODULE_name"), ("init", "logos_shapes_module_MODULE_init"), ("destroy", "logos_shapes_module_MODULE_destroy"), ("call_surface", "logos_shapes_module_MODULE_call_surface"), ("free", "logos_shapes_module_MODULE_free"), ("dispatch", "logos_shapes_module_MODULE_dispatch"), ("call", "logos_shapes_module_CALL_shapes_Pick"), ("call", "logos_shapes_module_CALL_shapes_Ping"), ("call", "logos_shapes_module_CALL_shapes_Reflect")];

#[rustfmt::skip]
pub mod shapes {
use ::sdk_reexport::sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blob(pub sdk__::typed::BoundedBytes<1, 16>);
impl sdk__::typed::Encode for Blob { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, (&self.0).as_bytes()); } }
impl sdk__::typed::FromValid for Blob { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedBytes<1, 16>>::new((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for Blob { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Blob { fn schema() -> &'static sdk__::schema::Node { &S__Blob } }
pub static S__Blob: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 1, max: 16 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counter(pub u32);
impl sdk__::typed::Encode for Counter { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_uint(s__, u64::from(*(&self.0))); } }
impl sdk__::typed::FromValid for Counter { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<u32>::try_from((v__).as_u64()?).ok()?)) } }
impl sdk__::wipe::Wipe for Counter { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Counter { fn schema() -> &'static sdk__::schema::Node { &S__Counter } }
pub static S__Counter: sdk__::schema::Node = sdk__::schema::Node::Uint(4294967295);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digest(pub [u8; 4]);
impl sdk__::typed::Encode for Digest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, &self.0); } }
impl sdk__::typed::FromValid for Digest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<[u8; 4]>::try_from((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for Digest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Digest { fn schema() -> &'static sdk__::schema::Node { &S__Digest } }
pub static S__Digest: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 4, max: 4 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    File(Entry_File),
    Dir(Entry_Dir),
}
impl sdk__::typed::Encode for Entry { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::File(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Dir(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for Entry { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Entry, v__)? { 0 => ::core::option::Option::Some(Self::File(<Entry_File as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Dir(<Entry_Dir as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Entry { fn wipe(&mut self) { match self { Self::File(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Dir(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Entry { fn schema() -> &'static sdk__::schema::Node { &S__Entry } }
pub static S__Entry: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__1, &P__5);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry_File {
    pub path: ::std::string::String,
}
impl sdk__::typed::Encode for Entry_File { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "file"); sdk__::cbor::write_text(s__, "path"); sdk__::cbor::write_text(s__, &self.path);  } }
impl sdk__::typed::FromValid for Entry_File { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { path: ::std::string::String::from((v__.get("path")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for Entry_File { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.path); } }
impl sdk__::typed::Typed for Entry_File { fn schema() -> &'static sdk__::schema::Node { &S__Entry_File } }
static S__Entry_File: sdk__::schema::Node = sdk__::schema::Node::Map(&F__7);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry_Dir {
    pub entries: ::std::vec::Vec<::std::string::String>,
    pub path: ::std::string::String,
}
impl sdk__::typed::Encode for Entry_Dir { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "dir"); sdk__::cbor::write_text(s__, "path"); sdk__::cbor::write_text(s__, &self.path); sdk__::cbor::write_text(s__, "entries"); { let l1__ = &self.entries; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_text(s__, x1__); } }  } }
impl sdk__::typed::FromValid for Entry_Dir { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { entries: { let xs1__ = (v__.get("entries")?).as_array()?; let mut o1__: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(::std::string::String::from((x1__).as_str()?)); } o1__ }, path: ::std::string::String::from((v__.get("path")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for Entry_Dir { fn wipe(&mut self) { { let l1__ = &mut self.entries; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.path); } }
impl sdk__::typed::Typed for Entry_Dir { fn schema() -> &'static sdk__::schema::Node { &S__Entry_Dir } }
static S__Entry_Dir: sdk__::schema::Node = sdk__::schema::Node::Map(&F__10);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Leaf;
impl sdk__::typed::Encode for Leaf { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, "leaf"); } }
impl sdk__::typed::FromValid for Leaf { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let _ = v__; ::core::option::Option::Some(Self) } }
impl sdk__::wipe::Wipe for Leaf { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for Leaf { fn schema() -> &'static sdk__::schema::Node { &S__Leaf } }
pub static S__Leaf: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("leaf"));
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names(pub ::std::vec::Vec<sdk__::typed::BoundedText<1, 8>>);
impl sdk__::typed::Encode for Names { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { { let l1__ = &self.0; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_text(s__, (x1__).as_str()); } } } }
impl sdk__::typed::FromValid for Names { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self({ let xs1__ = (v__).as_array()?; let mut o1__: ::std::vec::Vec<sdk__::typed::BoundedText<1, 8>> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<sdk__::typed::BoundedText<1, 8>>::new((x1__).as_str()?).ok()?); } o1__ })) } }
impl sdk__::wipe::Wipe for Names { fn wipe(&mut self) { { let l1__ = &mut self.0; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); }} }
impl sdk__::typed::Typed for Names { fn schema() -> &'static sdk__::schema::Node { &S__Names } }
pub static S__Names: sdk__::schema::Node = sdk__::schema::Node::List(&N__11);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair(pub ::std::boxed::Box<Tree>, pub u64);
impl sdk__::typed::Encode for Pair { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 2); sdk__::typed::Encode::encode(&**(&self.0), s__); sdk__::cbor::write_uint(s__, *(&self.1));  } }
impl sdk__::typed::FromValid for Pair { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self(::std::boxed::Box::new(<Tree as sdk__::typed::FromValid>::from_valid(t__.get(0)?)?), (t__.get(1)?).as_u64()?)) } }
impl sdk__::wipe::Wipe for Pair { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); sdk__::wipe::Wipe::wipe(&mut self.1); } }
impl sdk__::typed::Typed for Pair { fn schema() -> &'static sdk__::schema::Node { &S__Pair } }
pub static S__Pair: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__12);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickRequest {
    Id(PickRequest_Id),
    Name(PickRequest_Name),
}
impl sdk__::typed::Encode for PickRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Id(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Name(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for PickRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PickRequest, v__)? { 0 => ::core::option::Option::Some(Self::Id(<PickRequest_Id as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Name(<PickRequest_Name as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PickRequest { fn wipe(&mut self) { match self { Self::Id(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Name(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for PickRequest { fn schema() -> &'static sdk__::schema::Node { &S__PickRequest } }
pub static S__PickRequest: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__13, &P__17);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickRequest_Id {
    pub id: u64,
}
impl sdk__::typed::Encode for PickRequest_Id { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "by"); sdk__::cbor::write_text(s__, "id"); sdk__::cbor::write_text(s__, "id"); sdk__::cbor::write_uint(s__, *(&self.id));  } }
impl sdk__::typed::FromValid for PickRequest_Id { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { id: (v__.get("id")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for PickRequest_Id { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.id); } }
impl sdk__::typed::Typed for PickRequest_Id { fn schema() -> &'static sdk__::schema::Node { &S__PickRequest_Id } }
static S__PickRequest_Id: sdk__::schema::Node = sdk__::schema::Node::Map(&F__19);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickRequest_Name {
    pub name: ::std::string::String,
}
impl sdk__::typed::Encode for PickRequest_Name { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "by"); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, &self.name);  } }
impl sdk__::typed::FromValid for PickRequest_Name { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { name: ::std::string::String::from((v__.get("name")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for PickRequest_Name { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.name); } }
impl sdk__::typed::Typed for PickRequest_Name { fn schema() -> &'static sdk__::schema::Node { &S__PickRequest_Name } }
static S__PickRequest_Name: sdk__::schema::Node = sdk__::schema::Node::Map(&F__21);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickResponse {
    False(PickResponse_False),
    True(PickResponse_True),
}
impl sdk__::typed::Encode for PickResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::False(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::True(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for PickResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PickResponse, v__)? { 0 => ::core::option::Option::Some(Self::False(<PickResponse_False as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::True(<PickResponse_True as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PickResponse { fn wipe(&mut self) { match self { Self::False(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::True(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for PickResponse { fn schema() -> &'static sdk__::schema::Node { &S__PickResponse } }
pub static S__PickResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__22, &P__26);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickResponse_False {
}
impl sdk__::typed::Encode for PickResponse_False { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "found"); sdk__::cbor::write_bool(s__, false);  } }
impl sdk__::typed::FromValid for PickResponse_False { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for PickResponse_False { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for PickResponse_False { fn schema() -> &'static sdk__::schema::Node { &S__PickResponse_False } }
static S__PickResponse_False: sdk__::schema::Node = sdk__::schema::Node::Map(&F__28);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickResponse_True {
    pub entry: Entry,
}
impl sdk__::typed::Encode for PickResponse_True { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "entry"); sdk__::typed::Encode::encode(&self.entry, s__); sdk__::cbor::write_text(s__, "found"); sdk__::cbor::write_bool(s__, true);  } }
impl sdk__::typed::FromValid for PickResponse_True { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { entry: <Entry as sdk__::typed::FromValid>::from_valid(v__.get("entry")?)?, }) } }
impl sdk__::wipe::Wipe for PickResponse_True { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.entry); } }
impl sdk__::typed::Typed for PickResponse_True { fn schema() -> &'static sdk__::schema::Node { &S__PickResponse_True } }
static S__PickResponse_True: sdk__::schema::Node = sdk__::schema::Node::Map(&F__30);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PingRequest {
}
impl sdk__::typed::Encode for PingRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for PingRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for PingRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for PingRequest { fn schema() -> &'static sdk__::schema::Node { &S__PingRequest } }
pub static S__PingRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__31);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PingResponse {
}
impl sdk__::typed::Encode for PingResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for PingResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for PingResponse { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for PingResponse { fn schema() -> &'static sdk__::schema::Node { &S__PingResponse } }
pub static S__PingResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__32);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectRequest {
    pub b: i64,
    pub c: ::std::string::String,
    pub d: [u8; 32],
    pub e: ::std::vec::Vec<[u8; 4]>,
    pub f: ::std::vec::Vec<ReflectRequest_F_Item>,
    pub g: ReflectRequest_G,
    pub h: ::core::option::Option<ReflectRequest_H>,
    pub i: sdk__::common::logos::SchemaCommitment,
    pub j: (),
    pub l: [u8; 0],
    pub m: i8,
    pub n: u16,
    pub o: Counter,
    pub p: sdk__::common::logos::ErrorCode,
    pub q: ::core::option::Option<sdk__::common::logos::ErrorDetail>,
    pub r: Names,
    pub s: ::std::vec::Vec<u8>,
    pub t: ::std::vec::Vec<Entry>,
    pub u: Tree,
    pub v: ReflectRequest_V,
    pub y: Blob,
    pub z: Digest,
}
impl sdk__::typed::Encode for ReflectRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 21usize + usize::from(self.h.is_some()) + usize::from(self.q.is_some())); sdk__::cbor::write_text(s__, "a"); sdk__::cbor::write_uint(s__, 7); sdk__::cbor::write_text(s__, "b"); sdk__::cbor::write_int(s__, *(&self.b)); sdk__::cbor::write_text(s__, "c"); sdk__::cbor::write_text(s__, &self.c); sdk__::cbor::write_text(s__, "d"); sdk__::cbor::write_bytes(s__, &self.d); sdk__::cbor::write_text(s__, "e"); { let l1__ = &self.e; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_bytes(s__, x1__); } } sdk__::cbor::write_text(s__, "f"); { let l1__ = &self.f; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "g"); sdk__::typed::Encode::encode(&self.g, s__); if let ::core::option::Option::Some(x1__) = &self.h { sdk__::cbor::write_text(s__, "h"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "i"); sdk__::typed::Encode::encode(&self.i, s__); sdk__::cbor::write_text(s__, "j"); let _ = &self.j; sdk__::cbor::write_array_head(s__, 0); sdk__::cbor::write_text(s__, "l"); sdk__::cbor::write_bytes(s__, &self.l); sdk__::cbor::write_text(s__, "m"); sdk__::cbor::write_int(s__, i64::from(*(&self.m))); sdk__::cbor::write_text(s__, "n"); sdk__::cbor::write_uint(s__, u64::from(*(&self.n))); sdk__::cbor::write_text(s__, "o"); sdk__::typed::Encode::encode(&self.o, s__); sdk__::cbor::write_text(s__, "p"); sdk__::typed::Encode::encode(&self.p, s__); if let ::core::option::Option::Some(x1__) = &self.q { sdk__::cbor::write_text(s__, "q"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "r"); sdk__::typed::Encode::encode(&self.r, s__); sdk__::cbor::write_text(s__, "s"); sdk__::cbor::write_bytes(s__, &self.s); sdk__::cbor::write_text(s__, "t"); { let l1__ = &self.t; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "u"); sdk__::typed::Encode::encode(&self.u, s__); sdk__::cbor::write_text(s__, "v"); sdk__::typed::Encode::encode(&self.v, s__); sdk__::cbor::write_text(s__, "y"); sdk__::typed::Encode::encode(&self.y, s__); sdk__::cbor::write_text(s__, "z"); sdk__::typed::Encode::encode(&self.z, s__);  } }
impl sdk__::typed::FromValid for ReflectRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { b: (v__.get("b")?).as_i64()?, c: ::std::string::String::from((v__.get("c")?).as_str()?), d: <[u8; 32]>::try_from((v__.get("d")?).as_bytes()?).ok()?, e: { let xs1__ = (v__.get("e")?).as_array()?; let mut o1__: ::std::vec::Vec<[u8; 4]> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<[u8; 4]>::try_from((x1__).as_bytes()?).ok()?); } o1__ }, f: { let xs1__ = (v__.get("f")?).as_array()?; let mut o1__: ::std::vec::Vec<ReflectRequest_F_Item> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<ReflectRequest_F_Item as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, g: <ReflectRequest_G as sdk__::typed::FromValid>::from_valid(v__.get("g")?)?, h: match v__.get("h") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ReflectRequest_H as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, i: <sdk__::common::logos::SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("i")?)?, j: { let _ = v__.get("j")?; }, l: <[u8; 0]>::try_from((v__.get("l")?).as_bytes()?).ok()?, m: <i8>::try_from((v__.get("m")?).as_i64()?).ok()?, n: <u16>::try_from((v__.get("n")?).as_u64()?).ok()?, o: <Counter as sdk__::typed::FromValid>::from_valid(v__.get("o")?)?, p: <sdk__::common::logos::ErrorCode as sdk__::typed::FromValid>::from_valid(v__.get("p")?)?, q: match v__.get("q") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::common::logos::ErrorDetail as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, r: <Names as sdk__::typed::FromValid>::from_valid(v__.get("r")?)?, s: (v__.get("s")?).as_bytes()?.to_vec(), t: { let xs1__ = (v__.get("t")?).as_array()?; let mut o1__: ::std::vec::Vec<Entry> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Entry as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, u: <Tree as sdk__::typed::FromValid>::from_valid(v__.get("u")?)?, v: <ReflectRequest_V as sdk__::typed::FromValid>::from_valid(v__.get("v")?)?, y: <Blob as sdk__::typed::FromValid>::from_valid(v__.get("y")?)?, z: <Digest as sdk__::typed::FromValid>::from_valid(v__.get("z")?)?, }) } }
impl sdk__::wipe::Wipe for ReflectRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.b); sdk__::wipe::Wipe::wipe(&mut self.c); sdk__::wipe::Wipe::wipe(&mut self.d); { let l1__ = &mut self.e; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.f; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.g); if let ::core::option::Option::Some(x1__) = &mut self.h { sdk__::wipe::Wipe::wipe(x1__); } self.h = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.i); let _ = &mut self.j; sdk__::wipe::Wipe::wipe(&mut self.l); sdk__::wipe::Wipe::wipe(&mut self.m); sdk__::wipe::Wipe::wipe(&mut self.n); sdk__::wipe::Wipe::wipe(&mut self.o); sdk__::wipe::Wipe::wipe(&mut self.p); if let ::core::option::Option::Some(x1__) = &mut self.q { sdk__::wipe::Wipe::wipe(x1__); } self.q = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.r); sdk__::wipe::Wipe::wipe(&mut self.s); { let l1__ = &mut self.t; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.u); sdk__::wipe::Wipe::wipe(&mut self.v); sdk__::wipe::Wipe::wipe(&mut self.y); sdk__::wipe::Wipe::wipe(&mut self.z); } }
impl sdk__::typed::Typed for ReflectRequest { fn schema() -> &'static sdk__::schema::Node { &S__ReflectRequest } }
pub static S__ReflectRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__42);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectRequest_F_Item(pub u64, pub ::std::string::String);
impl sdk__::typed::Encode for ReflectRequest_F_Item { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 2); sdk__::cbor::write_uint(s__, *(&self.0)); sdk__::cbor::write_text(s__, &self.1);  } }
impl sdk__::typed::FromValid for ReflectRequest_F_Item { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?, ::std::string::String::from((t__.get(1)?).as_str()?))) } }
impl sdk__::wipe::Wipe for ReflectRequest_F_Item { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); sdk__::wipe::Wipe::wipe(&mut self.1); } }
impl sdk__::typed::Typed for ReflectRequest_F_Item { fn schema() -> &'static sdk__::schema::Node { &S__ReflectRequest_F_Item } }
static S__ReflectRequest_F_Item: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__43);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReflectRequest_G {
    Tuple1(ReflectRequest_G_Tuple1),
    Tuple2(ReflectRequest_G_Tuple2),
    ShapesValue(Value),
}
impl sdk__::typed::Encode for ReflectRequest_G { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Tuple1(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Tuple2(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::ShapesValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ReflectRequest_G { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ReflectRequest_G, v__)? { 0 => ::core::option::Option::Some(Self::Tuple1(<ReflectRequest_G_Tuple1 as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Tuple2(<ReflectRequest_G_Tuple2 as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::ShapesValue(<Value as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ReflectRequest_G { fn wipe(&mut self) { match self { Self::Tuple1(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Tuple2(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::ShapesValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ReflectRequest_G { fn schema() -> &'static sdk__::schema::Node { &S__ReflectRequest_G } }
static S__ReflectRequest_G: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__44, &P__53);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectRequest_G_Tuple1(pub u64);
impl sdk__::typed::Encode for ReflectRequest_G_Tuple1 { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 1); sdk__::cbor::write_uint(s__, *(&self.0));  } }
impl sdk__::typed::FromValid for ReflectRequest_G_Tuple1 { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?)) } }
impl sdk__::wipe::Wipe for ReflectRequest_G_Tuple1 { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); } }
impl sdk__::typed::Typed for ReflectRequest_G_Tuple1 { fn schema() -> &'static sdk__::schema::Node { &S__ReflectRequest_G_Tuple1 } }
static S__ReflectRequest_G_Tuple1: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__54);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectRequest_G_Tuple2(pub u64, pub u64);
impl sdk__::typed::Encode for ReflectRequest_G_Tuple2 { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 2); sdk__::cbor::write_uint(s__, *(&self.0)); sdk__::cbor::write_uint(s__, *(&self.1));  } }
impl sdk__::typed::FromValid for ReflectRequest_G_Tuple2 { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?, (t__.get(1)?).as_u64()?)) } }
impl sdk__::wipe::Wipe for ReflectRequest_G_Tuple2 { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); sdk__::wipe::Wipe::wipe(&mut self.1); } }
impl sdk__::typed::Typed for ReflectRequest_G_Tuple2 { fn schema() -> &'static sdk__::schema::Node { &S__ReflectRequest_G_Tuple2 } }
static S__ReflectRequest_G_Tuple2: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__55);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectRequest_H(pub u64, pub ::std::vec::Vec<u8>);
impl sdk__::typed::Encode for ReflectRequest_H { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 2); sdk__::cbor::write_uint(s__, *(&self.0)); sdk__::cbor::write_bytes(s__, &self.1);  } }
impl sdk__::typed::FromValid for ReflectRequest_H { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?, (t__.get(1)?).as_bytes()?.to_vec())) } }
impl sdk__::wipe::Wipe for ReflectRequest_H { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); sdk__::wipe::Wipe::wipe(&mut self.1); } }
impl sdk__::typed::Typed for ReflectRequest_H { fn schema() -> &'static sdk__::schema::Node { &S__ReflectRequest_H } }
static S__ReflectRequest_H: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__56);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectRequest_V {
    pub w: bool,
    pub x: ::core::option::Option<sdk__::typed::BoundedText<1, 8>>,
}
impl sdk__::typed::Encode for ReflectRequest_V { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.x.is_some())); sdk__::cbor::write_text(s__, "w"); sdk__::cbor::write_bool(s__, *(&self.w)); if let ::core::option::Option::Some(x1__) = &self.x { sdk__::cbor::write_text(s__, "x"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for ReflectRequest_V { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { w: (v__.get("w")?).as_bool()?, x: match v__.get("x") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 8>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ReflectRequest_V { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.w); if let ::core::option::Option::Some(x1__) = &mut self.x { sdk__::wipe::Wipe::wipe(x1__); } self.x = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ReflectRequest_V { fn schema() -> &'static sdk__::schema::Node { &S__ReflectRequest_V } }
static S__ReflectRequest_V: sdk__::schema::Node = sdk__::schema::Node::Map(&F__58);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectResponse {
    pub b: i64,
    pub c: ::std::string::String,
    pub d: [u8; 32],
    pub e: ::std::vec::Vec<[u8; 4]>,
    pub f: ::std::vec::Vec<ReflectResponse_F_Item>,
    pub g: ReflectResponse_G,
    pub h: ::core::option::Option<ReflectResponse_H>,
    pub i: sdk__::common::logos::SchemaCommitment,
    pub j: (),
    pub l: [u8; 0],
    pub m: i8,
    pub n: u16,
    pub o: Counter,
    pub p: sdk__::common::logos::ErrorCode,
    pub q: ::core::option::Option<sdk__::common::logos::ErrorDetail>,
    pub r: Names,
    pub s: ::std::vec::Vec<u8>,
    pub t: ::std::vec::Vec<Entry>,
    pub u: Tree,
    pub v: ReflectResponse_V,
    pub y: Blob,
    pub z: Digest,
}
impl sdk__::typed::Encode for ReflectResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 21usize + usize::from(self.h.is_some()) + usize::from(self.q.is_some())); sdk__::cbor::write_text(s__, "a"); sdk__::cbor::write_uint(s__, 7); sdk__::cbor::write_text(s__, "b"); sdk__::cbor::write_int(s__, *(&self.b)); sdk__::cbor::write_text(s__, "c"); sdk__::cbor::write_text(s__, &self.c); sdk__::cbor::write_text(s__, "d"); sdk__::cbor::write_bytes(s__, &self.d); sdk__::cbor::write_text(s__, "e"); { let l1__ = &self.e; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_bytes(s__, x1__); } } sdk__::cbor::write_text(s__, "f"); { let l1__ = &self.f; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "g"); sdk__::typed::Encode::encode(&self.g, s__); if let ::core::option::Option::Some(x1__) = &self.h { sdk__::cbor::write_text(s__, "h"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "i"); sdk__::typed::Encode::encode(&self.i, s__); sdk__::cbor::write_text(s__, "j"); let _ = &self.j; sdk__::cbor::write_array_head(s__, 0); sdk__::cbor::write_text(s__, "l"); sdk__::cbor::write_bytes(s__, &self.l); sdk__::cbor::write_text(s__, "m"); sdk__::cbor::write_int(s__, i64::from(*(&self.m))); sdk__::cbor::write_text(s__, "n"); sdk__::cbor::write_uint(s__, u64::from(*(&self.n))); sdk__::cbor::write_text(s__, "o"); sdk__::typed::Encode::encode(&self.o, s__); sdk__::cbor::write_text(s__, "p"); sdk__::typed::Encode::encode(&self.p, s__); if let ::core::option::Option::Some(x1__) = &self.q { sdk__::cbor::write_text(s__, "q"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "r"); sdk__::typed::Encode::encode(&self.r, s__); sdk__::cbor::write_text(s__, "s"); sdk__::cbor::write_bytes(s__, &self.s); sdk__::cbor::write_text(s__, "t"); { let l1__ = &self.t; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "u"); sdk__::typed::Encode::encode(&self.u, s__); sdk__::cbor::write_text(s__, "v"); sdk__::typed::Encode::encode(&self.v, s__); sdk__::cbor::write_text(s__, "y"); sdk__::typed::Encode::encode(&self.y, s__); sdk__::cbor::write_text(s__, "z"); sdk__::typed::Encode::encode(&self.z, s__);  } }
impl sdk__::typed::FromValid for ReflectResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { b: (v__.get("b")?).as_i64()?, c: ::std::string::String::from((v__.get("c")?).as_str()?), d: <[u8; 32]>::try_from((v__.get("d")?).as_bytes()?).ok()?, e: { let xs1__ = (v__.get("e")?).as_array()?; let mut o1__: ::std::vec::Vec<[u8; 4]> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<[u8; 4]>::try_from((x1__).as_bytes()?).ok()?); } o1__ }, f: { let xs1__ = (v__.get("f")?).as_array()?; let mut o1__: ::std::vec::Vec<ReflectResponse_F_Item> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<ReflectResponse_F_Item as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, g: <ReflectResponse_G as sdk__::typed::FromValid>::from_valid(v__.get("g")?)?, h: match v__.get("h") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ReflectResponse_H as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, i: <sdk__::common::logos::SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("i")?)?, j: { let _ = v__.get("j")?; }, l: <[u8; 0]>::try_from((v__.get("l")?).as_bytes()?).ok()?, m: <i8>::try_from((v__.get("m")?).as_i64()?).ok()?, n: <u16>::try_from((v__.get("n")?).as_u64()?).ok()?, o: <Counter as sdk__::typed::FromValid>::from_valid(v__.get("o")?)?, p: <sdk__::common::logos::ErrorCode as sdk__::typed::FromValid>::from_valid(v__.get("p")?)?, q: match v__.get("q") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::common::logos::ErrorDetail as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, r: <Names as sdk__::typed::FromValid>::from_valid(v__.get("r")?)?, s: (v__.get("s")?).as_bytes()?.to_vec(), t: { let xs1__ = (v__.get("t")?).as_array()?; let mut o1__: ::std::vec::Vec<Entry> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Entry as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, u: <Tree as sdk__::typed::FromValid>::from_valid(v__.get("u")?)?, v: <ReflectResponse_V as sdk__::typed::FromValid>::from_valid(v__.get("v")?)?, y: <Blob as sdk__::typed::FromValid>::from_valid(v__.get("y")?)?, z: <Digest as sdk__::typed::FromValid>::from_valid(v__.get("z")?)?, }) } }
impl sdk__::wipe::Wipe for ReflectResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.b); sdk__::wipe::Wipe::wipe(&mut self.c); sdk__::wipe::Wipe::wipe(&mut self.d); { let l1__ = &mut self.e; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.f; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.g); if let ::core::option::Option::Some(x1__) = &mut self.h { sdk__::wipe::Wipe::wipe(x1__); } self.h = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.i); let _ = &mut self.j; sdk__::wipe::Wipe::wipe(&mut self.l); sdk__::wipe::Wipe::wipe(&mut self.m); sdk__::wipe::Wipe::wipe(&mut self.n); sdk__::wipe::Wipe::wipe(&mut self.o); sdk__::wipe::Wipe::wipe(&mut self.p); if let ::core::option::Option::Some(x1__) = &mut self.q { sdk__::wipe::Wipe::wipe(x1__); } self.q = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.r); sdk__::wipe::Wipe::wipe(&mut self.s); { let l1__ = &mut self.t; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.u); sdk__::wipe::Wipe::wipe(&mut self.v); sdk__::wipe::Wipe::wipe(&mut self.y); sdk__::wipe::Wipe::wipe(&mut self.z); } }
impl sdk__::typed::Typed for ReflectResponse { fn schema() -> &'static sdk__::schema::Node { &S__ReflectResponse } }
pub static S__ReflectResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__68);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectResponse_F_Item(pub u64, pub ::std::string::String);
impl sdk__::typed::Encode for ReflectResponse_F_Item { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 2); sdk__::cbor::write_uint(s__, *(&self.0)); sdk__::cbor::write_text(s__, &self.1);  } }
impl sdk__::typed::FromValid for ReflectResponse_F_Item { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?, ::std::string::String::from((t__.get(1)?).as_str()?))) } }
impl sdk__::wipe::Wipe for ReflectResponse_F_Item { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); sdk__::wipe::Wipe::wipe(&mut self.1); } }
impl sdk__::typed::Typed for ReflectResponse_F_Item { fn schema() -> &'static sdk__::schema::Node { &S__ReflectResponse_F_Item } }
static S__ReflectResponse_F_Item: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__69);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReflectResponse_G {
    Tuple1(ReflectResponse_G_Tuple1),
    Tuple2(ReflectResponse_G_Tuple2),
    ShapesValue(Value),
}
impl sdk__::typed::Encode for ReflectResponse_G { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Tuple1(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Tuple2(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::ShapesValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ReflectResponse_G { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ReflectResponse_G, v__)? { 0 => ::core::option::Option::Some(Self::Tuple1(<ReflectResponse_G_Tuple1 as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Tuple2(<ReflectResponse_G_Tuple2 as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::ShapesValue(<Value as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ReflectResponse_G { fn wipe(&mut self) { match self { Self::Tuple1(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Tuple2(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::ShapesValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ReflectResponse_G { fn schema() -> &'static sdk__::schema::Node { &S__ReflectResponse_G } }
static S__ReflectResponse_G: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__70, &P__79);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectResponse_G_Tuple1(pub u64);
impl sdk__::typed::Encode for ReflectResponse_G_Tuple1 { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 1); sdk__::cbor::write_uint(s__, *(&self.0));  } }
impl sdk__::typed::FromValid for ReflectResponse_G_Tuple1 { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?)) } }
impl sdk__::wipe::Wipe for ReflectResponse_G_Tuple1 { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); } }
impl sdk__::typed::Typed for ReflectResponse_G_Tuple1 { fn schema() -> &'static sdk__::schema::Node { &S__ReflectResponse_G_Tuple1 } }
static S__ReflectResponse_G_Tuple1: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__80);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectResponse_G_Tuple2(pub u64, pub u64);
impl sdk__::typed::Encode for ReflectResponse_G_Tuple2 { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 2); sdk__::cbor::write_uint(s__, *(&self.0)); sdk__::cbor::write_uint(s__, *(&self.1));  } }
impl sdk__::typed::FromValid for ReflectResponse_G_Tuple2 { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?, (t__.get(1)?).as_u64()?)) } }
impl sdk__::wipe::Wipe for ReflectResponse_G_Tuple2 { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); sdk__::wipe::Wipe::wipe(&mut self.1); } }
impl sdk__::typed::Typed for ReflectResponse_G_Tuple2 { fn schema() -> &'static sdk__::schema::Node { &S__ReflectResponse_G_Tuple2 } }
static S__ReflectResponse_G_Tuple2: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__81);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectResponse_H(pub u64, pub ::std::vec::Vec<u8>);
impl sdk__::typed::Encode for ReflectResponse_H { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 2); sdk__::cbor::write_uint(s__, *(&self.0)); sdk__::cbor::write_bytes(s__, &self.1);  } }
impl sdk__::typed::FromValid for ReflectResponse_H { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?, (t__.get(1)?).as_bytes()?.to_vec())) } }
impl sdk__::wipe::Wipe for ReflectResponse_H { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); sdk__::wipe::Wipe::wipe(&mut self.1); } }
impl sdk__::typed::Typed for ReflectResponse_H { fn schema() -> &'static sdk__::schema::Node { &S__ReflectResponse_H } }
static S__ReflectResponse_H: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__82);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectResponse_V {
    pub w: bool,
    pub x: ::core::option::Option<sdk__::typed::BoundedText<1, 8>>,
}
impl sdk__::typed::Encode for ReflectResponse_V { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.x.is_some())); sdk__::cbor::write_text(s__, "w"); sdk__::cbor::write_bool(s__, *(&self.w)); if let ::core::option::Option::Some(x1__) = &self.x { sdk__::cbor::write_text(s__, "x"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for ReflectResponse_V { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { w: (v__.get("w")?).as_bool()?, x: match v__.get("x") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 8>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ReflectResponse_V { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.w); if let ::core::option::Option::Some(x1__) = &mut self.x { sdk__::wipe::Wipe::wipe(x1__); } self.x = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ReflectResponse_V { fn schema() -> &'static sdk__::schema::Node { &S__ReflectResponse_V } }
static S__ReflectResponse_V: sdk__::schema::Node = sdk__::schema::Node::Map(&F__84);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tree {
    pub kids: ::std::vec::Vec<Tree>,
    pub left: ::core::option::Option<::std::boxed::Box<Tree>>,
    pub tag: Leaf,
    pub twin: ::core::option::Option<::std::boxed::Box<Pair>>,
}
impl sdk__::typed::Encode for Tree { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.left.is_some()) + usize::from(self.twin.is_some())); sdk__::cbor::write_text(s__, "tag"); sdk__::typed::Encode::encode(&self.tag, s__); sdk__::cbor::write_text(s__, "kids"); { let l1__ = &self.kids; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } if let ::core::option::Option::Some(x1__) = &self.left { sdk__::cbor::write_text(s__, "left"); sdk__::typed::Encode::encode(&**(x1__), s__); } if let ::core::option::Option::Some(x1__) = &self.twin { sdk__::cbor::write_text(s__, "twin"); sdk__::typed::Encode::encode(&**(x1__), s__); }  } }
impl sdk__::typed::FromValid for Tree { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { kids: { let xs1__ = (v__.get("kids")?).as_array()?; let mut o1__: ::std::vec::Vec<Tree> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Tree as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, left: match v__.get("left") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::boxed::Box::new(<Tree as sdk__::typed::FromValid>::from_valid(x1__)?)), ::core::option::Option::None => ::core::option::Option::None }, tag: <Leaf as sdk__::typed::FromValid>::from_valid(v__.get("tag")?)?, twin: match v__.get("twin") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(::std::boxed::Box::new(<Pair as sdk__::typed::FromValid>::from_valid(x1__)?)), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Tree { fn wipe(&mut self) { { let l1__ = &mut self.kids; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } if let ::core::option::Option::Some(x1__) = &mut self.left { sdk__::wipe::Wipe::wipe(x1__); } self.left = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.tag); if let ::core::option::Option::Some(x1__) = &mut self.twin { sdk__::wipe::Wipe::wipe(x1__); } self.twin = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Tree { fn schema() -> &'static sdk__::schema::Node { &S__Tree } }
pub static S__Tree: sdk__::schema::Node = sdk__::schema::Node::Map(&F__86);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Bool(bool),
    Tstr(::std::string::String),
    Uint64(u64),
}
impl sdk__::typed::Encode for Value { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Bool(x1__) => { sdk__::cbor::write_bool(s__, *(x1__)); } Self::Tstr(x1__) => { sdk__::cbor::write_text(s__, x1__); } Self::Uint64(x1__) => { sdk__::cbor::write_uint(s__, *(x1__)); } } } }
impl sdk__::typed::FromValid for Value { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Value, v__)? { 0 => ::core::option::Option::Some(Self::Bool((v__).as_bool()?)), 1 => ::core::option::Option::Some(Self::Tstr(::std::string::String::from((v__).as_str()?))), 2 => ::core::option::Option::Some(Self::Uint64((v__).as_u64()?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Value { fn wipe(&mut self) { match self { Self::Bool(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Tstr(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Uint64(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Value { fn schema() -> &'static sdk__::schema::Node { &S__Value } }
pub static S__Value: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__87, &P__92);
static I__1: [&sdk__::schema::Node; 2] = [&S__Entry_File, &S__Entry_Dir];
static P__2: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__3: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__4: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__2) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__3) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__5: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "entries", &B__4);
static N__6: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("file"));
static F__7: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__6 }, sdk__::schema::Field { name: "path", optional: false, node: &sdk__::schema::TSTR }];
static N__8: sdk__::schema::Node = sdk__::schema::Node::List(&sdk__::schema::TSTR);
static N__9: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("dir"));
static F__10: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "entries", optional: false, node: &N__8 }, sdk__::schema::Field { name: "kind", optional: false, node: &N__9 }, sdk__::schema::Field { name: "path", optional: false, node: &sdk__::schema::TSTR }];
static N__11: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 8 });
static I__12: [&sdk__::schema::Node; 2] = [&S__Tree, &sdk__::schema::UINT64];
static I__13: [&sdk__::schema::Node; 2] = [&S__PickRequest_Id, &S__PickRequest_Name];
static P__14: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__16: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("id")), next: ::core::option::Option::Some(&P__14) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("name")), next: ::core::option::Option::Some(&P__15) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__17: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "by", &B__16);
static N__18: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("id"));
static F__19: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "by", optional: false, node: &N__18 }, sdk__::schema::Field { name: "id", optional: false, node: &sdk__::schema::UINT64 }];
static N__20: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("name"));
static F__21: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "by", optional: false, node: &N__20 }, sdk__::schema::Field { name: "name", optional: false, node: &sdk__::schema::TSTR }];
static I__22: [&sdk__::schema::Node; 2] = [&S__PickResponse_False, &S__PickResponse_True];
static P__23: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__24: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__25: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__23) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__24) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__26: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "entry", &B__25);
static N__27: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Bool(false));
static F__28: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "found", optional: false, node: &N__27 }];
static N__29: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Bool(true));
static F__30: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "entry", optional: false, node: &S__Entry }, sdk__::schema::Field { name: "found", optional: false, node: &N__29 }];
static F__31: [sdk__::schema::Field; 0] = [];
static F__32: [sdk__::schema::Field; 0] = [];
static N__33: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(7));
static N__34: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__35: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 4, max: 4 });
static N__36: sdk__::schema::Node = sdk__::schema::Node::List(&N__35);
static N__37: sdk__::schema::Node = sdk__::schema::Node::List(&S__ReflectRequest_F_Item);
static I__38: [&sdk__::schema::Node; 0] = [];
static N__39: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__38);
static N__40: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 0, max: 0 });
static N__41: sdk__::schema::Node = sdk__::schema::Node::List(&S__Entry);
static F__42: [sdk__::schema::Field; 23] = [sdk__::schema::Field { name: "a", optional: false, node: &N__33 }, sdk__::schema::Field { name: "b", optional: false, node: &sdk__::schema::INT64 }, sdk__::schema::Field { name: "c", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "d", optional: false, node: &N__34 }, sdk__::schema::Field { name: "e", optional: false, node: &N__36 }, sdk__::schema::Field { name: "f", optional: false, node: &N__37 }, sdk__::schema::Field { name: "g", optional: false, node: &S__ReflectRequest_G }, sdk__::schema::Field { name: "h", optional: true, node: &S__ReflectRequest_H }, sdk__::schema::Field { name: "i", optional: false, node: &sdk__::common::logos::S__SchemaCommitment }, sdk__::schema::Field { name: "j", optional: false, node: &N__39 }, sdk__::schema::Field { name: "l", optional: false, node: &N__40 }, sdk__::schema::Field { name: "m", optional: false, node: &sdk__::schema::INT8 }, sdk__::schema::Field { name: "n", optional: false, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "o", optional: false, node: &S__Counter }, sdk__::schema::Field { name: "p", optional: false, node: &sdk__::common::logos::S__ErrorCode }, sdk__::schema::Field { name: "q", optional: true, node: &sdk__::common::logos::S__ErrorDetail }, sdk__::schema::Field { name: "r", optional: false, node: &S__Names }, sdk__::schema::Field { name: "s", optional: false, node: &sdk__::schema::BSTR }, sdk__::schema::Field { name: "t", optional: false, node: &N__41 }, sdk__::schema::Field { name: "u", optional: false, node: &S__Tree }, sdk__::schema::Field { name: "v", optional: false, node: &S__ReflectRequest_V }, sdk__::schema::Field { name: "y", optional: false, node: &S__Blob }, sdk__::schema::Field { name: "z", optional: false, node: &S__Digest }];
static I__43: [&sdk__::schema::Node; 2] = [&sdk__::schema::UINT64, &sdk__::schema::TSTR];
static I__44: [&sdk__::schema::Node; 3] = [&S__ReflectRequest_G_Tuple1, &S__ReflectRequest_G_Tuple2, &S__Value];
static P__45: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__46: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__47: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__48: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__49: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Length(1), next: ::core::option::Option::Some(&P__47) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Length(2), next: ::core::option::Option::Some(&P__48) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__50: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::TupleLength, "", &B__49);
static P__51: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__52: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(0), next: ::core::option::Option::Some(&P__45) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(1), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(2), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(3), next: ::core::option::Option::Some(&P__46) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(4), next: ::core::option::Option::Some(&P__50) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(5), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(6), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(7), next: ::core::option::Option::Some(&P__51) }];
static P__53: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::MajorType, "", &B__52);
static I__54: [&sdk__::schema::Node; 1] = [&sdk__::schema::UINT64];
static I__55: [&sdk__::schema::Node; 2] = [&sdk__::schema::UINT64, &sdk__::schema::UINT64];
static I__56: [&sdk__::schema::Node; 2] = [&sdk__::schema::UINT64, &sdk__::schema::BSTR];
static N__57: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 8 });
static F__58: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "w", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "x", optional: true, node: &N__57 }];
static N__59: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(7));
static N__60: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__61: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 4, max: 4 });
static N__62: sdk__::schema::Node = sdk__::schema::Node::List(&N__61);
static N__63: sdk__::schema::Node = sdk__::schema::Node::List(&S__ReflectResponse_F_Item);
static I__64: [&sdk__::schema::Node; 0] = [];
static N__65: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__64);
static N__66: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 0, max: 0 });
static N__67: sdk__::schema::Node = sdk__::schema::Node::List(&S__Entry);
static F__68: [sdk__::schema::Field; 23] = [sdk__::schema::Field { name: "a", optional: false, node: &N__59 }, sdk__::schema::Field { name: "b", optional: false, node: &sdk__::schema::INT64 }, sdk__::schema::Field { name: "c", optional: false, node: &sdk__::schema::TSTR }, sdk__::schema::Field { name: "d", optional: false, node: &N__60 }, sdk__::schema::Field { name: "e", optional: false, node: &N__62 }, sdk__::schema::Field { name: "f", optional: false, node: &N__63 }, sdk__::schema::Field { name: "g", optional: false, node: &S__ReflectResponse_G }, sdk__::schema::Field { name: "h", optional: true, node: &S__ReflectResponse_H }, sdk__::schema::Field { name: "i", optional: false, node: &sdk__::common::logos::S__SchemaCommitment }, sdk__::schema::Field { name: "j", optional: false, node: &N__65 }, sdk__::schema::Field { name: "l", optional: false, node: &N__66 }, sdk__::schema::Field { name: "m", optional: false, node: &sdk__::schema::INT8 }, sdk__::schema::Field { name: "n", optional: false, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "o", optional: false, node: &S__Counter }, sdk__::schema::Field { name: "p", optional: false, node: &sdk__::common::logos::S__ErrorCode }, sdk__::schema::Field { name: "q", optional: true, node: &sdk__::common::logos::S__ErrorDetail }, sdk__::schema::Field { name: "r", optional: false, node: &S__Names }, sdk__::schema::Field { name: "s", optional: false, node: &sdk__::schema::BSTR }, sdk__::schema::Field { name: "t", optional: false, node: &N__67 }, sdk__::schema::Field { name: "u", optional: false, node: &S__Tree }, sdk__::schema::Field { name: "v", optional: false, node: &S__ReflectResponse_V }, sdk__::schema::Field { name: "y", optional: false, node: &S__Blob }, sdk__::schema::Field { name: "z", optional: false, node: &S__Digest }];
static I__69: [&sdk__::schema::Node; 2] = [&sdk__::schema::UINT64, &sdk__::schema::TSTR];
static I__70: [&sdk__::schema::Node; 3] = [&S__ReflectResponse_G_Tuple1, &S__ReflectResponse_G_Tuple2, &S__Value];
static P__71: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__72: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__73: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__74: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__75: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Length(1), next: ::core::option::Option::Some(&P__73) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Length(2), next: ::core::option::Option::Some(&P__74) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__76: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::TupleLength, "", &B__75);
static P__77: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__78: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(0), next: ::core::option::Option::Some(&P__71) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(1), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(2), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(3), next: ::core::option::Option::Some(&P__72) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(4), next: ::core::option::Option::Some(&P__76) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(5), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(6), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(7), next: ::core::option::Option::Some(&P__77) }];
static P__79: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::MajorType, "", &B__78);
static I__80: [&sdk__::schema::Node; 1] = [&sdk__::schema::UINT64];
static I__81: [&sdk__::schema::Node; 2] = [&sdk__::schema::UINT64, &sdk__::schema::UINT64];
static I__82: [&sdk__::schema::Node; 2] = [&sdk__::schema::UINT64, &sdk__::schema::BSTR];
static N__83: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 8 });
static F__84: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "w", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "x", optional: true, node: &N__83 }];
static N__85: sdk__::schema::Node = sdk__::schema::Node::List(&S__Tree);
static F__86: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "kids", optional: false, node: &N__85 }, sdk__::schema::Field { name: "left", optional: true, node: &S__Tree }, sdk__::schema::Field { name: "tag", optional: false, node: &S__Leaf }, sdk__::schema::Field { name: "twin", optional: true, node: &S__Pair }];
static I__87: [&sdk__::schema::Node; 3] = [&sdk__::schema::BOOL, &sdk__::schema::TSTR, &sdk__::schema::UINT64];
static P__88: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__89: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__90: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__91: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(0), next: ::core::option::Option::Some(&P__88) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(1), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(2), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(3), next: ::core::option::Option::Some(&P__89) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(4), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(5), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(6), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(7), next: ::core::option::Option::Some(&P__90) }];
static P__92: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::MajorType, "", &B__91);
}
/// The C mirror of shapes_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::sdk_reexport::sdk as sdk__;
pub type logos_bstr_size_1_16_t = *const u8;
pub type logos_tstr_size_1_8_t = *const ::std::ffi::c_char;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Blob_t {
    pub data: logos_bstr_size_1_16_t,
    pub len: usize,
}
pub type logos_shapes_Counter_t = u32;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Digest_t {
    pub data: [u8; 4],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Entry_AR_Dir_t {
    pub entries: *const *const ::std::ffi::c_char,
    pub entries_count: usize,
    pub kind: *const ::std::ffi::c_char,
    pub path: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Entry_AR_File_t {
    pub kind: *const ::std::ffi::c_char,
    pub path: *const ::std::ffi::c_char,
}
pub type logos_shapes_Leaf_t = *const ::std::ffi::c_char;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Names_t {
    pub items: *const logos_tstr_size_1_8_t,
    pub count: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Pair_t {
    pub item_0: *const logos_shapes_Tree_t,
    pub item_1: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Pick_request_AR_Id_t {
    pub by: *const ::std::ffi::c_char,
    pub id: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Pick_request_AR_Name_t {
    pub by: *const ::std::ffi::c_char,
    pub name: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Pick_response_AR_False_t {
    pub found: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_request_E_LI_t {
    pub data: [u8; 4],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_request_F_LI_t {
    pub item_0: u64,
    pub item_1: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_request_G_AR_Tuple1_t {
    pub item_0: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_request_G_AR_Tuple2_t {
    pub item_0: u64,
    pub item_1: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_request_H_TU1_t {
    pub data: *const u8,
    pub len: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_request_V_t {
    pub w: bool,
    pub has_x: bool,
    pub x: logos_tstr_size_1_8_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_response_E_LI_t {
    pub data: [u8; 4],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_response_F_LI_t {
    pub item_0: u64,
    pub item_1: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_response_G_AR_Tuple1_t {
    pub item_0: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_response_G_AR_Tuple2_t {
    pub item_0: u64,
    pub item_1: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_response_H_TU1_t {
    pub data: *const u8,
    pub len: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_response_V_t {
    pub w: bool,
    pub has_x: bool,
    pub x: logos_tstr_size_1_8_t,
}
pub type logos_shapes_Value_KIND_t = u32;
pub const LOGOS_ARM_shapes_Value_CASE_Bool: logos_shapes_Value_KIND_t = 0;
pub const LOGOS_ARM_shapes_Value_CASE_Tstr: logos_shapes_Value_KIND_t = 1;
pub const LOGOS_ARM_shapes_Value_CASE_Uint64: logos_shapes_Value_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_shapes_Value_t_value {
    pub arm_Bool: bool,
    pub arm_Tstr: *const ::std::ffi::c_char,
    pub arm_Uint64: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Value_t {
    pub kind: logos_shapes_Value_KIND_t,
    pub value: logos_shapes_Value_t_value,
}
pub type logos_shapes_Entry_KIND_t = u32;
pub const LOGOS_ARM_shapes_Entry_CASE_Dir: logos_shapes_Entry_KIND_t = 0;
pub const LOGOS_ARM_shapes_Entry_CASE_File: logos_shapes_Entry_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_shapes_Entry_t_value {
    pub arm_Dir: logos_shapes_Entry_AR_Dir_t,
    pub arm_File: logos_shapes_Entry_AR_File_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Entry_t {
    pub kind: logos_shapes_Entry_KIND_t,
    pub value: logos_shapes_Entry_t_value,
}
pub type logos_shapes_Pick_request_KIND_t = u32;
pub const LOGOS_ARM_shapes_Pick_request_CASE_Id: logos_shapes_Pick_request_KIND_t = 0;
pub const LOGOS_ARM_shapes_Pick_request_CASE_Name: logos_shapes_Pick_request_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_shapes_Pick_request_t_value {
    pub arm_Id: logos_shapes_Pick_request_AR_Id_t,
    pub arm_Name: logos_shapes_Pick_request_AR_Name_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Pick_request_t {
    pub kind: logos_shapes_Pick_request_KIND_t,
    pub value: logos_shapes_Pick_request_t_value,
}
pub type logos_shapes_Reflect_request_G_KIND_t = u32;
pub const LOGOS_ARM_shapes_Reflect_request_G_CASE_Tuple1: logos_shapes_Reflect_request_G_KIND_t = 0;
pub const LOGOS_ARM_shapes_Reflect_request_G_CASE_Tuple2: logos_shapes_Reflect_request_G_KIND_t = 1;
pub const LOGOS_ARM_shapes_Reflect_request_G_CASE_shapes_Value: logos_shapes_Reflect_request_G_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_shapes_Reflect_request_G_t_value {
    pub arm_Tuple1: logos_shapes_Reflect_request_G_AR_Tuple1_t,
    pub arm_Tuple2: logos_shapes_Reflect_request_G_AR_Tuple2_t,
    pub arm_shapes_Value: logos_shapes_Value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_request_G_t {
    pub kind: logos_shapes_Reflect_request_G_KIND_t,
    pub value: logos_shapes_Reflect_request_G_t_value,
}
pub type logos_shapes_Reflect_response_G_KIND_t = u32;
pub const LOGOS_ARM_shapes_Reflect_response_G_CASE_Tuple1: logos_shapes_Reflect_response_G_KIND_t = 0;
pub const LOGOS_ARM_shapes_Reflect_response_G_CASE_Tuple2: logos_shapes_Reflect_response_G_KIND_t = 1;
pub const LOGOS_ARM_shapes_Reflect_response_G_CASE_shapes_Value: logos_shapes_Reflect_response_G_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_shapes_Reflect_response_G_t_value {
    pub arm_Tuple1: logos_shapes_Reflect_response_G_AR_Tuple1_t,
    pub arm_Tuple2: logos_shapes_Reflect_response_G_AR_Tuple2_t,
    pub arm_shapes_Value: logos_shapes_Value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Reflect_response_G_t {
    pub kind: logos_shapes_Reflect_response_G_KIND_t,
    pub value: logos_shapes_Reflect_response_G_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Tree_t {
    pub kids: *const logos_shapes_Tree_t,
    pub kids_count: usize,
    pub has_left: bool,
    pub left: *const logos_shapes_Tree_t,
    pub tag: logos_shapes_Leaf_t,
    pub has_twin: bool,
    pub twin: *const logos_shapes_Pair_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Pick_response_AR_True_t {
    pub entry: logos_shapes_Entry_t,
    pub found: bool,
}
pub type logos_shapes_Pick_response_KIND_t = u32;
pub const LOGOS_ARM_shapes_Pick_response_CASE_False: logos_shapes_Pick_response_KIND_t = 0;
pub const LOGOS_ARM_shapes_Pick_response_CASE_True: logos_shapes_Pick_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_shapes_Pick_response_t_value {
    pub arm_False: logos_shapes_Pick_response_AR_False_t,
    pub arm_True: logos_shapes_Pick_response_AR_True_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_shapes_Pick_response_t {
    pub kind: logos_shapes_Pick_response_KIND_t,
    pub value: logos_shapes_Pick_response_t_value,
}
pub type logos_shapes_Pick_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_shapes_Pick_request_t, *mut logos_shapes_Pick_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_shapes_Ping_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t) -> sdk__::abi::c::logos_result_t;
pub type logos_shapes_Reflect_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u64, i64, *const ::std::ffi::c_char, *const [u8; 32], *const logos_shapes_Reflect_request_E_LI_t, usize, *const logos_shapes_Reflect_request_F_LI_t, usize, *const logos_shapes_Reflect_request_G_t, bool, u64, *const logos_shapes_Reflect_request_H_TU1_t, *const sdk__::abi::c::logos_schema_commitment_t, *const sdk__::abi::c::logos_tuple_size_0_t, *const sdk__::abi::c::logos_bstr_size_0_t, i8, u16, logos_shapes_Counter_t, sdk__::abi::c::logos_error_code_t, bool, *const sdk__::abi::c::logos_error_detail_t, *const logos_shapes_Names_t, *const u8, usize, *const logos_shapes_Entry_t, usize, *const logos_shapes_Tree_t, *const logos_shapes_Reflect_request_V_t, *const logos_shapes_Blob_t, *const logos_shapes_Digest_t, *mut u64, *mut i64, *mut *const ::std::ffi::c_char, *mut [u8; 32], *mut *mut logos_shapes_Reflect_response_E_LI_t, *mut usize, *mut *mut logos_shapes_Reflect_response_F_LI_t, *mut usize, *mut logos_shapes_Reflect_response_G_t, *mut bool, *mut u64, *mut logos_shapes_Reflect_response_H_TU1_t, *mut sdk__::abi::c::logos_schema_commitment_t, *mut sdk__::abi::c::logos_tuple_size_0_t, *mut sdk__::abi::c::logos_bstr_size_0_t, *mut i8, *mut u16, *mut logos_shapes_Counter_t, *mut sdk__::abi::c::logos_error_code_t, *mut bool, *mut sdk__::abi::c::logos_error_detail_t, *mut logos_shapes_Names_t, *mut *const u8, *mut usize, *mut *mut logos_shapes_Entry_t, *mut usize, *mut logos_shapes_Tree_t, *mut logos_shapes_Reflect_response_V_t, *mut logos_shapes_Blob_t, *mut logos_shapes_Digest_t) -> sdk__::abi::c::logos_result_t;
}
