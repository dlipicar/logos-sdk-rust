//! Shared-mode provider runtime [SPEC INTERFACE §2.4, §2.6, §2.7, §2.8, §2.9.3; CONFIG §6, §8]
//! (stepSDK-plan §3.2, §3.3, §7.1 R3).
//!
//! A shared-mode module implements the generated `<Module>Provider` trait on a `Send + Sync` type
//! `M`. Its generated `<stem>_provider.rs` implements [`SharedRuntime`] for `Provider<M>`, and
//! wiring `type Hooks = logos_sdk::provider::SharedHooks<Provider<M>>;` beside `<stem>_module.rs`
//! exports every C ABI symbol directly.

use crate::abi::{
    LOGOS_C_CONTEXT_MODEL, LOGOS_C_CONTEXT_PROFILE, LOGOS_C_CONTEXT_SUITE, LOGOS_CALLER_MODULE,
    LOGOS_CALLER_SYSTEM_SERVICE, LOGOS_INVOCATION_CONTEXT_ABI_VERSION,
    LOGOS_MODULE_INIT_ABI_VERSION, LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION, LogosCallerView,
    LogosInvocationContext, LogosInvocationContextVtable, LogosModuleContext, LogosModuleInitInput,
    LogosPublishFn, LogosResponseOwner, LogosResult, LogosRuntimeControlBinding,
    LogosRuntimeControlVtable, LogosUtf8View,
};
use crate::alloc;
use crate::bindings::BindingUse;
use crate::cbor::{self, DecodeOptions, Value};
use crate::diag;
use crate::failure::{
    ErrorCode, Failure, InvalidParamsDetail, InvalidParamsReason, MAX_DETAIL_BYTES,
    MAX_MESSAGE_BYTES, PathSegment,
};
use crate::module::{Binding, Hooks};
use crate::panic::{self, FailState};
use crate::report::{self, HandoffFn, ReleaseSet};
use crate::schema;
use crate::service::ServiceThread;
use crate::typed::{self, Typed};
use crate::wipe::Wipe;
use std::ffi::{CStr, c_char, c_void};
use std::marker::PhantomData;
use std::sync::Arc;

/// [SPEC CONFIG §6] Maximum encoded length of a configuration value (8 MiB).
const MAX_CONFIGURATION_VALUE_BYTES: usize = 8_388_608;

/// [SPEC CONFIG §2, §6] The configuration-schema commitment a module was built against:
/// the schema root and its root type's subtree root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConfigurationRoots {
    /// The configuration document's schema root.
    pub schema_root: [u8; 32],
    /// The configuration root declaration's subtree root.
    pub subtree_root: [u8; 32],
}

/// An event payload declared by a contract or implemented interface [SPEC INTERFACE §1.5, §2.5].
pub trait Event: Typed {
    /// The complete schema event identifier, NUL-terminated for the C ABI.
    const EVENT_ID: &'static CStr;
}

/// [SPEC INTERFACE §2.9.3] Origin kind of an authenticated provider invocation caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallerKind {
    /// `LOGOS_CALLER_MODULE`
    Module,
    /// `LOGOS_CALLER_SYSTEM_SERVICE`
    SystemService,
}

/// [SPEC INTERFACE §2.9.3] Authenticated origin of the active provider entry: copied out of the
/// invocation context, never borrowed past the query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caller {
    /// Whether the caller is a module instance or a system service.
    pub kind: CallerKind,
    /// The caller's runtime instance identifier.
    pub runtime_instance: String,
    /// The caller's module instance identifier (`None` for a system service).
    pub module_instance: Option<String>,
}

/// The Runtime bindings one module instance received at `_MODULE_init` [SPEC INTERFACE §2.6, §5.2].
/// A clone may be given to any thread. Once the instance is destroyed every operation is refused with
/// `NOT_READY`; `_MODULE_destroy` waits for those in progress.
#[derive(Clone, Debug)]
pub struct Services {
    runtime_control: *const LogosRuntimeControlBinding,
    publish_fn: Option<LogosPublishFn>,
    publish_user_data: *mut c_void,
    invocation_access_state: *mut c_void,
    invocation_access_current:
        Option<unsafe extern "C" fn(state: *mut c_void) -> *const LogosInvocationContext>,
    fail: Arc<FailState>,
}

// SAFETY: The Runtime Control binding, publish callback, and invocation access are owned by the
// Runtime for the instance's lifetime and are thread-safe by INTERFACE §2.6 and §2.8. They are used
// inside a `BindingUse` only, which none begins after that lifetime.
unsafe impl Send for Services {}
// SAFETY: As above.
unsafe impl Sync for Services {}

impl Services {
    /// Builds [`Services`] from a validated [`LogosModuleInitInput`].
    fn from_input(input: &LogosModuleInitInput, fail: &Arc<FailState>) -> Self {
        Services {
            runtime_control: input.runtime_control,
            publish_fn: input.publish,
            publish_user_data: input.publish_user_data,
            invocation_access_state: input.invocation_access.state,
            invocation_access_current: input.invocation_access.current,
            fail: Arc::clone(fail),
        }
    }

    /// The instance's failure state, which a consumer's handlers fail too.
    pub(crate) fn fail_state(&self) -> &Arc<FailState> {
        &self.fail
    }

    /// Raw Runtime Control binding pointer (for consumer bindings in R5), null once the instance is being
    /// destroyed. `_MODULE_destroy` does not wait for what the module does with it.
    pub fn runtime_control(&self) -> *const LogosRuntimeControlBinding {
        match self.fail.bindings.begin_use() {
            Ok(binding) => self.runtime_control_in(&binding),
            Err(_) => std::ptr::null(),
        }
    }

    /// The pointer for a use that has begun.
    pub(crate) fn runtime_control_in(
        &self,
        _: &BindingUse<'_>,
    ) -> *const LogosRuntimeControlBinding {
        self.runtime_control
    }

    /// Whether the Runtime supplied an instance-wide publish callback.
    pub fn has_publish(&self) -> bool {
        self.publish_fn.is_some()
    }

    /// [SPEC INTERFACE §2.5, §2.6, §5.2] Publishes one pre-encoded CBOR event through the
    /// instance-wide publish callback.
    pub fn publish_encoded(&self, event_id: &CStr, data: &[u8]) -> Result<(), Failure> {
        let Some(publish) = self.publish_fn else {
            return Err(Failure::new(ErrorCode::NotReady, "this instance has no publish callback"));
        };
        if data.is_empty() {
            return Err(Failure::module("an event payload is one CBOR map"));
        }
        let _binding = self.fail.bindings.begin_use()?;
        // SAFETY: `publish` and `publish_user_data` were validated at init and remain valid until
        // `_MODULE_destroy` returns; `event_id` is NUL-terminated and `data` has `data.len()` bytes.
        let rc = unsafe {
            publish(self.publish_user_data, event_id.as_ptr(), data.as_ptr(), data.len())
        };
        let Some(code) = ErrorCode::from_raw(rc) else {
            return Err(Failure::module(format!("the publish callback returned code {}", rc.0)));
        };
        if code == ErrorCode::Ok {
            return Ok(());
        }
        Err(Failure::new(
            code,
            format!("the publish callback refused {}", event_id.to_string_lossy()),
        ))
    }

    /// Encodes, validates, and publishes a typed event through the instance-wide publish callback.
    pub fn publish<E: Event>(&self, event: &E) -> Result<(), Failure> {
        let bytes = encode_checked_event::<E>(event)?;
        self.publish_encoded(E::EVENT_ID, &bytes)
    }

    /// The active entry's context, for the use that it comes with.
    fn active_invocation(
        &self,
    ) -> Result<(*const LogosInvocationContext, BindingUse<'_>), Failure> {
        let binding = self.fail.bindings.begin_use()?;
        let ctx = match self.invocation_access_current {
            // SAFETY: `invocation_access` was validated at init and stays valid until destroy returns.
            Some(current) => unsafe { current(self.invocation_access_state) },
            None => std::ptr::null(),
        };
        if ctx.is_null() {
            return Err(Failure::new(
                ErrorCode::NotReady,
                "no active provider entry on this thread",
            ));
        }
        // SAFETY: `ctx` was returned by the Runtime's `invocation_access.current`.
        unsafe { check_invocation_context(ctx)? };
        Ok((ctx, binding))
    }

    /// [SPEC INTERFACE §2.9.3] Publishes one pre-encoded CBOR event in the active invocation's
    /// scope.
    pub fn publish_scoped_encoded(&self, event_id: &CStr, data: &[u8]) -> Result<(), Failure> {
        let (ctx, _binding) = self.active_invocation()?;
        if data.is_empty() {
            return Err(Failure::module("an event payload is one CBOR map"));
        }
        // SAFETY: `ctx` and its vtable were validated by `check_invocation_context`.
        let r = unsafe {
            let vtable = &*(*ctx).vtable;
            let publish = vtable.publish.expect("checked by check_invocation_context");
            publish(ctx, event_id.as_ptr(), data.as_ptr(), data.len())
        };
        // SAFETY: `r` is the status returned by the Runtime's invocation context.
        unsafe { read_status(r) }
    }

    /// Encodes, validates, and publishes a typed event in the active invocation's scope.
    pub fn publish_scoped<E: Event>(&self, event: &E) -> Result<(), Failure> {
        let bytes = encode_checked_event::<E>(event)?;
        self.publish_scoped_encoded(E::EVENT_ID, &bytes)
    }

    /// [SPEC INTERFACE §2.9.3] Whether the active provider entry's invocation has been cancelled;
    /// `false` outside a provider entry.
    pub fn is_cancelled(&self) -> bool {
        let Ok((ctx, _binding)) = self.active_invocation() else {
            return false;
        };
        // SAFETY: `ctx` and `vtable.is_cancelled` were validated above.
        unsafe {
            let vtable = &*(*ctx).vtable;
            let f = vtable.is_cancelled.expect("checked by check_invocation_context");
            f(ctx)
        }
    }

    /// [SPEC INTERFACE §2.9.3] Returns the authenticated origin of the active provider entry.
    pub fn caller(&self) -> Result<Caller, Failure> {
        let (ctx, _binding) = self.active_invocation()?;
        let mut view = LogosCallerView {
            kind: 0,
            runtime_instance_id: LogosUtf8View { data: std::ptr::null(), len: 0 },
            module_instance_id: LogosUtf8View { data: std::ptr::null(), len: 0 },
        };
        // SAFETY: `ctx` and `vtable.caller` were validated by `check_invocation_context`.
        let r = unsafe {
            let vtable = &*(*ctx).vtable;
            let f = vtable.caller.expect("checked by check_invocation_context");
            f(ctx, &mut view)
        };
        // SAFETY: `r` is the status returned by `vtable.caller`.
        unsafe { read_status(r)? };
        // SAFETY: `view` was populated by a successful `vtable.caller`.
        unsafe { parse_caller_view(&view) }
    }
}

/// What a module's `init` receives [SPEC INTERFACE §2.6]. The state directory and raw
/// configuration bytes are owned copies: the C init input is borrowed only for `_MODULE_init`.
#[derive(Clone, Debug)]
pub struct ModuleInit {
    /// Runtime bindings valid until `_MODULE_destroy` returns.
    pub services: Services,
    /// Optional state directory path.
    pub state_dir: Option<String>,
    /// Optional raw `configuration_input` CBOR bytes.
    pub configuration: Option<Vec<u8>>,
    /// Delivered configuration value revision (for configured modules).
    pub configuration_revision: Option<u64>,
}

// ABI checks (exact I66 order from logos_sdk_common/abi/checks.nim) ----------------------------

fn check_versioned(
    what: &str,
    version: u32,
    size: usize,
    supported: u32,
    extent: usize,
) -> Result<(), Failure> {
    if version != supported {
        return Err(Failure::new(
            ErrorCode::VersionMismatch,
            format!("{what}: unsupported version {version} (supported: {supported})"),
        ));
    }
    if size < extent {
        return Err(Failure::new(
            ErrorCode::VersionMismatch,
            format!(
                "{what}: struct_size {size} is below the {extent} bytes version {supported} defines"
            ),
        ));
    }
    Ok(())
}

/// [SPEC INTERFACE §5.2] Validates a Runtime Control binding before use (I66 order).
///
/// # Safety
///
/// `b` must be null or point to a readable `LogosRuntimeControlBinding`.
pub unsafe fn check_runtime_control(b: *const LogosRuntimeControlBinding) -> Result<(), Failure> {
    const WHAT: &str = "Runtime Control binding";
    if b.is_null() {
        return Err(Failure::module(format!("{WHAT}: null vtable")));
    }
    // SAFETY: `b` is non-null per caller contract.
    let b = unsafe { &*b };
    if b.vtable.is_null() {
        return Err(Failure::module(format!("{WHAT}: null vtable")));
    }
    if b.state.is_null() {
        return Err(Failure::module(format!("{WHAT}: null state")));
    }
    // SAFETY: `b.vtable` is non-null; read only header fields before extent check.
    let (ver, size) = unsafe { ((*b.vtable).abi_version, (*b.vtable).struct_size) };
    check_versioned(
        WHAT,
        ver,
        size,
        LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION,
        size_of::<LogosRuntimeControlVtable>(),
    )?;
    // SAFETY: extent covers the full version-3 vtable.
    let v = unsafe { &*b.vtable };
    let ops: [(&str, bool); 9] = [
        ("call", v.call.is_some()),
        ("release_response", v.release_response.is_some()),
        ("subscribe", v.subscribe.is_some()),
        ("unsubscribe", v.unsubscribe.is_some()),
        ("materialize_route", v.materialize_route.is_some()),
        ("connect_remote", v.connect_remote.is_some()),
        ("release", v.release.is_some()),
        ("prepare_call", v.prepare_call.is_some()),
        ("observe_subscription_end", v.observe_subscription_end.is_some()),
    ];
    for (name, present) in ops {
        if !present {
            return Err(Failure::module(format!("{WHAT}: null required operation {name}")));
        }
    }
    Ok(())
}

/// [SPEC INTERFACE §2.9.3, §5.2] Validates an invocation context before use (I66 order).
///
/// # Safety
///
/// `c` must be null or point to a readable `LogosInvocationContext`.
pub unsafe fn check_invocation_context(c: *const LogosInvocationContext) -> Result<(), Failure> {
    const WHAT: &str = "invocation context";
    if c.is_null() {
        return Err(Failure::module(format!("{WHAT}: null vtable")));
    }
    // SAFETY: `c` is non-null.
    let c = unsafe { &*c };
    if c.vtable.is_null() {
        return Err(Failure::module(format!("{WHAT}: null vtable")));
    }
    if c.state.is_null() {
        return Err(Failure::module(format!("{WHAT}: null state")));
    }
    // SAFETY: `c.vtable` is non-null; read header fields first.
    let (ver, size) = unsafe { ((*c.vtable).abi_version, (*c.vtable).struct_size) };
    check_versioned(
        WHAT,
        ver,
        size,
        LOGOS_INVOCATION_CONTEXT_ABI_VERSION,
        size_of::<LogosInvocationContextVtable>(),
    )?;
    // SAFETY: extent covers the full vtable.
    let v = unsafe { &*c.vtable };
    if v.caller.is_none() {
        return Err(Failure::module(format!("{WHAT}: null required operation caller")));
    }
    if v.is_cancelled.is_none() {
        return Err(Failure::module(format!("{WHAT}: null required operation is_cancelled")));
    }
    if v.publish.is_none() {
        return Err(Failure::module(format!("{WHAT}: null required operation publish")));
    }
    Ok(())
}

/// [SPEC INTERFACE §5.2] Checks raw configuration pointer & length and deterministic CBOR.
///
/// # Safety
///
/// If `p` is non-null and `len > 0`, `p` must point to `len` readable bytes.
pub unsafe fn check_configuration_bytes(
    p: *const u8,
    len: usize,
    required: bool,
) -> Result<(), Failure> {
    if p.is_null() && len == 0 {
        if required {
            return Err(Failure::new(ErrorCode::InvalidParams, "configuration: absent"));
        }
        return Ok(());
    }
    if p.is_null() || len == 0 {
        return Err(Failure::new(
            ErrorCode::InvalidParams,
            "configuration: pointer and length disagree",
        ));
    }
    // SAFETY: `p` is non-null with `len > 0`.
    let bytes = unsafe { std::slice::from_raw_parts(p, len) };
    cbor::decode(bytes, &DecodeOptions::STRICT).map_err(|e| {
        Failure::new(
            ErrorCode::InvalidParams,
            format!("configuration: not one deterministic-CBOR value: {e}"),
        )
    })?;
    Ok(())
}

/// [SPEC INTERFACE §2.6, §5.2] Checks `_MODULE_init`'s input in exact I66 order.
///
/// # Safety
///
/// `input` must be null or point to a readable `LogosModuleInitInput` up to its `struct_size`.
pub unsafe fn check_init_input(
    input: *const LogosModuleInitInput,
    declares_events: bool,
) -> Result<(), Failure> {
    const WHAT: &str = "initialization input";
    if input.is_null() {
        return Err(Failure::module(format!("{WHAT}: null")));
    }
    // SAFETY: `input` is non-null; read header fields before extent check.
    let (ver, size) = unsafe { ((*input).abi_version, (*input).struct_size) };
    check_versioned(
        WHAT,
        ver,
        size,
        LOGOS_MODULE_INIT_ABI_VERSION,
        size_of::<LogosModuleInitInput>(),
    )?;
    // SAFETY: extent covers the full version-3 init input.
    let inp = unsafe { &*input };
    if inp.runtime_control.is_null() {
        return Err(Failure::module(format!("{WHAT}: null runtime_control")));
    }
    // SAFETY: checked non-null.
    unsafe { check_runtime_control(inp.runtime_control)? };
    if inp.invocation_access.state.is_null() {
        return Err(Failure::module(format!("{WHAT}: null invocation_access.state")));
    }
    if inp.invocation_access.current.is_none() {
        return Err(Failure::module(format!("{WHAT}: null invocation_access.current")));
    }
    if declares_events && inp.publish.is_none() {
        return Err(Failure::module(format!(
            "{WHAT}: the call surface declares events but publish is null"
        )));
    }
    // SAFETY: per caller contract.
    unsafe {
        check_configuration_bytes(inp.configuration_cbor, inp.configuration_cbor_len, false)?
    };
    if !inp.state_dir.is_null() {
        // SAFETY: non-null `state_dir` is a NUL-terminated C string.
        let c = unsafe { CStr::from_ptr(inp.state_dir) };
        if std::str::from_utf8(c.to_bytes()).is_err() {
            return Err(Failure::new(
                ErrorCode::InvalidParams,
                format!("{WHAT}: state_dir is not UTF-8"),
            ));
        }
    }
    Ok(())
}

/// Reads a returned `LogosResult` into `Result<(), Failure>` (exact `abi/checks.nim:readStatus`).
///
/// # Safety
///
/// `r`'s non-null pointers must be readable per INTERFACE §5.2.
pub unsafe fn read_status(r: LogosResult) -> Result<(), Failure> {
    let message = if r.message.is_null() {
        None
    } else {
        // Read at most MAX_MESSAGE_BYTES + 1 bytes looking for NUL.
        let p = r.message.cast::<u8>();
        let mut n = 0usize;
        // SAFETY: per INTERFACE §5.2, a message is readable up to one byte past its limit.
        while n <= MAX_MESSAGE_BYTES && unsafe { *p.add(n) } != 0 {
            n += 1;
        }
        if n > MAX_MESSAGE_BYTES {
            return Err(Failure::bare(ErrorCode::Module));
        }
        // SAFETY: `n` readable bytes before NUL.
        let slice = unsafe { std::slice::from_raw_parts(p, n) };
        let Ok(s) = std::str::from_utf8(slice) else {
            return Err(Failure::bare(ErrorCode::Module));
        };
        Some(s.to_owned())
    };
    let detail_bytes = if r.detail.is_null() && r.detail_len == 0 {
        None
    } else if r.detail.is_null() || r.detail_len == 0 || r.detail_len > MAX_DETAIL_BYTES {
        return Err(Failure::bare(ErrorCode::Module));
    } else {
        // SAFETY: non-null with valid length.
        Some(unsafe { std::slice::from_raw_parts(r.detail, r.detail_len) })
    };
    let Some(code) = ErrorCode::from_raw(r.code) else {
        return Err(Failure::bare(ErrorCode::Module));
    };
    if code == ErrorCode::Ok {
        if message.is_some() || detail_bytes.is_some() {
            return Err(Failure::bare(ErrorCode::Module));
        }
        return Ok(());
    }
    let detail = if let Some(raw) = detail_bytes {
        if code != ErrorCode::InvalidParams {
            return Err(Failure::bare(ErrorCode::Module));
        }
        let Ok(val) = cbor::decode(raw, &DecodeOptions::STRICT) else {
            return Err(Failure::bare(ErrorCode::Module));
        };
        if schema::validate(&crate::common::logos::S__InvalidParamsDetail, &val, false).is_err() {
            return Err(Failure::bare(ErrorCode::Module));
        }
        let reason = match val.get("reason").and_then(Value::as_str) {
            Some("malformed-cbor") => InvalidParamsReason::MalformedCbor,
            Some("schema-mismatch") => InvalidParamsReason::SchemaMismatch,
            Some("non-deterministic-cbor") => InvalidParamsReason::NonDeterministicCbor,
            Some("configuration-schema-mismatch") => {
                InvalidParamsReason::ConfigurationSchemaMismatch
            }
            _ => return Err(Failure::bare(ErrorCode::Module)),
        };
        let path = val.get("path").and_then(Value::as_array).map(|arr| {
            arr.iter()
                .filter_map(|seg| match seg {
                    Value::Text { bytes, valid: true } => {
                        std::str::from_utf8(bytes).ok().map(|s| PathSegment::Key(s.to_owned()))
                    }
                    Value::Uint(i) => Some(PathSegment::Index(*i)),
                    _ => None,
                })
                .collect()
        });
        Some(InvalidParamsDetail { reason, path })
    } else {
        None
    };
    let mut f = match message {
        Some(m) => Failure::new(code, m),
        None => Failure::bare(code),
    };
    if let Some(d) = detail {
        f = f.with_detail(d);
    }
    Err(f)
}

unsafe fn read_utf8_view(v: LogosUtf8View, required: bool) -> Result<Option<String>, Failure> {
    if !required {
        if v.data.is_null() && v.len == 0 {
            return Ok(None);
        }
        return Err(Failure::module(
            "caller view: a system-service caller has a Runtime identifier and no module identifier",
        ));
    }
    if v.data.is_null() || v.len == 0 {
        return Err(Failure::module("caller view: missing required identifier"));
    }
    // SAFETY: non-null with nonzero length, valid for the query.
    let slice = unsafe { std::slice::from_raw_parts(v.data, v.len) };
    let Ok(s) = std::str::from_utf8(slice) else {
        return Err(Failure::module("caller view: identifier is not valid UTF-8"));
    };
    Ok(Some(s.to_owned()))
}

unsafe fn parse_caller_view(v: &LogosCallerView) -> Result<Caller, Failure> {
    match v.kind {
        LOGOS_CALLER_MODULE => {
            // SAFETY: per caller contract.
            let runtime = unsafe { read_utf8_view(v.runtime_instance_id, true)? }
                .expect("required returns Some");
            // SAFETY: per caller contract.
            let module = unsafe { read_utf8_view(v.module_instance_id, true)? }
                .expect("required returns Some");
            Ok(Caller {
                kind: CallerKind::Module,
                runtime_instance: runtime,
                module_instance: Some(module),
            })
        }
        LOGOS_CALLER_SYSTEM_SERVICE => {
            // SAFETY: per caller contract.
            let runtime = unsafe { read_utf8_view(v.runtime_instance_id, true)? }
                .expect("required returns Some");
            // SAFETY: per caller contract.
            let _ = unsafe { read_utf8_view(v.module_instance_id, false)? };
            Ok(Caller {
                kind: CallerKind::SystemService,
                runtime_instance: runtime,
                module_instance: None,
            })
        }
        k => Err(Failure::module(format!("caller view: unknown kind {k}"))),
    }
}

// Configuration input validation (CONFIG §6) ---------------------------------------------------

fn same_commitment(v: &Value, expected: &ConfigurationRoots) -> bool {
    let Value::Map(entries) = v else { return false };
    if entries.len() != 5 {
        return false;
    }
    let text_eq = |k: &str, want: &str| v.get(k).and_then(Value::as_str) == Some(want);
    let bytes_eq = |k: &str, want: &[u8; 32]| v.get(k).and_then(Value::as_bytes) == Some(&want[..]);
    text_eq("commitment_model", LOGOS_C_CONTEXT_MODEL)
        && text_eq("hash_profile", LOGOS_C_CONTEXT_PROFILE)
        && text_eq("hash_suite", LOGOS_C_CONTEXT_SUITE)
        && bytes_eq("schema_root", &expected.schema_root)
        && bytes_eq("schema_subtree_root", &expected.subtree_root)
}

/// [SPEC CONFIG §6] Validates a `logos.module_configuration.configuration_input` CBOR payload
/// against `expected` roots and `T`'s schema, returning the typed configuration and value revision.
pub fn check_configuration_input<T: Typed>(
    bytes: &[u8],
    expected: &ConfigurationRoots,
) -> Result<(T, u64), Failure> {
    let input = cbor::decode(bytes, &DecodeOptions::PAYLOAD).map_err(|_| {
        Failure::new(ErrorCode::InvalidParams, "the configuration input is not one value")
    })?;
    let Value::Map(ref entries) = input else {
        return Err(Failure::new(ErrorCode::InvalidParams, "the configuration input is not one"));
    };
    let commitment = input.get("schema_commitment");
    let value = input.get("value");
    let revision = input.get("value_revision");
    let (Some(commitment), Some(Value::Bytes(data)), Some(Value::Uint(rev))) =
        (commitment, value, revision)
    else {
        return Err(Failure::new(ErrorCode::InvalidParams, "the configuration input is not one"));
    };
    if entries.len() != 3 || !matches!(commitment, Value::Map(_)) {
        return Err(Failure::new(ErrorCode::InvalidParams, "the configuration input is not one"));
    }
    if !same_commitment(commitment, expected) {
        return Err(Failure::new(
            ErrorCode::VersionMismatch,
            "the configuration is for another configuration schema",
        ));
    }
    if data.is_empty() || data.len() > MAX_CONFIGURATION_VALUE_BYTES {
        return Err(Failure::new(
            ErrorCode::InvalidParams,
            "the configuration value has 1 to 8388608 bytes",
        ));
    }
    let val = cbor::decode(data, &DecodeOptions::PAYLOAD).map_err(|_| {
        Failure::new(ErrorCode::InvalidParams, "the configuration value is not one value")
    })?;
    if let Err(path) = schema::validate(T::schema(), &val, false) {
        return Err(mismatch_failure(InvalidParamsReason::ConfigurationSchemaMismatch, path));
    }
    let typed = T::from_valid(&val).ok_or_else(|| {
        Failure::invalid_params(InvalidParamsDetail::at(
            InvalidParamsReason::ConfigurationSchemaMismatch,
            Vec::new(),
        ))
    })?;
    Ok((typed, *rev))
}

// Request / Response / Event payload validation ------------------------------------------------

fn mismatch_failure(reason: InvalidParamsReason, path: Vec<Value>) -> Failure {
    let mut segs = Vec::with_capacity(path.len());
    let mut all_valid = true;
    for seg in path {
        match seg {
            Value::Text { bytes, valid: true } if !bytes.contains(&0) => {
                if let Ok(s) = String::from_utf8(bytes) {
                    segs.push(PathSegment::Key(s));
                } else {
                    all_valid = false;
                    break;
                }
            }
            Value::Uint(i) => segs.push(PathSegment::Index(i)),
            _ => {
                all_valid = false;
                break;
            }
        }
    }
    let detail = if all_valid {
        InvalidParamsDetail::at(reason, segs)
    } else {
        InvalidParamsDetail::new(reason)
    };
    Failure::invalid_params(detail)
}

/// Validates a decoded request [`Value`] against `T::schema()` and builds `T`.
/// Wipes `v` when `marked` is true [G276].
pub fn validate_request_value<T: Typed>(v: &mut Value, marked: bool) -> Result<T, Failure> {
    if let Err(path) = schema::validate(T::schema(), v, marked) {
        if marked {
            v.wipe();
        }
        return Err(mismatch_failure(InvalidParamsReason::SchemaMismatch, path));
    }
    let built = T::from_valid(v);
    if marked {
        v.wipe();
    }
    built.ok_or_else(|| {
        Failure::invalid_params(InvalidParamsDetail::at(
            InvalidParamsReason::SchemaMismatch,
            Vec::new(),
        ))
    })
}

/// Decodes deterministic CBOR request bytes, validates against `T::schema()`, and builds `T`.
pub fn decode_request<T: Typed>(params: &[u8], marked: bool) -> Result<T, Failure> {
    let mut v = cbor::decode(params, &DecodeOptions::PAYLOAD)
        .map_err(|e| Failure::invalid_payload(ErrorCode::InvalidParams, &e))?;
    validate_request_value::<T>(&mut v, marked)
}

/// Encodes a handler's response `T` into deterministic CBOR and checks it against `T::schema()`.
/// A response outside its schema fails in the module (`MODULE_ERROR`, INTERFACE §4.3).
pub fn encode_checked_response<T: Typed>(resp: &T, marked: bool) -> Result<Vec<u8>, Failure> {
    let mut bytes = typed::to_cbor(resp);
    let mut v = match cbor::decode(&bytes, &DecodeOptions::PAYLOAD) {
        Ok(v) => v,
        Err(_) => {
            bytes.wipe();
            return Err(Failure::module("the response does not match its schema"));
        }
    };
    let ok = schema::validate(T::schema(), &v, marked).is_ok();
    if marked {
        v.wipe();
    }
    if !ok {
        bytes.wipe();
        return Err(Failure::module("the response does not match its schema"));
    }
    Ok(bytes)
}

/// Encodes, validates, and decodes a handler's response `T` into a checked [`Value`] for typed
/// `_CALL_` output conversion.
pub fn response_to_checked_value<T: Typed>(resp: &T, marked: bool) -> Result<Value, Failure> {
    let mut bytes = typed::to_cbor(resp);
    let mut v = match cbor::decode(&bytes, &DecodeOptions::PAYLOAD) {
        Ok(v) => v,
        Err(_) => {
            bytes.wipe();
            return Err(Failure::module("the response does not match its schema"));
        }
    };
    bytes.wipe();
    if schema::validate(T::schema(), &v, marked).is_err() {
        if marked {
            v.wipe();
        }
        return Err(Failure::module("the response does not match its schema"));
    }
    Ok(v)
}

pub(crate) fn encode_checked_event<E: Event>(event: &E) -> Result<Vec<u8>, Failure> {
    let mut bytes = typed::to_cbor(event);
    let v = match cbor::decode(&bytes, &DecodeOptions::PAYLOAD) {
        Ok(v) => v,
        Err(_) => {
            bytes.wipe();
            return Err(Failure::module("the event does not match its schema"));
        }
    };
    if schema::validate(E::schema(), &v, false).is_err() {
        bytes.wipe();
        return Err(Failure::module("the event does not match its schema"));
    }
    Ok(bytes)
}

// Shared-mode Hooks bridge ---------------------------------------------------------------------

/// Contract-specific shared-mode runtime table generated in `<stem>_provider.rs`.
pub trait SharedRuntime: 'static {
    /// Whether the contract surface declares any events (requires non-null `publish` at init).
    const DECLARES_EVENTS: bool;
    /// Configuration schema commitment roots, if the module declares a configuration.
    const CONFIG_ROOTS: Option<ConfigurationRoots>;
    /// The author's `Send + Sync` module type.
    type Instance: Send + Sync + 'static;

    /// Creates the author's instance from a validated [`ModuleInit`].
    fn create(init: ModuleInit) -> Result<Self::Instance, Failure>;

    /// Destroys the author's instance.
    fn destroy(instance: Self::Instance) {
        drop(instance);
    }

    /// Applies a live configuration update.
    fn apply_configuration(_instance: &Self::Instance, _bytes: &[u8]) -> Result<(), Failure> {
        Err(Failure::module("this module does not support live reconfiguration"))
    }

    /// Dispatches one bare method name with raw CBOR request bytes.
    fn dispatch(
        _instance: &Self::Instance,
        bare: &str,
        _params: &[u8],
    ) -> Result<Vec<u8>, Failure> {
        Err(Failure::new(ErrorCode::MethodNotFound, format!("unknown method {bare}")))
    }

    /// Runs one typed `_CALL_` function by index in [`Binding::methods`].
    ///
    /// # Safety
    ///
    /// `response_owner` is non-null and `params` holds the addresses of the method's C parameters
    /// after `module` and `response_owner`, in header order.
    unsafe fn call(
        _instance: &Self::Instance,
        _method: usize,
        _response_owner: *mut LogosResponseOwner,
        _params: &[*const c_void],
    ) -> LogosResult {
        diag::fail(ErrorCode::Module, "no typed provider methods")
    }
}

struct SharedInstance<M> {
    instance: M,
    fail: Arc<FailState>,
    service: Arc<ServiceThread>,
    releases: Arc<ReleaseSet>,
}

/// [`Hooks`] implementation for a shared-mode provider ([`SharedRuntime`]).
#[derive(Debug)]
pub struct SharedHooks<R: SharedRuntime>(PhantomData<fn() -> R>);

impl<R: SharedRuntime> Hooks for SharedHooks<R> {
    unsafe fn init(
        binding: &'static Binding,
        input: *const LogosModuleInitInput,
        out_context: *mut *mut LogosModuleContext,
    ) -> LogosResult {
        diag::enter();
        if out_context.is_null() {
            return diag::fail(ErrorCode::Module, "null out_context");
        }
        // SAFETY: `out_context` is non-null and caller-owned.
        unsafe { *out_context = std::ptr::null_mut() };
        // SAFETY: per ABI contract.
        if let Err(f) = unsafe { check_init_input(input, R::DECLARES_EVENTS) } {
            return diag::failure_result(&f);
        }
        // SAFETY: `input` was validated by `check_init_input`.
        let inp = unsafe { &*input };
        let fail = Arc::new(FailState::new());
        let services = Services::from_input(inp, &fail);
        let state_dir = if inp.state_dir.is_null() {
            None
        } else {
            // SAFETY: checked valid UTF-8 in `check_init_input`.
            let c = unsafe { CStr::from_ptr(inp.state_dir) };
            Some(c.to_str().expect("checked UTF-8").to_owned())
        };
        let configuration = if inp.configuration_cbor.is_null() {
            None
        } else {
            // SAFETY: checked non-null with nonzero length in `check_init_input`.
            Some(
                unsafe {
                    std::slice::from_raw_parts(inp.configuration_cbor, inp.configuration_cbor_len)
                }
                .to_vec(),
            )
        };
        match (R::CONFIG_ROOTS.is_some(), configuration.is_some()) {
            (true, false) => {
                return diag::fail(ErrorCode::InvalidParams, "the module declares a configuration");
            }
            (false, true) => {
                return diag::fail(
                    ErrorCode::InvalidParams,
                    "the module declares no configuration",
                );
            }
            _ => {}
        }
        let init = ModuleInit { services, state_dir, configuration, configuration_revision: None };
        let module_name = binding.module.to_string_lossy().into_owned();
        let service = Arc::new(ServiceThread::new(module_name.clone()));
        let releases = Arc::new(ReleaseSet::new());
        let svc_ho = Arc::clone(&service);
        let handoff: HandoffFn = Arc::new(move |task| svc_ho.post(task).is_ok());
        // The first failure is reported wherever it was caught: in an entry, or in a consumer's
        // handler [G611].
        let (svc_rep, rel_rep) = (Arc::clone(&service), Arc::clone(&releases));
        let runtime_control = inp.runtime_control as usize;
        let state = Arc::downgrade(&fail);
        fail.on_first_failure(Box::new(move |reason| {
            let state = state.upgrade();
            let Some(Ok(_binding)) = state.as_ref().map(|s| s.bindings.begin_use()) else {
                panic::log_line(&format!("{module_name}: {reason}, after destroy"));
                return;
            };
            // SAFETY: `runtime_control` stays valid while the use lasts.
            unsafe {
                report::submit_report_failure(
                    &module_name,
                    runtime_control as *const LogosRuntimeControlBinding,
                    reason,
                    &rel_rep,
                    &handoff,
                    &svc_rep,
                );
            }
        }));
        let instance = match panic::guard_init(|| R::create(init)) {
            Ok(m) => m,
            Err(f) => {
                fail.bindings.end(&service, &releases);
                return diag::failure_result(&f);
            }
        };
        let boxed = Box::new(SharedInstance { instance, fail, service, releases });
        // SAFETY: `out_context` is non-null and writable.
        unsafe { *out_context = Box::into_raw(boxed).cast::<LogosModuleContext>() };
        diag::ok_result()
    }

    unsafe fn destroy(binding: &'static Binding, module: *mut LogosModuleContext) {
        diag::enter();
        if module.is_null() {
            return;
        }
        let name = binding.module.to_string_lossy();
        // SAFETY: `module` came from `SharedHooks::init` and is destroyed once.
        let boxed = unsafe { Box::from_raw(module.cast::<SharedInstance<R::Instance>>()) };
        let SharedInstance { instance, fail, service, releases } = *boxed;
        // [G609] (Fable S6): the author's destroy, which takes the value and so drops it, while
        // releases are still handed off and failures reported; then what the SDK still holds, and what a
        // thread that the author did not join still uses.
        panic::guard_destroy(&name, || {
            R::destroy(instance);
        });
        fail.bindings.end(&service, &releases);
    }

    unsafe fn apply_configuration(
        _binding: &'static Binding,
        module: *mut LogosModuleContext,
        configuration: *const u8,
        len: usize,
    ) -> LogosResult {
        diag::enter();
        if module.is_null() {
            return diag::fail(ErrorCode::Module, "null module context");
        }
        // SAFETY: per ABI contract.
        if let Err(f) = unsafe { check_configuration_bytes(configuration, len, true) } {
            return diag::failure_result(&f);
        }
        // SAFETY: `module` is a live `SharedInstance` from `init`.
        let shared = unsafe { &*module.cast::<SharedInstance<R::Instance>>() };
        // SAFETY: checked non-null with nonzero length above.
        let bytes = unsafe { std::slice::from_raw_parts(configuration, len) };
        let (r, _) =
            panic::guard_call(
                &shared.fail,
                "apply_configuration",
                || match R::apply_configuration(&shared.instance, bytes) {
                    Ok(()) => diag::ok_result(),
                    Err(f) => diag::failure_result(&f),
                },
            );
        r
    }

    unsafe fn free(_binding: &'static Binding, _module: *mut LogosModuleContext, ptr: *mut c_void) {
        diag::enter();
        // SAFETY: `ptr` is null or a buffer from `alloc::store_response`.
        unsafe { alloc::free_response(ptr) };
    }

    unsafe fn dispatch(
        _binding: &'static Binding,
        module: *mut LogosModuleContext,
        method: *const c_char,
        params: *const u8,
        params_len: usize,
        out_response: *mut *mut u8,
        out_response_len: *mut usize,
    ) -> LogosResult {
        diag::enter();
        if out_response.is_null() || out_response_len.is_null() {
            return diag::fail(ErrorCode::Module, "null response outputs");
        }
        // SAFETY: both output pointers are non-null and writable.
        unsafe {
            *out_response = std::ptr::null_mut();
            *out_response_len = 0;
        }
        if module.is_null() {
            return diag::fail(ErrorCode::Module, "null module context");
        }
        if method.is_null() {
            return diag::fail(ErrorCode::MethodNotFound, "null method");
        }
        if params.is_null() && params_len != 0 {
            return diag::fail(ErrorCode::InvalidParams, "null params with a length");
        }
        // SAFETY: `method` is non-null NUL-terminated C string.
        let Ok(bare) = unsafe { CStr::from_ptr(method) }.to_str() else {
            return diag::fail(ErrorCode::MethodNotFound, "non-UTF-8 method");
        };
        let slice: &[u8] = if params_len == 0 {
            &[]
        } else {
            // SAFETY: `params` is non-null with `params_len` readable bytes.
            unsafe { std::slice::from_raw_parts(params, params_len) }
        };
        // SAFETY: `module` is a live `SharedInstance` from `init`.
        let shared = unsafe { &*module.cast::<SharedInstance<R::Instance>>() };
        let (r, _) = panic::guard_call(&shared.fail, bare, || {
            let mut resp = match R::dispatch(&shared.instance, bare, slice) {
                Ok(b) => b,
                Err(f) => return diag::failure_result(&f),
            };
            let stored = alloc::store_response(&resp);
            resp.wipe();
            match stored {
                Ok((p, n)) => {
                    // SAFETY: `out_response` and `out_response_len` are non-null and writable.
                    unsafe {
                        *out_response = p;
                        *out_response_len = n;
                    }
                    diag::ok_result()
                }
                Err(f) => diag::failure_result(&f),
            }
        });
        r
    }

    unsafe fn call(
        binding: &'static Binding,
        method: usize,
        module: *mut LogosModuleContext,
        response_owner: *mut LogosResponseOwner,
        params: &[*const c_void],
    ) -> LogosResult {
        diag::enter();
        if module.is_null() {
            return diag::fail(ErrorCode::Module, "null module context");
        }
        if response_owner.is_null() {
            return diag::fail(ErrorCode::Module, "null response_owner");
        }
        let name = binding.methods.get(method).copied().unwrap_or("unknown");
        // SAFETY: `module` is a live `SharedInstance` from `init`.
        let shared = unsafe { &*module.cast::<SharedInstance<R::Instance>>() };
        let (r, _) = panic::guard_call(&shared.fail, name, || {
            // SAFETY: `response_owner` is non-null and `params` matches header order.
            unsafe { R::call(&shared.instance, method, response_owner, params) }
        });
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::abi::{LogosErrorCode, LogosInvocationAccess, LogosRuntimeControlVtable};

    unsafe extern "C" fn stub_rc_call(
        _: *const LogosRuntimeControlBinding,
        _: *const c_char,
        _: *const u8,
        _: usize,
        _: *mut *mut u8,
        _: *mut usize,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn stub_rc_rel_resp(
        _: *const LogosRuntimeControlBinding,
        _: *mut u8,
        _: usize,
    ) {
    }
    unsafe extern "C" fn stub_rc_sub(
        _: *const LogosRuntimeControlBinding,
        _: *const c_char,
        _: Option<crate::abi::LogosEventHandler>,
        _: *mut c_void,
        _: *mut crate::abi::LogosSubscriptionId,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn stub_rc_unsub(
        _: *const LogosRuntimeControlBinding,
        _: crate::abi::LogosSubscriptionId,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn stub_rc_mat(
        _: *const LogosRuntimeControlBinding,
        _: *const c_char,
        _: *const [u8; 32],
        _: *const u8,
        _: usize,
        _: *mut crate::abi::LogosRouteHandle,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn stub_rc_conn(
        _: *const LogosRuntimeControlBinding,
        _: *const u8,
        _: usize,
        _: *const [u8; 32],
        _: *mut LogosRuntimeControlBinding,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn stub_rc_rel(_: *mut LogosRuntimeControlBinding) {}
    unsafe extern "C" fn stub_rc_prep(
        _: *const LogosRuntimeControlBinding,
        _: *const c_char,
        _: *const u8,
        _: usize,
        _: *const crate::abi::LogosAsyncOptions,
        _: *const crate::abi::LogosAsyncCallbacks,
        _: *mut crate::abi::LogosAsyncCall,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn stub_rc_obs(
        _: *const LogosRuntimeControlBinding,
        _: Option<crate::abi::LogosSubscriptionEndHandler>,
        _: *mut c_void,
    ) -> LogosResult {
        LogosResult::OK
    }
    unsafe extern "C" fn stub_current(_: *mut c_void) -> *const LogosInvocationContext {
        std::ptr::null()
    }
    unsafe extern "C" fn stub_publish(
        _: *mut c_void,
        _: *const c_char,
        _: *const u8,
        _: usize,
    ) -> LogosErrorCode {
        crate::abi::LOGOS_OK
    }

    static RC_VT: LogosRuntimeControlVtable = LogosRuntimeControlVtable {
        abi_version: LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION,
        struct_size: size_of::<LogosRuntimeControlVtable>(),
        call: Some(stub_rc_call),
        release_response: Some(stub_rc_rel_resp),
        subscribe: Some(stub_rc_sub),
        unsubscribe: Some(stub_rc_unsub),
        materialize_route: Some(stub_rc_mat),
        connect_remote: Some(stub_rc_conn),
        release: Some(stub_rc_rel),
        prepare_call: Some(stub_rc_prep),
        observe_subscription_end: Some(stub_rc_obs),
    };

    #[test]
    fn init_input_checks_follow_i66_order() {
        let mut dummy_state = 1u8;
        let rc =
            LogosRuntimeControlBinding { vtable: &RC_VT, state: (&raw mut dummy_state).cast() };
        let mut inp = LogosModuleInitInput {
            abi_version: LOGOS_MODULE_INIT_ABI_VERSION,
            struct_size: size_of::<LogosModuleInitInput>(),
            runtime_control: &rc,
            publish_user_data: std::ptr::null_mut(),
            publish: Some(stub_publish),
            state_dir: std::ptr::null(),
            configuration_cbor: std::ptr::null(),
            configuration_cbor_len: 0,
            invocation_access: LogosInvocationAccess {
                state: (&raw mut dummy_state).cast(),
                current: Some(stub_current),
            },
        };
        // SAFETY: valid test init input.
        assert!(unsafe { check_init_input(&inp, true) }.is_ok());

        // SAFETY: null input -> MODULE_ERROR.
        let r = unsafe { check_init_input(std::ptr::null(), false) };
        assert_eq!(r.unwrap_err().code(), ErrorCode::Module);

        inp.abi_version = 99;
        // SAFETY: version checked before reading further fields.
        let r = unsafe { check_init_input(&inp, false) };
        assert_eq!(r.unwrap_err().code(), ErrorCode::VersionMismatch);
        inp.abi_version = LOGOS_MODULE_INIT_ABI_VERSION;

        inp.struct_size = 8;
        // SAFETY: extent checked before reading further fields.
        let r = unsafe { check_init_input(&inp, false) };
        assert_eq!(r.unwrap_err().code(), ErrorCode::VersionMismatch);
        inp.struct_size = size_of::<LogosModuleInitInput>();

        inp.publish = None;
        // SAFETY: missing publish refused when declaring events, allowed otherwise.
        let r = unsafe { check_init_input(&inp, true) };
        assert_eq!(r.unwrap_err().code(), ErrorCode::Module);
        // SAFETY: as above.
        assert!(unsafe { check_init_input(&inp, false) }.is_ok());
    }

    #[test]
    fn configuration_commitment_and_schema_checked() {
        let roots = ConfigurationRoots { schema_root: [0x11; 32], subtree_root: [0x22; 32] };
        let good_val = cbor::encode(&Value::text("malformed-cbor")).unwrap();
        let make_cfg = |sroot: [u8; 32], val: Vec<u8>| {
            let commit = Value::Map(vec![
                (Value::text("commitment_model"), Value::text(LOGOS_C_CONTEXT_MODEL)),
                (Value::text("hash_profile"), Value::text(LOGOS_C_CONTEXT_PROFILE)),
                (Value::text("hash_suite"), Value::text(LOGOS_C_CONTEXT_SUITE)),
                (Value::text("schema_root"), Value::Bytes(sroot.to_vec())),
                (Value::text("schema_subtree_root"), Value::Bytes(roots.subtree_root.to_vec())),
            ]);
            let doc = Value::Map(vec![
                (Value::text("schema_commitment"), commit),
                (Value::text("value"), Value::Bytes(val)),
                (Value::text("value_revision"), Value::Uint(7)),
            ]);
            cbor::encode(&doc).unwrap()
        };
        let bytes = make_cfg(roots.schema_root, good_val.clone());
        let (parsed, rev) =
            check_configuration_input::<crate::common::logos::InvalidParamsReason>(&bytes, &roots)
                .unwrap();
        assert_eq!(parsed, crate::common::logos::InvalidParamsReason::MalformedCbor);
        assert_eq!(rev, 7);

        let stale = make_cfg([0x99; 32], good_val);
        let err =
            check_configuration_input::<crate::common::logos::InvalidParamsReason>(&stale, &roots)
                .unwrap_err();
        assert_eq!(err.code(), ErrorCode::VersionMismatch);

        let bad_val = cbor::encode(&Value::Uint(42)).unwrap();
        let wrong = make_cfg(roots.schema_root, bad_val);
        let err =
            check_configuration_input::<crate::common::logos::InvalidParamsReason>(&wrong, &roots)
                .unwrap_err();
        assert_eq!(err.code(), ErrorCode::InvalidParams);
        assert_eq!(err.detail().unwrap().reason, InvalidParamsReason::ConfigurationSchemaMismatch);
    }
}
