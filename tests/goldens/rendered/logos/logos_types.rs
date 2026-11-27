// logos_types.rs: the Rust types, codec and schema of the logos description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

#[rustfmt::skip]
pub mod logos {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorCode {
    Ok,
    MethodNotFound,
    InvalidParams,
    ModuleError,
    NotAuthorised,
    TransportError,
    Timeout,
    VersionMismatch,
    NotReady,
    Cancelled,
}
impl sdk__::typed::Encode for ErrorCode { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Ok => { sdk__::cbor::write_uint(s__, 0); } Self::MethodNotFound => { sdk__::cbor::write_uint(s__, 1); } Self::InvalidParams => { sdk__::cbor::write_uint(s__, 2); } Self::ModuleError => { sdk__::cbor::write_uint(s__, 3); } Self::NotAuthorised => { sdk__::cbor::write_uint(s__, 4); } Self::TransportError => { sdk__::cbor::write_uint(s__, 5); } Self::Timeout => { sdk__::cbor::write_uint(s__, 6); } Self::VersionMismatch => { sdk__::cbor::write_uint(s__, 7); } Self::NotReady => { sdk__::cbor::write_uint(s__, 8); } Self::Cancelled => { sdk__::cbor::write_uint(s__, 9); } } } }
impl sdk__::typed::FromValid for ErrorCode { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ErrorCode, v__)? { 0 => ::core::option::Option::Some(Self::Ok), 1 => ::core::option::Option::Some(Self::MethodNotFound), 2 => ::core::option::Option::Some(Self::InvalidParams), 3 => ::core::option::Option::Some(Self::ModuleError), 4 => ::core::option::Option::Some(Self::NotAuthorised), 5 => ::core::option::Option::Some(Self::TransportError), 6 => ::core::option::Option::Some(Self::Timeout), 7 => ::core::option::Option::Some(Self::VersionMismatch), 8 => ::core::option::Option::Some(Self::NotReady), 9 => ::core::option::Option::Some(Self::Cancelled), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ErrorCode { fn wipe(&mut self) { match self { Self::Ok => {} Self::MethodNotFound => {} Self::InvalidParams => {} Self::ModuleError => {} Self::NotAuthorised => {} Self::TransportError => {} Self::Timeout => {} Self::VersionMismatch => {} Self::NotReady => {} Self::Cancelled => {} }} }
impl sdk__::typed::Typed for ErrorCode { fn schema() -> &'static sdk__::schema::Node { &S__ErrorCode } }
pub static S__ErrorCode: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__11, &P__23);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorDetail(pub sdk__::typed::BoundedBytes<1, 4096>);
impl sdk__::typed::Encode for ErrorDetail { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, (&self.0).as_bytes()); } }
impl sdk__::typed::FromValid for ErrorDetail { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedBytes<1, 4096>>::new((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for ErrorDetail { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for ErrorDetail { fn schema() -> &'static sdk__::schema::Node { &S__ErrorDetail } }
pub static S__ErrorDetail: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 1, max: 4096 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidParamsDetail {
    pub path: ::core::option::Option<::std::vec::Vec<InvalidParamsPathSegment>>,
    pub reason: InvalidParamsReason,
}
impl sdk__::typed::Encode for InvalidParamsDetail { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.path.is_some())); if let ::core::option::Option::Some(x1__) = &self.path { sdk__::cbor::write_text(s__, "path"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::typed::Encode::encode(x2__, s__); } } } sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__);  } }
impl sdk__::typed::FromValid for InvalidParamsDetail { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { path: match v__.get("path") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<InvalidParamsPathSegment> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<InvalidParamsPathSegment as sdk__::typed::FromValid>::from_valid(x2__)?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, reason: <InvalidParamsReason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for InvalidParamsDetail { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.path { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.path = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for InvalidParamsDetail { fn schema() -> &'static sdk__::schema::Node { &S__InvalidParamsDetail } }
pub static S__InvalidParamsDetail: sdk__::schema::Node = sdk__::schema::Node::Map(&F__25);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvalidParamsPathSegment {
    Tstr(::std::string::String),
    Uint64(u64),
}
impl sdk__::typed::Encode for InvalidParamsPathSegment { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Tstr(x1__) => { sdk__::cbor::write_text(s__, x1__); } Self::Uint64(x1__) => { sdk__::cbor::write_uint(s__, *(x1__)); } } } }
impl sdk__::typed::FromValid for InvalidParamsPathSegment { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__InvalidParamsPathSegment, v__)? { 0 => ::core::option::Option::Some(Self::Tstr(::std::string::String::from((v__).as_str()?))), 1 => ::core::option::Option::Some(Self::Uint64((v__).as_u64()?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for InvalidParamsPathSegment { fn wipe(&mut self) { match self { Self::Tstr(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Uint64(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for InvalidParamsPathSegment { fn schema() -> &'static sdk__::schema::Node { &S__InvalidParamsPathSegment } }
pub static S__InvalidParamsPathSegment: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__26, &P__30);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvalidParamsReason {
    MalformedCbor,
    SchemaMismatch,
    NonDeterministicCbor,
    ConfigurationSchemaMismatch,
}
impl sdk__::typed::Encode for InvalidParamsReason { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MalformedCbor => { sdk__::cbor::write_text(s__, "malformed-cbor"); } Self::SchemaMismatch => { sdk__::cbor::write_text(s__, "schema-mismatch"); } Self::NonDeterministicCbor => { sdk__::cbor::write_text(s__, "non-deterministic-cbor"); } Self::ConfigurationSchemaMismatch => { sdk__::cbor::write_text(s__, "configuration-schema-mismatch"); } } } }
impl sdk__::typed::FromValid for InvalidParamsReason { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__InvalidParamsReason, v__)? { 0 => ::core::option::Option::Some(Self::MalformedCbor), 1 => ::core::option::Option::Some(Self::SchemaMismatch), 2 => ::core::option::Option::Some(Self::NonDeterministicCbor), 3 => ::core::option::Option::Some(Self::ConfigurationSchemaMismatch), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for InvalidParamsReason { fn wipe(&mut self) { match self { Self::MalformedCbor => {} Self::SchemaMismatch => {} Self::NonDeterministicCbor => {} Self::ConfigurationSchemaMismatch => {} }} }
impl sdk__::typed::Typed for InvalidParamsReason { fn schema() -> &'static sdk__::schema::Node { &S__InvalidParamsReason } }
pub static S__InvalidParamsReason: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__35, &P__41);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaCommitment {
    pub schema_root: [u8; 32],
}
impl sdk__::typed::Encode for SchemaCommitment { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "hash_suite"); sdk__::cbor::write_text(s__, "logos.hash-suite.blake3-256"); sdk__::cbor::write_text(s__, "schema_root"); sdk__::cbor::write_bytes(s__, &self.schema_root); sdk__::cbor::write_text(s__, "hash_profile"); sdk__::cbor::write_text(s__, "logos.hash-profile.2026-08.choice-index"); sdk__::cbor::write_text(s__, "commitment_model"); sdk__::cbor::write_text(s__, "logos.commitment-model.2026-10");  } }
impl sdk__::typed::FromValid for SchemaCommitment { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { schema_root: <[u8; 32]>::try_from((v__.get("schema_root")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SchemaCommitment { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.schema_root); } }
impl sdk__::typed::Typed for SchemaCommitment { fn schema() -> &'static sdk__::schema::Node { &S__SchemaCommitment } }
pub static S__SchemaCommitment: sdk__::schema::Node = sdk__::schema::Node::Map(&F__46);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaRequest {
}
impl sdk__::typed::Encode for SchemaRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for SchemaRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for SchemaRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SchemaRequest { fn schema() -> &'static sdk__::schema::Node { &S__SchemaRequest } }
pub static S__SchemaRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__47);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaResponse {
    pub interface_schemas: ::std::vec::Vec<SchemaResponse_InterfaceSchemas_Item>,
    pub schema: sdk__::typed::BoundedText<1, 1048576>,
    pub supporting_schemas: ::std::vec::Vec<SchemaResponse_SupportingSchemas_Item>,
}
impl sdk__::typed::Encode for SchemaResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "schema"); sdk__::cbor::write_text(s__, (&self.schema).as_str()); sdk__::cbor::write_text(s__, "interface_schemas"); { let l1__ = &self.interface_schemas; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "supporting_schemas"); { let l1__ = &self.supporting_schemas; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for SchemaResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { interface_schemas: { let xs1__ = (v__.get("interface_schemas")?).as_array()?; let mut o1__: ::std::vec::Vec<SchemaResponse_InterfaceSchemas_Item> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<SchemaResponse_InterfaceSchemas_Item as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, schema: <sdk__::typed::BoundedText<1, 1048576>>::new((v__.get("schema")?).as_str()?).ok()?, supporting_schemas: { let xs1__ = (v__.get("supporting_schemas")?).as_array()?; let mut o1__: ::std::vec::Vec<SchemaResponse_SupportingSchemas_Item> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<SchemaResponse_SupportingSchemas_Item as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for SchemaResponse { fn wipe(&mut self) { { let l1__ = &mut self.interface_schemas; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.schema); { let l1__ = &mut self.supporting_schemas; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for SchemaResponse { fn schema() -> &'static sdk__::schema::Node { &S__SchemaResponse } }
pub static S__SchemaResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__51);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaResponse_InterfaceSchemas_Item {
    pub commitment: SchemaCommitment,
    pub document: sdk__::typed::BoundedText<1, 1048576>,
    pub namespace: sdk__::typed::BoundedText<1, 128>,
}
impl sdk__::typed::Encode for SchemaResponse_InterfaceSchemas_Item { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "document"); sdk__::cbor::write_text(s__, (&self.document).as_str()); sdk__::cbor::write_text(s__, "namespace"); sdk__::cbor::write_text(s__, (&self.namespace).as_str()); sdk__::cbor::write_text(s__, "commitment"); sdk__::typed::Encode::encode(&self.commitment, s__);  } }
impl sdk__::typed::FromValid for SchemaResponse_InterfaceSchemas_Item { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { commitment: <SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("commitment")?)?, document: <sdk__::typed::BoundedText<1, 1048576>>::new((v__.get("document")?).as_str()?).ok()?, namespace: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("namespace")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SchemaResponse_InterfaceSchemas_Item { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.commitment); sdk__::wipe::Wipe::wipe(&mut self.document); sdk__::wipe::Wipe::wipe(&mut self.namespace); } }
impl sdk__::typed::Typed for SchemaResponse_InterfaceSchemas_Item { fn schema() -> &'static sdk__::schema::Node { &S__SchemaResponse_InterfaceSchemas_Item } }
static S__SchemaResponse_InterfaceSchemas_Item: sdk__::schema::Node = sdk__::schema::Node::Map(&F__54);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaResponse_SupportingSchemas_Item {
    pub commitment: SchemaCommitment,
    pub document: sdk__::typed::BoundedText<1, 1048576>,
    pub namespace: sdk__::typed::BoundedText<1, 128>,
}
impl sdk__::typed::Encode for SchemaResponse_SupportingSchemas_Item { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "document"); sdk__::cbor::write_text(s__, (&self.document).as_str()); sdk__::cbor::write_text(s__, "namespace"); sdk__::cbor::write_text(s__, (&self.namespace).as_str()); sdk__::cbor::write_text(s__, "commitment"); sdk__::typed::Encode::encode(&self.commitment, s__);  } }
impl sdk__::typed::FromValid for SchemaResponse_SupportingSchemas_Item { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { commitment: <SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("commitment")?)?, document: <sdk__::typed::BoundedText<1, 1048576>>::new((v__.get("document")?).as_str()?).ok()?, namespace: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("namespace")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SchemaResponse_SupportingSchemas_Item { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.commitment); sdk__::wipe::Wipe::wipe(&mut self.document); sdk__::wipe::Wipe::wipe(&mut self.namespace); } }
impl sdk__::typed::Typed for SchemaResponse_SupportingSchemas_Item { fn schema() -> &'static sdk__::schema::Node { &S__SchemaResponse_SupportingSchemas_Item } }
static S__SchemaResponse_SupportingSchemas_Item: sdk__::schema::Node = sdk__::schema::Node::Map(&F__57);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(0));
static N__2: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(1));
static N__3: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(2));
static N__4: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(3));
static N__5: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(4));
static N__6: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(5));
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(6));
static N__8: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(7));
static N__9: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(8));
static N__10: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Uint(9));
static I__11: [&sdk__::schema::Node; 10] = [&N__1, &N__2, &N__3, &N__4, &N__5, &N__6, &N__7, &N__8, &N__9, &N__10];
static P__12: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__13: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__14: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__16: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__17: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__18: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static P__19: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static P__20: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(8);
static P__21: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(9);
static B__22: [sdk__::schema::Branch; 12] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Uint(0)), next: ::core::option::Option::Some(&P__12) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Uint(1)), next: ::core::option::Option::Some(&P__13) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Uint(2)), next: ::core::option::Option::Some(&P__14) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Uint(3)), next: ::core::option::Option::Some(&P__15) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Uint(4)), next: ::core::option::Option::Some(&P__16) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Uint(5)), next: ::core::option::Option::Some(&P__17) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Uint(6)), next: ::core::option::Option::Some(&P__18) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Uint(7)), next: ::core::option::Option::Some(&P__19) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Uint(8)), next: ::core::option::Option::Some(&P__20) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Uint(9)), next: ::core::option::Option::Some(&P__21) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__23: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__22);
static N__24: sdk__::schema::Node = sdk__::schema::Node::List(&S__InvalidParamsPathSegment);
static F__25: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "path", optional: true, node: &N__24 }, sdk__::schema::Field { name: "reason", optional: false, node: &S__InvalidParamsReason }];
static I__26: [&sdk__::schema::Node; 2] = [&sdk__::schema::TSTR, &sdk__::schema::UINT64];
static P__27: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__28: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__29: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(0), next: ::core::option::Option::Some(&P__27) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(1), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(2), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(3), next: ::core::option::Option::Some(&P__28) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(4), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(5), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(6), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(7), next: ::core::option::Option::None }];
static P__30: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::MajorType, "", &B__29);
static N__31: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("malformed-cbor"));
static N__32: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("schema-mismatch"));
static N__33: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("non-deterministic-cbor"));
static N__34: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("configuration-schema-mismatch"));
static I__35: [&sdk__::schema::Node; 4] = [&N__31, &N__32, &N__33, &N__34];
static P__36: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__37: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__38: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__39: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__40: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("malformed-cbor")), next: ::core::option::Option::Some(&P__36) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("schema-mismatch")), next: ::core::option::Option::Some(&P__37) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("non-deterministic-cbor")), next: ::core::option::Option::Some(&P__38) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("configuration-schema-mismatch")), next: ::core::option::Option::Some(&P__39) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__41: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__40);
static N__42: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("logos.commitment-model.2026-10"));
static N__43: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("logos.hash-profile.2026-08.choice-index"));
static N__44: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("logos.hash-suite.blake3-256"));
static N__45: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__46: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "commitment_model", optional: false, node: &N__42 }, sdk__::schema::Field { name: "hash_profile", optional: false, node: &N__43 }, sdk__::schema::Field { name: "hash_suite", optional: false, node: &N__44 }, sdk__::schema::Field { name: "schema_root", optional: false, node: &N__45 }];
static F__47: [sdk__::schema::Field; 0] = [];
static N__48: sdk__::schema::Node = sdk__::schema::Node::List(&S__SchemaResponse_InterfaceSchemas_Item);
static N__49: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 1048576 });
static N__50: sdk__::schema::Node = sdk__::schema::Node::List(&S__SchemaResponse_SupportingSchemas_Item);
static F__51: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "interface_schemas", optional: false, node: &N__48 }, sdk__::schema::Field { name: "schema", optional: false, node: &N__49 }, sdk__::schema::Field { name: "supporting_schemas", optional: false, node: &N__50 }];
static N__52: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 1048576 });
static N__53: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static F__54: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "commitment", optional: false, node: &S__SchemaCommitment }, sdk__::schema::Field { name: "document", optional: false, node: &N__52 }, sdk__::schema::Field { name: "namespace", optional: false, node: &N__53 }];
static N__55: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 1048576 });
static N__56: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static F__57: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "commitment", optional: false, node: &S__SchemaCommitment }, sdk__::schema::Field { name: "document", optional: false, node: &N__55 }, sdk__::schema::Field { name: "namespace", optional: false, node: &N__56 }];
}
/// The C mirror of logos_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_bstr_size_1_4096_t = *const u8;
pub type logos_error_code_t = ::core::ffi::c_int;
pub const LOGOS_OK: logos_error_code_t = 0;
pub const LOGOS_ERR_METHOD_NOT_FOUND: logos_error_code_t = 1;
pub const LOGOS_ERR_INVALID_PARAMS: logos_error_code_t = 2;
pub const LOGOS_ERR_MODULE: logos_error_code_t = 3;
pub const LOGOS_ERR_NOT_AUTHORISED: logos_error_code_t = 4;
pub const LOGOS_ERR_TRANSPORT: logos_error_code_t = 5;
pub const LOGOS_ERR_TIMEOUT: logos_error_code_t = 6;
pub const LOGOS_ERR_VERSION_MISMATCH: logos_error_code_t = 7;
pub const LOGOS_ERR_NOT_READY: logos_error_code_t = 8;
pub const LOGOS_ERR_CANCELLED: logos_error_code_t = 9;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_error_detail_t {
    pub data: logos_bstr_size_1_4096_t,
    pub len: usize,
}
pub type logos_invalid_params_path_segment_kind_t = u32;
pub const LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_0: logos_invalid_params_path_segment_kind_t = 0;
pub const LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_1: logos_invalid_params_path_segment_kind_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_invalid_params_path_segment_t_value {
    pub arm_0: *const ::std::ffi::c_char,
    pub arm_1: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_invalid_params_path_segment_t {
    pub kind: logos_invalid_params_path_segment_kind_t,
    pub value: logos_invalid_params_path_segment_t_value,
}
pub type logos_invalid_params_reason_kind_t = u32;
pub const LOGOS_INVALID_PARAMS_REASON_ARM_0: logos_invalid_params_reason_kind_t = 0;
pub const LOGOS_INVALID_PARAMS_REASON_ARM_1: logos_invalid_params_reason_kind_t = 1;
pub const LOGOS_INVALID_PARAMS_REASON_ARM_2: logos_invalid_params_reason_kind_t = 2;
pub const LOGOS_INVALID_PARAMS_REASON_ARM_3: logos_invalid_params_reason_kind_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_invalid_params_reason_t {
    pub kind: logos_invalid_params_reason_kind_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_schema_commitment_t {
    pub commitment_model: *const ::std::ffi::c_char,
    pub hash_profile: *const ::std::ffi::c_char,
    pub hash_suite: *const ::std::ffi::c_char,
    pub schema_root: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_invalid_params_detail_t {
    pub has_path: bool,
    pub path: *const logos_invalid_params_path_segment_t,
    pub path_count: usize,
    pub reason: logos_invalid_params_reason_t,
}
}
