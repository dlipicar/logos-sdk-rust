// logos_runtime_control_types.rs: the Rust types, codec and schema of the logos_runtime_control description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module logos_runtime_control's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_logos_runtime_control_MODULE_name"), ("init", "logos_logos_runtime_control_MODULE_init"), ("destroy", "logos_logos_runtime_control_MODULE_destroy"), ("call_surface", "logos_logos_runtime_control_MODULE_call_surface"), ("free", "logos_logos_runtime_control_MODULE_free"), ("dispatch", "logos_logos_runtime_control_MODULE_dispatch"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Apply_configuration"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Close_route"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Create_module"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Describe_provider"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Establish_route"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Get_configuration"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Get_configuration_schema"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Get_configuration_summary"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Get_execution_permissions"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Get_execution_summary"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Get_permission_settings"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Get_readiness"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Get_self"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_List_modules"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_List_provider_exports"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_List_remote_listeners"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_List_routes"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Recover_module"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Renew_route"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Report_failure"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Retire_module"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Set_provider_export"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Set_remote_listener"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Shutdown_runtime"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Start_module"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Stop_module"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Update_configuration"), ("call", "logos_logos_runtime_control_CALL_logos_NS_runtime_control_Update_permission_settings")];

#[rustfmt::skip]
pub mod logos {
#[rustfmt::skip]
pub mod module_configuration {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigurationDeclaration {
    pub default_value: ::core::option::Option<ConfigurationValue>,
    pub schema: SchemaBinding,
}
impl sdk__::typed::Encode for ConfigurationDeclaration { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.default_value.is_some())); sdk__::cbor::write_text(s__, "schema"); sdk__::typed::Encode::encode(&self.schema, s__); if let ::core::option::Option::Some(x1__) = &self.default_value { sdk__::cbor::write_text(s__, "default_value"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ConfigurationDeclaration { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { default_value: match v__.get("default_value") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ConfigurationValue as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, schema: <SchemaBinding as sdk__::typed::FromValid>::from_valid(v__.get("schema")?)?, }) } }
impl sdk__::wipe::Wipe for ConfigurationDeclaration { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.default_value { sdk__::wipe::Wipe::wipe(x1__); } self.default_value = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.schema); } }
impl sdk__::typed::Typed for ConfigurationDeclaration { fn schema() -> &'static sdk__::schema::Node { &S__ConfigurationDeclaration } }
pub static S__ConfigurationDeclaration: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigurationInput {
    pub schema_commitment: SchemaCommitment,
    pub value: ConfigurationValue,
    pub value_revision: u64,
}
impl sdk__::typed::Encode for ConfigurationInput { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "value"); sdk__::typed::Encode::encode(&self.value, s__); sdk__::cbor::write_text(s__, "value_revision"); sdk__::cbor::write_uint(s__, *(&self.value_revision)); sdk__::cbor::write_text(s__, "schema_commitment"); sdk__::typed::Encode::encode(&self.schema_commitment, s__);  } }
impl sdk__::typed::FromValid for ConfigurationInput { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { schema_commitment: <SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("schema_commitment")?)?, value: <ConfigurationValue as sdk__::typed::FromValid>::from_valid(v__.get("value")?)?, value_revision: (v__.get("value_revision")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ConfigurationInput { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.schema_commitment); sdk__::wipe::Wipe::wipe(&mut self.value); sdk__::wipe::Wipe::wipe(&mut self.value_revision); } }
impl sdk__::typed::Typed for ConfigurationInput { fn schema() -> &'static sdk__::schema::Node { &S__ConfigurationInput } }
pub static S__ConfigurationInput: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigurationState {
    pub current: ::core::option::Option<ValueRecord>,
    pub schema_commitment: SchemaCommitment,
    pub staged: ::core::option::Option<ValueRecord>,
    pub state_revision: u64,
}
impl sdk__::typed::Encode for ConfigurationState { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.current.is_some()) + usize::from(self.staged.is_some())); if let ::core::option::Option::Some(x1__) = &self.staged { sdk__::cbor::write_text(s__, "staged"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.current { sdk__::cbor::write_text(s__, "current"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "state_revision"); sdk__::cbor::write_uint(s__, *(&self.state_revision)); sdk__::cbor::write_text(s__, "schema_commitment"); sdk__::typed::Encode::encode(&self.schema_commitment, s__);  } }
impl sdk__::typed::FromValid for ConfigurationState { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { current: match v__.get("current") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ValueRecord as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, schema_commitment: <SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("schema_commitment")?)?, staged: match v__.get("staged") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ValueRecord as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, state_revision: (v__.get("state_revision")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ConfigurationState { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.current { sdk__::wipe::Wipe::wipe(x1__); } self.current = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.schema_commitment); if let ::core::option::Option::Some(x1__) = &mut self.staged { sdk__::wipe::Wipe::wipe(x1__); } self.staged = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.state_revision); } }
impl sdk__::typed::Typed for ConfigurationState { fn schema() -> &'static sdk__::schema::Node { &S__ConfigurationState } }
pub static S__ConfigurationState: sdk__::schema::Node = sdk__::schema::Node::Map(&F__3);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigurationStateSummary {
    pub current: ::core::option::Option<ValueRecordMetadata>,
    pub schema_commitment: ::core::option::Option<SchemaCommitment>,
    pub staged: ::core::option::Option<ValueRecordMetadata>,
    pub state_revision: u64,
}
impl sdk__::typed::Encode for ConfigurationStateSummary { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.current.is_some()) + usize::from(self.schema_commitment.is_some()) + usize::from(self.staged.is_some())); if let ::core::option::Option::Some(x1__) = &self.staged { sdk__::cbor::write_text(s__, "staged"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.current { sdk__::cbor::write_text(s__, "current"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "state_revision"); sdk__::cbor::write_uint(s__, *(&self.state_revision)); if let ::core::option::Option::Some(x1__) = &self.schema_commitment { sdk__::cbor::write_text(s__, "schema_commitment"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ConfigurationStateSummary { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { current: match v__.get("current") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ValueRecordMetadata as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, schema_commitment: match v__.get("schema_commitment") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<SchemaCommitment as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, staged: match v__.get("staged") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ValueRecordMetadata as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, state_revision: (v__.get("state_revision")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ConfigurationStateSummary { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.current { sdk__::wipe::Wipe::wipe(x1__); } self.current = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.schema_commitment { sdk__::wipe::Wipe::wipe(x1__); } self.schema_commitment = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.staged { sdk__::wipe::Wipe::wipe(x1__); } self.staged = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.state_revision); } }
impl sdk__::typed::Typed for ConfigurationStateSummary { fn schema() -> &'static sdk__::schema::Node { &S__ConfigurationStateSummary } }
pub static S__ConfigurationStateSummary: sdk__::schema::Node = sdk__::schema::Node::Map(&F__4);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigurationValue(pub sdk__::typed::BoundedBytes<1, 8388608>);
impl sdk__::typed::Encode for ConfigurationValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, (&self.0).as_bytes()); } }
impl sdk__::typed::FromValid for ConfigurationValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedBytes<1, 8388608>>::new((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for ConfigurationValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for ConfigurationValue { fn schema() -> &'static sdk__::schema::Node { &S__ConfigurationValue } }
pub static S__ConfigurationValue: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 1, max: 8388608 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Provenance {
    PackageDefault,
    ProtectedProvisioning,
    RuntimeControlUpdate,
}
impl sdk__::typed::Encode for Provenance { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::PackageDefault => { sdk__::cbor::write_text(s__, "package-default"); } Self::ProtectedProvisioning => { sdk__::cbor::write_text(s__, "protected-provisioning"); } Self::RuntimeControlUpdate => { sdk__::cbor::write_text(s__, "runtime-control-update"); } } } }
impl sdk__::typed::FromValid for Provenance { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Provenance, v__)? { 0 => ::core::option::Option::Some(Self::PackageDefault), 1 => ::core::option::Option::Some(Self::ProtectedProvisioning), 2 => ::core::option::Option::Some(Self::RuntimeControlUpdate), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Provenance { fn wipe(&mut self) { match self { Self::PackageDefault => {} Self::ProtectedProvisioning => {} Self::RuntimeControlUpdate => {} }} }
impl sdk__::typed::Typed for Provenance { fn schema() -> &'static sdk__::schema::Node { &S__Provenance } }
pub static S__Provenance: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__8, &P__13);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaBinding {
    pub document: sdk__::typed::BoundedText<1, 1048576>,
    pub live_reconfiguration: ::core::option::Option<SchemaBinding_LiveReconfiguration>,
    pub root: sdk__::typed::BoundedText<1, 255>,
    pub schema_commitment: SchemaCommitment,
}
impl sdk__::typed::Encode for SchemaBinding { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.live_reconfiguration.is_some())); sdk__::cbor::write_text(s__, "root"); sdk__::cbor::write_text(s__, (&self.root).as_str()); sdk__::cbor::write_text(s__, "document"); sdk__::cbor::write_text(s__, (&self.document).as_str()); sdk__::cbor::write_text(s__, "schema_commitment"); sdk__::typed::Encode::encode(&self.schema_commitment, s__); if let ::core::option::Option::Some(x1__) = &self.live_reconfiguration { sdk__::cbor::write_text(s__, "live_reconfiguration"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for SchemaBinding { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { document: <sdk__::typed::BoundedText<1, 1048576>>::new((v__.get("document")?).as_str()?).ok()?, live_reconfiguration: match v__.get("live_reconfiguration") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<SchemaBinding_LiveReconfiguration as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, root: <sdk__::typed::BoundedText<1, 255>>::new((v__.get("root")?).as_str()?).ok()?, schema_commitment: <SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("schema_commitment")?)?, }) } }
impl sdk__::wipe::Wipe for SchemaBinding { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.document); if let ::core::option::Option::Some(x1__) = &mut self.live_reconfiguration { sdk__::wipe::Wipe::wipe(x1__); } self.live_reconfiguration = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.root); sdk__::wipe::Wipe::wipe(&mut self.schema_commitment); } }
impl sdk__::typed::Typed for SchemaBinding { fn schema() -> &'static sdk__::schema::Node { &S__SchemaBinding } }
pub static S__SchemaBinding: sdk__::schema::Node = sdk__::schema::Node::Map(&F__16);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SchemaBinding_LiveReconfiguration;
impl sdk__::typed::Encode for SchemaBinding_LiveReconfiguration { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bool(s__, true); } }
impl sdk__::typed::FromValid for SchemaBinding_LiveReconfiguration { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let _ = v__; ::core::option::Option::Some(Self) } }
impl sdk__::wipe::Wipe for SchemaBinding_LiveReconfiguration { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SchemaBinding_LiveReconfiguration { fn schema() -> &'static sdk__::schema::Node { &S__SchemaBinding_LiveReconfiguration } }
static S__SchemaBinding_LiveReconfiguration: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Bool(true));
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaCommitment {
    pub schema_root: [u8; 32],
    pub schema_subtree_root: [u8; 32],
}
impl sdk__::typed::Encode for SchemaCommitment { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "hash_suite"); sdk__::cbor::write_text(s__, "logos.hash-suite.blake3-256"); sdk__::cbor::write_text(s__, "schema_root"); sdk__::cbor::write_bytes(s__, &self.schema_root); sdk__::cbor::write_text(s__, "hash_profile"); sdk__::cbor::write_text(s__, "logos.hash-profile.2026-08.choice-index"); sdk__::cbor::write_text(s__, "commitment_model"); sdk__::cbor::write_text(s__, "logos.commitment-model.2026-10"); sdk__::cbor::write_text(s__, "schema_subtree_root"); sdk__::cbor::write_bytes(s__, &self.schema_subtree_root);  } }
impl sdk__::typed::FromValid for SchemaCommitment { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { schema_root: <[u8; 32]>::try_from((v__.get("schema_root")?).as_bytes()?).ok()?, schema_subtree_root: <[u8; 32]>::try_from((v__.get("schema_subtree_root")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SchemaCommitment { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.schema_root); sdk__::wipe::Wipe::wipe(&mut self.schema_subtree_root); } }
impl sdk__::typed::Typed for SchemaCommitment { fn schema() -> &'static sdk__::schema::Node { &S__SchemaCommitment } }
pub static S__SchemaCommitment: sdk__::schema::Node = sdk__::schema::Node::Map(&F__22);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueCommitment {
    pub schema_subtree_root: [u8; 32],
    pub value_root: [u8; 32],
}
impl sdk__::typed::Encode for ValueCommitment { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "value_root"); sdk__::cbor::write_bytes(s__, &self.value_root); sdk__::cbor::write_text(s__, "schema_subtree_root"); sdk__::cbor::write_bytes(s__, &self.schema_subtree_root);  } }
impl sdk__::typed::FromValid for ValueCommitment { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { schema_subtree_root: <[u8; 32]>::try_from((v__.get("schema_subtree_root")?).as_bytes()?).ok()?, value_root: <[u8; 32]>::try_from((v__.get("value_root")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ValueCommitment { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.schema_subtree_root); sdk__::wipe::Wipe::wipe(&mut self.value_root); } }
impl sdk__::typed::Typed for ValueCommitment { fn schema() -> &'static sdk__::schema::Node { &S__ValueCommitment } }
pub static S__ValueCommitment: sdk__::schema::Node = sdk__::schema::Node::Map(&F__25);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueRecord {
    pub provenance: Provenance,
    pub schema_commitment: SchemaCommitment,
    pub value: ConfigurationValue,
    pub value_commitment: ValueCommitment,
    pub value_revision: u64,
}
impl sdk__::typed::Encode for ValueRecord { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "value"); sdk__::typed::Encode::encode(&self.value, s__); sdk__::cbor::write_text(s__, "provenance"); sdk__::typed::Encode::encode(&self.provenance, s__); sdk__::cbor::write_text(s__, "value_revision"); sdk__::cbor::write_uint(s__, *(&self.value_revision)); sdk__::cbor::write_text(s__, "value_commitment"); sdk__::typed::Encode::encode(&self.value_commitment, s__); sdk__::cbor::write_text(s__, "schema_commitment"); sdk__::typed::Encode::encode(&self.schema_commitment, s__);  } }
impl sdk__::typed::FromValid for ValueRecord { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { provenance: <Provenance as sdk__::typed::FromValid>::from_valid(v__.get("provenance")?)?, schema_commitment: <SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("schema_commitment")?)?, value: <ConfigurationValue as sdk__::typed::FromValid>::from_valid(v__.get("value")?)?, value_commitment: <ValueCommitment as sdk__::typed::FromValid>::from_valid(v__.get("value_commitment")?)?, value_revision: (v__.get("value_revision")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ValueRecord { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.provenance); sdk__::wipe::Wipe::wipe(&mut self.schema_commitment); sdk__::wipe::Wipe::wipe(&mut self.value); sdk__::wipe::Wipe::wipe(&mut self.value_commitment); sdk__::wipe::Wipe::wipe(&mut self.value_revision); } }
impl sdk__::typed::Typed for ValueRecord { fn schema() -> &'static sdk__::schema::Node { &S__ValueRecord } }
pub static S__ValueRecord: sdk__::schema::Node = sdk__::schema::Node::Map(&F__26);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueRecordMetadata {
    pub provenance: Provenance,
    pub schema_commitment: SchemaCommitment,
    pub value_commitment: ValueCommitment,
    pub value_revision: u64,
}
impl sdk__::typed::Encode for ValueRecordMetadata { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "provenance"); sdk__::typed::Encode::encode(&self.provenance, s__); sdk__::cbor::write_text(s__, "value_revision"); sdk__::cbor::write_uint(s__, *(&self.value_revision)); sdk__::cbor::write_text(s__, "value_commitment"); sdk__::typed::Encode::encode(&self.value_commitment, s__); sdk__::cbor::write_text(s__, "schema_commitment"); sdk__::typed::Encode::encode(&self.schema_commitment, s__);  } }
impl sdk__::typed::FromValid for ValueRecordMetadata { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { provenance: <Provenance as sdk__::typed::FromValid>::from_valid(v__.get("provenance")?)?, schema_commitment: <SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("schema_commitment")?)?, value_commitment: <ValueCommitment as sdk__::typed::FromValid>::from_valid(v__.get("value_commitment")?)?, value_revision: (v__.get("value_revision")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ValueRecordMetadata { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.provenance); sdk__::wipe::Wipe::wipe(&mut self.schema_commitment); sdk__::wipe::Wipe::wipe(&mut self.value_commitment); sdk__::wipe::Wipe::wipe(&mut self.value_revision); } }
impl sdk__::typed::Typed for ValueRecordMetadata { fn schema() -> &'static sdk__::schema::Node { &S__ValueRecordMetadata } }
pub static S__ValueRecordMetadata: sdk__::schema::Node = sdk__::schema::Node::Map(&F__27);
static F__1: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "default_value", optional: true, node: &S__ConfigurationValue }, sdk__::schema::Field { name: "schema", optional: false, node: &S__SchemaBinding }];
static F__2: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "schema_commitment", optional: false, node: &S__SchemaCommitment }, sdk__::schema::Field { name: "value", optional: false, node: &S__ConfigurationValue }, sdk__::schema::Field { name: "value_revision", optional: false, node: &sdk__::schema::UINT64 }];
static F__3: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "current", optional: true, node: &S__ValueRecord }, sdk__::schema::Field { name: "schema_commitment", optional: false, node: &S__SchemaCommitment }, sdk__::schema::Field { name: "staged", optional: true, node: &S__ValueRecord }, sdk__::schema::Field { name: "state_revision", optional: false, node: &sdk__::schema::UINT64 }];
static F__4: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "current", optional: true, node: &S__ValueRecordMetadata }, sdk__::schema::Field { name: "schema_commitment", optional: true, node: &S__SchemaCommitment }, sdk__::schema::Field { name: "staged", optional: true, node: &S__ValueRecordMetadata }, sdk__::schema::Field { name: "state_revision", optional: false, node: &sdk__::schema::UINT64 }];
static N__5: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("package-default"));
static N__6: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("protected-provisioning"));
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("runtime-control-update"));
static I__8: [&sdk__::schema::Node; 3] = [&N__5, &N__6, &N__7];
static P__9: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__10: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__11: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__12: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("package-default")), next: ::core::option::Option::Some(&P__9) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("protected-provisioning")), next: ::core::option::Option::Some(&P__10) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("runtime-control-update")), next: ::core::option::Option::Some(&P__11) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__13: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__12);
static N__14: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 1048576 });
static N__15: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 255 });
static F__16: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "document", optional: false, node: &N__14 }, sdk__::schema::Field { name: "live_reconfiguration", optional: true, node: &S__SchemaBinding_LiveReconfiguration }, sdk__::schema::Field { name: "root", optional: false, node: &N__15 }, sdk__::schema::Field { name: "schema_commitment", optional: false, node: &S__SchemaCommitment }];
static N__17: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("logos.commitment-model.2026-10"));
static N__18: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("logos.hash-profile.2026-08.choice-index"));
static N__19: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("logos.hash-suite.blake3-256"));
static N__20: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__21: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__22: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "commitment_model", optional: false, node: &N__17 }, sdk__::schema::Field { name: "hash_profile", optional: false, node: &N__18 }, sdk__::schema::Field { name: "hash_suite", optional: false, node: &N__19 }, sdk__::schema::Field { name: "schema_root", optional: false, node: &N__20 }, sdk__::schema::Field { name: "schema_subtree_root", optional: false, node: &N__21 }];
static N__23: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__24: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__25: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "schema_subtree_root", optional: false, node: &N__23 }, sdk__::schema::Field { name: "value_root", optional: false, node: &N__24 }];
static F__26: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "provenance", optional: false, node: &S__Provenance }, sdk__::schema::Field { name: "schema_commitment", optional: false, node: &S__SchemaCommitment }, sdk__::schema::Field { name: "value", optional: false, node: &S__ConfigurationValue }, sdk__::schema::Field { name: "value_commitment", optional: false, node: &S__ValueCommitment }, sdk__::schema::Field { name: "value_revision", optional: false, node: &sdk__::schema::UINT64 }];
static F__27: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "provenance", optional: false, node: &S__Provenance }, sdk__::schema::Field { name: "schema_commitment", optional: false, node: &S__SchemaCommitment }, sdk__::schema::Field { name: "value_commitment", optional: false, node: &S__ValueCommitment }, sdk__::schema::Field { name: "value_revision", optional: false, node: &sdk__::schema::UINT64 }];
}
#[rustfmt::skip]
pub mod runtime {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleInstanceAddress {
    pub module_instance_id: ModuleInstanceId,
    pub runtime_instance_id: RuntimeInstanceId,
}
impl sdk__::typed::Encode for ModuleInstanceAddress { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "module_instance_id"); sdk__::typed::Encode::encode(&self.module_instance_id, s__); sdk__::cbor::write_text(s__, "runtime_instance_id"); sdk__::typed::Encode::encode(&self.runtime_instance_id, s__);  } }
impl sdk__::typed::FromValid for ModuleInstanceAddress { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { module_instance_id: <ModuleInstanceId as sdk__::typed::FromValid>::from_valid(v__.get("module_instance_id")?)?, runtime_instance_id: <RuntimeInstanceId as sdk__::typed::FromValid>::from_valid(v__.get("runtime_instance_id")?)?, }) } }
impl sdk__::wipe::Wipe for ModuleInstanceAddress { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.module_instance_id); sdk__::wipe::Wipe::wipe(&mut self.runtime_instance_id); } }
impl sdk__::typed::Typed for ModuleInstanceAddress { fn schema() -> &'static sdk__::schema::Node { &S__ModuleInstanceAddress } }
pub static S__ModuleInstanceAddress: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleInstanceId(pub sdk__::typed::BoundedText<1, 128>);
impl sdk__::typed::Encode for ModuleInstanceId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for ModuleInstanceId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for ModuleInstanceId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for ModuleInstanceId { fn schema() -> &'static sdk__::schema::Node { &S__ModuleInstanceId } }
pub static S__ModuleInstanceId: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleName(pub sdk__::typed::BoundedText<1, 64>);
impl sdk__::typed::Encode for ModuleName { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for ModuleName { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 64>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for ModuleName { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for ModuleName { fn schema() -> &'static sdk__::schema::Node { &S__ModuleName } }
pub static S__ModuleName: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleProviderAddress {
    pub provider: ModuleProviderId,
    pub runtime_instance_id: ::core::option::Option<RuntimeInstanceId>,
}
impl sdk__::typed::Encode for ModuleProviderAddress { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.runtime_instance_id.is_some())); sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(&self.provider, s__); if let ::core::option::Option::Some(x1__) = &self.runtime_instance_id { sdk__::cbor::write_text(s__, "runtime_instance_id"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ModuleProviderAddress { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { provider: <ModuleProviderId as sdk__::typed::FromValid>::from_valid(v__.get("provider")?)?, runtime_instance_id: match v__.get("runtime_instance_id") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<RuntimeInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ModuleProviderAddress { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.provider); if let ::core::option::Option::Some(x1__) = &mut self.runtime_instance_id { sdk__::wipe::Wipe::wipe(x1__); } self.runtime_instance_id = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ModuleProviderAddress { fn schema() -> &'static sdk__::schema::Node { &S__ModuleProviderAddress } }
pub static S__ModuleProviderAddress: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleProviderId(pub sdk__::typed::BoundedText<1, 128>);
impl sdk__::typed::Encode for ModuleProviderId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for ModuleProviderId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for ModuleProviderId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for ModuleProviderId { fn schema() -> &'static sdk__::schema::Node { &S__ModuleProviderId } }
pub static S__ModuleProviderId: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleStateAssignmentId(pub sdk__::typed::BoundedText<1, 128>);
impl sdk__::typed::Encode for ModuleStateAssignmentId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for ModuleStateAssignmentId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for ModuleStateAssignmentId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for ModuleStateAssignmentId { fn schema() -> &'static sdk__::schema::Node { &S__ModuleStateAssignmentId } }
pub static S__ModuleStateAssignmentId: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteId(pub sdk__::typed::BoundedText<1, 128>);
impl sdk__::typed::Encode for RouteId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for RouteId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for RouteId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for RouteId { fn schema() -> &'static sdk__::schema::Node { &S__RouteId } }
pub static S__RouteId: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeInstanceId(pub sdk__::typed::BoundedText<1, 128>);
impl sdk__::typed::Encode for RuntimeInstanceId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for RuntimeInstanceId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for RuntimeInstanceId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for RuntimeInstanceId { fn schema() -> &'static sdk__::schema::Node { &S__RuntimeInstanceId } }
pub static S__RuntimeInstanceId: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static F__1: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "module_instance_id", optional: false, node: &S__ModuleInstanceId }, sdk__::schema::Field { name: "runtime_instance_id", optional: false, node: &S__RuntimeInstanceId }];
static F__2: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "provider", optional: false, node: &S__ModuleProviderId }, sdk__::schema::Field { name: "runtime_instance_id", optional: true, node: &S__RuntimeInstanceId }];
}
#[rustfmt::skip]
pub mod runtime_control {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddressProfile(pub sdk__::typed::BoundedText<1, 128>);
impl sdk__::typed::Encode for AddressProfile { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for AddressProfile { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for AddressProfile { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for AddressProfile { fn schema() -> &'static sdk__::schema::Node { &S__AddressProfile } }
pub static S__AddressProfile: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alpn(pub sdk__::typed::BoundedText<1, 255>);
impl sdk__::typed::Encode for Alpn { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Alpn { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 255>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Alpn { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Alpn { fn schema() -> &'static sdk__::schema::Node { &S__Alpn } }
pub static S__Alpn: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 255 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplyConfigurationRequest {
    pub expected_state_revision: u64,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for ApplyConfigurationRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__); sdk__::cbor::write_text(s__, "expected_state_revision"); sdk__::cbor::write_uint(s__, *(&self.expected_state_revision));  } }
impl sdk__::typed::FromValid for ApplyConfigurationRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { expected_state_revision: (v__.get("expected_state_revision")?).as_u64()?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for ApplyConfigurationRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.expected_state_revision); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for ApplyConfigurationRequest { fn schema() -> &'static sdk__::schema::Node { &S__ApplyConfigurationRequest } }
pub static S__ApplyConfigurationRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApplyConfigurationResponse {
    MapError(ApplyConfigurationResponse_MapError),
    MapAppliedValueRevisionStateRevisionTarget(ApplyConfigurationResponse_MapAppliedValueRevisionStateRevisionTarget),
}
impl sdk__::typed::Encode for ApplyConfigurationResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapError(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapAppliedValueRevisionStateRevisionTarget(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ApplyConfigurationResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ApplyConfigurationResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapError(<ApplyConfigurationResponse_MapError as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapAppliedValueRevisionStateRevisionTarget(<ApplyConfigurationResponse_MapAppliedValueRevisionStateRevisionTarget as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ApplyConfigurationResponse { fn wipe(&mut self) { match self { Self::MapError(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapAppliedValueRevisionStateRevisionTarget(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ApplyConfigurationResponse { fn schema() -> &'static sdk__::schema::Node { &S__ApplyConfigurationResponse } }
pub static S__ApplyConfigurationResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__2, &P__6);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplyConfigurationResponse_MapError {
    pub error: Error,
}
impl sdk__::typed::Encode for ApplyConfigurationResponse_MapError { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "error"); sdk__::typed::Encode::encode(&self.error, s__);  } }
impl sdk__::typed::FromValid for ApplyConfigurationResponse_MapError { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { error: <Error as sdk__::typed::FromValid>::from_valid(v__.get("error")?)?, }) } }
impl sdk__::wipe::Wipe for ApplyConfigurationResponse_MapError { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.error); } }
impl sdk__::typed::Typed for ApplyConfigurationResponse_MapError { fn schema() -> &'static sdk__::schema::Node { &S__ApplyConfigurationResponse_MapError } }
static S__ApplyConfigurationResponse_MapError: sdk__::schema::Node = sdk__::schema::Node::Map(&F__7);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplyConfigurationResponse_MapAppliedValueRevisionStateRevisionTarget {
    pub applied_value_revision: u64,
    pub state_revision: u64,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for ApplyConfigurationResponse_MapAppliedValueRevisionStateRevisionTarget { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__); sdk__::cbor::write_text(s__, "state_revision"); sdk__::cbor::write_uint(s__, *(&self.state_revision)); sdk__::cbor::write_text(s__, "applied_value_revision"); sdk__::cbor::write_uint(s__, *(&self.applied_value_revision));  } }
impl sdk__::typed::FromValid for ApplyConfigurationResponse_MapAppliedValueRevisionStateRevisionTarget { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { applied_value_revision: (v__.get("applied_value_revision")?).as_u64()?, state_revision: (v__.get("state_revision")?).as_u64()?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for ApplyConfigurationResponse_MapAppliedValueRevisionStateRevisionTarget { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.applied_value_revision); sdk__::wipe::Wipe::wipe(&mut self.state_revision); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for ApplyConfigurationResponse_MapAppliedValueRevisionStateRevisionTarget { fn schema() -> &'static sdk__::schema::Node { &S__ApplyConfigurationResponse_MapAppliedValueRevisionStateRevisionTarget } }
static S__ApplyConfigurationResponse_MapAppliedValueRevisionStateRevisionTarget: sdk__::schema::Node = sdk__::schema::Node::Map(&F__8);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseRouteRequest {
    pub reason: ::core::option::Option<Reason>,
    pub route: super::super::logos::runtime::RouteId,
}
impl sdk__::typed::Encode for CloseRouteRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.reason.is_some())); sdk__::cbor::write_text(s__, "route"); sdk__::typed::Encode::encode(&self.route, s__); if let ::core::option::Option::Some(x1__) = &self.reason { sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for CloseRouteRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { reason: match v__.get("reason") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Reason as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, route: <super::super::logos::runtime::RouteId as sdk__::typed::FromValid>::from_valid(v__.get("route")?)?, }) } }
impl sdk__::wipe::Wipe for CloseRouteRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.reason { sdk__::wipe::Wipe::wipe(x1__); } self.reason = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.route); } }
impl sdk__::typed::Typed for CloseRouteRequest { fn schema() -> &'static sdk__::schema::Node { &S__CloseRouteRequest } }
pub static S__CloseRouteRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__9);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseRouteResponse {
    pub route: super::super::logos::runtime::RouteId,
    pub state: RouteState,
}
impl sdk__::typed::Encode for CloseRouteResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "route"); sdk__::typed::Encode::encode(&self.route, s__); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__);  } }
impl sdk__::typed::FromValid for CloseRouteResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { route: <super::super::logos::runtime::RouteId as sdk__::typed::FromValid>::from_valid(v__.get("route")?)?, state: <RouteState as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, }) } }
impl sdk__::wipe::Wipe for CloseRouteResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.route); sdk__::wipe::Wipe::wipe(&mut self.state); } }
impl sdk__::typed::Typed for CloseRouteResponse { fn schema() -> &'static sdk__::schema::Node { &S__CloseRouteResponse } }
pub static S__CloseRouteResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__10);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigurationStateChangedEvent {
    pub state: super::super::logos::module_configuration::ConfigurationStateSummary,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for ConfigurationStateChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__);  } }
impl sdk__::typed::FromValid for ConfigurationStateChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { state: <super::super::logos::module_configuration::ConfigurationStateSummary as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for ConfigurationStateChangedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.state); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for ConfigurationStateChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__ConfigurationStateChangedEvent } }
impl sdk__::provider::Event for ConfigurationStateChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"logos.runtime_control.configuration_state_changed_event"; }
pub static S__ConfigurationStateChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__11);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateModuleRequest {
    pub module: super::super::logos::runtime::ModuleName,
    pub request_key: sdk__::typed::BoundedText<1, 128>,
}
impl sdk__::typed::Encode for CreateModuleRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); sdk__::cbor::write_text(s__, "request_key"); sdk__::cbor::write_text(s__, (&self.request_key).as_str());  } }
impl sdk__::typed::FromValid for CreateModuleRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, request_key: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("request_key")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for CreateModuleRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.module); sdk__::wipe::Wipe::wipe(&mut self.request_key); } }
impl sdk__::typed::Typed for CreateModuleRequest { fn schema() -> &'static sdk__::schema::Node { &S__CreateModuleRequest } }
pub static S__CreateModuleRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__13);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CreateModuleResponse {
    MapError(CreateModuleResponse_MapError),
    MapInstanceModule(CreateModuleResponse_MapInstanceModule),
}
impl sdk__::typed::Encode for CreateModuleResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapError(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapInstanceModule(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for CreateModuleResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__CreateModuleResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapError(<CreateModuleResponse_MapError as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapInstanceModule(<CreateModuleResponse_MapInstanceModule as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for CreateModuleResponse { fn wipe(&mut self) { match self { Self::MapError(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapInstanceModule(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for CreateModuleResponse { fn schema() -> &'static sdk__::schema::Node { &S__CreateModuleResponse } }
pub static S__CreateModuleResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__14, &P__18);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateModuleResponse_MapError {
    pub error: Error,
}
impl sdk__::typed::Encode for CreateModuleResponse_MapError { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "error"); sdk__::typed::Encode::encode(&self.error, s__);  } }
impl sdk__::typed::FromValid for CreateModuleResponse_MapError { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { error: <Error as sdk__::typed::FromValid>::from_valid(v__.get("error")?)?, }) } }
impl sdk__::wipe::Wipe for CreateModuleResponse_MapError { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.error); } }
impl sdk__::typed::Typed for CreateModuleResponse_MapError { fn schema() -> &'static sdk__::schema::Node { &S__CreateModuleResponse_MapError } }
static S__CreateModuleResponse_MapError: sdk__::schema::Node = sdk__::schema::Node::Map(&F__19);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateModuleResponse_MapInstanceModule {
    pub instance: super::super::logos::runtime::ModuleInstanceId,
    pub module: super::super::logos::runtime::ModuleName,
}
impl sdk__::typed::Encode for CreateModuleResponse_MapInstanceModule { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(&self.instance, s__);  } }
impl sdk__::typed::FromValid for CreateModuleResponse_MapInstanceModule { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { instance: <super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(v__.get("instance")?)?, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, }) } }
impl sdk__::wipe::Wipe for CreateModuleResponse_MapInstanceModule { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.instance); sdk__::wipe::Wipe::wipe(&mut self.module); } }
impl sdk__::typed::Typed for CreateModuleResponse_MapInstanceModule { fn schema() -> &'static sdk__::schema::Node { &S__CreateModuleResponse_MapInstanceModule } }
static S__CreateModuleResponse_MapInstanceModule: sdk__::schema::Node = sdk__::schema::Node::Map(&F__20);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor(pub sdk__::typed::BoundedText<1, 512>);
impl sdk__::typed::Encode for Cursor { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Cursor { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 512>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Cursor { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Cursor { fn schema() -> &'static sdk__::schema::Node { &S__Cursor } }
pub static S__Cursor: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 512 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionId(pub sdk__::typed::BoundedText<1, 128>);
impl sdk__::typed::Encode for DecisionId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for DecisionId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for DecisionId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for DecisionId { fn schema() -> &'static sdk__::schema::Node { &S__DecisionId } }
pub static S__DecisionId: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescribeProviderRequest {
    pub provider: super::super::logos::runtime::ModuleProviderAddress,
}
impl sdk__::typed::Encode for DescribeProviderRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(&self.provider, s__);  } }
impl sdk__::typed::FromValid for DescribeProviderRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { provider: <super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(v__.get("provider")?)?, }) } }
impl sdk__::wipe::Wipe for DescribeProviderRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.provider); } }
impl sdk__::typed::Typed for DescribeProviderRequest { fn schema() -> &'static sdk__::schema::Node { &S__DescribeProviderRequest } }
pub static S__DescribeProviderRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__21);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescribeProviderResponse {
    pub provider: super::super::logos::runtime::ModuleProviderAddress,
    pub surface: sdk__::typed::BoundedBytes<1, 8388608>,
}
impl sdk__::typed::Encode for DescribeProviderResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "surface"); sdk__::cbor::write_bytes(s__, (&self.surface).as_bytes()); sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(&self.provider, s__);  } }
impl sdk__::typed::FromValid for DescribeProviderResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { provider: <super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(v__.get("provider")?)?, surface: <sdk__::typed::BoundedBytes<1, 8388608>>::new((v__.get("surface")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for DescribeProviderResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.provider); sdk__::wipe::Wipe::wipe(&mut self.surface); } }
impl sdk__::typed::Typed for DescribeProviderResponse { fn schema() -> &'static sdk__::schema::Node { &S__DescribeProviderResponse } }
pub static S__DescribeProviderResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__23);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub code: ErrorCode,
    pub current_revision: ::core::option::Option<u64>,
}
impl sdk__::typed::Encode for Error { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.current_revision.is_some())); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); if let ::core::option::Option::Some(x1__) = &self.current_revision { sdk__::cbor::write_text(s__, "current_revision"); sdk__::cbor::write_uint(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for Error { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <ErrorCode as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, current_revision: match v__.get("current_revision") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Error { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); if let ::core::option::Option::Some(x1__) = &mut self.current_revision { sdk__::wipe::Wipe::wipe(x1__); } self.current_revision = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Error { fn schema() -> &'static sdk__::schema::Node { &S__Error } }
pub static S__Error: sdk__::schema::Node = sdk__::schema::Node::Map(&F__24);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorCode {
    StaleRevision,
    ConfigurationRejected,
    DeclarationUnavailable,
}
impl sdk__::typed::Encode for ErrorCode { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::StaleRevision => { sdk__::cbor::write_text(s__, "stale-revision"); } Self::ConfigurationRejected => { sdk__::cbor::write_text(s__, "configuration-rejected"); } Self::DeclarationUnavailable => { sdk__::cbor::write_text(s__, "declaration-unavailable"); } } } }
impl sdk__::typed::FromValid for ErrorCode { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ErrorCode, v__)? { 0 => ::core::option::Option::Some(Self::StaleRevision), 1 => ::core::option::Option::Some(Self::ConfigurationRejected), 2 => ::core::option::Option::Some(Self::DeclarationUnavailable), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ErrorCode { fn wipe(&mut self) { match self { Self::StaleRevision => {} Self::ConfigurationRejected => {} Self::DeclarationUnavailable => {} }} }
impl sdk__::typed::Typed for ErrorCode { fn schema() -> &'static sdk__::schema::Node { &S__ErrorCode } }
pub static S__ErrorCode: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__28, &P__33);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EstablishRouteRequest {
    pub access: RouteAccess,
    pub cardinality: ProviderRequirementCardinality,
    pub contract: sdk__::common::logos::SchemaCommitment,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
    pub request_key: sdk__::typed::BoundedText<1, 128>,
}
impl sdk__::typed::Encode for EstablishRouteRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize + usize::from(self.provider.is_some())); sdk__::cbor::write_text(s__, "access"); sdk__::typed::Encode::encode(&self.access, s__); sdk__::cbor::write_text(s__, "contract"); sdk__::typed::Encode::encode(&self.contract, s__); if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "cardinality"); sdk__::typed::Encode::encode(&self.cardinality, s__); sdk__::cbor::write_text(s__, "request_key"); sdk__::cbor::write_text(s__, (&self.request_key).as_str());  } }
impl sdk__::typed::FromValid for EstablishRouteRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { access: <RouteAccess as sdk__::typed::FromValid>::from_valid(v__.get("access")?)?, cardinality: <ProviderRequirementCardinality as sdk__::typed::FromValid>::from_valid(v__.get("cardinality")?)?, contract: <sdk__::common::logos::SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("contract")?)?, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, request_key: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("request_key")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for EstablishRouteRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.access); sdk__::wipe::Wipe::wipe(&mut self.cardinality); sdk__::wipe::Wipe::wipe(&mut self.contract); if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.request_key); } }
impl sdk__::typed::Typed for EstablishRouteRequest { fn schema() -> &'static sdk__::schema::Node { &S__EstablishRouteRequest } }
pub static S__EstablishRouteRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__35);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EstablishRouteResponse {
    pub continuations: ::std::vec::Vec<RouteContinuation>,
    pub partial: bool,
    pub routes: ::std::vec::Vec<RouteRecord>,
}
impl sdk__::typed::Encode for EstablishRouteResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "routes"); { let l1__ = &self.routes; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "partial"); sdk__::cbor::write_bool(s__, *(&self.partial)); sdk__::cbor::write_text(s__, "continuations"); { let l1__ = &self.continuations; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for EstablishRouteResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { continuations: { let xs1__ = (v__.get("continuations")?).as_array()?; let mut o1__: ::std::vec::Vec<RouteContinuation> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<RouteContinuation as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, partial: (v__.get("partial")?).as_bool()?, routes: { let xs1__ = (v__.get("routes")?).as_array()?; let mut o1__: ::std::vec::Vec<RouteRecord> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<RouteRecord as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for EstablishRouteResponse { fn wipe(&mut self) { { let l1__ = &mut self.continuations; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.partial); { let l1__ = &mut self.routes; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for EstablishRouteResponse { fn schema() -> &'static sdk__::schema::Node { &S__EstablishRouteResponse } }
pub static S__EstablishRouteResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__38);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionSelection {
    pub implementation: ExecutionSelection_Implementation,
    pub package: ::core::option::Option<ExecutionSelection_Package>,
    pub signer: ::core::option::Option<ExecutionSelection_Signer>,
}
impl sdk__::typed::Encode for ExecutionSelection { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.package.is_some()) + usize::from(self.signer.is_some())); if let ::core::option::Option::Some(x1__) = &self.signer { sdk__::cbor::write_text(s__, "signer"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.package { sdk__::cbor::write_text(s__, "package"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "implementation"); sdk__::typed::Encode::encode(&self.implementation, s__);  } }
impl sdk__::typed::FromValid for ExecutionSelection { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { implementation: <ExecutionSelection_Implementation as sdk__::typed::FromValid>::from_valid(v__.get("implementation")?)?, package: match v__.get("package") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ExecutionSelection_Package as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, signer: match v__.get("signer") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ExecutionSelection_Signer as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ExecutionSelection { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.implementation); if let ::core::option::Option::Some(x1__) = &mut self.package { sdk__::wipe::Wipe::wipe(x1__); } self.package = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.signer { sdk__::wipe::Wipe::wipe(x1__); } self.signer = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ExecutionSelection { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionSelection } }
pub static S__ExecutionSelection: sdk__::schema::Node = sdk__::schema::Node::Map(&F__39);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionSelection_Implementation {
    DirectStatic(ExecutionSelection_Implementation_DirectStatic),
    DirectDynamic(ExecutionSelection_Implementation_DirectDynamic),
    ImplementationSpecific(ExecutionSelection_Implementation_ImplementationSpecific),
    HostedDynamic(ExecutionSelection_Implementation_HostedDynamic),
}
impl sdk__::typed::Encode for ExecutionSelection_Implementation { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::DirectStatic(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::DirectDynamic(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::ImplementationSpecific(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::HostedDynamic(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ExecutionSelection_Implementation { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ExecutionSelection_Implementation, v__)? { 0 => ::core::option::Option::Some(Self::DirectStatic(<ExecutionSelection_Implementation_DirectStatic as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::DirectDynamic(<ExecutionSelection_Implementation_DirectDynamic as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::ImplementationSpecific(<ExecutionSelection_Implementation_ImplementationSpecific as sdk__::typed::FromValid>::from_valid(v__)?)), 3 => ::core::option::Option::Some(Self::HostedDynamic(<ExecutionSelection_Implementation_HostedDynamic as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ExecutionSelection_Implementation { fn wipe(&mut self) { match self { Self::DirectStatic(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::DirectDynamic(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::ImplementationSpecific(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::HostedDynamic(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ExecutionSelection_Implementation { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionSelection_Implementation } }
static S__ExecutionSelection_Implementation: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__40, &P__50);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionSelection_Implementation_DirectStatic {
}
impl sdk__::typed::Encode for ExecutionSelection_Implementation_DirectStatic { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "strategy"); sdk__::cbor::write_text(s__, "direct_static");  } }
impl sdk__::typed::FromValid for ExecutionSelection_Implementation_DirectStatic { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ExecutionSelection_Implementation_DirectStatic { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ExecutionSelection_Implementation_DirectStatic { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionSelection_Implementation_DirectStatic } }
static S__ExecutionSelection_Implementation_DirectStatic: sdk__::schema::Node = sdk__::schema::Node::Map(&F__52);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionSelection_Implementation_DirectDynamic {
}
impl sdk__::typed::Encode for ExecutionSelection_Implementation_DirectDynamic { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "strategy"); sdk__::cbor::write_text(s__, "direct_dynamic");  } }
impl sdk__::typed::FromValid for ExecutionSelection_Implementation_DirectDynamic { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ExecutionSelection_Implementation_DirectDynamic { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ExecutionSelection_Implementation_DirectDynamic { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionSelection_Implementation_DirectDynamic } }
static S__ExecutionSelection_Implementation_DirectDynamic: sdk__::schema::Node = sdk__::schema::Node::Map(&F__54);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionSelection_Implementation_ImplementationSpecific {
}
impl sdk__::typed::Encode for ExecutionSelection_Implementation_ImplementationSpecific { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "strategy"); sdk__::cbor::write_text(s__, "implementation-specific");  } }
impl sdk__::typed::FromValid for ExecutionSelection_Implementation_ImplementationSpecific { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ExecutionSelection_Implementation_ImplementationSpecific { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ExecutionSelection_Implementation_ImplementationSpecific { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionSelection_Implementation_ImplementationSpecific } }
static S__ExecutionSelection_Implementation_ImplementationSpecific: sdk__::schema::Node = sdk__::schema::Node::Map(&F__56);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionSelection_Implementation_HostedDynamic {
    pub placement: ExecutionSelection_Implementation_HostedDynamic_Placement,
}
impl sdk__::typed::Encode for ExecutionSelection_Implementation_HostedDynamic { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "strategy"); sdk__::cbor::write_text(s__, "hosted_dynamic"); sdk__::cbor::write_text(s__, "placement"); sdk__::typed::Encode::encode(&self.placement, s__);  } }
impl sdk__::typed::FromValid for ExecutionSelection_Implementation_HostedDynamic { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { placement: <ExecutionSelection_Implementation_HostedDynamic_Placement as sdk__::typed::FromValid>::from_valid(v__.get("placement")?)?, }) } }
impl sdk__::wipe::Wipe for ExecutionSelection_Implementation_HostedDynamic { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.placement); } }
impl sdk__::typed::Typed for ExecutionSelection_Implementation_HostedDynamic { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionSelection_Implementation_HostedDynamic } }
static S__ExecutionSelection_Implementation_HostedDynamic: sdk__::schema::Node = sdk__::schema::Node::Map(&F__58);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionSelection_Implementation_HostedDynamic_Placement {
    Process,
    Sandbox,
    Container,
}
impl sdk__::typed::Encode for ExecutionSelection_Implementation_HostedDynamic_Placement { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Process => { sdk__::cbor::write_text(s__, "process"); } Self::Sandbox => { sdk__::cbor::write_text(s__, "sandbox"); } Self::Container => { sdk__::cbor::write_text(s__, "container"); } } } }
impl sdk__::typed::FromValid for ExecutionSelection_Implementation_HostedDynamic_Placement { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ExecutionSelection_Implementation_HostedDynamic_Placement, v__)? { 0 => ::core::option::Option::Some(Self::Process), 1 => ::core::option::Option::Some(Self::Sandbox), 2 => ::core::option::Option::Some(Self::Container), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ExecutionSelection_Implementation_HostedDynamic_Placement { fn wipe(&mut self) { match self { Self::Process => {} Self::Sandbox => {} Self::Container => {} }} }
impl sdk__::typed::Typed for ExecutionSelection_Implementation_HostedDynamic_Placement { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionSelection_Implementation_HostedDynamic_Placement } }
static S__ExecutionSelection_Implementation_HostedDynamic_Placement: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__62, &P__67);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionSelection_Package {
    pub package: sdk__::typed::BoundedText<1, 128>,
    pub version: sdk__::typed::BoundedText<1, 128>,
}
impl sdk__::typed::Encode for ExecutionSelection_Package { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "package"); sdk__::cbor::write_text(s__, (&self.package).as_str()); sdk__::cbor::write_text(s__, "version"); sdk__::cbor::write_text(s__, (&self.version).as_str());  } }
impl sdk__::typed::FromValid for ExecutionSelection_Package { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { package: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("package")?).as_str()?).ok()?, version: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("version")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ExecutionSelection_Package { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.package); sdk__::wipe::Wipe::wipe(&mut self.version); } }
impl sdk__::typed::Typed for ExecutionSelection_Package { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionSelection_Package } }
static S__ExecutionSelection_Package: sdk__::schema::Node = sdk__::schema::Node::Map(&F__70);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionSelection_Signer {
    pub public_key: [u8; 48],
}
impl sdk__::typed::Encode for ExecutionSelection_Signer { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "profile"); sdk__::cbor::write_text(s__, "logos.package-signing.cose-sign1-slh-dsa-sha2-192s"); sdk__::cbor::write_text(s__, "public_key"); sdk__::cbor::write_bytes(s__, &self.public_key);  } }
impl sdk__::typed::FromValid for ExecutionSelection_Signer { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { public_key: <[u8; 48]>::try_from((v__.get("public_key")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ExecutionSelection_Signer { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.public_key); } }
impl sdk__::typed::Typed for ExecutionSelection_Signer { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionSelection_Signer } }
static S__ExecutionSelection_Signer: sdk__::schema::Node = sdk__::schema::Node::Map(&F__73);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionState {
    pub intent: ExecutionState_Intent,
    pub intent_revision: ::core::option::Option<u64>,
    pub revision: u64,
}
impl sdk__::typed::Encode for ExecutionState { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.intent_revision.is_some())); sdk__::cbor::write_text(s__, "intent"); sdk__::typed::Encode::encode(&self.intent, s__); sdk__::cbor::write_text(s__, "revision"); sdk__::cbor::write_uint(s__, *(&self.revision)); if let ::core::option::Option::Some(x1__) = &self.intent_revision { sdk__::cbor::write_text(s__, "intent_revision"); sdk__::cbor::write_uint(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for ExecutionState { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { intent: <ExecutionState_Intent as sdk__::typed::FromValid>::from_valid(v__.get("intent")?)?, intent_revision: match v__.get("intent_revision") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, revision: (v__.get("revision")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ExecutionState { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.intent); if let ::core::option::Option::Some(x1__) = &mut self.intent_revision { sdk__::wipe::Wipe::wipe(x1__); } self.intent_revision = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.revision); } }
impl sdk__::typed::Typed for ExecutionState { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionState } }
pub static S__ExecutionState: sdk__::schema::Node = sdk__::schema::Node::Map(&F__74);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionState_Intent {
    Stopped,
    Requested,
    Uninitialized,
}
impl sdk__::typed::Encode for ExecutionState_Intent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Stopped => { sdk__::cbor::write_text(s__, "stopped"); } Self::Requested => { sdk__::cbor::write_text(s__, "requested"); } Self::Uninitialized => { sdk__::cbor::write_text(s__, "uninitialized"); } } } }
impl sdk__::typed::FromValid for ExecutionState_Intent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ExecutionState_Intent, v__)? { 0 => ::core::option::Option::Some(Self::Stopped), 1 => ::core::option::Option::Some(Self::Requested), 2 => ::core::option::Option::Some(Self::Uninitialized), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ExecutionState_Intent { fn wipe(&mut self) { match self { Self::Stopped => {} Self::Requested => {} Self::Uninitialized => {} }} }
impl sdk__::typed::Typed for ExecutionState_Intent { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionState_Intent } }
static S__ExecutionState_Intent: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__78, &P__83);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionStateChangedEvent {
    pub execution: ExecutionState,
    pub instance: super::super::logos::runtime::ModuleInstanceId,
    pub module: super::super::logos::runtime::ModuleName,
}
impl sdk__::typed::Encode for ExecutionStateChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(&self.instance, s__); sdk__::cbor::write_text(s__, "execution"); sdk__::typed::Encode::encode(&self.execution, s__);  } }
impl sdk__::typed::FromValid for ExecutionStateChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { execution: <ExecutionState as sdk__::typed::FromValid>::from_valid(v__.get("execution")?)?, instance: <super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(v__.get("instance")?)?, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, }) } }
impl sdk__::wipe::Wipe for ExecutionStateChangedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.execution); sdk__::wipe::Wipe::wipe(&mut self.instance); sdk__::wipe::Wipe::wipe(&mut self.module); } }
impl sdk__::typed::Typed for ExecutionStateChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__ExecutionStateChangedEvent } }
impl sdk__::provider::Event for ExecutionStateChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"logos.runtime_control.execution_state_changed_event"; }
pub static S__ExecutionStateChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__84);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailureCode(pub sdk__::typed::BoundedText<1, 64>);
impl sdk__::typed::Encode for FailureCode { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for FailureCode { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 64>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for FailureCode { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for FailureCode { fn schema() -> &'static sdk__::schema::Node { &S__FailureCode } }
pub static S__FailureCode: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetConfigurationRequest {
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for GetConfigurationRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__);  } }
impl sdk__::typed::FromValid for GetConfigurationRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for GetConfigurationRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for GetConfigurationRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetConfigurationRequest } }
pub static S__GetConfigurationRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__85);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetConfigurationResponse {
    pub state: super::super::logos::module_configuration::ConfigurationState,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for GetConfigurationResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__);  } }
impl sdk__::typed::FromValid for GetConfigurationResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { state: <super::super::logos::module_configuration::ConfigurationState as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for GetConfigurationResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.state); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for GetConfigurationResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetConfigurationResponse } }
pub static S__GetConfigurationResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__86);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetConfigurationSchemaRequest {
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for GetConfigurationSchemaRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__);  } }
impl sdk__::typed::FromValid for GetConfigurationSchemaRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for GetConfigurationSchemaRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for GetConfigurationSchemaRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetConfigurationSchemaRequest } }
pub static S__GetConfigurationSchemaRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__87);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetConfigurationSchemaResponse {
    pub schema: super::super::logos::module_configuration::SchemaBinding,
    pub state_revision: u64,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for GetConfigurationSchemaResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "schema"); sdk__::typed::Encode::encode(&self.schema, s__); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__); sdk__::cbor::write_text(s__, "state_revision"); sdk__::cbor::write_uint(s__, *(&self.state_revision));  } }
impl sdk__::typed::FromValid for GetConfigurationSchemaResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { schema: <super::super::logos::module_configuration::SchemaBinding as sdk__::typed::FromValid>::from_valid(v__.get("schema")?)?, state_revision: (v__.get("state_revision")?).as_u64()?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for GetConfigurationSchemaResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.schema); sdk__::wipe::Wipe::wipe(&mut self.state_revision); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for GetConfigurationSchemaResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetConfigurationSchemaResponse } }
pub static S__GetConfigurationSchemaResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__88);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetConfigurationSummaryRequest {
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for GetConfigurationSummaryRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__);  } }
impl sdk__::typed::FromValid for GetConfigurationSummaryRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for GetConfigurationSummaryRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for GetConfigurationSummaryRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetConfigurationSummaryRequest } }
pub static S__GetConfigurationSummaryRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__89);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetConfigurationSummaryResponse {
    pub state: super::super::logos::module_configuration::ConfigurationStateSummary,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for GetConfigurationSummaryResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__);  } }
impl sdk__::typed::FromValid for GetConfigurationSummaryResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { state: <super::super::logos::module_configuration::ConfigurationStateSummary as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for GetConfigurationSummaryResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.state); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for GetConfigurationSummaryResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetConfigurationSummaryResponse } }
pub static S__GetConfigurationSummaryResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__90);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetExecutionPermissionsRequest {
}
impl sdk__::typed::Encode for GetExecutionPermissionsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for GetExecutionPermissionsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for GetExecutionPermissionsRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for GetExecutionPermissionsRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetExecutionPermissionsRequest } }
pub static S__GetExecutionPermissionsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__91);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetExecutionPermissionsResponse {
    Unavailable(GetExecutionPermissionsResponse_Unavailable),
    Available(GetExecutionPermissionsResponse_Available),
}
impl sdk__::typed::Encode for GetExecutionPermissionsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Available(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetExecutionPermissionsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetExecutionPermissionsResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<GetExecutionPermissionsResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Available(<GetExecutionPermissionsResponse_Available as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetExecutionPermissionsResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Available(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetExecutionPermissionsResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetExecutionPermissionsResponse } }
pub static S__GetExecutionPermissionsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__92, &P__96);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetExecutionPermissionsResponse_Unavailable {
}
impl sdk__::typed::Encode for GetExecutionPermissionsResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for GetExecutionPermissionsResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for GetExecutionPermissionsResponse_Unavailable { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for GetExecutionPermissionsResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__GetExecutionPermissionsResponse_Unavailable } }
static S__GetExecutionPermissionsResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__98);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetExecutionPermissionsResponse_Available {
    pub permissions: ::std::vec::Vec<PermissionSetting>,
}
impl sdk__::typed::Encode for GetExecutionPermissionsResponse_Available { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "available"); sdk__::cbor::write_text(s__, "permissions"); { let l1__ = &self.permissions; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for GetExecutionPermissionsResponse_Available { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { permissions: { let xs1__ = (v__.get("permissions")?).as_array()?; let mut o1__: ::std::vec::Vec<PermissionSetting> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<PermissionSetting as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for GetExecutionPermissionsResponse_Available { fn wipe(&mut self) { { let l1__ = &mut self.permissions; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for GetExecutionPermissionsResponse_Available { fn schema() -> &'static sdk__::schema::Node { &S__GetExecutionPermissionsResponse_Available } }
static S__GetExecutionPermissionsResponse_Available: sdk__::schema::Node = sdk__::schema::Node::Map(&F__101);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetExecutionSummaryRequest {
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for GetExecutionSummaryRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__);  } }
impl sdk__::typed::FromValid for GetExecutionSummaryRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for GetExecutionSummaryRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for GetExecutionSummaryRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetExecutionSummaryRequest } }
pub static S__GetExecutionSummaryRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__102);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetExecutionSummaryResponse {
    pub execution: ExecutionState,
    pub failure: ::core::option::Option<FailureCode>,
    pub realization: GetExecutionSummaryResponse_Realization,
    pub selection: ::core::option::Option<ExecutionSelection>,
    pub state: State,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for GetExecutionSummaryResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize + usize::from(self.failure.is_some()) + usize::from(self.selection.is_some())); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__); if let ::core::option::Option::Some(x1__) = &self.failure { sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "execution"); sdk__::typed::Encode::encode(&self.execution, s__); if let ::core::option::Option::Some(x1__) = &self.selection { sdk__::cbor::write_text(s__, "selection"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "realization"); sdk__::typed::Encode::encode(&self.realization, s__);  } }
impl sdk__::typed::FromValid for GetExecutionSummaryResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { execution: <ExecutionState as sdk__::typed::FromValid>::from_valid(v__.get("execution")?)?, failure: match v__.get("failure") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<FailureCode as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, realization: <GetExecutionSummaryResponse_Realization as sdk__::typed::FromValid>::from_valid(v__.get("realization")?)?, selection: match v__.get("selection") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ExecutionSelection as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, state: <State as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for GetExecutionSummaryResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.execution); if let ::core::option::Option::Some(x1__) = &mut self.failure { sdk__::wipe::Wipe::wipe(x1__); } self.failure = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.realization); if let ::core::option::Option::Some(x1__) = &mut self.selection { sdk__::wipe::Wipe::wipe(x1__); } self.selection = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.state); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for GetExecutionSummaryResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetExecutionSummaryResponse } }
pub static S__GetExecutionSummaryResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__103);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetExecutionSummaryResponse_Realization {
    Absent,
    Current,
    Unknown,
}
impl sdk__::typed::Encode for GetExecutionSummaryResponse_Realization { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Absent => { sdk__::cbor::write_text(s__, "absent"); } Self::Current => { sdk__::cbor::write_text(s__, "current"); } Self::Unknown => { sdk__::cbor::write_text(s__, "unknown"); } } } }
impl sdk__::typed::FromValid for GetExecutionSummaryResponse_Realization { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetExecutionSummaryResponse_Realization, v__)? { 0 => ::core::option::Option::Some(Self::Absent), 1 => ::core::option::Option::Some(Self::Current), 2 => ::core::option::Option::Some(Self::Unknown), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetExecutionSummaryResponse_Realization { fn wipe(&mut self) { match self { Self::Absent => {} Self::Current => {} Self::Unknown => {} }} }
impl sdk__::typed::Typed for GetExecutionSummaryResponse_Realization { fn schema() -> &'static sdk__::schema::Node { &S__GetExecutionSummaryResponse_Realization } }
static S__GetExecutionSummaryResponse_Realization: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__107, &P__112);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetPermissionSettingsRequest {
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for GetPermissionSettingsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__);  } }
impl sdk__::typed::FromValid for GetPermissionSettingsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for GetPermissionSettingsRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for GetPermissionSettingsRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetPermissionSettingsRequest } }
pub static S__GetPermissionSettingsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__113);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetPermissionSettingsResponse {
    pub state: PermissionSettingsState,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for GetPermissionSettingsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__);  } }
impl sdk__::typed::FromValid for GetPermissionSettingsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { state: <PermissionSettingsState as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for GetPermissionSettingsResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.state); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for GetPermissionSettingsResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetPermissionSettingsResponse } }
pub static S__GetPermissionSettingsResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__114);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetReadinessRequest {
    pub instance: ::core::option::Option<super::super::logos::runtime::ModuleInstanceId>,
    pub module: super::super::logos::runtime::ModuleName,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
}
impl sdk__::typed::Encode for GetReadinessRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.instance.is_some()) + usize::from(self.provider.is_some())); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); if let ::core::option::Option::Some(x1__) = &self.instance { sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for GetReadinessRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { instance: match v__.get("instance") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for GetReadinessRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.instance { sdk__::wipe::Wipe::wipe(x1__); } self.instance = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.module); if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; } }
impl sdk__::typed::Typed for GetReadinessRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetReadinessRequest } }
pub static S__GetReadinessRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__115);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetReadinessResponse {
    pub execution: ::core::option::Option<ExecutionState>,
    pub failure: ::core::option::Option<FailureCode>,
    pub instance: ::core::option::Option<super::super::logos::runtime::ModuleInstanceId>,
    pub module: super::super::logos::runtime::ModuleName,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
    pub reason: ::core::option::Option<Reason>,
    pub state: State,
}
impl sdk__::typed::Encode for GetReadinessResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.execution.is_some()) + usize::from(self.failure.is_some()) + usize::from(self.instance.is_some()) + usize::from(self.provider.is_some()) + usize::from(self.reason.is_some())); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); if let ::core::option::Option::Some(x1__) = &self.reason { sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.failure { sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.instance { sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.execution { sdk__::cbor::write_text(s__, "execution"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for GetReadinessResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { execution: match v__.get("execution") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ExecutionState as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, failure: match v__.get("failure") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<FailureCode as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, instance: match v__.get("instance") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, reason: match v__.get("reason") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Reason as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, state: <State as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, }) } }
impl sdk__::wipe::Wipe for GetReadinessResponse { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.execution { sdk__::wipe::Wipe::wipe(x1__); } self.execution = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.failure { sdk__::wipe::Wipe::wipe(x1__); } self.failure = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.instance { sdk__::wipe::Wipe::wipe(x1__); } self.instance = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.module); if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.reason { sdk__::wipe::Wipe::wipe(x1__); } self.reason = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.state); } }
impl sdk__::typed::Typed for GetReadinessResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetReadinessResponse } }
pub static S__GetReadinessResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__116);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetSelfRequest {
}
impl sdk__::typed::Encode for GetSelfRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for GetSelfRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for GetSelfRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for GetSelfRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetSelfRequest } }
pub static S__GetSelfRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__117);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetSelfResponse {
    pub consumer: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for GetSelfResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "consumer"); sdk__::typed::Encode::encode(&self.consumer, s__);  } }
impl sdk__::typed::FromValid for GetSelfResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { consumer: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("consumer")?)?, }) } }
impl sdk__::wipe::Wipe for GetSelfResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.consumer); } }
impl sdk__::typed::Typed for GetSelfResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetSelfResponse } }
pub static S__GetSelfResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__118);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostName(pub sdk__::typed::BoundedText<1, 255>);
impl sdk__::typed::Encode for HostName { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for HostName { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 255>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for HostName { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for HostName { fn schema() -> &'static sdk__::schema::Node { &S__HostName } }
pub static S__HostName: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 255 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InventoryChangedEvent {
    pub collection: InventoryCollection,
}
impl sdk__::typed::Encode for InventoryChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "collection"); sdk__::typed::Encode::encode(&self.collection, s__);  } }
impl sdk__::typed::FromValid for InventoryChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { collection: <InventoryCollection as sdk__::typed::FromValid>::from_valid(v__.get("collection")?)?, }) } }
impl sdk__::wipe::Wipe for InventoryChangedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.collection); } }
impl sdk__::typed::Typed for InventoryChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__InventoryChangedEvent } }
impl sdk__::provider::Event for InventoryChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"logos.runtime_control.inventory_changed_event"; }
pub static S__InventoryChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__119);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InventoryCollection {
    Routes,
    Modules,
    ProviderExports,
    RemoteListeners,
}
impl sdk__::typed::Encode for InventoryCollection { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Routes => { sdk__::cbor::write_text(s__, "routes"); } Self::Modules => { sdk__::cbor::write_text(s__, "modules"); } Self::ProviderExports => { sdk__::cbor::write_text(s__, "provider-exports"); } Self::RemoteListeners => { sdk__::cbor::write_text(s__, "remote-listeners"); } } } }
impl sdk__::typed::FromValid for InventoryCollection { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__InventoryCollection, v__)? { 0 => ::core::option::Option::Some(Self::Routes), 1 => ::core::option::Option::Some(Self::Modules), 2 => ::core::option::Option::Some(Self::ProviderExports), 3 => ::core::option::Option::Some(Self::RemoteListeners), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for InventoryCollection { fn wipe(&mut self) { match self { Self::Routes => {} Self::Modules => {} Self::ProviderExports => {} Self::RemoteListeners => {} }} }
impl sdk__::typed::Typed for InventoryCollection { fn schema() -> &'static sdk__::schema::Node { &S__InventoryCollection } }
pub static S__InventoryCollection: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__124, &P__130);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvocationDescriptor {
    Arm0(InvocationDescriptor_Arm0),
    Arm1(InvocationDescriptor_Arm1),
}
impl sdk__::typed::Encode for InvocationDescriptor { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Arm0(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Arm1(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for InvocationDescriptor { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__InvocationDescriptor, v__)? { 0 => ::core::option::Option::Some(Self::Arm0(<InvocationDescriptor_Arm0 as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Arm1(<InvocationDescriptor_Arm1 as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for InvocationDescriptor { fn wipe(&mut self) { match self { Self::Arm0(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Arm1(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for InvocationDescriptor { fn schema() -> &'static sdk__::schema::Node { &S__InvocationDescriptor } }
pub static S__InvocationDescriptor: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__131, &P__135);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvocationDescriptor_Arm0 {
    pub path: Path,
    pub ticket: [u8; 32],
}
impl sdk__::typed::Encode for InvocationDescriptor_Arm0 { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "local-transport"); sdk__::cbor::write_text(s__, "path"); sdk__::typed::Encode::encode(&self.path, s__); sdk__::cbor::write_text(s__, "ticket"); sdk__::cbor::write_bytes(s__, &self.ticket); sdk__::cbor::write_text(s__, "profile"); sdk__::cbor::write_text(s__, "logos.local.unix-stream");  } }
impl sdk__::typed::FromValid for InvocationDescriptor_Arm0 { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { path: <Path as sdk__::typed::FromValid>::from_valid(v__.get("path")?)?, ticket: <[u8; 32]>::try_from((v__.get("ticket")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for InvocationDescriptor_Arm0 { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.path); sdk__::wipe::Wipe::wipe(&mut self.ticket); } }
impl sdk__::typed::Typed for InvocationDescriptor_Arm0 { fn schema() -> &'static sdk__::schema::Node { &S__InvocationDescriptor_Arm0 } }
static S__InvocationDescriptor_Arm0: sdk__::schema::Node = sdk__::schema::Node::Map(&F__139);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvocationDescriptor_Arm1 {
    pub endpoint: RemoteListenerAddress,
    pub provider: super::super::logos::runtime::ModuleProviderId,
    pub runtime: super::super::logos::runtime::RuntimeInstanceId,
    pub ticket: [u8; 32],
}
impl sdk__::typed::Encode for InvocationDescriptor_Arm1 { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "remote-transport"); sdk__::cbor::write_text(s__, "ticket"); sdk__::cbor::write_bytes(s__, &self.ticket); sdk__::cbor::write_text(s__, "runtime"); sdk__::typed::Encode::encode(&self.runtime, s__); sdk__::cbor::write_text(s__, "endpoint"); sdk__::typed::Encode::encode(&self.endpoint, s__); sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(&self.provider, s__);  } }
impl sdk__::typed::FromValid for InvocationDescriptor_Arm1 { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { endpoint: <RemoteListenerAddress as sdk__::typed::FromValid>::from_valid(v__.get("endpoint")?)?, provider: <super::super::logos::runtime::ModuleProviderId as sdk__::typed::FromValid>::from_valid(v__.get("provider")?)?, runtime: <super::super::logos::runtime::RuntimeInstanceId as sdk__::typed::FromValid>::from_valid(v__.get("runtime")?)?, ticket: <[u8; 32]>::try_from((v__.get("ticket")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for InvocationDescriptor_Arm1 { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.endpoint); sdk__::wipe::Wipe::wipe(&mut self.provider); sdk__::wipe::Wipe::wipe(&mut self.runtime); sdk__::wipe::Wipe::wipe(&mut self.ticket); } }
impl sdk__::typed::Typed for InvocationDescriptor_Arm1 { fn schema() -> &'static sdk__::schema::Node { &S__InvocationDescriptor_Arm1 } }
static S__InvocationDescriptor_Arm1: sdk__::schema::Node = sdk__::schema::Node::Map(&F__142);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListModulesRequest {
    pub cursor: ::core::option::Option<Cursor>,
    pub instance: ::core::option::Option<super::super::logos::runtime::ModuleInstanceId>,
    pub limit: ::core::option::Option<u16>,
    pub module: ::core::option::Option<super::super::logos::runtime::ModuleName>,
}
impl sdk__::typed::Encode for ListModulesRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.cursor.is_some()) + usize::from(self.instance.is_some()) + usize::from(self.limit.is_some()) + usize::from(self.module.is_some())); if let ::core::option::Option::Some(x1__) = &self.limit { sdk__::cbor::write_text(s__, "limit"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } if let ::core::option::Option::Some(x1__) = &self.cursor { sdk__::cbor::write_text(s__, "cursor"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.module { sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.instance { sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ListModulesRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { cursor: match v__.get("cursor") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Cursor as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, instance: match v__.get("instance") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, limit: match v__.get("limit") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u16>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, module: match v__.get("module") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ListModulesRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.cursor { sdk__::wipe::Wipe::wipe(x1__); } self.cursor = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.instance { sdk__::wipe::Wipe::wipe(x1__); } self.instance = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.limit { sdk__::wipe::Wipe::wipe(x1__); } self.limit = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.module { sdk__::wipe::Wipe::wipe(x1__); } self.module = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ListModulesRequest { fn schema() -> &'static sdk__::schema::Node { &S__ListModulesRequest } }
pub static S__ListModulesRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__143);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListModulesResponse {
    pub modules: ::std::vec::Vec<ModuleRecord>,
    pub next_cursor: ::core::option::Option<Cursor>,
}
impl sdk__::typed::Encode for ListModulesResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.next_cursor.is_some())); sdk__::cbor::write_text(s__, "modules"); { let l1__ = &self.modules; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } if let ::core::option::Option::Some(x1__) = &self.next_cursor { sdk__::cbor::write_text(s__, "next_cursor"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ListModulesResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { modules: { let xs1__ = (v__.get("modules")?).as_array()?; let mut o1__: ::std::vec::Vec<ModuleRecord> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<ModuleRecord as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, next_cursor: match v__.get("next_cursor") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Cursor as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ListModulesResponse { fn wipe(&mut self) { { let l1__ = &mut self.modules; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } if let ::core::option::Option::Some(x1__) = &mut self.next_cursor { sdk__::wipe::Wipe::wipe(x1__); } self.next_cursor = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ListModulesResponse { fn schema() -> &'static sdk__::schema::Node { &S__ListModulesResponse } }
pub static S__ListModulesResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__145);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListProviderExportsRequest {
    pub cursor: ::core::option::Option<Cursor>,
    pub limit: ::core::option::Option<u16>,
    pub listener: ::core::option::Option<RemoteListenerAddress>,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
}
impl sdk__::typed::Encode for ListProviderExportsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.cursor.is_some()) + usize::from(self.limit.is_some()) + usize::from(self.listener.is_some()) + usize::from(self.provider.is_some())); if let ::core::option::Option::Some(x1__) = &self.limit { sdk__::cbor::write_text(s__, "limit"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } if let ::core::option::Option::Some(x1__) = &self.cursor { sdk__::cbor::write_text(s__, "cursor"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.listener { sdk__::cbor::write_text(s__, "listener"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ListProviderExportsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { cursor: match v__.get("cursor") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Cursor as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, limit: match v__.get("limit") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u16>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, listener: match v__.get("listener") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<RemoteListenerAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ListProviderExportsRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.cursor { sdk__::wipe::Wipe::wipe(x1__); } self.cursor = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.limit { sdk__::wipe::Wipe::wipe(x1__); } self.limit = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.listener { sdk__::wipe::Wipe::wipe(x1__); } self.listener = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ListProviderExportsRequest { fn schema() -> &'static sdk__::schema::Node { &S__ListProviderExportsRequest } }
pub static S__ListProviderExportsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__146);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListProviderExportsResponse {
    pub exports: ::std::vec::Vec<ProviderExportRecord>,
    pub next_cursor: ::core::option::Option<Cursor>,
}
impl sdk__::typed::Encode for ListProviderExportsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.next_cursor.is_some())); sdk__::cbor::write_text(s__, "exports"); { let l1__ = &self.exports; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } if let ::core::option::Option::Some(x1__) = &self.next_cursor { sdk__::cbor::write_text(s__, "next_cursor"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ListProviderExportsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { exports: { let xs1__ = (v__.get("exports")?).as_array()?; let mut o1__: ::std::vec::Vec<ProviderExportRecord> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<ProviderExportRecord as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, next_cursor: match v__.get("next_cursor") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Cursor as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ListProviderExportsResponse { fn wipe(&mut self) { { let l1__ = &mut self.exports; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } if let ::core::option::Option::Some(x1__) = &mut self.next_cursor { sdk__::wipe::Wipe::wipe(x1__); } self.next_cursor = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ListProviderExportsResponse { fn schema() -> &'static sdk__::schema::Node { &S__ListProviderExportsResponse } }
pub static S__ListProviderExportsResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__148);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRemoteListenersRequest {
    pub cursor: ::core::option::Option<Cursor>,
    pub limit: ::core::option::Option<u16>,
}
impl sdk__::typed::Encode for ListRemoteListenersRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.cursor.is_some()) + usize::from(self.limit.is_some())); if let ::core::option::Option::Some(x1__) = &self.limit { sdk__::cbor::write_text(s__, "limit"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } if let ::core::option::Option::Some(x1__) = &self.cursor { sdk__::cbor::write_text(s__, "cursor"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ListRemoteListenersRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { cursor: match v__.get("cursor") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Cursor as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, limit: match v__.get("limit") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u16>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ListRemoteListenersRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.cursor { sdk__::wipe::Wipe::wipe(x1__); } self.cursor = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.limit { sdk__::wipe::Wipe::wipe(x1__); } self.limit = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ListRemoteListenersRequest { fn schema() -> &'static sdk__::schema::Node { &S__ListRemoteListenersRequest } }
pub static S__ListRemoteListenersRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__149);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRemoteListenersResponse {
    pub listeners: ::std::vec::Vec<RemoteListenerRecord>,
    pub next_cursor: ::core::option::Option<Cursor>,
}
impl sdk__::typed::Encode for ListRemoteListenersResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.next_cursor.is_some())); sdk__::cbor::write_text(s__, "listeners"); { let l1__ = &self.listeners; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } if let ::core::option::Option::Some(x1__) = &self.next_cursor { sdk__::cbor::write_text(s__, "next_cursor"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ListRemoteListenersResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { listeners: { let xs1__ = (v__.get("listeners")?).as_array()?; let mut o1__: ::std::vec::Vec<RemoteListenerRecord> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<RemoteListenerRecord as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, next_cursor: match v__.get("next_cursor") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Cursor as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ListRemoteListenersResponse { fn wipe(&mut self) { { let l1__ = &mut self.listeners; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } if let ::core::option::Option::Some(x1__) = &mut self.next_cursor { sdk__::wipe::Wipe::wipe(x1__); } self.next_cursor = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ListRemoteListenersResponse { fn schema() -> &'static sdk__::schema::Node { &S__ListRemoteListenersResponse } }
pub static S__ListRemoteListenersResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__151);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRoutesRequest {
    pub cursor: ::core::option::Option<Cursor>,
    pub limit: ::core::option::Option<u16>,
    pub module: ::core::option::Option<super::super::logos::runtime::ModuleName>,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
}
impl sdk__::typed::Encode for ListRoutesRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.cursor.is_some()) + usize::from(self.limit.is_some()) + usize::from(self.module.is_some()) + usize::from(self.provider.is_some())); if let ::core::option::Option::Some(x1__) = &self.limit { sdk__::cbor::write_text(s__, "limit"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } if let ::core::option::Option::Some(x1__) = &self.cursor { sdk__::cbor::write_text(s__, "cursor"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.module { sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ListRoutesRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { cursor: match v__.get("cursor") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Cursor as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, limit: match v__.get("limit") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u16>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, module: match v__.get("module") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ListRoutesRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.cursor { sdk__::wipe::Wipe::wipe(x1__); } self.cursor = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.limit { sdk__::wipe::Wipe::wipe(x1__); } self.limit = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.module { sdk__::wipe::Wipe::wipe(x1__); } self.module = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ListRoutesRequest { fn schema() -> &'static sdk__::schema::Node { &S__ListRoutesRequest } }
pub static S__ListRoutesRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__152);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRoutesResponse {
    pub next_cursor: ::core::option::Option<Cursor>,
    pub routes: ::std::vec::Vec<RouteRecord>,
}
impl sdk__::typed::Encode for ListRoutesResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.next_cursor.is_some())); sdk__::cbor::write_text(s__, "routes"); { let l1__ = &self.routes; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } if let ::core::option::Option::Some(x1__) = &self.next_cursor { sdk__::cbor::write_text(s__, "next_cursor"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ListRoutesResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { next_cursor: match v__.get("next_cursor") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Cursor as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, routes: { let xs1__ = (v__.get("routes")?).as_array()?; let mut o1__: ::std::vec::Vec<RouteRecord> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<RouteRecord as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for ListRoutesResponse { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.next_cursor { sdk__::wipe::Wipe::wipe(x1__); } self.next_cursor = ::core::option::Option::None; { let l1__ = &mut self.routes; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for ListRoutesResponse { fn schema() -> &'static sdk__::schema::Node { &S__ListRoutesResponse } }
pub static S__ListRoutesResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__154);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Direct,
    LocalTransport,
    RemoteTransport,
}
impl sdk__::typed::Encode for Mode { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Direct => { sdk__::cbor::write_text(s__, "direct"); } Self::LocalTransport => { sdk__::cbor::write_text(s__, "local-transport"); } Self::RemoteTransport => { sdk__::cbor::write_text(s__, "remote-transport"); } } } }
impl sdk__::typed::FromValid for Mode { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Mode, v__)? { 0 => ::core::option::Option::Some(Self::Direct), 1 => ::core::option::Option::Some(Self::LocalTransport), 2 => ::core::option::Option::Some(Self::RemoteTransport), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Mode { fn wipe(&mut self) { match self { Self::Direct => {} Self::LocalTransport => {} Self::RemoteTransport => {} }} }
impl sdk__::typed::Typed for Mode { fn schema() -> &'static sdk__::schema::Node { &S__Mode } }
pub static S__Mode: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__158, &P__163);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleRecord {
    pub execution: ::core::option::Option<ExecutionState>,
    pub extends: ::core::option::Option<::std::vec::Vec<sdk__::common::logos::SchemaCommitment>>,
    pub failure: ::core::option::Option<FailureCode>,
    pub implements: ::core::option::Option<::std::vec::Vec<sdk__::common::logos::SchemaCommitment>>,
    pub instance: ::core::option::Option<super::super::logos::runtime::ModuleInstanceId>,
    pub mode: Mode,
    pub module: super::super::logos::runtime::ModuleName,
    pub primary_contract: ::core::option::Option<sdk__::common::logos::SchemaCommitment>,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
    pub reason: ::core::option::Option<Reason>,
    pub remote: ::core::option::Option<RemoteProviderTarget>,
    pub state: State,
    pub state_assignment: ::core::option::Option<super::super::logos::runtime::ModuleStateAssignmentId>,
}
impl sdk__::typed::Encode for ModuleRecord { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.execution.is_some()) + usize::from(self.extends.is_some()) + usize::from(self.failure.is_some()) + usize::from(self.implements.is_some()) + usize::from(self.instance.is_some()) + usize::from(self.primary_contract.is_some()) + usize::from(self.provider.is_some()) + usize::from(self.reason.is_some()) + usize::from(self.remote.is_some()) + usize::from(self.state_assignment.is_some())); sdk__::cbor::write_text(s__, "mode"); sdk__::typed::Encode::encode(&self.mode, s__); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); if let ::core::option::Option::Some(x1__) = &self.reason { sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.remote { sdk__::cbor::write_text(s__, "remote"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.extends { sdk__::cbor::write_text(s__, "extends"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::typed::Encode::encode(x2__, s__); } } } if let ::core::option::Option::Some(x1__) = &self.failure { sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.instance { sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.execution { sdk__::cbor::write_text(s__, "execution"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.implements { sdk__::cbor::write_text(s__, "implements"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::typed::Encode::encode(x2__, s__); } } } if let ::core::option::Option::Some(x1__) = &self.primary_contract { sdk__::cbor::write_text(s__, "primary_contract"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.state_assignment { sdk__::cbor::write_text(s__, "state_assignment"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ModuleRecord { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { execution: match v__.get("execution") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ExecutionState as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, extends: match v__.get("extends") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<sdk__::common::logos::SchemaCommitment> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<sdk__::common::logos::SchemaCommitment as sdk__::typed::FromValid>::from_valid(x2__)?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, failure: match v__.get("failure") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<FailureCode as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, implements: match v__.get("implements") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<sdk__::common::logos::SchemaCommitment> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<sdk__::common::logos::SchemaCommitment as sdk__::typed::FromValid>::from_valid(x2__)?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, instance: match v__.get("instance") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, mode: <Mode as sdk__::typed::FromValid>::from_valid(v__.get("mode")?)?, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, primary_contract: match v__.get("primary_contract") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::common::logos::SchemaCommitment as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, reason: match v__.get("reason") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Reason as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, remote: match v__.get("remote") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<RemoteProviderTarget as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, state: <State as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, state_assignment: match v__.get("state_assignment") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleStateAssignmentId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ModuleRecord { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.execution { sdk__::wipe::Wipe::wipe(x1__); } self.execution = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.extends { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.extends = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.failure { sdk__::wipe::Wipe::wipe(x1__); } self.failure = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.implements { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.implements = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.instance { sdk__::wipe::Wipe::wipe(x1__); } self.instance = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.mode); sdk__::wipe::Wipe::wipe(&mut self.module); if let ::core::option::Option::Some(x1__) = &mut self.primary_contract { sdk__::wipe::Wipe::wipe(x1__); } self.primary_contract = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.reason { sdk__::wipe::Wipe::wipe(x1__); } self.reason = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.remote { sdk__::wipe::Wipe::wipe(x1__); } self.remote = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.state); if let ::core::option::Option::Some(x1__) = &mut self.state_assignment { sdk__::wipe::Wipe::wipe(x1__); } self.state_assignment = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ModuleRecord { fn schema() -> &'static sdk__::schema::Node { &S__ModuleRecord } }
pub static S__ModuleRecord: sdk__::schema::Node = sdk__::schema::Node::Map(&F__166);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleStateChangedEvent {
    pub failure: ::core::option::Option<FailureCode>,
    pub instance: ::core::option::Option<super::super::logos::runtime::ModuleInstanceId>,
    pub module: super::super::logos::runtime::ModuleName,
    pub new_state: State,
    pub old_state: State,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
    pub reason: ::core::option::Option<Reason>,
}
impl sdk__::typed::Encode for ModuleStateChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.failure.is_some()) + usize::from(self.instance.is_some()) + usize::from(self.provider.is_some()) + usize::from(self.reason.is_some())); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); if let ::core::option::Option::Some(x1__) = &self.reason { sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.failure { sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.instance { sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "new_state"); sdk__::typed::Encode::encode(&self.new_state, s__); sdk__::cbor::write_text(s__, "old_state"); sdk__::typed::Encode::encode(&self.old_state, s__);  } }
impl sdk__::typed::FromValid for ModuleStateChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: match v__.get("failure") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<FailureCode as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, instance: match v__.get("instance") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, new_state: <State as sdk__::typed::FromValid>::from_valid(v__.get("new_state")?)?, old_state: <State as sdk__::typed::FromValid>::from_valid(v__.get("old_state")?)?, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, reason: match v__.get("reason") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Reason as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ModuleStateChangedEvent { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.failure { sdk__::wipe::Wipe::wipe(x1__); } self.failure = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.instance { sdk__::wipe::Wipe::wipe(x1__); } self.instance = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.module); sdk__::wipe::Wipe::wipe(&mut self.new_state); sdk__::wipe::Wipe::wipe(&mut self.old_state); if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.reason { sdk__::wipe::Wipe::wipe(x1__); } self.reason = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ModuleStateChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__ModuleStateChangedEvent } }
impl sdk__::provider::Event for ModuleStateChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"logos.runtime_control.module_state_changed_event"; }
pub static S__ModuleStateChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__167);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path(pub sdk__::typed::BoundedText<1, 4096>);
impl sdk__::typed::Encode for Path { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Path { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 4096>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Path { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Path { fn schema() -> &'static sdk__::schema::Node { &S__Path } }
pub static S__Path: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionSetting {
    pub constraints: sdk__::typed::BoundedBytes<1, 1048576>,
    pub permission: sdk__::typed::BoundedText<1, 128>,
}
impl sdk__::typed::Encode for PermissionSetting { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "permission"); sdk__::cbor::write_text(s__, (&self.permission).as_str()); sdk__::cbor::write_text(s__, "constraints"); sdk__::cbor::write_bytes(s__, (&self.constraints).as_bytes());  } }
impl sdk__::typed::FromValid for PermissionSetting { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { constraints: <sdk__::typed::BoundedBytes<1, 1048576>>::new((v__.get("constraints")?).as_bytes()?).ok()?, permission: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("permission")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for PermissionSetting { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.constraints); sdk__::wipe::Wipe::wipe(&mut self.permission); } }
impl sdk__::typed::Typed for PermissionSetting { fn schema() -> &'static sdk__::schema::Node { &S__PermissionSetting } }
pub static S__PermissionSetting: sdk__::schema::Node = sdk__::schema::Node::Map(&F__170);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionSettingsChangedEvent {
    pub state: PermissionSettingsState,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for PermissionSettingsChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__);  } }
impl sdk__::typed::FromValid for PermissionSettingsChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { state: <PermissionSettingsState as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for PermissionSettingsChangedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.state); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for PermissionSettingsChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__PermissionSettingsChangedEvent } }
impl sdk__::provider::Event for PermissionSettingsChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"logos.runtime_control.permission_settings_changed_event"; }
pub static S__PermissionSettingsChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__171);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionSettingsState {
    pub application: PermissionSettingsState_Application,
    pub failure: ::core::option::Option<FailureCode>,
    pub permissions: ::std::vec::Vec<PermissionSetting>,
    pub revision: u64,
}
impl sdk__::typed::Encode for PermissionSettingsState { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.failure.is_some())); if let ::core::option::Option::Some(x1__) = &self.failure { sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "revision"); sdk__::cbor::write_uint(s__, *(&self.revision)); sdk__::cbor::write_text(s__, "application"); sdk__::typed::Encode::encode(&self.application, s__); sdk__::cbor::write_text(s__, "permissions"); { let l1__ = &self.permissions; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for PermissionSettingsState { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { application: <PermissionSettingsState_Application as sdk__::typed::FromValid>::from_valid(v__.get("application")?)?, failure: match v__.get("failure") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<FailureCode as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, permissions: { let xs1__ = (v__.get("permissions")?).as_array()?; let mut o1__: ::std::vec::Vec<PermissionSetting> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<PermissionSetting as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, revision: (v__.get("revision")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for PermissionSettingsState { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.application); if let ::core::option::Option::Some(x1__) = &mut self.failure { sdk__::wipe::Wipe::wipe(x1__); } self.failure = ::core::option::Option::None; { let l1__ = &mut self.permissions; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.revision); } }
impl sdk__::typed::Typed for PermissionSettingsState { fn schema() -> &'static sdk__::schema::Node { &S__PermissionSettingsState } }
pub static S__PermissionSettingsState: sdk__::schema::Node = sdk__::schema::Node::Map(&F__173);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PermissionSettingsState_Application {
    Failed,
    Applied,
    Pending,
}
impl sdk__::typed::Encode for PermissionSettingsState_Application { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed => { sdk__::cbor::write_text(s__, "failed"); } Self::Applied => { sdk__::cbor::write_text(s__, "applied"); } Self::Pending => { sdk__::cbor::write_text(s__, "pending"); } } } }
impl sdk__::typed::FromValid for PermissionSettingsState_Application { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PermissionSettingsState_Application, v__)? { 0 => ::core::option::Option::Some(Self::Failed), 1 => ::core::option::Option::Some(Self::Applied), 2 => ::core::option::Option::Some(Self::Pending), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PermissionSettingsState_Application { fn wipe(&mut self) { match self { Self::Failed => {} Self::Applied => {} Self::Pending => {} }} }
impl sdk__::typed::Typed for PermissionSettingsState_Application { fn schema() -> &'static sdk__::schema::Node { &S__PermissionSettingsState_Application } }
static S__PermissionSettingsState_Application: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__177, &P__182);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port(pub u16);
impl sdk__::typed::Encode for Port { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_uint(s__, u64::from(*(&self.0))); } }
impl sdk__::typed::FromValid for Port { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<u16>::try_from((v__).as_u64()?).ok()?)) } }
impl sdk__::wipe::Wipe for Port { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Port { fn schema() -> &'static sdk__::schema::Node { &S__Port } }
pub static S__Port: sdk__::schema::Node = sdk__::schema::Node::Uint(65535);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderExportRecord {
    pub enabled: bool,
    pub listener: RemoteListenerAddress,
    pub provider: super::super::logos::runtime::ModuleProviderAddress,
}
impl sdk__::typed::Encode for ProviderExportRecord { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "enabled"); sdk__::cbor::write_bool(s__, *(&self.enabled)); sdk__::cbor::write_text(s__, "listener"); sdk__::typed::Encode::encode(&self.listener, s__); sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(&self.provider, s__);  } }
impl sdk__::typed::FromValid for ProviderExportRecord { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { enabled: (v__.get("enabled")?).as_bool()?, listener: <RemoteListenerAddress as sdk__::typed::FromValid>::from_valid(v__.get("listener")?)?, provider: <super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(v__.get("provider")?)?, }) } }
impl sdk__::wipe::Wipe for ProviderExportRecord { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.enabled); sdk__::wipe::Wipe::wipe(&mut self.listener); sdk__::wipe::Wipe::wipe(&mut self.provider); } }
impl sdk__::typed::Typed for ProviderExportRecord { fn schema() -> &'static sdk__::schema::Node { &S__ProviderExportRecord } }
pub static S__ProviderExportRecord: sdk__::schema::Node = sdk__::schema::Node::Map(&F__183);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderRequirementCardinality {
    Single,
    AllRuntimeVisible,
}
impl sdk__::typed::Encode for ProviderRequirementCardinality { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Single => { sdk__::cbor::write_text(s__, "single"); } Self::AllRuntimeVisible => { sdk__::cbor::write_text(s__, "all-runtime-visible"); } } } }
impl sdk__::typed::FromValid for ProviderRequirementCardinality { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ProviderRequirementCardinality, v__)? { 0 => ::core::option::Option::Some(Self::Single), 1 => ::core::option::Option::Some(Self::AllRuntimeVisible), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ProviderRequirementCardinality { fn wipe(&mut self) { match self { Self::Single => {} Self::AllRuntimeVisible => {} }} }
impl sdk__::typed::Typed for ProviderRequirementCardinality { fn schema() -> &'static sdk__::schema::Node { &S__ProviderRequirementCardinality } }
pub static S__ProviderRequirementCardinality: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__186, &P__190);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuicRuntimeAddress {
    pub alpn: ::core::option::Option<Alpn>,
    pub host: HostName,
    pub port: Port,
    pub profile: ::core::option::Option<AddressProfile>,
    pub server_name: ::core::option::Option<ServerName>,
}
impl sdk__::typed::Encode for QuicRuntimeAddress { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.alpn.is_some()) + usize::from(self.profile.is_some()) + usize::from(self.server_name.is_some())); if let ::core::option::Option::Some(x1__) = &self.alpn { sdk__::cbor::write_text(s__, "alpn"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "host"); sdk__::typed::Encode::encode(&self.host, s__); sdk__::cbor::write_text(s__, "port"); sdk__::typed::Encode::encode(&self.port, s__); if let ::core::option::Option::Some(x1__) = &self.profile { sdk__::cbor::write_text(s__, "profile"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "transport"); sdk__::cbor::write_text(s__, "quic"); if let ::core::option::Option::Some(x1__) = &self.server_name { sdk__::cbor::write_text(s__, "server_name"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for QuicRuntimeAddress { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { alpn: match v__.get("alpn") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Alpn as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, host: <HostName as sdk__::typed::FromValid>::from_valid(v__.get("host")?)?, port: <Port as sdk__::typed::FromValid>::from_valid(v__.get("port")?)?, profile: match v__.get("profile") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<AddressProfile as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, server_name: match v__.get("server_name") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ServerName as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for QuicRuntimeAddress { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.alpn { sdk__::wipe::Wipe::wipe(x1__); } self.alpn = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.host); sdk__::wipe::Wipe::wipe(&mut self.port); if let ::core::option::Option::Some(x1__) = &mut self.profile { sdk__::wipe::Wipe::wipe(x1__); } self.profile = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.server_name { sdk__::wipe::Wipe::wipe(x1__); } self.server_name = ::core::option::Option::None; } }
impl sdk__::typed::Typed for QuicRuntimeAddress { fn schema() -> &'static sdk__::schema::Node { &S__QuicRuntimeAddress } }
pub static S__QuicRuntimeAddress: sdk__::schema::Node = sdk__::schema::Node::Map(&F__192);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason(pub sdk__::typed::BoundedText<0, 512>);
impl sdk__::typed::Encode for Reason { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Reason { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<0, 512>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Reason { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Reason { fn schema() -> &'static sdk__::schema::Node { &S__Reason } }
pub static S__Reason: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 512 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoverModuleRequest {
    pub expected_execution_revision: u64,
    pub instance: super::super::logos::runtime::ModuleInstanceId,
    pub module: super::super::logos::runtime::ModuleName,
}
impl sdk__::typed::Encode for RecoverModuleRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(&self.instance, s__); sdk__::cbor::write_text(s__, "expected_execution_revision"); sdk__::cbor::write_uint(s__, *(&self.expected_execution_revision));  } }
impl sdk__::typed::FromValid for RecoverModuleRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { expected_execution_revision: (v__.get("expected_execution_revision")?).as_u64()?, instance: <super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(v__.get("instance")?)?, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, }) } }
impl sdk__::wipe::Wipe for RecoverModuleRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.expected_execution_revision); sdk__::wipe::Wipe::wipe(&mut self.instance); sdk__::wipe::Wipe::wipe(&mut self.module); } }
impl sdk__::typed::Typed for RecoverModuleRequest { fn schema() -> &'static sdk__::schema::Node { &S__RecoverModuleRequest } }
pub static S__RecoverModuleRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__193);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecoverModuleResponse {
    MapError(RecoverModuleResponse_MapError),
    MapInstanceModuleState(RecoverModuleResponse_MapInstanceModuleState),
}
impl sdk__::typed::Encode for RecoverModuleResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapError(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapInstanceModuleState(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for RecoverModuleResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__RecoverModuleResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapError(<RecoverModuleResponse_MapError as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapInstanceModuleState(<RecoverModuleResponse_MapInstanceModuleState as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for RecoverModuleResponse { fn wipe(&mut self) { match self { Self::MapError(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapInstanceModuleState(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for RecoverModuleResponse { fn schema() -> &'static sdk__::schema::Node { &S__RecoverModuleResponse } }
pub static S__RecoverModuleResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__194, &P__198);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoverModuleResponse_MapError {
    pub error: Error,
}
impl sdk__::typed::Encode for RecoverModuleResponse_MapError { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "error"); sdk__::typed::Encode::encode(&self.error, s__);  } }
impl sdk__::typed::FromValid for RecoverModuleResponse_MapError { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { error: <Error as sdk__::typed::FromValid>::from_valid(v__.get("error")?)?, }) } }
impl sdk__::wipe::Wipe for RecoverModuleResponse_MapError { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.error); } }
impl sdk__::typed::Typed for RecoverModuleResponse_MapError { fn schema() -> &'static sdk__::schema::Node { &S__RecoverModuleResponse_MapError } }
static S__RecoverModuleResponse_MapError: sdk__::schema::Node = sdk__::schema::Node::Map(&F__199);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoverModuleResponse_MapInstanceModuleState {
    pub instance: super::super::logos::runtime::ModuleInstanceId,
    pub module: super::super::logos::runtime::ModuleName,
    pub state: State,
}
impl sdk__::typed::Encode for RecoverModuleResponse_MapInstanceModuleState { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(&self.instance, s__);  } }
impl sdk__::typed::FromValid for RecoverModuleResponse_MapInstanceModuleState { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { instance: <super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(v__.get("instance")?)?, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, state: <State as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, }) } }
impl sdk__::wipe::Wipe for RecoverModuleResponse_MapInstanceModuleState { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.instance); sdk__::wipe::Wipe::wipe(&mut self.module); sdk__::wipe::Wipe::wipe(&mut self.state); } }
impl sdk__::typed::Typed for RecoverModuleResponse_MapInstanceModuleState { fn schema() -> &'static sdk__::schema::Node { &S__RecoverModuleResponse_MapInstanceModuleState } }
static S__RecoverModuleResponse_MapInstanceModuleState: sdk__::schema::Node = sdk__::schema::Node::Map(&F__200);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteListenerAddress {
    LogosNsRuntimeControlQuicRuntimeAddress(QuicRuntimeAddress),
    LogosNsRuntimeControlTlsTcpRuntimeAddress(TlsTcpRuntimeAddress),
}
impl sdk__::typed::Encode for RemoteListenerAddress { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::LogosNsRuntimeControlQuicRuntimeAddress(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::LogosNsRuntimeControlTlsTcpRuntimeAddress(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for RemoteListenerAddress { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__RemoteListenerAddress, v__)? { 0 => ::core::option::Option::Some(Self::LogosNsRuntimeControlQuicRuntimeAddress(<QuicRuntimeAddress as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::LogosNsRuntimeControlTlsTcpRuntimeAddress(<TlsTcpRuntimeAddress as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for RemoteListenerAddress { fn wipe(&mut self) { match self { Self::LogosNsRuntimeControlQuicRuntimeAddress(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::LogosNsRuntimeControlTlsTcpRuntimeAddress(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for RemoteListenerAddress { fn schema() -> &'static sdk__::schema::Node { &S__RemoteListenerAddress } }
pub static S__RemoteListenerAddress: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__201, &P__205);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteListenerRecord {
    pub address: RemoteListenerAddress,
    pub enabled: bool,
    pub runtime_control_enabled: bool,
}
impl sdk__::typed::Encode for RemoteListenerRecord { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "address"); sdk__::typed::Encode::encode(&self.address, s__); sdk__::cbor::write_text(s__, "enabled"); sdk__::cbor::write_bool(s__, *(&self.enabled)); sdk__::cbor::write_text(s__, "runtime_control_enabled"); sdk__::cbor::write_bool(s__, *(&self.runtime_control_enabled));  } }
impl sdk__::typed::FromValid for RemoteListenerRecord { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { address: <RemoteListenerAddress as sdk__::typed::FromValid>::from_valid(v__.get("address")?)?, enabled: (v__.get("enabled")?).as_bool()?, runtime_control_enabled: (v__.get("runtime_control_enabled")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for RemoteListenerRecord { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.address); sdk__::wipe::Wipe::wipe(&mut self.enabled); sdk__::wipe::Wipe::wipe(&mut self.runtime_control_enabled); } }
impl sdk__::typed::Typed for RemoteListenerRecord { fn schema() -> &'static sdk__::schema::Node { &S__RemoteListenerRecord } }
pub static S__RemoteListenerRecord: sdk__::schema::Node = sdk__::schema::Node::Map(&F__206);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteProviderTarget {
    pub module: ::core::option::Option<super::super::logos::runtime::ModuleName>,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderId>,
    pub runtime: RuntimeEndpoint,
}
impl sdk__::typed::Encode for RemoteProviderTarget { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.module.is_some()) + usize::from(self.provider.is_some())); if let ::core::option::Option::Some(x1__) = &self.module { sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "runtime"); sdk__::typed::Encode::encode(&self.runtime, s__); if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for RemoteProviderTarget { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { module: match v__.get("module") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, runtime: <RuntimeEndpoint as sdk__::typed::FromValid>::from_valid(v__.get("runtime")?)?, }) } }
impl sdk__::wipe::Wipe for RemoteProviderTarget { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.module { sdk__::wipe::Wipe::wipe(x1__); } self.module = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.runtime); } }
impl sdk__::typed::Typed for RemoteProviderTarget { fn schema() -> &'static sdk__::schema::Node { &S__RemoteProviderTarget } }
pub static S__RemoteProviderTarget: sdk__::schema::Node = sdk__::schema::Node::Map(&F__207);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenewRouteRequest {
    pub request_key: sdk__::typed::BoundedText<1, 128>,
    pub route: super::super::logos::runtime::RouteId,
}
impl sdk__::typed::Encode for RenewRouteRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "route"); sdk__::typed::Encode::encode(&self.route, s__); sdk__::cbor::write_text(s__, "request_key"); sdk__::cbor::write_text(s__, (&self.request_key).as_str());  } }
impl sdk__::typed::FromValid for RenewRouteRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { request_key: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("request_key")?).as_str()?).ok()?, route: <super::super::logos::runtime::RouteId as sdk__::typed::FromValid>::from_valid(v__.get("route")?)?, }) } }
impl sdk__::wipe::Wipe for RenewRouteRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.request_key); sdk__::wipe::Wipe::wipe(&mut self.route); } }
impl sdk__::typed::Typed for RenewRouteRequest { fn schema() -> &'static sdk__::schema::Node { &S__RenewRouteRequest } }
pub static S__RenewRouteRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__209);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenewRouteResponse {
    pub route: RouteRecord,
}
impl sdk__::typed::Encode for RenewRouteResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "route"); sdk__::typed::Encode::encode(&self.route, s__);  } }
impl sdk__::typed::FromValid for RenewRouteResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { route: <RouteRecord as sdk__::typed::FromValid>::from_valid(v__.get("route")?)?, }) } }
impl sdk__::wipe::Wipe for RenewRouteResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.route); } }
impl sdk__::typed::Typed for RenewRouteResponse { fn schema() -> &'static sdk__::schema::Node { &S__RenewRouteResponse } }
pub static S__RenewRouteResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__210);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportFailureRequest {
    pub reason: ::core::option::Option<Reason>,
}
impl sdk__::typed::Encode for ReportFailureRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.reason.is_some())); if let ::core::option::Option::Some(x1__) = &self.reason { sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ReportFailureRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { reason: match v__.get("reason") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Reason as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ReportFailureRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.reason { sdk__::wipe::Wipe::wipe(x1__); } self.reason = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ReportFailureRequest { fn schema() -> &'static sdk__::schema::Node { &S__ReportFailureRequest } }
pub static S__ReportFailureRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__211);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportFailureResponse {
}
impl sdk__::typed::Encode for ReportFailureResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for ReportFailureResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ReportFailureResponse { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ReportFailureResponse { fn schema() -> &'static sdk__::schema::Node { &S__ReportFailureResponse } }
pub static S__ReportFailureResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__212);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetireModuleRequest {
    pub expected_execution_revision: u64,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for RetireModuleRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__); sdk__::cbor::write_text(s__, "expected_execution_revision"); sdk__::cbor::write_uint(s__, *(&self.expected_execution_revision));  } }
impl sdk__::typed::FromValid for RetireModuleRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { expected_execution_revision: (v__.get("expected_execution_revision")?).as_u64()?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for RetireModuleRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.expected_execution_revision); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for RetireModuleRequest { fn schema() -> &'static sdk__::schema::Node { &S__RetireModuleRequest } }
pub static S__RetireModuleRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__213);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RetireModuleResponse {
    Map(RetireModuleResponse_Map),
    MapError(RetireModuleResponse_MapError),
}
impl sdk__::typed::Encode for RetireModuleResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Map(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapError(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for RetireModuleResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__RetireModuleResponse, v__)? { 0 => ::core::option::Option::Some(Self::Map(<RetireModuleResponse_Map as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapError(<RetireModuleResponse_MapError as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for RetireModuleResponse { fn wipe(&mut self) { match self { Self::Map(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapError(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for RetireModuleResponse { fn schema() -> &'static sdk__::schema::Node { &S__RetireModuleResponse } }
pub static S__RetireModuleResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__214, &P__218);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetireModuleResponse_Map {
}
impl sdk__::typed::Encode for RetireModuleResponse_Map { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for RetireModuleResponse_Map { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for RetireModuleResponse_Map { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for RetireModuleResponse_Map { fn schema() -> &'static sdk__::schema::Node { &S__RetireModuleResponse_Map } }
static S__RetireModuleResponse_Map: sdk__::schema::Node = sdk__::schema::Node::Map(&F__219);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetireModuleResponse_MapError {
    pub error: Error,
}
impl sdk__::typed::Encode for RetireModuleResponse_MapError { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "error"); sdk__::typed::Encode::encode(&self.error, s__);  } }
impl sdk__::typed::FromValid for RetireModuleResponse_MapError { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { error: <Error as sdk__::typed::FromValid>::from_valid(v__.get("error")?)?, }) } }
impl sdk__::wipe::Wipe for RetireModuleResponse_MapError { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.error); } }
impl sdk__::typed::Typed for RetireModuleResponse_MapError { fn schema() -> &'static sdk__::schema::Node { &S__RetireModuleResponse_MapError } }
static S__RetireModuleResponse_MapError: sdk__::schema::Node = sdk__::schema::Node::Map(&F__220);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteAccess {
    pub methods: ::core::option::Option<::std::vec::Vec<[u8; 32]>>,
    pub publish_events: ::core::option::Option<::std::vec::Vec<[u8; 32]>>,
    pub subscribe_events: ::core::option::Option<::std::vec::Vec<[u8; 32]>>,
}
impl sdk__::typed::Encode for RouteAccess { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.methods.is_some()) + usize::from(self.publish_events.is_some()) + usize::from(self.subscribe_events.is_some())); if let ::core::option::Option::Some(x1__) = &self.methods { sdk__::cbor::write_text(s__, "methods"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::cbor::write_bytes(s__, x2__); } } } if let ::core::option::Option::Some(x1__) = &self.publish_events { sdk__::cbor::write_text(s__, "publish_events"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::cbor::write_bytes(s__, x2__); } } } if let ::core::option::Option::Some(x1__) = &self.subscribe_events { sdk__::cbor::write_text(s__, "subscribe_events"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::cbor::write_bytes(s__, x2__); } } }  } }
impl sdk__::typed::FromValid for RouteAccess { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { methods: match v__.get("methods") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<[u8; 32]> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<[u8; 32]>::try_from((x2__).as_bytes()?).ok()?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, publish_events: match v__.get("publish_events") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<[u8; 32]> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<[u8; 32]>::try_from((x2__).as_bytes()?).ok()?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, subscribe_events: match v__.get("subscribe_events") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<[u8; 32]> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<[u8; 32]>::try_from((x2__).as_bytes()?).ok()?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for RouteAccess { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.methods { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.methods = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.publish_events { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.publish_events = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.subscribe_events { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.subscribe_events = ::core::option::Option::None; } }
impl sdk__::typed::Typed for RouteAccess { fn schema() -> &'static sdk__::schema::Node { &S__RouteAccess } }
pub static S__RouteAccess: sdk__::schema::Node = sdk__::schema::Node::Map(&F__227);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteContinuation {
    pub provider: super::super::logos::runtime::ModuleProviderAddress,
    pub target: RemoteProviderTarget,
}
impl sdk__::typed::Encode for RouteContinuation { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__); sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(&self.provider, s__);  } }
impl sdk__::typed::FromValid for RouteContinuation { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { provider: <super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(v__.get("provider")?)?, target: <RemoteProviderTarget as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for RouteContinuation { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.provider); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for RouteContinuation { fn schema() -> &'static sdk__::schema::Node { &S__RouteContinuation } }
pub static S__RouteContinuation: sdk__::schema::Node = sdk__::schema::Node::Map(&F__228);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteFailure {
    pub code: FailureCode,
    pub message: ::core::option::Option<Reason>,
}
impl sdk__::typed::Encode for RouteFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.message.is_some())); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); if let ::core::option::Option::Some(x1__) = &self.message { sdk__::cbor::write_text(s__, "message"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for RouteFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <FailureCode as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, message: match v__.get("message") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Reason as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for RouteFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); if let ::core::option::Option::Some(x1__) = &mut self.message { sdk__::wipe::Wipe::wipe(x1__); } self.message = ::core::option::Option::None; } }
impl sdk__::typed::Typed for RouteFailure { fn schema() -> &'static sdk__::schema::Node { &S__RouteFailure } }
pub static S__RouteFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__229);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteRecord {
    pub access: RouteAccess,
    pub consumer: super::super::logos::runtime::ModuleInstanceAddress,
    pub decision_id: ::core::option::Option<DecisionId>,
    pub expected_contract: ::core::option::Option<sdk__::common::logos::SchemaCommitment>,
    pub expires_at: ::core::option::Option<u64>,
    pub failure: ::core::option::Option<RouteFailure>,
    pub instance: ::core::option::Option<super::super::logos::runtime::ModuleInstanceId>,
    pub invocation: ::core::option::Option<InvocationDescriptor>,
    pub module: super::super::logos::runtime::ModuleName,
    pub route: super::super::logos::runtime::RouteId,
    pub state: RouteState,
    pub target_provider: super::super::logos::runtime::ModuleProviderAddress,
}
impl sdk__::typed::Encode for RouteRecord { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 6usize + usize::from(self.decision_id.is_some()) + usize::from(self.expected_contract.is_some()) + usize::from(self.expires_at.is_some()) + usize::from(self.failure.is_some()) + usize::from(self.instance.is_some()) + usize::from(self.invocation.is_some())); sdk__::cbor::write_text(s__, "route"); sdk__::typed::Encode::encode(&self.route, s__); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "access"); sdk__::typed::Encode::encode(&self.access, s__); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); if let ::core::option::Option::Some(x1__) = &self.failure { sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "consumer"); sdk__::typed::Encode::encode(&self.consumer, s__); if let ::core::option::Option::Some(x1__) = &self.instance { sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.expires_at { sdk__::cbor::write_text(s__, "expires_at"); sdk__::cbor::write_uint(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.invocation { sdk__::cbor::write_text(s__, "invocation"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.decision_id { sdk__::cbor::write_text(s__, "decision_id"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "target_provider"); sdk__::typed::Encode::encode(&self.target_provider, s__); if let ::core::option::Option::Some(x1__) = &self.expected_contract { sdk__::cbor::write_text(s__, "expected_contract"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for RouteRecord { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { access: <RouteAccess as sdk__::typed::FromValid>::from_valid(v__.get("access")?)?, consumer: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("consumer")?)?, decision_id: match v__.get("decision_id") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<DecisionId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, expected_contract: match v__.get("expected_contract") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::common::logos::SchemaCommitment as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, expires_at: match v__.get("expires_at") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, failure: match v__.get("failure") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<RouteFailure as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, instance: match v__.get("instance") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, invocation: match v__.get("invocation") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<InvocationDescriptor as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, route: <super::super::logos::runtime::RouteId as sdk__::typed::FromValid>::from_valid(v__.get("route")?)?, state: <RouteState as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, target_provider: <super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(v__.get("target_provider")?)?, }) } }
impl sdk__::wipe::Wipe for RouteRecord { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.access); sdk__::wipe::Wipe::wipe(&mut self.consumer); if let ::core::option::Option::Some(x1__) = &mut self.decision_id { sdk__::wipe::Wipe::wipe(x1__); } self.decision_id = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.expected_contract { sdk__::wipe::Wipe::wipe(x1__); } self.expected_contract = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.expires_at { sdk__::wipe::Wipe::wipe(x1__); } self.expires_at = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.failure { sdk__::wipe::Wipe::wipe(x1__); } self.failure = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.instance { sdk__::wipe::Wipe::wipe(x1__); } self.instance = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.invocation { sdk__::wipe::Wipe::wipe(x1__); } self.invocation = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.module); sdk__::wipe::Wipe::wipe(&mut self.route); sdk__::wipe::Wipe::wipe(&mut self.state); sdk__::wipe::Wipe::wipe(&mut self.target_provider); } }
impl sdk__::typed::Typed for RouteRecord { fn schema() -> &'static sdk__::schema::Node { &S__RouteRecord } }
pub static S__RouteRecord: sdk__::schema::Node = sdk__::schema::Node::Map(&F__230);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteState {
    Ready,
    Closed,
    Failed,
    Revoked,
    Establishing,
}
impl sdk__::typed::Encode for RouteState { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Ready => { sdk__::cbor::write_text(s__, "ready"); } Self::Closed => { sdk__::cbor::write_text(s__, "closed"); } Self::Failed => { sdk__::cbor::write_text(s__, "failed"); } Self::Revoked => { sdk__::cbor::write_text(s__, "revoked"); } Self::Establishing => { sdk__::cbor::write_text(s__, "establishing"); } } } }
impl sdk__::typed::FromValid for RouteState { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__RouteState, v__)? { 0 => ::core::option::Option::Some(Self::Ready), 1 => ::core::option::Option::Some(Self::Closed), 2 => ::core::option::Option::Some(Self::Failed), 3 => ::core::option::Option::Some(Self::Revoked), 4 => ::core::option::Option::Some(Self::Establishing), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for RouteState { fn wipe(&mut self) { match self { Self::Ready => {} Self::Closed => {} Self::Failed => {} Self::Revoked => {} Self::Establishing => {} }} }
impl sdk__::typed::Typed for RouteState { fn schema() -> &'static sdk__::schema::Node { &S__RouteState } }
pub static S__RouteState: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__236, &P__243);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteStateChangedEvent {
    pub module: ::core::option::Option<super::super::logos::runtime::ModuleName>,
    pub new_state: RouteState,
    pub old_state: RouteState,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
    pub reason: ::core::option::Option<Reason>,
    pub route: super::super::logos::runtime::RouteId,
}
impl sdk__::typed::Encode for RouteStateChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.module.is_some()) + usize::from(self.provider.is_some()) + usize::from(self.reason.is_some())); sdk__::cbor::write_text(s__, "route"); sdk__::typed::Encode::encode(&self.route, s__); if let ::core::option::Option::Some(x1__) = &self.module { sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.reason { sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "new_state"); sdk__::typed::Encode::encode(&self.new_state, s__); sdk__::cbor::write_text(s__, "old_state"); sdk__::typed::Encode::encode(&self.old_state, s__);  } }
impl sdk__::typed::FromValid for RouteStateChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { module: match v__.get("module") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, new_state: <RouteState as sdk__::typed::FromValid>::from_valid(v__.get("new_state")?)?, old_state: <RouteState as sdk__::typed::FromValid>::from_valid(v__.get("old_state")?)?, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, reason: match v__.get("reason") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Reason as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, route: <super::super::logos::runtime::RouteId as sdk__::typed::FromValid>::from_valid(v__.get("route")?)?, }) } }
impl sdk__::wipe::Wipe for RouteStateChangedEvent { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.module { sdk__::wipe::Wipe::wipe(x1__); } self.module = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.new_state); sdk__::wipe::Wipe::wipe(&mut self.old_state); if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.reason { sdk__::wipe::Wipe::wipe(x1__); } self.reason = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.route); } }
impl sdk__::typed::Typed for RouteStateChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__RouteStateChangedEvent } }
impl sdk__::provider::Event for RouteStateChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"logos.runtime_control.route_state_changed_event"; }
pub static S__RouteStateChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__244);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuntimeAddress {
    LogosNsRuntimeControlQuicRuntimeAddress(QuicRuntimeAddress),
    LogosNsRuntimeControlTlsTcpRuntimeAddress(TlsTcpRuntimeAddress),
    LogosNsRuntimeControlUnixStreamRuntimeAddress(UnixStreamRuntimeAddress),
}
impl sdk__::typed::Encode for RuntimeAddress { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::LogosNsRuntimeControlQuicRuntimeAddress(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::LogosNsRuntimeControlTlsTcpRuntimeAddress(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::LogosNsRuntimeControlUnixStreamRuntimeAddress(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for RuntimeAddress { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__RuntimeAddress, v__)? { 0 => ::core::option::Option::Some(Self::LogosNsRuntimeControlQuicRuntimeAddress(<QuicRuntimeAddress as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::LogosNsRuntimeControlTlsTcpRuntimeAddress(<TlsTcpRuntimeAddress as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::LogosNsRuntimeControlUnixStreamRuntimeAddress(<UnixStreamRuntimeAddress as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for RuntimeAddress { fn wipe(&mut self) { match self { Self::LogosNsRuntimeControlQuicRuntimeAddress(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::LogosNsRuntimeControlTlsTcpRuntimeAddress(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::LogosNsRuntimeControlUnixStreamRuntimeAddress(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for RuntimeAddress { fn schema() -> &'static sdk__::schema::Node { &S__RuntimeAddress } }
pub static S__RuntimeAddress: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__245, &P__252);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeEndpoint {
    pub address: RuntimeAddress,
    pub runtime_instance_id: ::core::option::Option<super::super::logos::runtime::RuntimeInstanceId>,
}
impl sdk__::typed::Encode for RuntimeEndpoint { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.runtime_instance_id.is_some())); sdk__::cbor::write_text(s__, "address"); sdk__::typed::Encode::encode(&self.address, s__); if let ::core::option::Option::Some(x1__) = &self.runtime_instance_id { sdk__::cbor::write_text(s__, "runtime_instance_id"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for RuntimeEndpoint { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { address: <RuntimeAddress as sdk__::typed::FromValid>::from_valid(v__.get("address")?)?, runtime_instance_id: match v__.get("runtime_instance_id") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::RuntimeInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for RuntimeEndpoint { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.address); if let ::core::option::Option::Some(x1__) = &mut self.runtime_instance_id { sdk__::wipe::Wipe::wipe(x1__); } self.runtime_instance_id = ::core::option::Option::None; } }
impl sdk__::typed::Typed for RuntimeEndpoint { fn schema() -> &'static sdk__::schema::Node { &S__RuntimeEndpoint } }
pub static S__RuntimeEndpoint: sdk__::schema::Node = sdk__::schema::Node::Map(&F__253);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerName(pub sdk__::typed::BoundedText<1, 255>);
impl sdk__::typed::Encode for ServerName { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for ServerName { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 255>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for ServerName { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for ServerName { fn schema() -> &'static sdk__::schema::Node { &S__ServerName } }
pub static S__ServerName: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 255 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetProviderExportRequest {
    pub export: ProviderExportRecord,
}
impl sdk__::typed::Encode for SetProviderExportRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "export"); sdk__::typed::Encode::encode(&self.export, s__);  } }
impl sdk__::typed::FromValid for SetProviderExportRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { export: <ProviderExportRecord as sdk__::typed::FromValid>::from_valid(v__.get("export")?)?, }) } }
impl sdk__::wipe::Wipe for SetProviderExportRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.export); } }
impl sdk__::typed::Typed for SetProviderExportRequest { fn schema() -> &'static sdk__::schema::Node { &S__SetProviderExportRequest } }
pub static S__SetProviderExportRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__254);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetProviderExportResponse {
    pub export: ProviderExportRecord,
}
impl sdk__::typed::Encode for SetProviderExportResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "export"); sdk__::typed::Encode::encode(&self.export, s__);  } }
impl sdk__::typed::FromValid for SetProviderExportResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { export: <ProviderExportRecord as sdk__::typed::FromValid>::from_valid(v__.get("export")?)?, }) } }
impl sdk__::wipe::Wipe for SetProviderExportResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.export); } }
impl sdk__::typed::Typed for SetProviderExportResponse { fn schema() -> &'static sdk__::schema::Node { &S__SetProviderExportResponse } }
pub static S__SetProviderExportResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__255);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetRemoteListenerRequest {
    pub listener: RemoteListenerRecord,
}
impl sdk__::typed::Encode for SetRemoteListenerRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "listener"); sdk__::typed::Encode::encode(&self.listener, s__);  } }
impl sdk__::typed::FromValid for SetRemoteListenerRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { listener: <RemoteListenerRecord as sdk__::typed::FromValid>::from_valid(v__.get("listener")?)?, }) } }
impl sdk__::wipe::Wipe for SetRemoteListenerRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.listener); } }
impl sdk__::typed::Typed for SetRemoteListenerRequest { fn schema() -> &'static sdk__::schema::Node { &S__SetRemoteListenerRequest } }
pub static S__SetRemoteListenerRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__256);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetRemoteListenerResponse {
    pub listener: RemoteListenerRecord,
}
impl sdk__::typed::Encode for SetRemoteListenerResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "listener"); sdk__::typed::Encode::encode(&self.listener, s__);  } }
impl sdk__::typed::FromValid for SetRemoteListenerResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { listener: <RemoteListenerRecord as sdk__::typed::FromValid>::from_valid(v__.get("listener")?)?, }) } }
impl sdk__::wipe::Wipe for SetRemoteListenerResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.listener); } }
impl sdk__::typed::Typed for SetRemoteListenerResponse { fn schema() -> &'static sdk__::schema::Node { &S__SetRemoteListenerResponse } }
pub static S__SetRemoteListenerResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__257);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShutdownRuntimeRequest {
}
impl sdk__::typed::Encode for ShutdownRuntimeRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for ShutdownRuntimeRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ShutdownRuntimeRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ShutdownRuntimeRequest { fn schema() -> &'static sdk__::schema::Node { &S__ShutdownRuntimeRequest } }
pub static S__ShutdownRuntimeRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__258);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShutdownRuntimeResponse {
}
impl sdk__::typed::Encode for ShutdownRuntimeResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for ShutdownRuntimeResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ShutdownRuntimeResponse { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ShutdownRuntimeResponse { fn schema() -> &'static sdk__::schema::Node { &S__ShutdownRuntimeResponse } }
pub static S__ShutdownRuntimeResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__259);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartModuleRequest {
    pub expected_execution_revision: ::core::option::Option<u64>,
    pub instance: ::core::option::Option<super::super::logos::runtime::ModuleInstanceId>,
    pub module: super::super::logos::runtime::ModuleName,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
}
impl sdk__::typed::Encode for StartModuleRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.expected_execution_revision.is_some()) + usize::from(self.instance.is_some()) + usize::from(self.provider.is_some())); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); if let ::core::option::Option::Some(x1__) = &self.instance { sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.expected_execution_revision { sdk__::cbor::write_text(s__, "expected_execution_revision"); sdk__::cbor::write_uint(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for StartModuleRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { expected_execution_revision: match v__.get("expected_execution_revision") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, instance: match v__.get("instance") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for StartModuleRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.expected_execution_revision { sdk__::wipe::Wipe::wipe(x1__); } self.expected_execution_revision = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.instance { sdk__::wipe::Wipe::wipe(x1__); } self.instance = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.module); if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; } }
impl sdk__::typed::Typed for StartModuleRequest { fn schema() -> &'static sdk__::schema::Node { &S__StartModuleRequest } }
pub static S__StartModuleRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__260);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartModuleResponse {
    MapError(StartModuleResponse_MapError),
    MapModuleState(StartModuleResponse_MapModuleState),
}
impl sdk__::typed::Encode for StartModuleResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapError(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapModuleState(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for StartModuleResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__StartModuleResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapError(<StartModuleResponse_MapError as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapModuleState(<StartModuleResponse_MapModuleState as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for StartModuleResponse { fn wipe(&mut self) { match self { Self::MapError(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapModuleState(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for StartModuleResponse { fn schema() -> &'static sdk__::schema::Node { &S__StartModuleResponse } }
pub static S__StartModuleResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__261, &P__265);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartModuleResponse_MapError {
    pub error: Error,
}
impl sdk__::typed::Encode for StartModuleResponse_MapError { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "error"); sdk__::typed::Encode::encode(&self.error, s__);  } }
impl sdk__::typed::FromValid for StartModuleResponse_MapError { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { error: <Error as sdk__::typed::FromValid>::from_valid(v__.get("error")?)?, }) } }
impl sdk__::wipe::Wipe for StartModuleResponse_MapError { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.error); } }
impl sdk__::typed::Typed for StartModuleResponse_MapError { fn schema() -> &'static sdk__::schema::Node { &S__StartModuleResponse_MapError } }
static S__StartModuleResponse_MapError: sdk__::schema::Node = sdk__::schema::Node::Map(&F__266);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartModuleResponse_MapModuleState {
    pub instance: ::core::option::Option<super::super::logos::runtime::ModuleInstanceId>,
    pub module: super::super::logos::runtime::ModuleName,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
    pub state: State,
}
impl sdk__::typed::Encode for StartModuleResponse_MapModuleState { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.instance.is_some()) + usize::from(self.provider.is_some())); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); if let ::core::option::Option::Some(x1__) = &self.instance { sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for StartModuleResponse_MapModuleState { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { instance: match v__.get("instance") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, state: <State as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, }) } }
impl sdk__::wipe::Wipe for StartModuleResponse_MapModuleState { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.instance { sdk__::wipe::Wipe::wipe(x1__); } self.instance = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.module); if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.state); } }
impl sdk__::typed::Typed for StartModuleResponse_MapModuleState { fn schema() -> &'static sdk__::schema::Node { &S__StartModuleResponse_MapModuleState } }
static S__StartModuleResponse_MapModuleState: sdk__::schema::Node = sdk__::schema::Node::Map(&F__267);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Error,
    Ready,
    Loaded,
    Stopping,
    Unloaded,
}
impl sdk__::typed::Encode for State { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Error => { sdk__::cbor::write_text(s__, "error"); } Self::Ready => { sdk__::cbor::write_text(s__, "ready"); } Self::Loaded => { sdk__::cbor::write_text(s__, "loaded"); } Self::Stopping => { sdk__::cbor::write_text(s__, "stopping"); } Self::Unloaded => { sdk__::cbor::write_text(s__, "unloaded"); } } } }
impl sdk__::typed::FromValid for State { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__State, v__)? { 0 => ::core::option::Option::Some(Self::Error), 1 => ::core::option::Option::Some(Self::Ready), 2 => ::core::option::Option::Some(Self::Loaded), 3 => ::core::option::Option::Some(Self::Stopping), 4 => ::core::option::Option::Some(Self::Unloaded), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for State { fn wipe(&mut self) { match self { Self::Error => {} Self::Ready => {} Self::Loaded => {} Self::Stopping => {} Self::Unloaded => {} }} }
impl sdk__::typed::Typed for State { fn schema() -> &'static sdk__::schema::Node { &S__State } }
pub static S__State: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__273, &P__280);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopModuleRequest {
    pub expected_execution_revision: ::core::option::Option<u64>,
    pub instance: ::core::option::Option<super::super::logos::runtime::ModuleInstanceId>,
    pub module: super::super::logos::runtime::ModuleName,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
}
impl sdk__::typed::Encode for StopModuleRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.expected_execution_revision.is_some()) + usize::from(self.instance.is_some()) + usize::from(self.provider.is_some())); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); if let ::core::option::Option::Some(x1__) = &self.instance { sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.expected_execution_revision { sdk__::cbor::write_text(s__, "expected_execution_revision"); sdk__::cbor::write_uint(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for StopModuleRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { expected_execution_revision: match v__.get("expected_execution_revision") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, instance: match v__.get("instance") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for StopModuleRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.expected_execution_revision { sdk__::wipe::Wipe::wipe(x1__); } self.expected_execution_revision = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.instance { sdk__::wipe::Wipe::wipe(x1__); } self.instance = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.module); if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; } }
impl sdk__::typed::Typed for StopModuleRequest { fn schema() -> &'static sdk__::schema::Node { &S__StopModuleRequest } }
pub static S__StopModuleRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__281);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StopModuleResponse {
    MapError(StopModuleResponse_MapError),
    MapModuleState(StopModuleResponse_MapModuleState),
}
impl sdk__::typed::Encode for StopModuleResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapError(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapModuleState(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for StopModuleResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__StopModuleResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapError(<StopModuleResponse_MapError as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapModuleState(<StopModuleResponse_MapModuleState as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for StopModuleResponse { fn wipe(&mut self) { match self { Self::MapError(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapModuleState(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for StopModuleResponse { fn schema() -> &'static sdk__::schema::Node { &S__StopModuleResponse } }
pub static S__StopModuleResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__282, &P__286);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopModuleResponse_MapError {
    pub error: Error,
}
impl sdk__::typed::Encode for StopModuleResponse_MapError { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "error"); sdk__::typed::Encode::encode(&self.error, s__);  } }
impl sdk__::typed::FromValid for StopModuleResponse_MapError { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { error: <Error as sdk__::typed::FromValid>::from_valid(v__.get("error")?)?, }) } }
impl sdk__::wipe::Wipe for StopModuleResponse_MapError { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.error); } }
impl sdk__::typed::Typed for StopModuleResponse_MapError { fn schema() -> &'static sdk__::schema::Node { &S__StopModuleResponse_MapError } }
static S__StopModuleResponse_MapError: sdk__::schema::Node = sdk__::schema::Node::Map(&F__287);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopModuleResponse_MapModuleState {
    pub instance: ::core::option::Option<super::super::logos::runtime::ModuleInstanceId>,
    pub module: super::super::logos::runtime::ModuleName,
    pub provider: ::core::option::Option<super::super::logos::runtime::ModuleProviderAddress>,
    pub state: State,
}
impl sdk__::typed::Encode for StopModuleResponse_MapModuleState { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.instance.is_some()) + usize::from(self.provider.is_some())); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "module"); sdk__::typed::Encode::encode(&self.module, s__); if let ::core::option::Option::Some(x1__) = &self.instance { sdk__::cbor::write_text(s__, "instance"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.provider { sdk__::cbor::write_text(s__, "provider"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for StopModuleResponse_MapModuleState { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { instance: match v__.get("instance") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleInstanceId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, module: <super::super::logos::runtime::ModuleName as sdk__::typed::FromValid>::from_valid(v__.get("module")?)?, provider: match v__.get("provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::runtime::ModuleProviderAddress as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, state: <State as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, }) } }
impl sdk__::wipe::Wipe for StopModuleResponse_MapModuleState { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.instance { sdk__::wipe::Wipe::wipe(x1__); } self.instance = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.module); if let ::core::option::Option::Some(x1__) = &mut self.provider { sdk__::wipe::Wipe::wipe(x1__); } self.provider = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.state); } }
impl sdk__::typed::Typed for StopModuleResponse_MapModuleState { fn schema() -> &'static sdk__::schema::Node { &S__StopModuleResponse_MapModuleState } }
static S__StopModuleResponse_MapModuleState: sdk__::schema::Node = sdk__::schema::Node::Map(&F__288);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TlsTcpRuntimeAddress {
    pub host: HostName,
    pub port: Port,
    pub profile: ::core::option::Option<AddressProfile>,
    pub server_name: ::core::option::Option<ServerName>,
}
impl sdk__::typed::Encode for TlsTcpRuntimeAddress { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.profile.is_some()) + usize::from(self.server_name.is_some())); sdk__::cbor::write_text(s__, "host"); sdk__::typed::Encode::encode(&self.host, s__); sdk__::cbor::write_text(s__, "port"); sdk__::typed::Encode::encode(&self.port, s__); if let ::core::option::Option::Some(x1__) = &self.profile { sdk__::cbor::write_text(s__, "profile"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "transport"); sdk__::cbor::write_text(s__, "tls-tcp"); if let ::core::option::Option::Some(x1__) = &self.server_name { sdk__::cbor::write_text(s__, "server_name"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for TlsTcpRuntimeAddress { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { host: <HostName as sdk__::typed::FromValid>::from_valid(v__.get("host")?)?, port: <Port as sdk__::typed::FromValid>::from_valid(v__.get("port")?)?, profile: match v__.get("profile") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<AddressProfile as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, server_name: match v__.get("server_name") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ServerName as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for TlsTcpRuntimeAddress { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.host); sdk__::wipe::Wipe::wipe(&mut self.port); if let ::core::option::Option::Some(x1__) = &mut self.profile { sdk__::wipe::Wipe::wipe(x1__); } self.profile = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.server_name { sdk__::wipe::Wipe::wipe(x1__); } self.server_name = ::core::option::Option::None; } }
impl sdk__::typed::Typed for TlsTcpRuntimeAddress { fn schema() -> &'static sdk__::schema::Node { &S__TlsTcpRuntimeAddress } }
pub static S__TlsTcpRuntimeAddress: sdk__::schema::Node = sdk__::schema::Node::Map(&F__290);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnixStreamRuntimeAddress {
    pub path: Path,
    pub profile: ::core::option::Option<AddressProfile>,
}
impl sdk__::typed::Encode for UnixStreamRuntimeAddress { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.profile.is_some())); sdk__::cbor::write_text(s__, "path"); sdk__::typed::Encode::encode(&self.path, s__); if let ::core::option::Option::Some(x1__) = &self.profile { sdk__::cbor::write_text(s__, "profile"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "transport"); sdk__::cbor::write_text(s__, "unix-stream");  } }
impl sdk__::typed::FromValid for UnixStreamRuntimeAddress { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { path: <Path as sdk__::typed::FromValid>::from_valid(v__.get("path")?)?, profile: match v__.get("profile") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<AddressProfile as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for UnixStreamRuntimeAddress { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.path); if let ::core::option::Option::Some(x1__) = &mut self.profile { sdk__::wipe::Wipe::wipe(x1__); } self.profile = ::core::option::Option::None; } }
impl sdk__::typed::Typed for UnixStreamRuntimeAddress { fn schema() -> &'static sdk__::schema::Node { &S__UnixStreamRuntimeAddress } }
pub static S__UnixStreamRuntimeAddress: sdk__::schema::Node = sdk__::schema::Node::Map(&F__292);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateConfigurationRequest {
    Discard(UpdateConfigurationRequest_Discard),
    Stage(UpdateConfigurationRequest_Stage),
}
impl sdk__::typed::Encode for UpdateConfigurationRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Discard(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Stage(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for UpdateConfigurationRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__UpdateConfigurationRequest, v__)? { 0 => ::core::option::Option::Some(Self::Discard(<UpdateConfigurationRequest_Discard as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Stage(<UpdateConfigurationRequest_Stage as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for UpdateConfigurationRequest { fn wipe(&mut self) { match self { Self::Discard(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Stage(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for UpdateConfigurationRequest { fn schema() -> &'static sdk__::schema::Node { &S__UpdateConfigurationRequest } }
pub static S__UpdateConfigurationRequest: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__293, &P__297);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateConfigurationRequest_Discard {
    pub expected_schema_commitment: super::super::logos::module_configuration::SchemaCommitment,
    pub expected_state_revision: u64,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for UpdateConfigurationRequest_Discard { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "action"); sdk__::cbor::write_text(s__, "discard"); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__); sdk__::cbor::write_text(s__, "expected_state_revision"); sdk__::cbor::write_uint(s__, *(&self.expected_state_revision)); sdk__::cbor::write_text(s__, "expected_schema_commitment"); sdk__::typed::Encode::encode(&self.expected_schema_commitment, s__);  } }
impl sdk__::typed::FromValid for UpdateConfigurationRequest_Discard { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { expected_schema_commitment: <super::super::logos::module_configuration::SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("expected_schema_commitment")?)?, expected_state_revision: (v__.get("expected_state_revision")?).as_u64()?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for UpdateConfigurationRequest_Discard { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.expected_schema_commitment); sdk__::wipe::Wipe::wipe(&mut self.expected_state_revision); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for UpdateConfigurationRequest_Discard { fn schema() -> &'static sdk__::schema::Node { &S__UpdateConfigurationRequest_Discard } }
static S__UpdateConfigurationRequest_Discard: sdk__::schema::Node = sdk__::schema::Node::Map(&F__299);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateConfigurationRequest_Stage {
    pub expected_schema_commitment: super::super::logos::module_configuration::SchemaCommitment,
    pub expected_state_revision: u64,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
    pub value: super::super::logos::module_configuration::ConfigurationValue,
}
impl sdk__::typed::Encode for UpdateConfigurationRequest_Stage { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "value"); sdk__::typed::Encode::encode(&self.value, s__); sdk__::cbor::write_text(s__, "action"); sdk__::cbor::write_text(s__, "stage"); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__); sdk__::cbor::write_text(s__, "expected_state_revision"); sdk__::cbor::write_uint(s__, *(&self.expected_state_revision)); sdk__::cbor::write_text(s__, "expected_schema_commitment"); sdk__::typed::Encode::encode(&self.expected_schema_commitment, s__);  } }
impl sdk__::typed::FromValid for UpdateConfigurationRequest_Stage { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { expected_schema_commitment: <super::super::logos::module_configuration::SchemaCommitment as sdk__::typed::FromValid>::from_valid(v__.get("expected_schema_commitment")?)?, expected_state_revision: (v__.get("expected_state_revision")?).as_u64()?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, value: <super::super::logos::module_configuration::ConfigurationValue as sdk__::typed::FromValid>::from_valid(v__.get("value")?)?, }) } }
impl sdk__::wipe::Wipe for UpdateConfigurationRequest_Stage { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.expected_schema_commitment); sdk__::wipe::Wipe::wipe(&mut self.expected_state_revision); sdk__::wipe::Wipe::wipe(&mut self.target); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for UpdateConfigurationRequest_Stage { fn schema() -> &'static sdk__::schema::Node { &S__UpdateConfigurationRequest_Stage } }
static S__UpdateConfigurationRequest_Stage: sdk__::schema::Node = sdk__::schema::Node::Map(&F__301);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateConfigurationResponse {
    MapError(UpdateConfigurationResponse_MapError),
    MapStateRevisionTarget(UpdateConfigurationResponse_MapStateRevisionTarget),
}
impl sdk__::typed::Encode for UpdateConfigurationResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapError(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapStateRevisionTarget(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for UpdateConfigurationResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__UpdateConfigurationResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapError(<UpdateConfigurationResponse_MapError as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapStateRevisionTarget(<UpdateConfigurationResponse_MapStateRevisionTarget as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for UpdateConfigurationResponse { fn wipe(&mut self) { match self { Self::MapError(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapStateRevisionTarget(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for UpdateConfigurationResponse { fn schema() -> &'static sdk__::schema::Node { &S__UpdateConfigurationResponse } }
pub static S__UpdateConfigurationResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__302, &P__306);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateConfigurationResponse_MapError {
    pub error: Error,
}
impl sdk__::typed::Encode for UpdateConfigurationResponse_MapError { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "error"); sdk__::typed::Encode::encode(&self.error, s__);  } }
impl sdk__::typed::FromValid for UpdateConfigurationResponse_MapError { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { error: <Error as sdk__::typed::FromValid>::from_valid(v__.get("error")?)?, }) } }
impl sdk__::wipe::Wipe for UpdateConfigurationResponse_MapError { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.error); } }
impl sdk__::typed::Typed for UpdateConfigurationResponse_MapError { fn schema() -> &'static sdk__::schema::Node { &S__UpdateConfigurationResponse_MapError } }
static S__UpdateConfigurationResponse_MapError: sdk__::schema::Node = sdk__::schema::Node::Map(&F__307);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateConfigurationResponse_MapStateRevisionTarget {
    pub staged: ::core::option::Option<super::super::logos::module_configuration::ValueRecord>,
    pub state_revision: u64,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for UpdateConfigurationResponse_MapStateRevisionTarget { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.staged.is_some())); if let ::core::option::Option::Some(x1__) = &self.staged { sdk__::cbor::write_text(s__, "staged"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__); sdk__::cbor::write_text(s__, "state_revision"); sdk__::cbor::write_uint(s__, *(&self.state_revision));  } }
impl sdk__::typed::FromValid for UpdateConfigurationResponse_MapStateRevisionTarget { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { staged: match v__.get("staged") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<super::super::logos::module_configuration::ValueRecord as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, state_revision: (v__.get("state_revision")?).as_u64()?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for UpdateConfigurationResponse_MapStateRevisionTarget { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.staged { sdk__::wipe::Wipe::wipe(x1__); } self.staged = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.state_revision); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for UpdateConfigurationResponse_MapStateRevisionTarget { fn schema() -> &'static sdk__::schema::Node { &S__UpdateConfigurationResponse_MapStateRevisionTarget } }
static S__UpdateConfigurationResponse_MapStateRevisionTarget: sdk__::schema::Node = sdk__::schema::Node::Map(&F__308);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdatePermissionSettingsRequest {
    pub expected_revision: u64,
    pub permissions: ::std::vec::Vec<PermissionSetting>,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for UpdatePermissionSettingsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__); sdk__::cbor::write_text(s__, "permissions"); { let l1__ = &self.permissions; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "expected_revision"); sdk__::cbor::write_uint(s__, *(&self.expected_revision));  } }
impl sdk__::typed::FromValid for UpdatePermissionSettingsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { expected_revision: (v__.get("expected_revision")?).as_u64()?, permissions: { let xs1__ = (v__.get("permissions")?).as_array()?; let mut o1__: ::std::vec::Vec<PermissionSetting> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<PermissionSetting as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for UpdatePermissionSettingsRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.expected_revision); { let l1__ = &mut self.permissions; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for UpdatePermissionSettingsRequest { fn schema() -> &'static sdk__::schema::Node { &S__UpdatePermissionSettingsRequest } }
pub static S__UpdatePermissionSettingsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__310);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdatePermissionSettingsResponse {
    MapError(UpdatePermissionSettingsResponse_MapError),
    MapStateTarget(UpdatePermissionSettingsResponse_MapStateTarget),
}
impl sdk__::typed::Encode for UpdatePermissionSettingsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapError(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapStateTarget(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for UpdatePermissionSettingsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__UpdatePermissionSettingsResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapError(<UpdatePermissionSettingsResponse_MapError as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapStateTarget(<UpdatePermissionSettingsResponse_MapStateTarget as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for UpdatePermissionSettingsResponse { fn wipe(&mut self) { match self { Self::MapError(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapStateTarget(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for UpdatePermissionSettingsResponse { fn schema() -> &'static sdk__::schema::Node { &S__UpdatePermissionSettingsResponse } }
pub static S__UpdatePermissionSettingsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__311, &P__315);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdatePermissionSettingsResponse_MapError {
    pub error: Error,
}
impl sdk__::typed::Encode for UpdatePermissionSettingsResponse_MapError { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "error"); sdk__::typed::Encode::encode(&self.error, s__);  } }
impl sdk__::typed::FromValid for UpdatePermissionSettingsResponse_MapError { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { error: <Error as sdk__::typed::FromValid>::from_valid(v__.get("error")?)?, }) } }
impl sdk__::wipe::Wipe for UpdatePermissionSettingsResponse_MapError { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.error); } }
impl sdk__::typed::Typed for UpdatePermissionSettingsResponse_MapError { fn schema() -> &'static sdk__::schema::Node { &S__UpdatePermissionSettingsResponse_MapError } }
static S__UpdatePermissionSettingsResponse_MapError: sdk__::schema::Node = sdk__::schema::Node::Map(&F__316);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdatePermissionSettingsResponse_MapStateTarget {
    pub state: PermissionSettingsState,
    pub target: super::super::logos::runtime::ModuleInstanceAddress,
}
impl sdk__::typed::Encode for UpdatePermissionSettingsResponse_MapStateTarget { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "state"); sdk__::typed::Encode::encode(&self.state, s__); sdk__::cbor::write_text(s__, "target"); sdk__::typed::Encode::encode(&self.target, s__);  } }
impl sdk__::typed::FromValid for UpdatePermissionSettingsResponse_MapStateTarget { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { state: <PermissionSettingsState as sdk__::typed::FromValid>::from_valid(v__.get("state")?)?, target: <super::super::logos::runtime::ModuleInstanceAddress as sdk__::typed::FromValid>::from_valid(v__.get("target")?)?, }) } }
impl sdk__::wipe::Wipe for UpdatePermissionSettingsResponse_MapStateTarget { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.state); sdk__::wipe::Wipe::wipe(&mut self.target); } }
impl sdk__::typed::Typed for UpdatePermissionSettingsResponse_MapStateTarget { fn schema() -> &'static sdk__::schema::Node { &S__UpdatePermissionSettingsResponse_MapStateTarget } }
static S__UpdatePermissionSettingsResponse_MapStateTarget: sdk__::schema::Node = sdk__::schema::Node::Map(&F__317);
static F__1: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "expected_state_revision", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static I__2: [&sdk__::schema::Node; 2] = [&S__ApplyConfigurationResponse_MapError, &S__ApplyConfigurationResponse_MapAppliedValueRevisionStateRevisionTarget];
static P__3: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__4: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__5: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__3) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__4) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__6: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "applied_value_revision", &B__5);
static F__7: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "error", optional: false, node: &S__Error }];
static F__8: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "applied_value_revision", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "state_revision", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static F__9: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "reason", optional: true, node: &S__Reason }, sdk__::schema::Field { name: "route", optional: false, node: &super::super::logos::runtime::S__RouteId }];
static F__10: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "route", optional: false, node: &super::super::logos::runtime::S__RouteId }, sdk__::schema::Field { name: "state", optional: false, node: &S__RouteState }];
static F__11: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "state", optional: false, node: &super::super::logos::module_configuration::S__ConfigurationStateSummary }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static N__12: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static F__13: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "request_key", optional: false, node: &N__12 }];
static I__14: [&sdk__::schema::Node; 2] = [&S__CreateModuleResponse_MapError, &S__CreateModuleResponse_MapInstanceModule];
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__16: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__17: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__15) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__16) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__18: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "error", &B__17);
static F__19: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "error", optional: false, node: &S__Error }];
static F__20: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "instance", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }];
static F__21: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "provider", optional: false, node: &super::super::logos::runtime::S__ModuleProviderAddress }];
static N__22: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 1, max: 8388608 });
static F__23: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "provider", optional: false, node: &super::super::logos::runtime::S__ModuleProviderAddress }, sdk__::schema::Field { name: "surface", optional: false, node: &N__22 }];
static F__24: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "code", optional: false, node: &S__ErrorCode }, sdk__::schema::Field { name: "current_revision", optional: true, node: &sdk__::schema::UINT64 }];
static N__25: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("stale-revision"));
static N__26: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("configuration-rejected"));
static N__27: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("declaration-unavailable"));
static I__28: [&sdk__::schema::Node; 3] = [&N__25, &N__26, &N__27];
static P__29: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__30: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__31: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__32: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("stale-revision")), next: ::core::option::Option::Some(&P__29) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("configuration-rejected")), next: ::core::option::Option::Some(&P__30) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("declaration-unavailable")), next: ::core::option::Option::Some(&P__31) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__33: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__32);
static N__34: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static F__35: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "access", optional: false, node: &S__RouteAccess }, sdk__::schema::Field { name: "cardinality", optional: false, node: &S__ProviderRequirementCardinality }, sdk__::schema::Field { name: "contract", optional: false, node: &sdk__::common::logos::S__SchemaCommitment }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }, sdk__::schema::Field { name: "request_key", optional: false, node: &N__34 }];
static N__36: sdk__::schema::Node = sdk__::schema::Node::List(&S__RouteContinuation);
static N__37: sdk__::schema::Node = sdk__::schema::Node::List(&S__RouteRecord);
static F__38: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "continuations", optional: false, node: &N__36 }, sdk__::schema::Field { name: "partial", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "routes", optional: false, node: &N__37 }];
static F__39: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "implementation", optional: false, node: &S__ExecutionSelection_Implementation }, sdk__::schema::Field { name: "package", optional: true, node: &S__ExecutionSelection_Package }, sdk__::schema::Field { name: "signer", optional: true, node: &S__ExecutionSelection_Signer }];
static I__40: [&sdk__::schema::Node; 4] = [&S__ExecutionSelection_Implementation_DirectStatic, &S__ExecutionSelection_Implementation_DirectDynamic, &S__ExecutionSelection_Implementation_ImplementationSpecific, &S__ExecutionSelection_Implementation_HostedDynamic];
static P__41: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__42: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__43: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__44: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("direct_static")), next: ::core::option::Option::Some(&P__41) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("direct_dynamic")), next: ::core::option::Option::Some(&P__42) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("implementation-specific")), next: ::core::option::Option::Some(&P__43) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__45: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "strategy", &B__44);
static P__46: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__47: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__48: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__49: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__45) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("process")), next: ::core::option::Option::Some(&P__46) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("sandbox")), next: ::core::option::Option::Some(&P__47) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("container")), next: ::core::option::Option::Some(&P__48) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__50: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "placement", &B__49);
static N__51: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("direct_static"));
static F__52: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "strategy", optional: false, node: &N__51 }];
static N__53: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("direct_dynamic"));
static F__54: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "strategy", optional: false, node: &N__53 }];
static N__55: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("implementation-specific"));
static F__56: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "strategy", optional: false, node: &N__55 }];
static N__57: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("hosted_dynamic"));
static F__58: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "placement", optional: false, node: &S__ExecutionSelection_Implementation_HostedDynamic_Placement }, sdk__::schema::Field { name: "strategy", optional: false, node: &N__57 }];
static N__59: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("process"));
static N__60: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("sandbox"));
static N__61: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("container"));
static I__62: [&sdk__::schema::Node; 3] = [&N__59, &N__60, &N__61];
static P__63: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__64: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__65: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__66: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("process")), next: ::core::option::Option::Some(&P__63) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("sandbox")), next: ::core::option::Option::Some(&P__64) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("container")), next: ::core::option::Option::Some(&P__65) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__67: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__66);
static N__68: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static N__69: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static F__70: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "package", optional: false, node: &N__68 }, sdk__::schema::Field { name: "version", optional: false, node: &N__69 }];
static N__71: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("logos.package-signing.cose-sign1-slh-dsa-sha2-192s"));
static N__72: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 48, max: 48 });
static F__73: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "profile", optional: false, node: &N__71 }, sdk__::schema::Field { name: "public_key", optional: false, node: &N__72 }];
static F__74: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "intent", optional: false, node: &S__ExecutionState_Intent }, sdk__::schema::Field { name: "intent_revision", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "revision", optional: false, node: &sdk__::schema::UINT64 }];
static N__75: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("stopped"));
static N__76: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("requested"));
static N__77: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("uninitialized"));
static I__78: [&sdk__::schema::Node; 3] = [&N__75, &N__76, &N__77];
static P__79: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__80: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__81: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__82: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("stopped")), next: ::core::option::Option::Some(&P__79) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("requested")), next: ::core::option::Option::Some(&P__80) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("uninitialized")), next: ::core::option::Option::Some(&P__81) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__83: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__82);
static F__84: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "execution", optional: false, node: &S__ExecutionState }, sdk__::schema::Field { name: "instance", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }];
static F__85: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static F__86: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "state", optional: false, node: &super::super::logos::module_configuration::S__ConfigurationState }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static F__87: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static F__88: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "schema", optional: false, node: &super::super::logos::module_configuration::S__SchemaBinding }, sdk__::schema::Field { name: "state_revision", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static F__89: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static F__90: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "state", optional: false, node: &super::super::logos::module_configuration::S__ConfigurationStateSummary }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static F__91: [sdk__::schema::Field; 0] = [];
static I__92: [&sdk__::schema::Node; 2] = [&S__GetExecutionPermissionsResponse_Unavailable, &S__GetExecutionPermissionsResponse_Available];
static P__93: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__94: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__95: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__93) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__94) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__96: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "permissions", &B__95);
static N__97: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__98: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__97 }];
static N__99: sdk__::schema::Node = sdk__::schema::Node::List(&S__PermissionSetting);
static N__100: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("available"));
static F__101: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "permissions", optional: false, node: &N__99 }, sdk__::schema::Field { name: "status", optional: false, node: &N__100 }];
static F__102: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static F__103: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "execution", optional: false, node: &S__ExecutionState }, sdk__::schema::Field { name: "failure", optional: true, node: &S__FailureCode }, sdk__::schema::Field { name: "realization", optional: false, node: &S__GetExecutionSummaryResponse_Realization }, sdk__::schema::Field { name: "selection", optional: true, node: &S__ExecutionSelection }, sdk__::schema::Field { name: "state", optional: false, node: &S__State }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static N__104: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("absent"));
static N__105: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("current"));
static N__106: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unknown"));
static I__107: [&sdk__::schema::Node; 3] = [&N__104, &N__105, &N__106];
static P__108: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__109: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__110: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__111: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("absent")), next: ::core::option::Option::Some(&P__108) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("current")), next: ::core::option::Option::Some(&P__109) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("unknown")), next: ::core::option::Option::Some(&P__110) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__112: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__111);
static F__113: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static F__114: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "state", optional: false, node: &S__PermissionSettingsState }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static F__115: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "instance", optional: true, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }];
static F__116: [sdk__::schema::Field; 7] = [sdk__::schema::Field { name: "execution", optional: true, node: &S__ExecutionState }, sdk__::schema::Field { name: "failure", optional: true, node: &S__FailureCode }, sdk__::schema::Field { name: "instance", optional: true, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }, sdk__::schema::Field { name: "reason", optional: true, node: &S__Reason }, sdk__::schema::Field { name: "state", optional: false, node: &S__State }];
static F__117: [sdk__::schema::Field; 0] = [];
static F__118: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "consumer", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static F__119: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "collection", optional: false, node: &S__InventoryCollection }];
static N__120: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("routes"));
static N__121: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("modules"));
static N__122: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("provider-exports"));
static N__123: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("remote-listeners"));
static I__124: [&sdk__::schema::Node; 4] = [&N__120, &N__121, &N__122, &N__123];
static P__125: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__126: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__127: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__128: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__129: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("routes")), next: ::core::option::Option::Some(&P__125) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("modules")), next: ::core::option::Option::Some(&P__126) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("provider-exports")), next: ::core::option::Option::Some(&P__127) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("remote-listeners")), next: ::core::option::Option::Some(&P__128) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__130: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__129);
static I__131: [&sdk__::schema::Node; 2] = [&S__InvocationDescriptor_Arm0, &S__InvocationDescriptor_Arm1];
static P__132: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__133: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__134: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__132) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__133) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__135: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "endpoint", &B__134);
static N__136: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("local-transport"));
static N__137: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("logos.local.unix-stream"));
static N__138: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__139: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__136 }, sdk__::schema::Field { name: "path", optional: false, node: &S__Path }, sdk__::schema::Field { name: "profile", optional: false, node: &N__137 }, sdk__::schema::Field { name: "ticket", optional: false, node: &N__138 }];
static N__140: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("remote-transport"));
static N__141: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__142: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "endpoint", optional: false, node: &S__RemoteListenerAddress }, sdk__::schema::Field { name: "kind", optional: false, node: &N__140 }, sdk__::schema::Field { name: "provider", optional: false, node: &super::super::logos::runtime::S__ModuleProviderId }, sdk__::schema::Field { name: "runtime", optional: false, node: &super::super::logos::runtime::S__RuntimeInstanceId }, sdk__::schema::Field { name: "ticket", optional: false, node: &N__141 }];
static F__143: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "cursor", optional: true, node: &S__Cursor }, sdk__::schema::Field { name: "instance", optional: true, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "limit", optional: true, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "module", optional: true, node: &super::super::logos::runtime::S__ModuleName }];
static N__144: sdk__::schema::Node = sdk__::schema::Node::List(&S__ModuleRecord);
static F__145: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "modules", optional: false, node: &N__144 }, sdk__::schema::Field { name: "next_cursor", optional: true, node: &S__Cursor }];
static F__146: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "cursor", optional: true, node: &S__Cursor }, sdk__::schema::Field { name: "limit", optional: true, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "listener", optional: true, node: &S__RemoteListenerAddress }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }];
static N__147: sdk__::schema::Node = sdk__::schema::Node::List(&S__ProviderExportRecord);
static F__148: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "exports", optional: false, node: &N__147 }, sdk__::schema::Field { name: "next_cursor", optional: true, node: &S__Cursor }];
static F__149: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "cursor", optional: true, node: &S__Cursor }, sdk__::schema::Field { name: "limit", optional: true, node: &sdk__::schema::UINT16 }];
static N__150: sdk__::schema::Node = sdk__::schema::Node::List(&S__RemoteListenerRecord);
static F__151: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "listeners", optional: false, node: &N__150 }, sdk__::schema::Field { name: "next_cursor", optional: true, node: &S__Cursor }];
static F__152: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "cursor", optional: true, node: &S__Cursor }, sdk__::schema::Field { name: "limit", optional: true, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "module", optional: true, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }];
static N__153: sdk__::schema::Node = sdk__::schema::Node::List(&S__RouteRecord);
static F__154: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "next_cursor", optional: true, node: &S__Cursor }, sdk__::schema::Field { name: "routes", optional: false, node: &N__153 }];
static N__155: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("direct"));
static N__156: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("local-transport"));
static N__157: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("remote-transport"));
static I__158: [&sdk__::schema::Node; 3] = [&N__155, &N__156, &N__157];
static P__159: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__160: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__161: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__162: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("direct")), next: ::core::option::Option::Some(&P__159) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("local-transport")), next: ::core::option::Option::Some(&P__160) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("remote-transport")), next: ::core::option::Option::Some(&P__161) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__163: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__162);
static N__164: sdk__::schema::Node = sdk__::schema::Node::List(&sdk__::common::logos::S__SchemaCommitment);
static N__165: sdk__::schema::Node = sdk__::schema::Node::List(&sdk__::common::logos::S__SchemaCommitment);
static F__166: [sdk__::schema::Field; 13] = [sdk__::schema::Field { name: "execution", optional: true, node: &S__ExecutionState }, sdk__::schema::Field { name: "extends", optional: true, node: &N__164 }, sdk__::schema::Field { name: "failure", optional: true, node: &S__FailureCode }, sdk__::schema::Field { name: "implements", optional: true, node: &N__165 }, sdk__::schema::Field { name: "instance", optional: true, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "mode", optional: false, node: &S__Mode }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "primary_contract", optional: true, node: &sdk__::common::logos::S__SchemaCommitment }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }, sdk__::schema::Field { name: "reason", optional: true, node: &S__Reason }, sdk__::schema::Field { name: "remote", optional: true, node: &S__RemoteProviderTarget }, sdk__::schema::Field { name: "state", optional: false, node: &S__State }, sdk__::schema::Field { name: "state_assignment", optional: true, node: &super::super::logos::runtime::S__ModuleStateAssignmentId }];
static F__167: [sdk__::schema::Field; 7] = [sdk__::schema::Field { name: "failure", optional: true, node: &S__FailureCode }, sdk__::schema::Field { name: "instance", optional: true, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "new_state", optional: false, node: &S__State }, sdk__::schema::Field { name: "old_state", optional: false, node: &S__State }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }, sdk__::schema::Field { name: "reason", optional: true, node: &S__Reason }];
static N__168: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 1, max: 1048576 });
static N__169: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static F__170: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "constraints", optional: false, node: &N__168 }, sdk__::schema::Field { name: "permission", optional: false, node: &N__169 }];
static F__171: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "state", optional: false, node: &S__PermissionSettingsState }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static N__172: sdk__::schema::Node = sdk__::schema::Node::List(&S__PermissionSetting);
static F__173: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "application", optional: false, node: &S__PermissionSettingsState_Application }, sdk__::schema::Field { name: "failure", optional: true, node: &S__FailureCode }, sdk__::schema::Field { name: "permissions", optional: false, node: &N__172 }, sdk__::schema::Field { name: "revision", optional: false, node: &sdk__::schema::UINT64 }];
static N__174: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static N__175: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("applied"));
static N__176: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("pending"));
static I__177: [&sdk__::schema::Node; 3] = [&N__174, &N__175, &N__176];
static P__178: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__179: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__180: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__181: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("failed")), next: ::core::option::Option::Some(&P__178) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("applied")), next: ::core::option::Option::Some(&P__179) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("pending")), next: ::core::option::Option::Some(&P__180) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__182: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__181);
static F__183: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "enabled", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "listener", optional: false, node: &S__RemoteListenerAddress }, sdk__::schema::Field { name: "provider", optional: false, node: &super::super::logos::runtime::S__ModuleProviderAddress }];
static N__184: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("single"));
static N__185: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("all-runtime-visible"));
static I__186: [&sdk__::schema::Node; 2] = [&N__184, &N__185];
static P__187: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__188: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__189: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("single")), next: ::core::option::Option::Some(&P__187) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("all-runtime-visible")), next: ::core::option::Option::Some(&P__188) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__190: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__189);
static N__191: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("quic"));
static F__192: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "alpn", optional: true, node: &S__Alpn }, sdk__::schema::Field { name: "host", optional: false, node: &S__HostName }, sdk__::schema::Field { name: "port", optional: false, node: &S__Port }, sdk__::schema::Field { name: "profile", optional: true, node: &S__AddressProfile }, sdk__::schema::Field { name: "server_name", optional: true, node: &S__ServerName }, sdk__::schema::Field { name: "transport", optional: false, node: &N__191 }];
static F__193: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "expected_execution_revision", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "instance", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }];
static I__194: [&sdk__::schema::Node; 2] = [&S__RecoverModuleResponse_MapError, &S__RecoverModuleResponse_MapInstanceModuleState];
static P__195: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__196: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__197: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__195) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__196) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__198: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "error", &B__197);
static F__199: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "error", optional: false, node: &S__Error }];
static F__200: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "instance", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "state", optional: false, node: &S__State }];
static I__201: [&sdk__::schema::Node; 2] = [&S__QuicRuntimeAddress, &S__TlsTcpRuntimeAddress];
static P__202: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__203: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__204: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("quic")), next: ::core::option::Option::Some(&P__202) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("tls-tcp")), next: ::core::option::Option::Some(&P__203) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__205: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "transport", &B__204);
static F__206: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "address", optional: false, node: &S__RemoteListenerAddress }, sdk__::schema::Field { name: "enabled", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "runtime_control_enabled", optional: false, node: &sdk__::schema::BOOL }];
static F__207: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "module", optional: true, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderId }, sdk__::schema::Field { name: "runtime", optional: false, node: &S__RuntimeEndpoint }];
static N__208: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static F__209: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "request_key", optional: false, node: &N__208 }, sdk__::schema::Field { name: "route", optional: false, node: &super::super::logos::runtime::S__RouteId }];
static F__210: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "route", optional: false, node: &S__RouteRecord }];
static F__211: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "reason", optional: true, node: &S__Reason }];
static F__212: [sdk__::schema::Field; 0] = [];
static F__213: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "expected_execution_revision", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static I__214: [&sdk__::schema::Node; 2] = [&S__RetireModuleResponse_Map, &S__RetireModuleResponse_MapError];
static P__215: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__216: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__217: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__215) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__216) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__218: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "error", &B__217);
static F__219: [sdk__::schema::Field; 0] = [];
static F__220: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "error", optional: false, node: &S__Error }];
static N__221: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__222: sdk__::schema::Node = sdk__::schema::Node::List(&N__221);
static N__223: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__224: sdk__::schema::Node = sdk__::schema::Node::List(&N__223);
static N__225: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__226: sdk__::schema::Node = sdk__::schema::Node::List(&N__225);
static F__227: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "methods", optional: true, node: &N__222 }, sdk__::schema::Field { name: "publish_events", optional: true, node: &N__224 }, sdk__::schema::Field { name: "subscribe_events", optional: true, node: &N__226 }];
static F__228: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "provider", optional: false, node: &super::super::logos::runtime::S__ModuleProviderAddress }, sdk__::schema::Field { name: "target", optional: false, node: &S__RemoteProviderTarget }];
static F__229: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "code", optional: false, node: &S__FailureCode }, sdk__::schema::Field { name: "message", optional: true, node: &S__Reason }];
static F__230: [sdk__::schema::Field; 12] = [sdk__::schema::Field { name: "access", optional: false, node: &S__RouteAccess }, sdk__::schema::Field { name: "consumer", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }, sdk__::schema::Field { name: "decision_id", optional: true, node: &S__DecisionId }, sdk__::schema::Field { name: "expected_contract", optional: true, node: &sdk__::common::logos::S__SchemaCommitment }, sdk__::schema::Field { name: "expires_at", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "failure", optional: true, node: &S__RouteFailure }, sdk__::schema::Field { name: "instance", optional: true, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "invocation", optional: true, node: &S__InvocationDescriptor }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "route", optional: false, node: &super::super::logos::runtime::S__RouteId }, sdk__::schema::Field { name: "state", optional: false, node: &S__RouteState }, sdk__::schema::Field { name: "target_provider", optional: false, node: &super::super::logos::runtime::S__ModuleProviderAddress }];
static N__231: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ready"));
static N__232: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("closed"));
static N__233: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static N__234: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("revoked"));
static N__235: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("establishing"));
static I__236: [&sdk__::schema::Node; 5] = [&N__231, &N__232, &N__233, &N__234, &N__235];
static P__237: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__238: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__239: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__240: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__241: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static B__242: [sdk__::schema::Branch; 7] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("ready")), next: ::core::option::Option::Some(&P__237) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("closed")), next: ::core::option::Option::Some(&P__238) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("failed")), next: ::core::option::Option::Some(&P__239) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("revoked")), next: ::core::option::Option::Some(&P__240) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("establishing")), next: ::core::option::Option::Some(&P__241) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__243: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__242);
static F__244: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "module", optional: true, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "new_state", optional: false, node: &S__RouteState }, sdk__::schema::Field { name: "old_state", optional: false, node: &S__RouteState }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }, sdk__::schema::Field { name: "reason", optional: true, node: &S__Reason }, sdk__::schema::Field { name: "route", optional: false, node: &super::super::logos::runtime::S__RouteId }];
static I__245: [&sdk__::schema::Node; 3] = [&S__QuicRuntimeAddress, &S__TlsTcpRuntimeAddress, &S__UnixStreamRuntimeAddress];
static P__246: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__247: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__248: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__249: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("quic")), next: ::core::option::Option::Some(&P__247) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("tls-tcp")), next: ::core::option::Option::Some(&P__248) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__250: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "transport", &B__249);
static B__251: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__246) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__250) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__252: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "host", &B__251);
static F__253: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "address", optional: false, node: &S__RuntimeAddress }, sdk__::schema::Field { name: "runtime_instance_id", optional: true, node: &super::super::logos::runtime::S__RuntimeInstanceId }];
static F__254: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "export", optional: false, node: &S__ProviderExportRecord }];
static F__255: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "export", optional: false, node: &S__ProviderExportRecord }];
static F__256: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "listener", optional: false, node: &S__RemoteListenerRecord }];
static F__257: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "listener", optional: false, node: &S__RemoteListenerRecord }];
static F__258: [sdk__::schema::Field; 0] = [];
static F__259: [sdk__::schema::Field; 0] = [];
static F__260: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "expected_execution_revision", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "instance", optional: true, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }];
static I__261: [&sdk__::schema::Node; 2] = [&S__StartModuleResponse_MapError, &S__StartModuleResponse_MapModuleState];
static P__262: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__263: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__264: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__262) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__263) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__265: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "error", &B__264);
static F__266: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "error", optional: false, node: &S__Error }];
static F__267: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "instance", optional: true, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }, sdk__::schema::Field { name: "state", optional: false, node: &S__State }];
static N__268: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("error"));
static N__269: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ready"));
static N__270: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("loaded"));
static N__271: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("stopping"));
static N__272: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unloaded"));
static I__273: [&sdk__::schema::Node; 5] = [&N__268, &N__269, &N__270, &N__271, &N__272];
static P__274: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__275: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__276: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__277: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__278: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static B__279: [sdk__::schema::Branch; 7] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("error")), next: ::core::option::Option::Some(&P__274) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("ready")), next: ::core::option::Option::Some(&P__275) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("loaded")), next: ::core::option::Option::Some(&P__276) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("stopping")), next: ::core::option::Option::Some(&P__277) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("unloaded")), next: ::core::option::Option::Some(&P__278) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__280: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__279);
static F__281: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "expected_execution_revision", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "instance", optional: true, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }];
static I__282: [&sdk__::schema::Node; 2] = [&S__StopModuleResponse_MapError, &S__StopModuleResponse_MapModuleState];
static P__283: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__284: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__285: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__283) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__284) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__286: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "error", &B__285);
static F__287: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "error", optional: false, node: &S__Error }];
static F__288: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "instance", optional: true, node: &super::super::logos::runtime::S__ModuleInstanceId }, sdk__::schema::Field { name: "module", optional: false, node: &super::super::logos::runtime::S__ModuleName }, sdk__::schema::Field { name: "provider", optional: true, node: &super::super::logos::runtime::S__ModuleProviderAddress }, sdk__::schema::Field { name: "state", optional: false, node: &S__State }];
static N__289: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("tls-tcp"));
static F__290: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "host", optional: false, node: &S__HostName }, sdk__::schema::Field { name: "port", optional: false, node: &S__Port }, sdk__::schema::Field { name: "profile", optional: true, node: &S__AddressProfile }, sdk__::schema::Field { name: "server_name", optional: true, node: &S__ServerName }, sdk__::schema::Field { name: "transport", optional: false, node: &N__289 }];
static N__291: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unix-stream"));
static F__292: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "path", optional: false, node: &S__Path }, sdk__::schema::Field { name: "profile", optional: true, node: &S__AddressProfile }, sdk__::schema::Field { name: "transport", optional: false, node: &N__291 }];
static I__293: [&sdk__::schema::Node; 2] = [&S__UpdateConfigurationRequest_Discard, &S__UpdateConfigurationRequest_Stage];
static P__294: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__295: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__296: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("stage")), next: ::core::option::Option::Some(&P__294) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("discard")), next: ::core::option::Option::Some(&P__295) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__297: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "action", &B__296);
static N__298: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("discard"));
static F__299: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "action", optional: false, node: &N__298 }, sdk__::schema::Field { name: "expected_schema_commitment", optional: false, node: &super::super::logos::module_configuration::S__SchemaCommitment }, sdk__::schema::Field { name: "expected_state_revision", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static N__300: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("stage"));
static F__301: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "action", optional: false, node: &N__300 }, sdk__::schema::Field { name: "expected_schema_commitment", optional: false, node: &super::super::logos::module_configuration::S__SchemaCommitment }, sdk__::schema::Field { name: "expected_state_revision", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }, sdk__::schema::Field { name: "value", optional: false, node: &super::super::logos::module_configuration::S__ConfigurationValue }];
static I__302: [&sdk__::schema::Node; 2] = [&S__UpdateConfigurationResponse_MapError, &S__UpdateConfigurationResponse_MapStateRevisionTarget];
static P__303: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__304: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__305: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__303) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__304) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__306: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "error", &B__305);
static F__307: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "error", optional: false, node: &S__Error }];
static F__308: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "staged", optional: true, node: &super::super::logos::module_configuration::S__ValueRecord }, sdk__::schema::Field { name: "state_revision", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static N__309: sdk__::schema::Node = sdk__::schema::Node::List(&S__PermissionSetting);
static F__310: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "expected_revision", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "permissions", optional: false, node: &N__309 }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
static I__311: [&sdk__::schema::Node; 2] = [&S__UpdatePermissionSettingsResponse_MapError, &S__UpdatePermissionSettingsResponse_MapStateTarget];
static P__312: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__313: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__314: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__312) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__313) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__315: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "error", &B__314);
static F__316: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "error", optional: false, node: &S__Error }];
static F__317: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "state", optional: false, node: &S__PermissionSettingsState }, sdk__::schema::Field { name: "target", optional: false, node: &super::super::logos::runtime::S__ModuleInstanceAddress }];
}
}
/// The C mirror of logos_runtime_control_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_bstr_size_1_1048576_t = *const u8;
pub type logos_bstr_size_1_8388608_t = *const u8;
pub type logos_tstr_size_0_512_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_1048576_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_128_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_255_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_4096_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_512_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_64_t = *const ::std::ffi::c_char;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_module_configuration_Configuration_value_t {
    pub data: logos_bstr_size_1_8388608_t,
    pub len: usize,
}
pub type logos_logos_NS_module_configuration_Provenance_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_module_configuration_Provenance_CASE_Package_default: logos_logos_NS_module_configuration_Provenance_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_module_configuration_Provenance_CASE_Protected_provisioning: logos_logos_NS_module_configuration_Provenance_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_module_configuration_Provenance_CASE_Runtime_control_update: logos_logos_NS_module_configuration_Provenance_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_module_configuration_Provenance_t {
    pub kind: logos_logos_NS_module_configuration_Provenance_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_module_configuration_Schema_commitment_t {
    pub commitment_model: *const ::std::ffi::c_char,
    pub hash_profile: *const ::std::ffi::c_char,
    pub hash_suite: *const ::std::ffi::c_char,
    pub schema_root: [u8; 32],
    pub schema_subtree_root: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_module_configuration_Value_commitment_t {
    pub schema_subtree_root: [u8; 32],
    pub value_root: [u8; 32],
}
pub type logos_logos_NS_runtime_Module_instance_id_t = logos_tstr_size_1_128_t;
pub type logos_logos_NS_runtime_Module_name_t = logos_tstr_size_1_64_t;
pub type logos_logos_NS_runtime_Module_provider_id_t = logos_tstr_size_1_128_t;
pub type logos_logos_NS_runtime_Module_state_assignment_id_t = logos_tstr_size_1_128_t;
pub type logos_logos_NS_runtime_Route_id_t = logos_tstr_size_1_128_t;
pub type logos_logos_NS_runtime_Runtime_instance_id_t = logos_tstr_size_1_128_t;
pub type logos_logos_NS_runtime_control_Address_profile_t = logos_tstr_size_1_128_t;
pub type logos_logos_NS_runtime_control_Alpn_t = logos_tstr_size_1_255_t;
pub type logos_logos_NS_runtime_control_Cursor_t = logos_tstr_size_1_512_t;
pub type logos_logos_NS_runtime_control_Decision_id_t = logos_tstr_size_1_128_t;
pub type logos_logos_NS_runtime_control_Error_code_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Error_code_CASE_Configuration_rejected: logos_logos_NS_runtime_control_Error_code_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Error_code_CASE_Declaration_unavailable: logos_logos_NS_runtime_control_Error_code_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_runtime_control_Error_code_CASE_Stale_revision: logos_logos_NS_runtime_control_Error_code_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Error_code_t {
    pub kind: logos_logos_NS_runtime_control_Error_code_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_dynamic_t {
    pub strategy: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_static_t {
    pub strategy: *const ::std::ffi::c_char,
}
pub type logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_CASE_Container: logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_CASE_Process: logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_CASE_Sandbox: logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_t {
    pub kind: logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Implementation_specific_t {
    pub strategy: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_selection_Package_t {
    pub package: logos_tstr_size_1_128_t,
    pub version: logos_tstr_size_1_128_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_selection_Signer_t {
    pub profile: *const ::std::ffi::c_char,
    pub public_key: [u8; 48],
}
pub type logos_logos_NS_runtime_control_Execution_state_Intent_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Execution_state_Intent_CASE_Requested: logos_logos_NS_runtime_control_Execution_state_Intent_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Execution_state_Intent_CASE_Stopped: logos_logos_NS_runtime_control_Execution_state_Intent_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_runtime_control_Execution_state_Intent_CASE_Uninitialized: logos_logos_NS_runtime_control_Execution_state_Intent_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_state_Intent_t {
    pub kind: logos_logos_NS_runtime_control_Execution_state_Intent_KIND_t,
}
pub type logos_logos_NS_runtime_control_Failure_code_t = logos_tstr_size_1_64_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Unavailable_t {
    pub status: *const ::std::ffi::c_char,
}
pub type logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Get_execution_summary_response_Realization_CASE_Absent: logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Get_execution_summary_response_Realization_CASE_Current: logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_runtime_control_Get_execution_summary_response_Realization_CASE_Unknown: logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t {
    pub kind: logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_KIND_t,
}
pub type logos_logos_NS_runtime_control_Host_name_t = logos_tstr_size_1_255_t;
pub type logos_logos_NS_runtime_control_Inventory_collection_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Inventory_collection_CASE_Modules: logos_logos_NS_runtime_control_Inventory_collection_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Inventory_collection_CASE_Provider_exports: logos_logos_NS_runtime_control_Inventory_collection_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_runtime_control_Inventory_collection_CASE_Remote_listeners: logos_logos_NS_runtime_control_Inventory_collection_KIND_t = 2;
pub const LOGOS_ARM_logos_NS_runtime_control_Inventory_collection_CASE_Routes: logos_logos_NS_runtime_control_Inventory_collection_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Inventory_collection_t {
    pub kind: logos_logos_NS_runtime_control_Inventory_collection_KIND_t,
}
pub type logos_logos_NS_runtime_control_Mode_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Mode_CASE_Direct: logos_logos_NS_runtime_control_Mode_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Mode_CASE_Local_transport: logos_logos_NS_runtime_control_Mode_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_runtime_control_Mode_CASE_Remote_transport: logos_logos_NS_runtime_control_Mode_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Mode_t {
    pub kind: logos_logos_NS_runtime_control_Mode_KIND_t,
}
pub type logos_logos_NS_runtime_control_Path_t = logos_tstr_size_1_4096_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Permission_setting_t {
    pub constraints: logos_bstr_size_1_1048576_t,
    pub constraints_len: usize,
    pub permission: logos_tstr_size_1_128_t,
}
pub type logos_logos_NS_runtime_control_Permission_settings_state_Application_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Permission_settings_state_Application_CASE_Applied: logos_logos_NS_runtime_control_Permission_settings_state_Application_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Permission_settings_state_Application_CASE_Failed: logos_logos_NS_runtime_control_Permission_settings_state_Application_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_runtime_control_Permission_settings_state_Application_CASE_Pending: logos_logos_NS_runtime_control_Permission_settings_state_Application_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Permission_settings_state_Application_t {
    pub kind: logos_logos_NS_runtime_control_Permission_settings_state_Application_KIND_t,
}
pub type logos_logos_NS_runtime_control_Port_t = u16;
pub type logos_logos_NS_runtime_control_Provider_requirement_cardinality_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Provider_requirement_cardinality_CASE_All_runtime_visible: logos_logos_NS_runtime_control_Provider_requirement_cardinality_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Provider_requirement_cardinality_CASE_Single: logos_logos_NS_runtime_control_Provider_requirement_cardinality_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Provider_requirement_cardinality_t {
    pub kind: logos_logos_NS_runtime_control_Provider_requirement_cardinality_KIND_t,
}
pub type logos_logos_NS_runtime_control_Reason_t = logos_tstr_size_0_512_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Retire_module_response_AR_Map_t {
    pub _empty: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Route_access_Methods_LI_t {
    pub data: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t {
    pub data: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t {
    pub data: [u8; 32],
}
pub type logos_logos_NS_runtime_control_Route_state_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Route_state_CASE_Closed: logos_logos_NS_runtime_control_Route_state_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Route_state_CASE_Establishing: logos_logos_NS_runtime_control_Route_state_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_runtime_control_Route_state_CASE_Failed: logos_logos_NS_runtime_control_Route_state_KIND_t = 2;
pub const LOGOS_ARM_logos_NS_runtime_control_Route_state_CASE_Ready: logos_logos_NS_runtime_control_Route_state_KIND_t = 3;
pub const LOGOS_ARM_logos_NS_runtime_control_Route_state_CASE_Revoked: logos_logos_NS_runtime_control_Route_state_KIND_t = 4;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Route_state_t {
    pub kind: logos_logos_NS_runtime_control_Route_state_KIND_t,
}
pub type logos_logos_NS_runtime_control_Server_name_t = logos_tstr_size_1_255_t;
pub type logos_logos_NS_runtime_control_State_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_State_CASE_Error: logos_logos_NS_runtime_control_State_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_State_CASE_Loaded: logos_logos_NS_runtime_control_State_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_runtime_control_State_CASE_Ready: logos_logos_NS_runtime_control_State_KIND_t = 2;
pub const LOGOS_ARM_logos_NS_runtime_control_State_CASE_Stopping: logos_logos_NS_runtime_control_State_KIND_t = 3;
pub const LOGOS_ARM_logos_NS_runtime_control_State_CASE_Unloaded: logos_logos_NS_runtime_control_State_KIND_t = 4;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_State_t {
    pub kind: logos_logos_NS_runtime_control_State_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_module_configuration_Configuration_input_t {
    pub schema_commitment: logos_logos_NS_module_configuration_Schema_commitment_t,
    pub value: logos_logos_NS_module_configuration_Configuration_value_t,
    pub value_revision: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_module_configuration_Schema_binding_t {
    pub document: logos_tstr_size_1_1048576_t,
    pub has_live_reconfiguration: bool,
    pub live_reconfiguration: bool,
    pub root: logos_tstr_size_1_255_t,
    pub schema_commitment: logos_logos_NS_module_configuration_Schema_commitment_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_module_configuration_Value_record_t {
    pub provenance: logos_logos_NS_module_configuration_Provenance_t,
    pub schema_commitment: logos_logos_NS_module_configuration_Schema_commitment_t,
    pub value: logos_logos_NS_module_configuration_Configuration_value_t,
    pub value_commitment: logos_logos_NS_module_configuration_Value_commitment_t,
    pub value_revision: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_module_configuration_Value_record_metadata_t {
    pub provenance: logos_logos_NS_module_configuration_Provenance_t,
    pub schema_commitment: logos_logos_NS_module_configuration_Schema_commitment_t,
    pub value_commitment: logos_logos_NS_module_configuration_Value_commitment_t,
    pub value_revision: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_Module_instance_address_t {
    pub module_instance_id: logos_logos_NS_runtime_Module_instance_id_t,
    pub runtime_instance_id: logos_logos_NS_runtime_Runtime_instance_id_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_Module_provider_address_t {
    pub provider: logos_logos_NS_runtime_Module_provider_id_t,
    pub has_runtime_instance_id: bool,
    pub runtime_instance_id: logos_logos_NS_runtime_Runtime_instance_id_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Create_module_response_AR_Map_instance_module_t {
    pub instance: logos_logos_NS_runtime_Module_instance_id_t,
    pub module: logos_logos_NS_runtime_Module_name_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Error_t {
    pub code: logos_logos_NS_runtime_control_Error_code_t,
    pub has_current_revision: bool,
    pub current_revision: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_t {
    pub placement: logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_Placement_t,
    pub strategy: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_state_t {
    pub intent: logos_logos_NS_runtime_control_Execution_state_Intent_t,
    pub has_intent_revision: bool,
    pub intent_revision: u64,
    pub revision: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Available_t {
    pub permissions: *const logos_logos_NS_runtime_control_Permission_setting_t,
    pub permissions_count: usize,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Inventory_changed_event_t {
    pub collection: logos_logos_NS_runtime_control_Inventory_collection_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Invocation_descriptor_AR0_t {
    pub kind: *const ::std::ffi::c_char,
    pub path: logos_logos_NS_runtime_control_Path_t,
    pub profile: *const ::std::ffi::c_char,
    pub ticket: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Permission_settings_state_t {
    pub application: logos_logos_NS_runtime_control_Permission_settings_state_Application_t,
    pub has_failure: bool,
    pub failure: logos_logos_NS_runtime_control_Failure_code_t,
    pub permissions: *const logos_logos_NS_runtime_control_Permission_setting_t,
    pub permissions_count: usize,
    pub revision: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Quic_runtime_address_t {
    pub has_alpn: bool,
    pub alpn: logos_logos_NS_runtime_control_Alpn_t,
    pub host: logos_logos_NS_runtime_control_Host_name_t,
    pub port: logos_logos_NS_runtime_control_Port_t,
    pub has_profile: bool,
    pub profile: logos_logos_NS_runtime_control_Address_profile_t,
    pub has_server_name: bool,
    pub server_name: logos_logos_NS_runtime_control_Server_name_t,
    pub transport: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Recover_module_response_AR_Map_instance_module_state_t {
    pub instance: logos_logos_NS_runtime_Module_instance_id_t,
    pub module: logos_logos_NS_runtime_Module_name_t,
    pub state: logos_logos_NS_runtime_control_State_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Route_access_t {
    pub has_methods: bool,
    pub methods: *const logos_logos_NS_runtime_control_Route_access_Methods_LI_t,
    pub methods_count: usize,
    pub has_publish_events: bool,
    pub publish_events: *const logos_logos_NS_runtime_control_Route_access_Publish_events_LI_t,
    pub publish_events_count: usize,
    pub has_subscribe_events: bool,
    pub subscribe_events: *const logos_logos_NS_runtime_control_Route_access_Subscribe_events_LI_t,
    pub subscribe_events_count: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Route_failure_t {
    pub code: logos_logos_NS_runtime_control_Failure_code_t,
    pub has_message: bool,
    pub message: logos_logos_NS_runtime_control_Reason_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Tls_tcp_runtime_address_t {
    pub host: logos_logos_NS_runtime_control_Host_name_t,
    pub port: logos_logos_NS_runtime_control_Port_t,
    pub has_profile: bool,
    pub profile: logos_logos_NS_runtime_control_Address_profile_t,
    pub has_server_name: bool,
    pub server_name: logos_logos_NS_runtime_control_Server_name_t,
    pub transport: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Unix_stream_runtime_address_t {
    pub path: logos_logos_NS_runtime_control_Path_t,
    pub has_profile: bool,
    pub profile: logos_logos_NS_runtime_control_Address_profile_t,
    pub transport: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_module_configuration_Configuration_declaration_t {
    pub has_default_value: bool,
    pub default_value: logos_logos_NS_module_configuration_Configuration_value_t,
    pub schema: logos_logos_NS_module_configuration_Schema_binding_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_module_configuration_Configuration_state_t {
    pub has_current: bool,
    pub current: logos_logos_NS_module_configuration_Value_record_t,
    pub schema_commitment: logos_logos_NS_module_configuration_Schema_commitment_t,
    pub has_staged: bool,
    pub staged: logos_logos_NS_module_configuration_Value_record_t,
    pub state_revision: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_module_configuration_Configuration_state_summary_t {
    pub has_current: bool,
    pub current: logos_logos_NS_module_configuration_Value_record_metadata_t,
    pub has_schema_commitment: bool,
    pub schema_commitment: logos_logos_NS_module_configuration_Schema_commitment_t,
    pub has_staged: bool,
    pub staged: logos_logos_NS_module_configuration_Value_record_metadata_t,
    pub state_revision: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_applied_value_revision_state_revision_target_t {
    pub applied_value_revision: u64,
    pub state_revision: u64,
    pub target: logos_logos_NS_runtime_Module_instance_address_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_error_t {
    pub error: logos_logos_NS_runtime_control_Error_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Create_module_response_AR_Map_error_t {
    pub error: logos_logos_NS_runtime_control_Error_t,
}
pub type logos_logos_NS_runtime_control_Execution_selection_Implementation_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Execution_selection_Implementation_CASE_Direct_dynamic: logos_logos_NS_runtime_control_Execution_selection_Implementation_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Execution_selection_Implementation_CASE_Direct_static: logos_logos_NS_runtime_control_Execution_selection_Implementation_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_runtime_control_Execution_selection_Implementation_CASE_Hosted_dynamic: logos_logos_NS_runtime_control_Execution_selection_Implementation_KIND_t = 2;
pub const LOGOS_ARM_logos_NS_runtime_control_Execution_selection_Implementation_CASE_Implementation_specific: logos_logos_NS_runtime_control_Execution_selection_Implementation_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Execution_selection_Implementation_t_value {
    pub arm_Direct_dynamic: logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_dynamic_t,
    pub arm_Direct_static: logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Direct_static_t,
    pub arm_Hosted_dynamic: logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Hosted_dynamic_t,
    pub arm_Implementation_specific: logos_logos_NS_runtime_control_Execution_selection_Implementation_AR_Implementation_specific_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_selection_Implementation_t {
    pub kind: logos_logos_NS_runtime_control_Execution_selection_Implementation_KIND_t,
    pub value: logos_logos_NS_runtime_control_Execution_selection_Implementation_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_state_changed_event_t {
    pub execution: logos_logos_NS_runtime_control_Execution_state_t,
    pub instance: logos_logos_NS_runtime_Module_instance_id_t,
    pub module: logos_logos_NS_runtime_Module_name_t,
}
pub type logos_logos_NS_runtime_control_Get_execution_permissions_response_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Get_execution_permissions_response_CASE_Available: logos_logos_NS_runtime_control_Get_execution_permissions_response_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Get_execution_permissions_response_CASE_Unavailable: logos_logos_NS_runtime_control_Get_execution_permissions_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Get_execution_permissions_response_t_value {
    pub arm_Available: logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Available_t,
    pub arm_Unavailable: logos_logos_NS_runtime_control_Get_execution_permissions_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Get_execution_permissions_response_t {
    pub kind: logos_logos_NS_runtime_control_Get_execution_permissions_response_KIND_t,
    pub value: logos_logos_NS_runtime_control_Get_execution_permissions_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Module_state_changed_event_t {
    pub has_failure: bool,
    pub failure: logos_logos_NS_runtime_control_Failure_code_t,
    pub has_instance: bool,
    pub instance: logos_logos_NS_runtime_Module_instance_id_t,
    pub module: logos_logos_NS_runtime_Module_name_t,
    pub new_state: logos_logos_NS_runtime_control_State_t,
    pub old_state: logos_logos_NS_runtime_control_State_t,
    pub has_provider: bool,
    pub provider: logos_logos_NS_runtime_Module_provider_address_t,
    pub has_reason: bool,
    pub reason: logos_logos_NS_runtime_control_Reason_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Permission_settings_changed_event_t {
    pub state: logos_logos_NS_runtime_control_Permission_settings_state_t,
    pub target: logos_logos_NS_runtime_Module_instance_address_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Recover_module_response_AR_Map_error_t {
    pub error: logos_logos_NS_runtime_control_Error_t,
}
pub type logos_logos_NS_runtime_control_Remote_listener_address_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Remote_listener_address_CASE_logos_NS_runtime_control_Quic_runtime_address: logos_logos_NS_runtime_control_Remote_listener_address_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Remote_listener_address_CASE_logos_NS_runtime_control_Tls_tcp_runtime_address: logos_logos_NS_runtime_control_Remote_listener_address_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Remote_listener_address_t_value {
    pub arm_logos_NS_runtime_control_Quic_runtime_address: logos_logos_NS_runtime_control_Quic_runtime_address_t,
    pub arm_logos_NS_runtime_control_Tls_tcp_runtime_address: logos_logos_NS_runtime_control_Tls_tcp_runtime_address_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Remote_listener_address_t {
    pub kind: logos_logos_NS_runtime_control_Remote_listener_address_KIND_t,
    pub value: logos_logos_NS_runtime_control_Remote_listener_address_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Retire_module_response_AR_Map_error_t {
    pub error: logos_logos_NS_runtime_control_Error_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Route_state_changed_event_t {
    pub has_module: bool,
    pub module: logos_logos_NS_runtime_Module_name_t,
    pub new_state: logos_logos_NS_runtime_control_Route_state_t,
    pub old_state: logos_logos_NS_runtime_control_Route_state_t,
    pub has_provider: bool,
    pub provider: logos_logos_NS_runtime_Module_provider_address_t,
    pub has_reason: bool,
    pub reason: logos_logos_NS_runtime_control_Reason_t,
    pub route: logos_logos_NS_runtime_Route_id_t,
}
pub type logos_logos_NS_runtime_control_Runtime_address_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Runtime_address_CASE_logos_NS_runtime_control_Quic_runtime_address: logos_logos_NS_runtime_control_Runtime_address_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Runtime_address_CASE_logos_NS_runtime_control_Tls_tcp_runtime_address: logos_logos_NS_runtime_control_Runtime_address_KIND_t = 1;
pub const LOGOS_ARM_logos_NS_runtime_control_Runtime_address_CASE_logos_NS_runtime_control_Unix_stream_runtime_address: logos_logos_NS_runtime_control_Runtime_address_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Runtime_address_t_value {
    pub arm_logos_NS_runtime_control_Quic_runtime_address: logos_logos_NS_runtime_control_Quic_runtime_address_t,
    pub arm_logos_NS_runtime_control_Tls_tcp_runtime_address: logos_logos_NS_runtime_control_Tls_tcp_runtime_address_t,
    pub arm_logos_NS_runtime_control_Unix_stream_runtime_address: logos_logos_NS_runtime_control_Unix_stream_runtime_address_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Runtime_address_t {
    pub kind: logos_logos_NS_runtime_control_Runtime_address_KIND_t,
    pub value: logos_logos_NS_runtime_control_Runtime_address_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Start_module_response_AR_Map_error_t {
    pub error: logos_logos_NS_runtime_control_Error_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Start_module_response_AR_Map_module_state_t {
    pub has_instance: bool,
    pub instance: logos_logos_NS_runtime_Module_instance_id_t,
    pub module: logos_logos_NS_runtime_Module_name_t,
    pub has_provider: bool,
    pub provider: logos_logos_NS_runtime_Module_provider_address_t,
    pub state: logos_logos_NS_runtime_control_State_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Stop_module_response_AR_Map_error_t {
    pub error: logos_logos_NS_runtime_control_Error_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Stop_module_response_AR_Map_module_state_t {
    pub has_instance: bool,
    pub instance: logos_logos_NS_runtime_Module_instance_id_t,
    pub module: logos_logos_NS_runtime_Module_name_t,
    pub has_provider: bool,
    pub provider: logos_logos_NS_runtime_Module_provider_address_t,
    pub state: logos_logos_NS_runtime_control_State_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Update_configuration_request_AR_Discard_t {
    pub action: *const ::std::ffi::c_char,
    pub expected_schema_commitment: logos_logos_NS_module_configuration_Schema_commitment_t,
    pub expected_state_revision: u64,
    pub target: logos_logos_NS_runtime_Module_instance_address_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Update_configuration_request_AR_Stage_t {
    pub action: *const ::std::ffi::c_char,
    pub expected_schema_commitment: logos_logos_NS_module_configuration_Schema_commitment_t,
    pub expected_state_revision: u64,
    pub target: logos_logos_NS_runtime_Module_instance_address_t,
    pub value: logos_logos_NS_module_configuration_Configuration_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_error_t {
    pub error: logos_logos_NS_runtime_control_Error_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_state_revision_target_t {
    pub has_staged: bool,
    pub staged: logos_logos_NS_module_configuration_Value_record_t,
    pub state_revision: u64,
    pub target: logos_logos_NS_runtime_Module_instance_address_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_error_t {
    pub error: logos_logos_NS_runtime_control_Error_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_state_target_t {
    pub state: logos_logos_NS_runtime_control_Permission_settings_state_t,
    pub target: logos_logos_NS_runtime_Module_instance_address_t,
}
pub type logos_logos_NS_runtime_control_Apply_configuration_response_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Apply_configuration_response_CASE_Map_applied_value_revision_state_revision_target: logos_logos_NS_runtime_control_Apply_configuration_response_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Apply_configuration_response_CASE_Map_error: logos_logos_NS_runtime_control_Apply_configuration_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Apply_configuration_response_t_value {
    pub arm_Map_applied_value_revision_state_revision_target: logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_applied_value_revision_state_revision_target_t,
    pub arm_Map_error: logos_logos_NS_runtime_control_Apply_configuration_response_AR_Map_error_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Apply_configuration_response_t {
    pub kind: logos_logos_NS_runtime_control_Apply_configuration_response_KIND_t,
    pub value: logos_logos_NS_runtime_control_Apply_configuration_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Configuration_state_changed_event_t {
    pub state: logos_logos_NS_module_configuration_Configuration_state_summary_t,
    pub target: logos_logos_NS_runtime_Module_instance_address_t,
}
pub type logos_logos_NS_runtime_control_Create_module_response_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Create_module_response_CASE_Map_error: logos_logos_NS_runtime_control_Create_module_response_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Create_module_response_CASE_Map_instance_module: logos_logos_NS_runtime_control_Create_module_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Create_module_response_t_value {
    pub arm_Map_error: logos_logos_NS_runtime_control_Create_module_response_AR_Map_error_t,
    pub arm_Map_instance_module: logos_logos_NS_runtime_control_Create_module_response_AR_Map_instance_module_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Create_module_response_t {
    pub kind: logos_logos_NS_runtime_control_Create_module_response_KIND_t,
    pub value: logos_logos_NS_runtime_control_Create_module_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Execution_selection_t {
    pub implementation: logos_logos_NS_runtime_control_Execution_selection_Implementation_t,
    pub has_package: bool,
    pub package: logos_logos_NS_runtime_control_Execution_selection_Package_t,
    pub has_signer: bool,
    pub signer: logos_logos_NS_runtime_control_Execution_selection_Signer_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Invocation_descriptor_AR1_t {
    pub endpoint: logos_logos_NS_runtime_control_Remote_listener_address_t,
    pub kind: *const ::std::ffi::c_char,
    pub provider: logos_logos_NS_runtime_Module_provider_id_t,
    pub runtime: logos_logos_NS_runtime_Runtime_instance_id_t,
    pub ticket: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Provider_export_record_t {
    pub enabled: bool,
    pub listener: logos_logos_NS_runtime_control_Remote_listener_address_t,
    pub provider: logos_logos_NS_runtime_Module_provider_address_t,
}
pub type logos_logos_NS_runtime_control_Recover_module_response_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Recover_module_response_CASE_Map_error: logos_logos_NS_runtime_control_Recover_module_response_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Recover_module_response_CASE_Map_instance_module_state: logos_logos_NS_runtime_control_Recover_module_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Recover_module_response_t_value {
    pub arm_Map_error: logos_logos_NS_runtime_control_Recover_module_response_AR_Map_error_t,
    pub arm_Map_instance_module_state: logos_logos_NS_runtime_control_Recover_module_response_AR_Map_instance_module_state_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Recover_module_response_t {
    pub kind: logos_logos_NS_runtime_control_Recover_module_response_KIND_t,
    pub value: logos_logos_NS_runtime_control_Recover_module_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Remote_listener_record_t {
    pub address: logos_logos_NS_runtime_control_Remote_listener_address_t,
    pub enabled: bool,
    pub runtime_control_enabled: bool,
}
pub type logos_logos_NS_runtime_control_Retire_module_response_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Retire_module_response_CASE_Map: logos_logos_NS_runtime_control_Retire_module_response_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Retire_module_response_CASE_Map_error: logos_logos_NS_runtime_control_Retire_module_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Retire_module_response_t_value {
    pub arm_Map: logos_logos_NS_runtime_control_Retire_module_response_AR_Map_t,
    pub arm_Map_error: logos_logos_NS_runtime_control_Retire_module_response_AR_Map_error_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Retire_module_response_t {
    pub kind: logos_logos_NS_runtime_control_Retire_module_response_KIND_t,
    pub value: logos_logos_NS_runtime_control_Retire_module_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Runtime_endpoint_t {
    pub address: logos_logos_NS_runtime_control_Runtime_address_t,
    pub has_runtime_instance_id: bool,
    pub runtime_instance_id: logos_logos_NS_runtime_Runtime_instance_id_t,
}
pub type logos_logos_NS_runtime_control_Start_module_response_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Start_module_response_CASE_Map_error: logos_logos_NS_runtime_control_Start_module_response_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Start_module_response_CASE_Map_module_state: logos_logos_NS_runtime_control_Start_module_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Start_module_response_t_value {
    pub arm_Map_error: logos_logos_NS_runtime_control_Start_module_response_AR_Map_error_t,
    pub arm_Map_module_state: logos_logos_NS_runtime_control_Start_module_response_AR_Map_module_state_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Start_module_response_t {
    pub kind: logos_logos_NS_runtime_control_Start_module_response_KIND_t,
    pub value: logos_logos_NS_runtime_control_Start_module_response_t_value,
}
pub type logos_logos_NS_runtime_control_Stop_module_response_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Stop_module_response_CASE_Map_error: logos_logos_NS_runtime_control_Stop_module_response_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Stop_module_response_CASE_Map_module_state: logos_logos_NS_runtime_control_Stop_module_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Stop_module_response_t_value {
    pub arm_Map_error: logos_logos_NS_runtime_control_Stop_module_response_AR_Map_error_t,
    pub arm_Map_module_state: logos_logos_NS_runtime_control_Stop_module_response_AR_Map_module_state_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Stop_module_response_t {
    pub kind: logos_logos_NS_runtime_control_Stop_module_response_KIND_t,
    pub value: logos_logos_NS_runtime_control_Stop_module_response_t_value,
}
pub type logos_logos_NS_runtime_control_Update_configuration_request_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Update_configuration_request_CASE_Discard: logos_logos_NS_runtime_control_Update_configuration_request_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Update_configuration_request_CASE_Stage: logos_logos_NS_runtime_control_Update_configuration_request_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Update_configuration_request_t_value {
    pub arm_Discard: logos_logos_NS_runtime_control_Update_configuration_request_AR_Discard_t,
    pub arm_Stage: logos_logos_NS_runtime_control_Update_configuration_request_AR_Stage_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Update_configuration_request_t {
    pub kind: logos_logos_NS_runtime_control_Update_configuration_request_KIND_t,
    pub value: logos_logos_NS_runtime_control_Update_configuration_request_t_value,
}
pub type logos_logos_NS_runtime_control_Update_configuration_response_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Update_configuration_response_CASE_Map_error: logos_logos_NS_runtime_control_Update_configuration_response_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Update_configuration_response_CASE_Map_state_revision_target: logos_logos_NS_runtime_control_Update_configuration_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Update_configuration_response_t_value {
    pub arm_Map_error: logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_error_t,
    pub arm_Map_state_revision_target: logos_logos_NS_runtime_control_Update_configuration_response_AR_Map_state_revision_target_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Update_configuration_response_t {
    pub kind: logos_logos_NS_runtime_control_Update_configuration_response_KIND_t,
    pub value: logos_logos_NS_runtime_control_Update_configuration_response_t_value,
}
pub type logos_logos_NS_runtime_control_Update_permission_settings_response_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Update_permission_settings_response_CASE_Map_error: logos_logos_NS_runtime_control_Update_permission_settings_response_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Update_permission_settings_response_CASE_Map_state_target: logos_logos_NS_runtime_control_Update_permission_settings_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Update_permission_settings_response_t_value {
    pub arm_Map_error: logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_error_t,
    pub arm_Map_state_target: logos_logos_NS_runtime_control_Update_permission_settings_response_AR_Map_state_target_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Update_permission_settings_response_t {
    pub kind: logos_logos_NS_runtime_control_Update_permission_settings_response_KIND_t,
    pub value: logos_logos_NS_runtime_control_Update_permission_settings_response_t_value,
}
pub type logos_logos_NS_runtime_control_Invocation_descriptor_KIND_t = u32;
pub const LOGOS_ARM_logos_NS_runtime_control_Invocation_descriptor_CASE0: logos_logos_NS_runtime_control_Invocation_descriptor_KIND_t = 0;
pub const LOGOS_ARM_logos_NS_runtime_control_Invocation_descriptor_CASE1: logos_logos_NS_runtime_control_Invocation_descriptor_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_logos_NS_runtime_control_Invocation_descriptor_t_value {
    pub arm_0: logos_logos_NS_runtime_control_Invocation_descriptor_AR0_t,
    pub arm_1: logos_logos_NS_runtime_control_Invocation_descriptor_AR1_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Invocation_descriptor_t {
    pub kind: logos_logos_NS_runtime_control_Invocation_descriptor_KIND_t,
    pub value: logos_logos_NS_runtime_control_Invocation_descriptor_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Remote_provider_target_t {
    pub has_module: bool,
    pub module: logos_logos_NS_runtime_Module_name_t,
    pub has_provider: bool,
    pub provider: logos_logos_NS_runtime_Module_provider_id_t,
    pub runtime: logos_logos_NS_runtime_control_Runtime_endpoint_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Module_record_t {
    pub has_execution: bool,
    pub execution: logos_logos_NS_runtime_control_Execution_state_t,
    pub has_extends: bool,
    pub extends: *const sdk__::abi::c::logos_schema_commitment_t,
    pub extends_count: usize,
    pub has_failure: bool,
    pub failure: logos_logos_NS_runtime_control_Failure_code_t,
    pub has_implements: bool,
    pub implements: *const sdk__::abi::c::logos_schema_commitment_t,
    pub implements_count: usize,
    pub has_instance: bool,
    pub instance: logos_logos_NS_runtime_Module_instance_id_t,
    pub mode: logos_logos_NS_runtime_control_Mode_t,
    pub module: logos_logos_NS_runtime_Module_name_t,
    pub has_primary_contract: bool,
    pub primary_contract: sdk__::abi::c::logos_schema_commitment_t,
    pub has_provider: bool,
    pub provider: logos_logos_NS_runtime_Module_provider_address_t,
    pub has_reason: bool,
    pub reason: logos_logos_NS_runtime_control_Reason_t,
    pub has_remote: bool,
    pub remote: logos_logos_NS_runtime_control_Remote_provider_target_t,
    pub state: logos_logos_NS_runtime_control_State_t,
    pub has_state_assignment: bool,
    pub state_assignment: logos_logos_NS_runtime_Module_state_assignment_id_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Route_continuation_t {
    pub provider: logos_logos_NS_runtime_Module_provider_address_t,
    pub target: logos_logos_NS_runtime_control_Remote_provider_target_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_logos_NS_runtime_control_Route_record_t {
    pub access: logos_logos_NS_runtime_control_Route_access_t,
    pub consumer: logos_logos_NS_runtime_Module_instance_address_t,
    pub has_decision_id: bool,
    pub decision_id: logos_logos_NS_runtime_control_Decision_id_t,
    pub has_expected_contract: bool,
    pub expected_contract: sdk__::abi::c::logos_schema_commitment_t,
    pub has_expires_at: bool,
    pub expires_at: u64,
    pub has_failure: bool,
    pub failure: logos_logos_NS_runtime_control_Route_failure_t,
    pub has_instance: bool,
    pub instance: logos_logos_NS_runtime_Module_instance_id_t,
    pub has_invocation: bool,
    pub invocation: logos_logos_NS_runtime_control_Invocation_descriptor_t,
    pub module: logos_logos_NS_runtime_Module_name_t,
    pub route: logos_logos_NS_runtime_Route_id_t,
    pub state: logos_logos_NS_runtime_control_Route_state_t,
    pub target_provider: logos_logos_NS_runtime_Module_provider_address_t,
}
pub type logos_logos_NS_runtime_control_Apply_configuration_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u64, *const logos_logos_NS_runtime_Module_instance_address_t, *mut logos_logos_NS_runtime_control_Apply_configuration_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Close_route_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, logos_logos_NS_runtime_control_Reason_t, logos_logos_NS_runtime_Route_id_t, *mut logos_logos_NS_runtime_Route_id_t, *mut logos_logos_NS_runtime_control_Route_state_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Create_module_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_logos_NS_runtime_Module_name_t, logos_tstr_size_1_128_t, *mut logos_logos_NS_runtime_control_Create_module_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Describe_provider_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_logos_NS_runtime_Module_provider_address_t, *mut logos_logos_NS_runtime_Module_provider_address_t, *mut logos_bstr_size_1_8388608_t, *mut usize) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Establish_route_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_logos_NS_runtime_control_Route_access_t, *const logos_logos_NS_runtime_control_Provider_requirement_cardinality_t, *const sdk__::abi::c::logos_schema_commitment_t, bool, *const logos_logos_NS_runtime_Module_provider_address_t, logos_tstr_size_1_128_t, *mut *mut logos_logos_NS_runtime_control_Route_continuation_t, *mut usize, *mut bool, *mut *mut logos_logos_NS_runtime_control_Route_record_t, *mut usize) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Get_configuration_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_logos_NS_runtime_Module_instance_address_t, *mut logos_logos_NS_module_configuration_Configuration_state_t, *mut logos_logos_NS_runtime_Module_instance_address_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Get_configuration_schema_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_logos_NS_runtime_Module_instance_address_t, *mut logos_logos_NS_module_configuration_Schema_binding_t, *mut u64, *mut logos_logos_NS_runtime_Module_instance_address_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Get_configuration_summary_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_logos_NS_runtime_Module_instance_address_t, *mut logos_logos_NS_module_configuration_Configuration_state_summary_t, *mut logos_logos_NS_runtime_Module_instance_address_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Get_execution_permissions_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_logos_NS_runtime_control_Get_execution_permissions_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Get_execution_summary_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_logos_NS_runtime_Module_instance_address_t, *mut logos_logos_NS_runtime_control_Execution_state_t, *mut bool, *mut logos_logos_NS_runtime_control_Failure_code_t, *mut logos_logos_NS_runtime_control_Get_execution_summary_response_Realization_t, *mut bool, *mut logos_logos_NS_runtime_control_Execution_selection_t, *mut logos_logos_NS_runtime_control_State_t, *mut logos_logos_NS_runtime_Module_instance_address_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Get_permission_settings_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_logos_NS_runtime_Module_instance_address_t, *mut logos_logos_NS_runtime_control_Permission_settings_state_t, *mut logos_logos_NS_runtime_Module_instance_address_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Get_readiness_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, logos_logos_NS_runtime_Module_instance_id_t, logos_logos_NS_runtime_Module_name_t, bool, *const logos_logos_NS_runtime_Module_provider_address_t, *mut bool, *mut logos_logos_NS_runtime_control_Execution_state_t, *mut bool, *mut logos_logos_NS_runtime_control_Failure_code_t, *mut bool, *mut logos_logos_NS_runtime_Module_instance_id_t, *mut logos_logos_NS_runtime_Module_name_t, *mut bool, *mut logos_logos_NS_runtime_Module_provider_address_t, *mut bool, *mut logos_logos_NS_runtime_control_Reason_t, *mut logos_logos_NS_runtime_control_State_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Get_self_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_logos_NS_runtime_Module_instance_address_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_List_modules_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, logos_logos_NS_runtime_control_Cursor_t, bool, logos_logos_NS_runtime_Module_instance_id_t, bool, u16, bool, logos_logos_NS_runtime_Module_name_t, *mut *mut logos_logos_NS_runtime_control_Module_record_t, *mut usize, *mut bool, *mut logos_logos_NS_runtime_control_Cursor_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_List_provider_exports_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, logos_logos_NS_runtime_control_Cursor_t, bool, u16, bool, *const logos_logos_NS_runtime_control_Remote_listener_address_t, bool, *const logos_logos_NS_runtime_Module_provider_address_t, *mut *mut logos_logos_NS_runtime_control_Provider_export_record_t, *mut usize, *mut bool, *mut logos_logos_NS_runtime_control_Cursor_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_List_remote_listeners_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, logos_logos_NS_runtime_control_Cursor_t, bool, u16, *mut *mut logos_logos_NS_runtime_control_Remote_listener_record_t, *mut usize, *mut bool, *mut logos_logos_NS_runtime_control_Cursor_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_List_routes_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, logos_logos_NS_runtime_control_Cursor_t, bool, u16, bool, logos_logos_NS_runtime_Module_name_t, bool, *const logos_logos_NS_runtime_Module_provider_address_t, *mut bool, *mut logos_logos_NS_runtime_control_Cursor_t, *mut *mut logos_logos_NS_runtime_control_Route_record_t, *mut usize) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Recover_module_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u64, logos_logos_NS_runtime_Module_instance_id_t, logos_logos_NS_runtime_Module_name_t, *mut logos_logos_NS_runtime_control_Recover_module_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Renew_route_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_1_128_t, logos_logos_NS_runtime_Route_id_t, *mut logos_logos_NS_runtime_control_Route_record_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Report_failure_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, logos_logos_NS_runtime_control_Reason_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Retire_module_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u64, *const logos_logos_NS_runtime_Module_instance_address_t, *mut logos_logos_NS_runtime_control_Retire_module_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Set_provider_export_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_logos_NS_runtime_control_Provider_export_record_t, *mut logos_logos_NS_runtime_control_Provider_export_record_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Set_remote_listener_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_logos_NS_runtime_control_Remote_listener_record_t, *mut logos_logos_NS_runtime_control_Remote_listener_record_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Shutdown_runtime_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Start_module_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, u64, bool, logos_logos_NS_runtime_Module_instance_id_t, logos_logos_NS_runtime_Module_name_t, bool, *const logos_logos_NS_runtime_Module_provider_address_t, *mut logos_logos_NS_runtime_control_Start_module_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Stop_module_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, u64, bool, logos_logos_NS_runtime_Module_instance_id_t, logos_logos_NS_runtime_Module_name_t, bool, *const logos_logos_NS_runtime_Module_provider_address_t, *mut logos_logos_NS_runtime_control_Stop_module_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Update_configuration_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_logos_NS_runtime_control_Update_configuration_request_t, *mut logos_logos_NS_runtime_control_Update_configuration_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_logos_NS_runtime_control_Update_permission_settings_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u64, *const logos_logos_NS_runtime_control_Permission_setting_t, usize, *const logos_logos_NS_runtime_Module_instance_address_t, *mut logos_logos_NS_runtime_control_Update_permission_settings_response_t) -> sdk__::abi::c::logos_result_t;
}
