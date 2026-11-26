// demo_types.rs: the Rust types, codec and schema of the demo description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

#[rustfmt::skip]
pub mod demo {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counter(pub u32);
impl sdk__::typed::Encode for Counter { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_uint(s__, u64::from(*(&self.0))); } }
impl sdk__::typed::FromValid for Counter { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<u32>::try_from((v__).as_u64()?).ok()?)) } }
impl sdk__::wipe::Wipe for Counter { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Counter { fn schema() -> &'static sdk__::schema::Node { &S__Counter } }
pub static S__Counter: sdk__::schema::Node = sdk__::schema::Node::Uint(4294967295);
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct K {
    pub d: [u8; 32],
    pub e: ::std::vec::Vec<[u8; 4]>,
    pub f: ::std::vec::Vec<K_F_Item>,
    pub g: K_G,
    pub h: ::core::option::Option<K_H>,
    pub i: sdk__::common::logos::SchemaCommitment,
    pub j: (),
    pub l: [u8; 0],
    pub m: i8,
    pub n: u16,
    pub o: Counter,
    pub p: sdk__::common::logos::ErrorCode,
    pub q: sdk__::common::logos::ErrorDetail,
    pub r#type: Names,
}
impl sdk__::typed::Encode for K { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 16usize + usize::from(self.h.is_some())); sdk__::cbor::write_text(s__, "a"); sdk__::cbor::write_uint(s__, 7); sdk__::cbor::write_text(s__, "b"); sdk__::cbor::write_int(s__, -9223372036854775808); sdk__::cbor::write_text(s__, "c"); sdk__::cbor::write_text(s__, "é1"); sdk__::cbor::write_text(s__, "d"); sdk__::cbor::write_bytes(s__, &self.d); sdk__::cbor::write_text(s__, "e"); { let l1__ = &self.e; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_bytes(s__, x1__); } } sdk__::cbor::write_text(s__, "f"); { let l1__ = &self.f; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "g"); sdk__::typed::Encode::encode(&self.g, s__); if let ::core::option::Option::Some(x1__) = &self.h { sdk__::cbor::write_text(s__, "h"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "i"); sdk__::typed::Encode::encode(&self.i, s__); sdk__::cbor::write_text(s__, "j"); let _ = &self.j; sdk__::cbor::write_array_head(s__, 0); sdk__::cbor::write_text(s__, "l"); sdk__::cbor::write_bytes(s__, &self.l); sdk__::cbor::write_text(s__, "m"); sdk__::cbor::write_int(s__, i64::from(*(&self.m))); sdk__::cbor::write_text(s__, "n"); sdk__::cbor::write_uint(s__, u64::from(*(&self.n))); sdk__::cbor::write_text(s__, "o"); sdk__::typed::Encode::encode(&self.o, s__); sdk__::cbor::write_text(s__, "p"); sdk__::typed::Encode::encode(&self.p, s__); sdk__::cbor::write_text(s__, "q"); sdk__::typed::Encode::encode(&self.q, s__); sdk__::cbor::write_text(s__, "type"); sdk__::typed::Encode::encode(&self.r#type, s__);  } }
impl sdk__::typed::FromValid for K { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { d: <[u8; 32]>::try_from((v__.get("d")?).as_bytes()?).ok()?, e: { let xs1__ = (v__.get("e")?).as_array()?; let mut o1__: ::std::vec::Vec<[u8; 4]> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<[u8; 4]>::try_from((x1__).as_bytes()?).ok()?); } o1__ }, f: { let xs1__ = (v__.get("f")?).as_array()?; let mut o1__: ::std::vec::Vec<K_F_Item> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<K_F_Item as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, g: <K_G as sdk__::typed::FromValid>::from_valid(v__.get("g")?)?, h: match v__.get("h") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<K_H as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, i: <sdk__::common::logos::SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("i")?)?, j: { let _ = v__.get("j")?; }, l: <[u8; 0]>::try_from((v__.get("l")?).as_bytes()?).ok()?, m: <i8>::try_from((v__.get("m")?).as_i64()?).ok()?, n: <u16>::try_from((v__.get("n")?).as_u64()?).ok()?, o: <Counter as sdk__::typed::FromValid>::from_valid(v__.get("o")?)?, p: <sdk__::common::logos::ErrorCode as sdk__::typed::FromValid>::from_valid(v__.get("p")?)?, q: <sdk__::common::logos::ErrorDetail as sdk__::typed::FromValid>::from_valid(v__.get("q")?)?, r#type: <Names as sdk__::typed::FromValid>::from_valid(v__.get("type")?)?, }) } }
impl sdk__::wipe::Wipe for K { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.d); { let l1__ = &mut self.e; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.f; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.g); if let ::core::option::Option::Some(x1__) = &mut self.h { sdk__::wipe::Wipe::wipe(x1__); } self.h = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.i); let _ = &mut self.j; sdk__::wipe::Wipe::wipe(&mut self.l); sdk__::wipe::Wipe::wipe(&mut self.m); sdk__::wipe::Wipe::wipe(&mut self.n); sdk__::wipe::Wipe::wipe(&mut self.o); sdk__::wipe::Wipe::wipe(&mut self.p); sdk__::wipe::Wipe::wipe(&mut self.q); sdk__::wipe::Wipe::wipe(&mut self.r#type); } }
impl sdk__::typed::Typed for K { fn schema() -> &'static sdk__::schema::Node { &S__K } }
pub static S__K: sdk__::schema::Node = sdk__::schema::Node::Map(&F__21);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct K_F_Item(pub u64, pub ::std::string::String);
impl sdk__::typed::Encode for K_F_Item { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 2); sdk__::cbor::write_uint(s__, *(&self.0)); sdk__::cbor::write_text(s__, &self.1);  } }
impl sdk__::typed::FromValid for K_F_Item { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?, ::std::string::String::from((t__.get(1)?).as_str()?))) } }
impl sdk__::wipe::Wipe for K_F_Item { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); sdk__::wipe::Wipe::wipe(&mut self.1); } }
impl sdk__::typed::Typed for K_F_Item { fn schema() -> &'static sdk__::schema::Node { &S__K_F_Item } }
static S__K_F_Item: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__22);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum K_G {
    Tuple1(K_G_Tuple1),
    Tuple2(K_G_Tuple2),
    DemoV(V),
}
impl sdk__::typed::Encode for K_G { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Tuple1(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Tuple2(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::DemoV(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for K_G { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__K_G, v__)? { 0 => ::core::option::Option::Some(Self::Tuple1(<K_G_Tuple1 as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Tuple2(<K_G_Tuple2 as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::DemoV(<V as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for K_G { fn wipe(&mut self) { match self { Self::Tuple1(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Tuple2(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::DemoV(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for K_G { fn schema() -> &'static sdk__::schema::Node { &S__K_G } }
static S__K_G: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__23, &P__30);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct K_G_Tuple1(pub u64);
impl sdk__::typed::Encode for K_G_Tuple1 { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 1); sdk__::cbor::write_uint(s__, *(&self.0));  } }
impl sdk__::typed::FromValid for K_G_Tuple1 { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?)) } }
impl sdk__::wipe::Wipe for K_G_Tuple1 { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); } }
impl sdk__::typed::Typed for K_G_Tuple1 { fn schema() -> &'static sdk__::schema::Node { &S__K_G_Tuple1 } }
static S__K_G_Tuple1: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__31);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct K_G_Tuple2(pub u64, pub u64);
impl sdk__::typed::Encode for K_G_Tuple2 { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 2); sdk__::cbor::write_uint(s__, *(&self.0)); sdk__::cbor::write_uint(s__, *(&self.1));  } }
impl sdk__::typed::FromValid for K_G_Tuple2 { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?, (t__.get(1)?).as_u64()?)) } }
impl sdk__::wipe::Wipe for K_G_Tuple2 { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); sdk__::wipe::Wipe::wipe(&mut self.1); } }
impl sdk__::typed::Typed for K_G_Tuple2 { fn schema() -> &'static sdk__::schema::Node { &S__K_G_Tuple2 } }
static S__K_G_Tuple2: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__32);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct K_H(pub u64, pub ::std::vec::Vec<u8>);
impl sdk__::typed::Encode for K_H { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 2); sdk__::cbor::write_uint(s__, *(&self.0)); sdk__::cbor::write_bytes(s__, &self.1);  } }
impl sdk__::typed::FromValid for K_H { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self((t__.get(0)?).as_u64()?, (t__.get(1)?).as_bytes()?.to_vec())) } }
impl sdk__::wipe::Wipe for K_H { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); sdk__::wipe::Wipe::wipe(&mut self.1); } }
impl sdk__::typed::Typed for K_H { fn schema() -> &'static sdk__::schema::Node { &S__K_H } }
static S__K_H: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__33);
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
pub static S__Names: sdk__::schema::Node = sdk__::schema::Node::List(&N__34);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair(pub ::std::boxed::Box<Tree>, pub u64);
impl sdk__::typed::Encode for Pair { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_array_head(s__, 2); sdk__::typed::Encode::encode(&**(&self.0), s__); sdk__::cbor::write_uint(s__, *(&self.1));  } }
impl sdk__::typed::FromValid for Pair { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let t__ = v__.as_array()?; ::core::option::Option::Some(Self(::std::boxed::Box::new(<Tree as sdk__::typed::FromValid>::from_valid(t__.get(0)?)?), (t__.get(1)?).as_u64()?)) } }
impl sdk__::wipe::Wipe for Pair { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0); sdk__::wipe::Wipe::wipe(&mut self.1); } }
impl sdk__::typed::Typed for Pair { fn schema() -> &'static sdk__::schema::Node { &S__Pair } }
pub static S__Pair: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__35);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub sub: Record_Sub,
}
impl sdk__::typed::Encode for Record { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "sub"); sdk__::typed::Encode::encode(&self.sub, s__);  } }
impl sdk__::typed::FromValid for Record { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { sub: <Record_Sub as sdk__::typed::FromValid>::from_valid(v__.get("sub")?)?, }) } }
impl sdk__::wipe::Wipe for Record { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.sub); } }
impl sdk__::typed::Typed for Record { fn schema() -> &'static sdk__::schema::Node { &S__Record } }
pub static S__Record: sdk__::schema::Node = sdk__::schema::Node::Map(&F__36);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record_Sub {
    pub inner: Record_Sub_Inner,
}
impl sdk__::typed::Encode for Record_Sub { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "inner"); sdk__::typed::Encode::encode(&self.inner, s__);  } }
impl sdk__::typed::FromValid for Record_Sub { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { inner: <Record_Sub_Inner as sdk__::typed::FromValid>::from_valid(v__.get("inner")?)?, }) } }
impl sdk__::wipe::Wipe for Record_Sub { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.inner); } }
impl sdk__::typed::Typed for Record_Sub { fn schema() -> &'static sdk__::schema::Node { &S__Record_Sub } }
static S__Record_Sub: sdk__::schema::Node = sdk__::schema::Node::Map(&F__37);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Record_Sub_Inner {
    Tstr(::std::string::String),
    Uint64(u64),
}
impl sdk__::typed::Encode for Record_Sub_Inner { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Tstr(x1__) => { sdk__::cbor::write_text(s__, x1__); } Self::Uint64(x1__) => { sdk__::cbor::write_uint(s__, *(x1__)); } } } }
impl sdk__::typed::FromValid for Record_Sub_Inner { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Record_Sub_Inner, v__)? { 0 => ::core::option::Option::Some(Self::Tstr(::std::string::String::from((v__).as_str()?))), 1 => ::core::option::Option::Some(Self::Uint64((v__).as_u64()?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Record_Sub_Inner { fn wipe(&mut self) { match self { Self::Tstr(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Uint64(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Record_Sub_Inner { fn schema() -> &'static sdk__::schema::Node { &S__Record_Sub_Inner } }
static S__Record_Sub_Inner: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__38, &P__42);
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
pub static S__Tree: sdk__::schema::Node = sdk__::schema::Node::Map(&F__44);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct V {
    pub x: u64,
}
impl sdk__::typed::Encode for V { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "x"); sdk__::cbor::write_uint(s__, *(&self.x));  } }
impl sdk__::typed::FromValid for V { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { x: (v__.get("x")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for V { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.x); } }
impl sdk__::typed::Typed for V { fn schema() -> &'static sdk__::schema::Node { &S__V } }
pub static S__V: sdk__::schema::Node = sdk__::schema::Node::Map(&F__45);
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
pub static S__Value: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__46, &P__51);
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
static N__11: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(7));
static N__12: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Nint(9223372036854775807));
static N__13: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("é1"));
static N__14: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__15: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 4, max: 4 });
static N__16: sdk__::schema::Node = sdk__::schema::Node::List(&N__15);
static N__17: sdk__::schema::Node = sdk__::schema::Node::List(&S__K_F_Item);
static I__18: [&sdk__::schema::Node; 0] = [];
static N__19: sdk__::schema::Node = sdk__::schema::Node::Tuple(&I__18);
static N__20: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 0, max: 0 });
static F__21: [sdk__::schema::Field; 17] = [sdk__::schema::Field { name: "a", optional: false, node: &N__11 }, sdk__::schema::Field { name: "b", optional: false, node: &N__12 }, sdk__::schema::Field { name: "c", optional: false, node: &N__13 }, sdk__::schema::Field { name: "d", optional: false, node: &N__14 }, sdk__::schema::Field { name: "e", optional: false, node: &N__16 }, sdk__::schema::Field { name: "f", optional: false, node: &N__17 }, sdk__::schema::Field { name: "g", optional: false, node: &S__K_G }, sdk__::schema::Field { name: "h", optional: true, node: &S__K_H }, sdk__::schema::Field { name: "i", optional: false, node: &sdk__::common::logos::S__SchemaCommitment }, sdk__::schema::Field { name: "j", optional: false, node: &N__19 }, sdk__::schema::Field { name: "l", optional: false, node: &N__20 }, sdk__::schema::Field { name: "m", optional: false, node: &sdk__::schema::INT8 }, sdk__::schema::Field { name: "n", optional: false, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "o", optional: false, node: &S__Counter }, sdk__::schema::Field { name: "p", optional: false, node: &sdk__::common::logos::S__ErrorCode }, sdk__::schema::Field { name: "q", optional: false, node: &sdk__::common::logos::S__ErrorDetail }, sdk__::schema::Field { name: "type", optional: false, node: &S__Names }];
static I__22: [&sdk__::schema::Node; 2] = [&sdk__::schema::UINT64, &sdk__::schema::TSTR];
static I__23: [&sdk__::schema::Node; 3] = [&S__K_G_Tuple1, &S__K_G_Tuple2, &S__V];
static P__24: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__25: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__26: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Length(1), next: ::core::option::Option::Some(&P__24) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Length(2), next: ::core::option::Option::Some(&P__25) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__27: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::TupleLength, "", &B__26);
static P__28: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__29: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(0), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(1), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(2), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(3), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(4), next: ::core::option::Option::Some(&P__27) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(5), next: ::core::option::Option::Some(&P__28) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(6), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(7), next: ::core::option::Option::None }];
static P__30: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::MajorType, "", &B__29);
static I__31: [&sdk__::schema::Node; 1] = [&sdk__::schema::UINT64];
static I__32: [&sdk__::schema::Node; 2] = [&sdk__::schema::UINT64, &sdk__::schema::UINT64];
static I__33: [&sdk__::schema::Node; 2] = [&sdk__::schema::UINT64, &sdk__::schema::BSTR];
static N__34: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 8 });
static I__35: [&sdk__::schema::Node; 2] = [&S__Tree, &sdk__::schema::UINT64];
static F__36: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "sub", optional: false, node: &S__Record_Sub }];
static F__37: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "inner", optional: false, node: &S__Record_Sub_Inner }];
static I__38: [&sdk__::schema::Node; 2] = [&sdk__::schema::TSTR, &sdk__::schema::UINT64];
static P__39: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__40: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__41: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(0), next: ::core::option::Option::Some(&P__39) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(1), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(2), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(3), next: ::core::option::Option::Some(&P__40) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(4), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(5), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(6), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(7), next: ::core::option::Option::None }];
static P__42: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::MajorType, "", &B__41);
static N__43: sdk__::schema::Node = sdk__::schema::Node::List(&S__Tree);
static F__44: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "kids", optional: false, node: &N__43 }, sdk__::schema::Field { name: "left", optional: true, node: &S__Tree }, sdk__::schema::Field { name: "tag", optional: false, node: &S__Leaf }, sdk__::schema::Field { name: "twin", optional: true, node: &S__Pair }];
static F__45: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "x", optional: false, node: &sdk__::schema::UINT64 }];
static I__46: [&sdk__::schema::Node; 3] = [&sdk__::schema::BOOL, &sdk__::schema::TSTR, &sdk__::schema::UINT64];
static P__47: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__48: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__49: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__50: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(0), next: ::core::option::Option::Some(&P__47) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(1), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(2), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(3), next: ::core::option::Option::Some(&P__48) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(4), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(5), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(6), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(7), next: ::core::option::Option::Some(&P__49) }];
static P__51: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::MajorType, "", &B__50);
}
/// The C mirror of demo_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_tstr_size_1_8_t = *const ::std::ffi::c_char;
pub type logos_demo_Counter_t = u32;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_Entry_AR_Dir_t {
    pub entries: *const *const ::std::ffi::c_char,
    pub entries_count: usize,
    pub kind: *const ::std::ffi::c_char,
    pub path: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_Entry_AR_File_t {
    pub kind: *const ::std::ffi::c_char,
    pub path: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_K_E_LI_t {
    pub data: [u8; 4],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_K_F_LI_t {
    pub item_0: u64,
    pub item_1: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_K_G_AR_Tuple1_t {
    pub item_0: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_K_G_AR_Tuple2_t {
    pub item_0: u64,
    pub item_1: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_K_H_TU1_t {
    pub data: *const u8,
    pub len: usize,
}
pub type logos_demo_Leaf_t = *const ::std::ffi::c_char;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_Names_t {
    pub items: *const logos_tstr_size_1_8_t,
    pub count: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_Pair_t {
    pub item_0: *const logos_demo_Tree_t,
    pub item_1: u64,
}
pub type logos_demo_Record_Sub_Inner_KIND_t = u32;
pub const LOGOS_ARM_demo_Record_Sub_Inner_CASE_Tstr: logos_demo_Record_Sub_Inner_KIND_t = 0;
pub const LOGOS_ARM_demo_Record_Sub_Inner_CASE_Uint64: logos_demo_Record_Sub_Inner_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_demo_Record_Sub_Inner_t_value {
    pub arm_Tstr: *const ::std::ffi::c_char,
    pub arm_Uint64: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_Record_Sub_Inner_t {
    pub kind: logos_demo_Record_Sub_Inner_KIND_t,
    pub value: logos_demo_Record_Sub_Inner_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_V_t {
    pub x: u64,
}
pub type logos_demo_Value_KIND_t = u32;
pub const LOGOS_ARM_demo_Value_CASE_Bool: logos_demo_Value_KIND_t = 0;
pub const LOGOS_ARM_demo_Value_CASE_Tstr: logos_demo_Value_KIND_t = 1;
pub const LOGOS_ARM_demo_Value_CASE_Uint64: logos_demo_Value_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_demo_Value_t_value {
    pub arm_Bool: bool,
    pub arm_Tstr: *const ::std::ffi::c_char,
    pub arm_Uint64: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_Value_t {
    pub kind: logos_demo_Value_KIND_t,
    pub value: logos_demo_Value_t_value,
}
pub type logos_demo_Entry_KIND_t = u32;
pub const LOGOS_ARM_demo_Entry_CASE_Dir: logos_demo_Entry_KIND_t = 0;
pub const LOGOS_ARM_demo_Entry_CASE_File: logos_demo_Entry_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_demo_Entry_t_value {
    pub arm_Dir: logos_demo_Entry_AR_Dir_t,
    pub arm_File: logos_demo_Entry_AR_File_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_Entry_t {
    pub kind: logos_demo_Entry_KIND_t,
    pub value: logos_demo_Entry_t_value,
}
pub type logos_demo_K_G_KIND_t = u32;
pub const LOGOS_ARM_demo_K_G_CASE_Tuple1: logos_demo_K_G_KIND_t = 0;
pub const LOGOS_ARM_demo_K_G_CASE_Tuple2: logos_demo_K_G_KIND_t = 1;
pub const LOGOS_ARM_demo_K_G_CASE_demo_V: logos_demo_K_G_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_demo_K_G_t_value {
    pub arm_Tuple1: logos_demo_K_G_AR_Tuple1_t,
    pub arm_Tuple2: logos_demo_K_G_AR_Tuple2_t,
    pub arm_demo_V: logos_demo_V_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_K_G_t {
    pub kind: logos_demo_K_G_KIND_t,
    pub value: logos_demo_K_G_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_Record_Sub_t {
    pub inner: logos_demo_Record_Sub_Inner_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_Tree_t {
    pub kids: *const logos_demo_Tree_t,
    pub kids_count: usize,
    pub has_left: bool,
    pub left: *const logos_demo_Tree_t,
    pub tag: logos_demo_Leaf_t,
    pub has_twin: bool,
    pub twin: *const logos_demo_Pair_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_K_t {
    pub a: u64,
    pub b: i64,
    pub c: *const ::std::ffi::c_char,
    pub d: [u8; 32],
    pub e: *const logos_demo_K_E_LI_t,
    pub e_count: usize,
    pub f: *const logos_demo_K_F_LI_t,
    pub f_count: usize,
    pub g: logos_demo_K_G_t,
    pub has_h: bool,
    pub h_0: u64,
    pub h_1: logos_demo_K_H_TU1_t,
    pub i: sdk__::abi::c::logos_schema_commitment_t,
    pub j: sdk__::abi::c::logos_tuple_size_0_t,
    pub l: sdk__::abi::c::logos_bstr_size_0_t,
    pub m: i8,
    pub n: u16,
    pub o: logos_demo_Counter_t,
    pub p: sdk__::abi::c::logos_error_code_t,
    pub q: sdk__::abi::c::logos_error_detail_t,
    pub r#type: logos_demo_Names_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_demo_Record_t {
    pub sub: logos_demo_Record_Sub_t,
}
}
