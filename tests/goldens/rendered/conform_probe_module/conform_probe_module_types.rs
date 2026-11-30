// conform_probe_module_types.rs: the Rust types, codec and schema of the conform_probe_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module conform_probe_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_conform_probe_module_MODULE_name"), ("init", "logos_conform_probe_module_MODULE_init"), ("destroy", "logos_conform_probe_module_MODULE_destroy"), ("call_surface", "logos_conform_probe_module_MODULE_call_surface"), ("free", "logos_conform_probe_module_MODULE_free"), ("dispatch", "logos_conform_probe_module_MODULE_dispatch"), ("call", "logos_conform_probe_module_CALL_conform_probe_Capabilities"), ("call", "logos_conform_probe_module_CALL_conform_probe_Counts"), ("call", "logos_conform_probe_module_CALL_conform_probe_Hold_gate"), ("call", "logos_conform_probe_module_CALL_conform_probe_Lane_job"), ("call", "logos_conform_probe_module_CALL_conform_probe_Publish_burst"), ("call", "logos_conform_probe_module_CALL_conform_probe_Release_gate"), ("call", "logos_conform_probe_module_CALL_conform_probe_Trigger_panic")];

#[rustfmt::skip]
pub mod conform_probe {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BurstEvent {
    pub data: sdk__::typed::BoundedBytes<0, 262144>,
    pub seq: u64,
}
impl sdk__::typed::Encode for BurstEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "seq"); sdk__::cbor::write_uint(s__, *(&self.seq)); sdk__::cbor::write_text(s__, "data"); sdk__::cbor::write_bytes(s__, (&self.data).as_bytes());  } }
impl sdk__::typed::FromValid for BurstEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { data: <sdk__::typed::BoundedBytes<0, 262144>>::new((v__.get("data")?).as_bytes()?).ok()?, seq: (v__.get("seq")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for BurstEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.data); sdk__::wipe::Wipe::wipe(&mut self.seq); } }
impl sdk__::typed::Typed for BurstEvent { fn schema() -> &'static sdk__::schema::Node { &S__BurstEvent } }
impl sdk__::provider::Event for BurstEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"conform_probe.burst_event"; }
pub static S__BurstEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilitiesRequest {
}
impl sdk__::typed::Encode for CapabilitiesRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for CapabilitiesRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for CapabilitiesRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for CapabilitiesRequest { fn schema() -> &'static sdk__::schema::Node { &S__CapabilitiesRequest } }
pub static S__CapabilitiesRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__3);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilitiesResponse {
    pub async_api: bool,
    pub mode: Mode,
    pub probes: ::std::vec::Vec<ProbeKind>,
}
impl sdk__::typed::Encode for CapabilitiesResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "mode"); sdk__::typed::Encode::encode(&self.mode, s__); sdk__::cbor::write_text(s__, "probes"); { let l1__ = &self.probes; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "async_api"); sdk__::cbor::write_bool(s__, *(&self.async_api));  } }
impl sdk__::typed::FromValid for CapabilitiesResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { async_api: (v__.get("async_api")?).as_bool()?, mode: <Mode as sdk__::typed::FromValid>::from_valid(v__.get("mode")?)?, probes: { let xs1__ = (v__.get("probes")?).as_array()?; let mut o1__: ::std::vec::Vec<ProbeKind> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<ProbeKind as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for CapabilitiesResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.async_api); sdk__::wipe::Wipe::wipe(&mut self.mode); { let l1__ = &mut self.probes; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for CapabilitiesResponse { fn schema() -> &'static sdk__::schema::Node { &S__CapabilitiesResponse } }
pub static S__CapabilitiesResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__5);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CountsRequest {
}
impl sdk__::typed::Encode for CountsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for CountsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for CountsRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for CountsRequest { fn schema() -> &'static sdk__::schema::Node { &S__CountsRequest } }
pub static S__CountsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__6);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CountsResponse {
    pub invocations_outstanding: u64,
    pub last_publish_refusal_code: u32,
    pub live_tasks: u64,
    pub posts_refused: u64,
    pub publish_refusals: u64,
    pub running_lane_jobs: u64,
}
impl sdk__::typed::Encode for CountsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 6usize); sdk__::cbor::write_text(s__, "live_tasks"); sdk__::cbor::write_uint(s__, *(&self.live_tasks)); sdk__::cbor::write_text(s__, "posts_refused"); sdk__::cbor::write_uint(s__, *(&self.posts_refused)); sdk__::cbor::write_text(s__, "publish_refusals"); sdk__::cbor::write_uint(s__, *(&self.publish_refusals)); sdk__::cbor::write_text(s__, "running_lane_jobs"); sdk__::cbor::write_uint(s__, *(&self.running_lane_jobs)); sdk__::cbor::write_text(s__, "invocations_outstanding"); sdk__::cbor::write_uint(s__, *(&self.invocations_outstanding)); sdk__::cbor::write_text(s__, "last_publish_refusal_code"); sdk__::cbor::write_uint(s__, u64::from(*(&self.last_publish_refusal_code)));  } }
impl sdk__::typed::FromValid for CountsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { invocations_outstanding: (v__.get("invocations_outstanding")?).as_u64()?, last_publish_refusal_code: <u32>::try_from((v__.get("last_publish_refusal_code")?).as_u64()?).ok()?, live_tasks: (v__.get("live_tasks")?).as_u64()?, posts_refused: (v__.get("posts_refused")?).as_u64()?, publish_refusals: (v__.get("publish_refusals")?).as_u64()?, running_lane_jobs: (v__.get("running_lane_jobs")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for CountsResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.invocations_outstanding); sdk__::wipe::Wipe::wipe(&mut self.last_publish_refusal_code); sdk__::wipe::Wipe::wipe(&mut self.live_tasks); sdk__::wipe::Wipe::wipe(&mut self.posts_refused); sdk__::wipe::Wipe::wipe(&mut self.publish_refusals); sdk__::wipe::Wipe::wipe(&mut self.running_lane_jobs); } }
impl sdk__::typed::Typed for CountsResponse { fn schema() -> &'static sdk__::schema::Node { &S__CountsResponse } }
pub static S__CountsResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__7);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoldGateRequest {
    pub gate: u32,
    pub timeout_ms: ::core::option::Option<u32>,
}
impl sdk__::typed::Encode for HoldGateRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.timeout_ms.is_some())); sdk__::cbor::write_text(s__, "gate"); sdk__::cbor::write_uint(s__, u64::from(*(&self.gate))); if let ::core::option::Option::Some(x1__) = &self.timeout_ms { sdk__::cbor::write_text(s__, "timeout_ms"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); }  } }
impl sdk__::typed::FromValid for HoldGateRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { gate: <u32>::try_from((v__.get("gate")?).as_u64()?).ok()?, timeout_ms: match v__.get("timeout_ms") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for HoldGateRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.gate); if let ::core::option::Option::Some(x1__) = &mut self.timeout_ms { sdk__::wipe::Wipe::wipe(x1__); } self.timeout_ms = ::core::option::Option::None; } }
impl sdk__::typed::Typed for HoldGateRequest { fn schema() -> &'static sdk__::schema::Node { &S__HoldGateRequest } }
pub static S__HoldGateRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__8);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoldGateResponse {
    pub cancelled: bool,
    pub released: bool,
    pub thread: u64,
}
impl sdk__::typed::Encode for HoldGateResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "thread"); sdk__::cbor::write_uint(s__, *(&self.thread)); sdk__::cbor::write_text(s__, "released"); sdk__::cbor::write_bool(s__, *(&self.released)); sdk__::cbor::write_text(s__, "cancelled"); sdk__::cbor::write_bool(s__, *(&self.cancelled));  } }
impl sdk__::typed::FromValid for HoldGateResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { cancelled: (v__.get("cancelled")?).as_bool()?, released: (v__.get("released")?).as_bool()?, thread: (v__.get("thread")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for HoldGateResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.cancelled); sdk__::wipe::Wipe::wipe(&mut self.released); sdk__::wipe::Wipe::wipe(&mut self.thread); } }
impl sdk__::typed::Typed for HoldGateResponse { fn schema() -> &'static sdk__::schema::Node { &S__HoldGateResponse } }
pub static S__HoldGateResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__9);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaneJobRequest {
    pub gate: u32,
    pub hold_ms: u32,
    pub lane: LaneKind,
    pub observe_cancel: bool,
}
impl sdk__::typed::Encode for LaneJobRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "gate"); sdk__::cbor::write_uint(s__, u64::from(*(&self.gate))); sdk__::cbor::write_text(s__, "lane"); sdk__::typed::Encode::encode(&self.lane, s__); sdk__::cbor::write_text(s__, "hold_ms"); sdk__::cbor::write_uint(s__, u64::from(*(&self.hold_ms))); sdk__::cbor::write_text(s__, "observe_cancel"); sdk__::cbor::write_bool(s__, *(&self.observe_cancel));  } }
impl sdk__::typed::FromValid for LaneJobRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { gate: <u32>::try_from((v__.get("gate")?).as_u64()?).ok()?, hold_ms: <u32>::try_from((v__.get("hold_ms")?).as_u64()?).ok()?, lane: <LaneKind as sdk__::typed::FromValid>::from_valid(v__.get("lane")?)?, observe_cancel: (v__.get("observe_cancel")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for LaneJobRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.gate); sdk__::wipe::Wipe::wipe(&mut self.hold_ms); sdk__::wipe::Wipe::wipe(&mut self.lane); sdk__::wipe::Wipe::wipe(&mut self.observe_cancel); } }
impl sdk__::typed::Typed for LaneJobRequest { fn schema() -> &'static sdk__::schema::Node { &S__LaneJobRequest } }
pub static S__LaneJobRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__10);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaneJobResponse {
    pub cancelled: bool,
    pub completed: bool,
    pub refused: bool,
    pub thread: u64,
}
impl sdk__::typed::Encode for LaneJobResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "thread"); sdk__::cbor::write_uint(s__, *(&self.thread)); sdk__::cbor::write_text(s__, "refused"); sdk__::cbor::write_bool(s__, *(&self.refused)); sdk__::cbor::write_text(s__, "cancelled"); sdk__::cbor::write_bool(s__, *(&self.cancelled)); sdk__::cbor::write_text(s__, "completed"); sdk__::cbor::write_bool(s__, *(&self.completed));  } }
impl sdk__::typed::FromValid for LaneJobResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { cancelled: (v__.get("cancelled")?).as_bool()?, completed: (v__.get("completed")?).as_bool()?, refused: (v__.get("refused")?).as_bool()?, thread: (v__.get("thread")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for LaneJobResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.cancelled); sdk__::wipe::Wipe::wipe(&mut self.completed); sdk__::wipe::Wipe::wipe(&mut self.refused); sdk__::wipe::Wipe::wipe(&mut self.thread); } }
impl sdk__::typed::Typed for LaneJobResponse { fn schema() -> &'static sdk__::schema::Node { &S__LaneJobResponse } }
pub static S__LaneJobResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__11);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaneKind {
    Wait,
    Refuse,
}
impl sdk__::typed::Encode for LaneKind { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Wait => { sdk__::cbor::write_text(s__, "wait"); } Self::Refuse => { sdk__::cbor::write_text(s__, "refuse"); } } } }
impl sdk__::typed::FromValid for LaneKind { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__LaneKind, v__)? { 0 => ::core::option::Option::Some(Self::Wait), 1 => ::core::option::Option::Some(Self::Refuse), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for LaneKind { fn wipe(&mut self) { match self { Self::Wait => {} Self::Refuse => {} }} }
impl sdk__::typed::Typed for LaneKind { fn schema() -> &'static sdk__::schema::Node { &S__LaneKind } }
pub static S__LaneKind: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__14, &P__18);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Shared,
    Confined,
}
impl sdk__::typed::Encode for Mode { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Shared => { sdk__::cbor::write_text(s__, "shared"); } Self::Confined => { sdk__::cbor::write_text(s__, "confined"); } } } }
impl sdk__::typed::FromValid for Mode { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Mode, v__)? { 0 => ::core::option::Option::Some(Self::Shared), 1 => ::core::option::Option::Some(Self::Confined), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Mode { fn wipe(&mut self) { match self { Self::Shared => {} Self::Confined => {} }} }
impl sdk__::typed::Typed for Mode { fn schema() -> &'static sdk__::schema::Node { &S__Mode } }
pub static S__Mode: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__21, &P__25);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PanicWhere {
    Lane,
    Async,
    Handler,
    EndCallback,
}
impl sdk__::typed::Encode for PanicWhere { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Lane => { sdk__::cbor::write_text(s__, "lane"); } Self::Async => { sdk__::cbor::write_text(s__, "async"); } Self::Handler => { sdk__::cbor::write_text(s__, "handler"); } Self::EndCallback => { sdk__::cbor::write_text(s__, "end_callback"); } } } }
impl sdk__::typed::FromValid for PanicWhere { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PanicWhere, v__)? { 0 => ::core::option::Option::Some(Self::Lane), 1 => ::core::option::Option::Some(Self::Async), 2 => ::core::option::Option::Some(Self::Handler), 3 => ::core::option::Option::Some(Self::EndCallback), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PanicWhere { fn wipe(&mut self) { match self { Self::Lane => {} Self::Async => {} Self::Handler => {} Self::EndCallback => {} }} }
impl sdk__::typed::Typed for PanicWhere { fn schema() -> &'static sdk__::schema::Node { &S__PanicWhere } }
pub static S__PanicWhere: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__30, &P__36);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeKind {
    Gate,
    Lane,
    Fatal,
    Panic,
    Counts,
    Publish,
    Consumer,
}
impl sdk__::typed::Encode for ProbeKind { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Gate => { sdk__::cbor::write_text(s__, "gate"); } Self::Lane => { sdk__::cbor::write_text(s__, "lane"); } Self::Fatal => { sdk__::cbor::write_text(s__, "fatal"); } Self::Panic => { sdk__::cbor::write_text(s__, "panic"); } Self::Counts => { sdk__::cbor::write_text(s__, "counts"); } Self::Publish => { sdk__::cbor::write_text(s__, "publish"); } Self::Consumer => { sdk__::cbor::write_text(s__, "consumer"); } } } }
impl sdk__::typed::FromValid for ProbeKind { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ProbeKind, v__)? { 0 => ::core::option::Option::Some(Self::Gate), 1 => ::core::option::Option::Some(Self::Lane), 2 => ::core::option::Option::Some(Self::Fatal), 3 => ::core::option::Option::Some(Self::Panic), 4 => ::core::option::Option::Some(Self::Counts), 5 => ::core::option::Option::Some(Self::Publish), 6 => ::core::option::Option::Some(Self::Consumer), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ProbeKind { fn wipe(&mut self) { match self { Self::Gate => {} Self::Lane => {} Self::Fatal => {} Self::Panic => {} Self::Counts => {} Self::Publish => {} Self::Consumer => {} }} }
impl sdk__::typed::Typed for ProbeKind { fn schema() -> &'static sdk__::schema::Node { &S__ProbeKind } }
pub static S__ProbeKind: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__44, &P__53);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishBurstRequest {
    pub count: u32,
    pub payload_size: u32,
    pub scoped: bool,
}
impl sdk__::typed::Encode for PublishBurstRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "count"); sdk__::cbor::write_uint(s__, u64::from(*(&self.count))); sdk__::cbor::write_text(s__, "scoped"); sdk__::cbor::write_bool(s__, *(&self.scoped)); sdk__::cbor::write_text(s__, "payload_size"); sdk__::cbor::write_uint(s__, u64::from(*(&self.payload_size)));  } }
impl sdk__::typed::FromValid for PublishBurstRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { count: <u32>::try_from((v__.get("count")?).as_u64()?).ok()?, payload_size: <u32>::try_from((v__.get("payload_size")?).as_u64()?).ok()?, scoped: (v__.get("scoped")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for PublishBurstRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.count); sdk__::wipe::Wipe::wipe(&mut self.payload_size); sdk__::wipe::Wipe::wipe(&mut self.scoped); } }
impl sdk__::typed::Typed for PublishBurstRequest { fn schema() -> &'static sdk__::schema::Node { &S__PublishBurstRequest } }
pub static S__PublishBurstRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__54);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishBurstResponse {
    pub accepted: u32,
    pub refused: u32,
    pub results: ::std::vec::Vec<u32>,
}
impl sdk__::typed::Encode for PublishBurstResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "refused"); sdk__::cbor::write_uint(s__, u64::from(*(&self.refused))); sdk__::cbor::write_text(s__, "results"); { let l1__ = &self.results; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } } sdk__::cbor::write_text(s__, "accepted"); sdk__::cbor::write_uint(s__, u64::from(*(&self.accepted)));  } }
impl sdk__::typed::FromValid for PublishBurstResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { accepted: <u32>::try_from((v__.get("accepted")?).as_u64()?).ok()?, refused: <u32>::try_from((v__.get("refused")?).as_u64()?).ok()?, results: { let xs1__ = (v__.get("results")?).as_array()?; let mut o1__: ::std::vec::Vec<u32> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<u32>::try_from((x1__).as_u64()?).ok()?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for PublishBurstResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.accepted); sdk__::wipe::Wipe::wipe(&mut self.refused); { let l1__ = &mut self.results; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for PublishBurstResponse { fn schema() -> &'static sdk__::schema::Node { &S__PublishBurstResponse } }
pub static S__PublishBurstResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__56);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseGateRequest {
    pub gate: u32,
}
impl sdk__::typed::Encode for ReleaseGateRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "gate"); sdk__::cbor::write_uint(s__, u64::from(*(&self.gate)));  } }
impl sdk__::typed::FromValid for ReleaseGateRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { gate: <u32>::try_from((v__.get("gate")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ReleaseGateRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.gate); } }
impl sdk__::typed::Typed for ReleaseGateRequest { fn schema() -> &'static sdk__::schema::Node { &S__ReleaseGateRequest } }
pub static S__ReleaseGateRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__57);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseGateResponse {
    pub released_waiters: u32,
}
impl sdk__::typed::Encode for ReleaseGateResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "released_waiters"); sdk__::cbor::write_uint(s__, u64::from(*(&self.released_waiters)));  } }
impl sdk__::typed::FromValid for ReleaseGateResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { released_waiters: <u32>::try_from((v__.get("released_waiters")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ReleaseGateResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.released_waiters); } }
impl sdk__::typed::Typed for ReleaseGateResponse { fn schema() -> &'static sdk__::schema::Node { &S__ReleaseGateResponse } }
pub static S__ReleaseGateResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__58);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriggerPanicRequest {
    pub r#where: PanicWhere,
}
impl sdk__::typed::Encode for TriggerPanicRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "where"); sdk__::typed::Encode::encode(&self.r#where, s__);  } }
impl sdk__::typed::FromValid for TriggerPanicRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { r#where: <PanicWhere as sdk__::typed::FromValid>::from_valid(v__.get("where")?)?, }) } }
impl sdk__::wipe::Wipe for TriggerPanicRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.r#where); } }
impl sdk__::typed::Typed for TriggerPanicRequest { fn schema() -> &'static sdk__::schema::Node { &S__TriggerPanicRequest } }
pub static S__TriggerPanicRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__59);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriggerPanicResponse {
    pub survived: bool,
}
impl sdk__::typed::Encode for TriggerPanicResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "survived"); sdk__::cbor::write_bool(s__, *(&self.survived));  } }
impl sdk__::typed::FromValid for TriggerPanicResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { survived: (v__.get("survived")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for TriggerPanicResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.survived); } }
impl sdk__::typed::Typed for TriggerPanicResponse { fn schema() -> &'static sdk__::schema::Node { &S__TriggerPanicResponse } }
pub static S__TriggerPanicResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__60);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 0, max: 262144 });
static F__2: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "data", optional: false, node: &N__1 }, sdk__::schema::Field { name: "seq", optional: false, node: &sdk__::schema::UINT64 }];
static F__3: [sdk__::schema::Field; 0] = [];
static N__4: sdk__::schema::Node = sdk__::schema::Node::List(&S__ProbeKind);
static F__5: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "async_api", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "mode", optional: false, node: &S__Mode }, sdk__::schema::Field { name: "probes", optional: false, node: &N__4 }];
static F__6: [sdk__::schema::Field; 0] = [];
static F__7: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "invocations_outstanding", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "last_publish_refusal_code", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "live_tasks", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "posts_refused", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "publish_refusals", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "running_lane_jobs", optional: false, node: &sdk__::schema::UINT64 }];
static F__8: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "gate", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "timeout_ms", optional: true, node: &sdk__::schema::UINT32 }];
static F__9: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "cancelled", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "released", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "thread", optional: false, node: &sdk__::schema::UINT64 }];
static F__10: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "gate", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "hold_ms", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "lane", optional: false, node: &S__LaneKind }, sdk__::schema::Field { name: "observe_cancel", optional: false, node: &sdk__::schema::BOOL }];
static F__11: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "cancelled", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "completed", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "refused", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "thread", optional: false, node: &sdk__::schema::UINT64 }];
static N__12: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("wait"));
static N__13: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("refuse"));
static I__14: [&sdk__::schema::Node; 2] = [&N__12, &N__13];
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__16: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__17: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("wait")), next: ::core::option::Option::Some(&P__15) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("refuse")), next: ::core::option::Option::Some(&P__16) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__18: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__17);
static N__19: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("shared"));
static N__20: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("confined"));
static I__21: [&sdk__::schema::Node; 2] = [&N__19, &N__20];
static P__22: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__23: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__24: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("shared")), next: ::core::option::Option::Some(&P__22) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("confined")), next: ::core::option::Option::Some(&P__23) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__25: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__24);
static N__26: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("lane"));
static N__27: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("async"));
static N__28: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("handler"));
static N__29: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("end_callback"));
static I__30: [&sdk__::schema::Node; 4] = [&N__26, &N__27, &N__28, &N__29];
static P__31: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__32: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__33: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__34: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__35: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("lane")), next: ::core::option::Option::Some(&P__31) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("async")), next: ::core::option::Option::Some(&P__32) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("handler")), next: ::core::option::Option::Some(&P__33) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("end_callback")), next: ::core::option::Option::Some(&P__34) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__36: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__35);
static N__37: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("gate"));
static N__38: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("lane"));
static N__39: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("fatal"));
static N__40: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("panic"));
static N__41: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("counts"));
static N__42: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("publish"));
static N__43: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("consumer"));
static I__44: [&sdk__::schema::Node; 7] = [&N__37, &N__38, &N__39, &N__40, &N__41, &N__42, &N__43];
static P__45: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__46: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__47: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__48: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__49: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__50: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__51: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static B__52: [sdk__::schema::Branch; 9] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("gate")), next: ::core::option::Option::Some(&P__45) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("lane")), next: ::core::option::Option::Some(&P__46) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("fatal")), next: ::core::option::Option::Some(&P__47) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("panic")), next: ::core::option::Option::Some(&P__48) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("counts")), next: ::core::option::Option::Some(&P__49) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("publish")), next: ::core::option::Option::Some(&P__50) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("consumer")), next: ::core::option::Option::Some(&P__51) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__53: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__52);
static F__54: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "count", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "payload_size", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "scoped", optional: false, node: &sdk__::schema::BOOL }];
static N__55: sdk__::schema::Node = sdk__::schema::Node::List(&sdk__::schema::UINT32);
static F__56: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "accepted", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "refused", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "results", optional: false, node: &N__55 }];
static F__57: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "gate", optional: false, node: &sdk__::schema::UINT32 }];
static F__58: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "released_waiters", optional: false, node: &sdk__::schema::UINT32 }];
static F__59: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "where", optional: false, node: &S__PanicWhere }];
static F__60: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "survived", optional: false, node: &sdk__::schema::BOOL }];
}
/// The C mirror of conform_probe_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_bstr_size_0_262144_t = *const u8;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_conform_probe_Burst_event_t {
    pub data: logos_bstr_size_0_262144_t,
    pub data_len: usize,
    pub seq: u64,
}
pub type logos_conform_probe_Lane_kind_KIND_t = u32;
pub const LOGOS_ARM_conform_probe_Lane_kind_CASE_Refuse: logos_conform_probe_Lane_kind_KIND_t = 0;
pub const LOGOS_ARM_conform_probe_Lane_kind_CASE_Wait: logos_conform_probe_Lane_kind_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_conform_probe_Lane_kind_t {
    pub kind: logos_conform_probe_Lane_kind_KIND_t,
}
pub type logos_conform_probe_Mode_KIND_t = u32;
pub const LOGOS_ARM_conform_probe_Mode_CASE_Confined: logos_conform_probe_Mode_KIND_t = 0;
pub const LOGOS_ARM_conform_probe_Mode_CASE_Shared: logos_conform_probe_Mode_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_conform_probe_Mode_t {
    pub kind: logos_conform_probe_Mode_KIND_t,
}
pub type logos_conform_probe_Panic_where_KIND_t = u32;
pub const LOGOS_ARM_conform_probe_Panic_where_CASE_Async: logos_conform_probe_Panic_where_KIND_t = 0;
pub const LOGOS_ARM_conform_probe_Panic_where_CASE_End_callback: logos_conform_probe_Panic_where_KIND_t = 1;
pub const LOGOS_ARM_conform_probe_Panic_where_CASE_Handler: logos_conform_probe_Panic_where_KIND_t = 2;
pub const LOGOS_ARM_conform_probe_Panic_where_CASE_Lane: logos_conform_probe_Panic_where_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_conform_probe_Panic_where_t {
    pub kind: logos_conform_probe_Panic_where_KIND_t,
}
pub type logos_conform_probe_Probe_kind_KIND_t = u32;
pub const LOGOS_ARM_conform_probe_Probe_kind_CASE_Consumer: logos_conform_probe_Probe_kind_KIND_t = 0;
pub const LOGOS_ARM_conform_probe_Probe_kind_CASE_Counts: logos_conform_probe_Probe_kind_KIND_t = 1;
pub const LOGOS_ARM_conform_probe_Probe_kind_CASE_Fatal: logos_conform_probe_Probe_kind_KIND_t = 2;
pub const LOGOS_ARM_conform_probe_Probe_kind_CASE_Gate: logos_conform_probe_Probe_kind_KIND_t = 3;
pub const LOGOS_ARM_conform_probe_Probe_kind_CASE_Lane: logos_conform_probe_Probe_kind_KIND_t = 4;
pub const LOGOS_ARM_conform_probe_Probe_kind_CASE_Panic: logos_conform_probe_Probe_kind_KIND_t = 5;
pub const LOGOS_ARM_conform_probe_Probe_kind_CASE_Publish: logos_conform_probe_Probe_kind_KIND_t = 6;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_conform_probe_Probe_kind_t {
    pub kind: logos_conform_probe_Probe_kind_KIND_t,
}
pub type logos_conform_probe_Capabilities_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut bool, *mut logos_conform_probe_Mode_t, *mut *mut logos_conform_probe_Probe_kind_t, *mut usize) -> sdk__::abi::c::logos_result_t;
pub type logos_conform_probe_Counts_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut u64, *mut u32, *mut u64, *mut u64, *mut u64, *mut u64) -> sdk__::abi::c::logos_result_t;
pub type logos_conform_probe_Hold_gate_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u32, bool, u32, *mut bool, *mut bool, *mut u64) -> sdk__::abi::c::logos_result_t;
pub type logos_conform_probe_Lane_job_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u32, u32, *const logos_conform_probe_Lane_kind_t, bool, *mut bool, *mut bool, *mut bool, *mut u64) -> sdk__::abi::c::logos_result_t;
pub type logos_conform_probe_Publish_burst_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u32, u32, bool, *mut u32, *mut u32, *mut *mut u32, *mut usize) -> sdk__::abi::c::logos_result_t;
pub type logos_conform_probe_Release_gate_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u32, *mut u32) -> sdk__::abi::c::logos_result_t;
pub type logos_conform_probe_Trigger_panic_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_conform_probe_Panic_where_t, *mut bool) -> sdk__::abi::c::logos_result_t;
}
