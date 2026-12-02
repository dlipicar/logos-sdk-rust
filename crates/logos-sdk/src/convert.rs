//! Iterative C-mirror ↔ CBOR [`Value`] converters for typed `_CALL_` functions
//! [SPEC INTERFACE §2.3, §2.4, §2.7, §4.5.1] (stepSDK-plan §3.2; I72, I79).
//!
//! Converters run on a heap stack ([`run_in`], [`run_out`]) so deeply nested C values up to
//! [`MAX_CONVERT_DEPTH`] (1024) never grow the native call stack and succeed even on a 512 KiB
//! thread stack. On input failure, every partially constructed [`Value`] in the frame stack is
//! wiped before returning [G276].

use crate::abi::{
    LogosBstrSize0, LogosErrorCode, LogosErrorDetail, LogosInvalidParamsDetail,
    LogosInvalidParamsPathSegment, LogosInvalidParamsPathSegmentValue, LogosInvalidParamsReason,
    LogosSchemaCommitment, LogosTupleSize0,
};
use crate::arena::{self, CallArena};
use crate::cbor::Value;
use crate::schema::MAX_DEPTH;
use crate::wipe::Wipe;
use std::ffi::{c_char, c_int, c_void};

/// [SPEC INTERFACE §4.5.1] Converter nesting limit: matches the payload depth limit (1024).
/// Also stops cyclic C input pointers from recursing without end.
pub const MAX_CONVERT_DEPTH: usize = MAX_DEPTH;

/// Checks that `depth` does not exceed [`MAX_CONVERT_DEPTH`].
pub fn depth_check(depth: usize) -> Result<(), String> {
    if depth > MAX_CONVERT_DEPTH {
        return Err(format!("a value nested deeper than {MAX_CONVERT_DEPTH} levels"));
    }
    Ok(())
}

// Iterative input (C -> Value) driver ----------------------------------------------------------

/// One step of an iterative C → [`Value`] converter.
pub type InStep = unsafe fn(&mut InFrame, Option<Value>) -> Result<InAction, String>;

/// What an [`InStep`] tells [`run_in`] to do next.
#[derive(Debug)]
pub enum InAction {
    /// Push a child converter frame; when it finishes, resume this frame with `Some(child_value)`.
    Push(InFrame),
    /// This frame completed and produced `Value`.
    Done(Value),
}

/// One heap-allocated frame for C → [`Value`] conversion.
pub struct InFrame {
    /// The converter step function.
    pub step: InStep,
    /// Pointer to the source C struct/union.
    pub src: *const c_void,
    /// Current container nesting depth.
    pub depth: usize,
    /// Resume point inside `step`.
    pub pc: usize,
    /// Current element index for lists.
    pub i: usize,
    /// Accumulated list or tuple elements.
    pub list: Vec<Value>,
    /// Accumulated map entries.
    pub entries: Vec<(Value, Value)>,
}

impl std::fmt::Debug for InFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InFrame")
            .field("depth", &self.depth)
            .field("pc", &self.pc)
            .field("i", &self.i)
            .finish()
    }
}

impl InFrame {
    /// Creates a fresh frame at `pc = 0`.
    pub fn new(step: InStep, src: *const c_void, depth: usize) -> Self {
        InFrame { step, src, depth, pc: 0, i: 0, list: Vec::new(), entries: Vec::new() }
    }
}

/// Runs `root` and every nested C → [`Value`] converter it pushes, depth first, on a heap stack.
/// On failure, wipes every partially built value [G276].
///
/// # Safety
///
/// `root.src` must point to a readable C value of the type `root.step` expects.
pub unsafe fn run_in(root: InFrame) -> Result<Value, String> {
    let mut stack = vec![root];
    let mut incoming: Option<Value> = None;
    loop {
        let frame = stack.last_mut().expect("in stack is non-empty");
        // SAFETY: per `run_in` and each `InStep`'s contract.
        let action = match unsafe { (frame.step)(frame, incoming.take()) } {
            Ok(a) => a,
            Err(e) => {
                for f in &mut stack {
                    for v in &mut f.list {
                        v.wipe();
                    }
                    for (k, v) in &mut f.entries {
                        k.wipe();
                        v.wipe();
                    }
                }
                return Err(e);
            }
        };
        match action {
            InAction::Push(child) => stack.push(child),
            InAction::Done(val) => {
                stack.pop();
                if stack.is_empty() {
                    return Ok(val);
                }
                incoming = Some(val);
            }
        }
    }
}

/// A list that a converter reads from C, with nothing else to hold its items yet. An error on the way
/// drops it, and it wipes them then [SPEC INTERFACE §1.4.1] [G276].
pub struct PartialArray(Vec<Value>);

// No value is shown, as in `Sensitive`'s.
impl std::fmt::Debug for PartialArray {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PartialArray(..)")
    }
}

impl PartialArray {
    /// An empty one, for `n` items.
    pub fn new(n: usize) -> Self {
        PartialArray(Vec::with_capacity(n))
    }

    /// Adds the next item.
    pub fn push(&mut self, v: Value) {
        self.0.push(v);
    }

    /// The whole list.
    pub fn finish(mut self) -> Value {
        Value::Array(std::mem::take(&mut self.0))
    }
}

impl Drop for PartialArray {
    fn drop(&mut self) {
        if !self.0.is_empty() {
            Value::Array(std::mem::take(&mut self.0)).wipe();
        }
    }
}

/// A typed call's request as its members are read from C, as [`PartialArray`] is for a list.
pub struct PartialMap(Vec<(Value, Value)>);

// As above.
impl std::fmt::Debug for PartialMap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PartialMap(..)")
    }
}

impl PartialMap {
    /// An empty one, for `n` members.
    pub fn new(n: usize) -> Self {
        PartialMap(Vec::with_capacity(n))
    }

    /// Adds the next member.
    pub fn entry(&mut self, name: &str, v: Value) {
        self.0.push((Value::text(name), v));
    }

    /// The whole request.
    pub fn finish(mut self) -> Value {
        Value::Map(std::mem::take(&mut self.0))
    }
}

impl Drop for PartialMap {
    fn drop(&mut self) {
        if !self.0.is_empty() {
            Value::Map(std::mem::take(&mut self.0)).wipe();
        }
    }
}

// Iterative output (Value -> C) driver ---------------------------------------------------------

/// One step of an iterative [`Value`] → C converter.
pub type OutStep<'v> =
    unsafe fn(&mut CallArena, &mut OutFrame<'v>) -> Result<Option<OutFrame<'v>>, String>;

/// One heap-allocated frame for [`Value`] → C conversion.
pub struct OutFrame<'v> {
    /// The converter step function.
    pub step: OutStep<'v>,
    /// The validated CBOR value to write.
    pub v: &'v Value,
    /// Pointer to the destination C struct/union (already zeroed).
    pub dst: *mut c_void,
    /// Current container nesting depth.
    pub depth: usize,
    /// Resume point inside `step`.
    pub pc: usize,
    /// Current element index for lists.
    pub i: usize,
    /// Destination array pointer for a list in progress.
    pub list_dst: *mut c_void,
}

impl std::fmt::Debug for OutFrame<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OutFrame")
            .field("depth", &self.depth)
            .field("pc", &self.pc)
            .field("i", &self.i)
            .finish()
    }
}

impl<'v> OutFrame<'v> {
    /// Creates a fresh output frame at `pc = 0`.
    pub fn new(step: OutStep<'v>, v: &'v Value, dst: *mut c_void, depth: usize) -> Self {
        OutFrame { step, v, dst, depth, pc: 0, i: 0, list_dst: std::ptr::null_mut() }
    }
}

/// Runs `root` and every nested [`Value`] → C converter it pushes, depth first, on a heap stack.
///
/// # Safety
///
/// `root.dst` must point to writable, zeroed storage of the C type `root.step` expects.
pub unsafe fn run_out<'v>(arena: &mut CallArena, root: OutFrame<'v>) -> Result<(), String> {
    let mut stack = vec![root];
    while let Some(frame) = stack.last_mut() {
        // SAFETY: per `run_out` and each `OutStep`'s contract.
        match unsafe { (frame.step)(arena, frame) }? {
            Some(child) => stack.push(child),
            None => {
                stack.pop();
            }
        }
    }
    Ok(())
}

// Scalar helpers -------------------------------------------------------------------------------

/// Signed integer to CBOR [`Value`], lossless across the full `i64` range.
pub fn in_signed(v: i64) -> Value {
    if v >= 0 { Value::Uint(v as u64) } else { Value::Nint(!(v as u64)) }
}

/// C `logos_error_code_t` (`c_int`) to CBOR [`Value`]. Out-of-range integers stay representable
/// so schema validation refuses them with the field's path.
pub fn in_error_code(v: LogosErrorCode) -> Value {
    in_signed(i64::from(v.0))
}

/// CBOR [`Value`] to `bool`.
pub fn out_bool(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "expected bool".into())
}

/// CBOR [`Value`] to `u64`.
pub fn out_u64(v: &Value) -> Result<u64, String> {
    v.as_u64().ok_or_else(|| "expected uint".into())
}

/// CBOR [`Value`] to `u32`.
pub fn out_u32(v: &Value) -> Result<u32, String> {
    u32::try_from(out_u64(v)?).map_err(|_| "uint32 out of range".into())
}

/// CBOR [`Value`] to `u16`.
pub fn out_u16(v: &Value) -> Result<u16, String> {
    u16::try_from(out_u64(v)?).map_err(|_| "uint16 out of range".into())
}

/// CBOR [`Value`] to `u8`.
pub fn out_u8(v: &Value) -> Result<u8, String> {
    u8::try_from(out_u64(v)?).map_err(|_| "uint8 out of range".into())
}

/// CBOR [`Value`] to `i64`.
pub fn out_i64(v: &Value) -> Result<i64, String> {
    v.as_i64().ok_or_else(|| "expected int64".into())
}

/// CBOR [`Value`] to `i32`.
pub fn out_i32(v: &Value) -> Result<i32, String> {
    i32::try_from(out_i64(v)?).map_err(|_| "int32 out of range".into())
}

/// CBOR [`Value`] to `i16`.
pub fn out_i16(v: &Value) -> Result<i16, String> {
    i16::try_from(out_i64(v)?).map_err(|_| "int16 out of range".into())
}

/// CBOR [`Value`] to `i8`.
pub fn out_i8(v: &Value) -> Result<i8, String> {
    i8::try_from(out_i64(v)?).map_err(|_| "int8 out of range".into())
}

/// CBOR [`Value`] to `logos_error_code_t`.
pub fn out_error_code(v: &Value) -> Result<LogosErrorCode, String> {
    let n = out_u64(v)?;
    if n > 9 {
        return Err(format!("error code {n} out of range"));
    }
    Ok(LogosErrorCode(n as c_int))
}

/// CBOR [`Value`] text to arena-owned NUL-terminated C string.
pub fn out_text(arena: &mut CallArena, v: &Value) -> Result<*const c_char, String> {
    let s = v.as_str().ok_or_else(|| "expected valid UTF-8 text".to_owned())?;
    arena.text(s)
}

/// CBOR [`Value`] bytes to arena-owned `(ptr, len)`.
pub fn out_bytes(arena: &mut CallArena, v: &Value) -> Result<(*const u8, usize), String> {
    let b = v.as_bytes().ok_or_else(|| "expected bytes".to_owned())?;
    arena.bytes(b)
}

/// CBOR [`Value`] bytes into fixed array `[u8; N]`.
pub fn out_exact_bytes<const N: usize>(v: &Value, dst: &mut [u8; N]) -> Result<(), String> {
    let b = v.as_bytes().ok_or_else(|| "expected bytes".to_owned())?;
    arena::fill(b, dst)
}

/// CBOR [`Value`] zero-length byte string to `logos_bstr_size_0_t`.
pub fn out_bstr_size_0(v: &Value) -> Result<LogosBstrSize0, String> {
    let b = v.as_bytes().ok_or_else(|| "expected empty bytes".to_owned())?;
    if !b.is_empty() {
        return Err(format!("expected 0 bytes, got {}", b.len()));
    }
    Ok(LogosBstrSize0 { _empty: 0 })
}

/// CBOR [`Value`] empty tuple to `logos_tuple_size_0_t`.
pub fn out_tuple_size_0(v: &Value) -> Result<LogosTupleSize0, String> {
    let a = v.as_array().ok_or_else(|| "expected empty tuple".to_owned())?;
    if !a.is_empty() {
        return Err(format!("expected empty tuple, got {} items", a.len()));
    }
    Ok(LogosTupleSize0 { _empty: 0 })
}

// Common schema C struct converters ------------------------------------------------------------

/// `logos_schema_commitment_t` → [`Value`].
///
/// # Safety
///
/// `f.src` points to a readable `LogosSchemaCommitment`.
pub unsafe fn c_in_logos_schema_commitment_t(
    f: &mut InFrame,
    _incoming: Option<Value>,
) -> Result<InAction, String> {
    depth_check(f.depth)?;
    // SAFETY: per contract.
    let s = unsafe { &*f.src.cast::<LogosSchemaCommitment>() };
    for (name, p) in [
        ("commitment_model", s.commitment_model),
        ("hash_profile", s.hash_profile),
        ("hash_suite", s.hash_suite),
    ] {
        // SAFETY: text pointers are checked for null by `in_text`.
        f.entries.push((Value::text(name), unsafe { arena::in_text(p)? }));
    }
    f.entries.push((Value::text("schema_root"), Value::Bytes(s.schema_root.to_vec())));
    Ok(InAction::Done(Value::Map(std::mem::take(&mut f.entries))))
}

/// [`Value`] → `logos_schema_commitment_t`.
///
/// # Safety
///
/// `f.dst` points to a writable `LogosSchemaCommitment`.
pub unsafe fn c_out_logos_schema_commitment_t<'v>(
    arena: &mut CallArena,
    f: &mut OutFrame<'v>,
) -> Result<Option<OutFrame<'v>>, String> {
    depth_check(f.depth)?;
    // SAFETY: per contract.
    let d = unsafe { &mut *f.dst.cast::<LogosSchemaCommitment>() };
    let cm = f.v.get("commitment_model").ok_or("missing commitment_model")?;
    let hp = f.v.get("hash_profile").ok_or("missing hash_profile")?;
    let hs = f.v.get("hash_suite").ok_or("missing hash_suite")?;
    let sr = f.v.get("schema_root").ok_or("missing schema_root")?;
    d.commitment_model = out_text(arena, cm)?;
    d.hash_profile = out_text(arena, hp)?;
    d.hash_suite = out_text(arena, hs)?;
    out_exact_bytes(sr, &mut d.schema_root)?;
    Ok(None)
}

/// `logos_error_detail_t` → [`Value`].
///
/// # Safety
///
/// `f.src` points to a readable `LogosErrorDetail`.
pub unsafe fn c_in_logos_error_detail_t(
    f: &mut InFrame,
    _incoming: Option<Value>,
) -> Result<InAction, String> {
    depth_check(f.depth)?;
    // SAFETY: per contract.
    let s = unsafe { &*f.src.cast::<LogosErrorDetail>() };
    // SAFETY: `in_bytes` checks null when `len > 0` and checks `MAX_COUNT`.
    Ok(InAction::Done(unsafe { arena::in_bytes(s.data, s.len)? }))
}

/// [`Value`] → `logos_error_detail_t`.
///
/// # Safety
///
/// `f.dst` points to a writable `LogosErrorDetail`.
pub unsafe fn c_out_logos_error_detail_t<'v>(
    arena: &mut CallArena,
    f: &mut OutFrame<'v>,
) -> Result<Option<OutFrame<'v>>, String> {
    depth_check(f.depth)?;
    // SAFETY: per contract.
    let d = unsafe { &mut *f.dst.cast::<LogosErrorDetail>() };
    let (p, n) = out_bytes(arena, f.v)?;
    d.data = p;
    d.len = n;
    Ok(None)
}

/// `logos_invalid_params_reason_t` → [`Value`].
///
/// # Safety
///
/// `f.src` points to a readable `LogosInvalidParamsReason`.
pub unsafe fn c_in_logos_invalid_params_reason_t(
    f: &mut InFrame,
    _incoming: Option<Value>,
) -> Result<InAction, String> {
    depth_check(f.depth)?;
    // SAFETY: per contract.
    let s = unsafe { &*f.src.cast::<LogosInvalidParamsReason>() };
    let text = match s.kind {
        0 => "malformed-cbor",
        1 => "schema-mismatch",
        2 => "non-deterministic-cbor",
        3 => "configuration-schema-mismatch",
        k => return Err(format!("invalid logos_invalid_params_reason_t kind {k}")),
    };
    Ok(InAction::Done(Value::text(text)))
}

/// [`Value`] → `logos_invalid_params_reason_t`.
///
/// # Safety
///
/// `f.dst` points to a writable `LogosInvalidParamsReason`.
pub unsafe fn c_out_logos_invalid_params_reason_t<'v>(
    _arena: &mut CallArena,
    f: &mut OutFrame<'v>,
) -> Result<Option<OutFrame<'v>>, String> {
    depth_check(f.depth)?;
    // SAFETY: per contract.
    let d = unsafe { &mut *f.dst.cast::<LogosInvalidParamsReason>() };
    d.kind = match f.v.as_str() {
        Some("malformed-cbor") => 0,
        Some("schema-mismatch") => 1,
        Some("non-deterministic-cbor") => 2,
        Some("configuration-schema-mismatch") => 3,
        _ => return Err("unexpected invalid_params_reason".into()),
    };
    Ok(None)
}

/// `logos_invalid_params_path_segment_t` → [`Value`].
///
/// # Safety
///
/// `f.src` points to a readable `LogosInvalidParamsPathSegment`.
pub unsafe fn c_in_logos_invalid_params_path_segment_t(
    f: &mut InFrame,
    _incoming: Option<Value>,
) -> Result<InAction, String> {
    depth_check(f.depth)?;
    // SAFETY: per contract.
    let s = unsafe { &*f.src.cast::<LogosInvalidParamsPathSegment>() };
    let v = match s.kind {
        // SAFETY: `kind == 0` selects `arm_0`.
        0 => unsafe { arena::in_text(s.value.arm_0)? },
        // SAFETY: `kind == 1` selects `arm_1`.
        1 => Value::Uint(unsafe { s.value.arm_1 }),
        k => return Err(format!("invalid logos_invalid_params_path_segment_t kind {k}")),
    };
    Ok(InAction::Done(v))
}

/// [`Value`] → `logos_invalid_params_path_segment_t`.
///
/// # Safety
///
/// `f.dst` points to a writable `LogosInvalidParamsPathSegment`.
pub unsafe fn c_out_logos_invalid_params_path_segment_t<'v>(
    arena: &mut CallArena,
    f: &mut OutFrame<'v>,
) -> Result<Option<OutFrame<'v>>, String> {
    depth_check(f.depth)?;
    // SAFETY: per contract.
    let d = unsafe { &mut *f.dst.cast::<LogosInvalidParamsPathSegment>() };
    match f.v {
        Value::Text { .. } => {
            d.kind = 0;
            d.value = LogosInvalidParamsPathSegmentValue { arm_0: out_text(arena, f.v)? };
        }
        Value::Uint(n) => {
            d.kind = 1;
            d.value = LogosInvalidParamsPathSegmentValue { arm_1: *n };
        }
        _ => return Err("unexpected invalid_params_path_segment".into()),
    }
    Ok(None)
}

/// `logos_invalid_params_detail_t` → [`Value`].
///
/// # Safety
///
/// `f.src` points to a readable `LogosInvalidParamsDetail`.
pub unsafe fn c_in_logos_invalid_params_detail_t(
    f: &mut InFrame,
    incoming: Option<Value>,
) -> Result<InAction, String> {
    depth_check(f.depth)?;
    // SAFETY: per contract.
    let s = unsafe { &*f.src.cast::<LogosInvalidParamsDetail>() };
    match f.pc {
        0 => {
            f.pc = 1;
            Ok(InAction::Push(InFrame::new(
                c_in_logos_invalid_params_reason_t,
                (&raw const s.reason).cast(),
                f.depth + 1,
            )))
        }
        1 => {
            if let Some(v) = incoming {
                f.entries.push((Value::text("reason"), v));
            }
            if !s.has_path {
                return Ok(InAction::Done(Value::Map(std::mem::take(&mut f.entries))));
            }
            let n = arena::counted(s.path, s.path_count)?;
            f.list = Vec::with_capacity(n);
            f.i = 0;
            f.pc = 2;
            if n == 0 {
                f.entries.push((Value::text("path"), Value::Array(Vec::new())));
                return Ok(InAction::Done(Value::Map(std::mem::take(&mut f.entries))));
            }
            // SAFETY: `n > 0`, checked non-null by `counted`.
            let elem = unsafe { s.path.add(0) }.cast();
            f.i = 1;
            Ok(InAction::Push(InFrame::new(
                c_in_logos_invalid_params_path_segment_t,
                elem,
                f.depth + 2,
            )))
        }
        _ => {
            if let Some(v) = incoming {
                f.list.push(v);
            }
            let n = s.path_count;
            if f.i < n {
                // SAFETY: `f.i < n` and `s.path` was validated by `counted`.
                let elem = unsafe { s.path.add(f.i) }.cast();
                f.i += 1;
                return Ok(InAction::Push(InFrame::new(
                    c_in_logos_invalid_params_path_segment_t,
                    elem,
                    f.depth + 2,
                )));
            }
            f.entries.push((Value::text("path"), Value::Array(std::mem::take(&mut f.list))));
            Ok(InAction::Done(Value::Map(std::mem::take(&mut f.entries))))
        }
    }
}

/// [`Value`] → `logos_invalid_params_detail_t`.
///
/// # Safety
///
/// `f.dst` points to a writable `LogosInvalidParamsDetail`.
pub unsafe fn c_out_logos_invalid_params_detail_t<'v>(
    arena: &mut CallArena,
    f: &mut OutFrame<'v>,
) -> Result<Option<OutFrame<'v>>, String> {
    depth_check(f.depth)?;
    // SAFETY: per contract.
    let d = unsafe { &mut *f.dst.cast::<LogosInvalidParamsDetail>() };
    match f.pc {
        0 => {
            f.pc = 1;
            let reason = f.v.get("reason").ok_or("missing reason")?;
            Ok(Some(OutFrame::new(
                c_out_logos_invalid_params_reason_t,
                reason,
                (&raw mut d.reason).cast(),
                f.depth + 1,
            )))
        }
        1 => {
            let Some(path) = f.v.get("path") else {
                d.has_path = false;
                return Ok(None);
            };
            let items = path.as_array().ok_or("path must be array")?;
            d.has_path = true;
            d.path_count = items.len();
            let buf = arena.list::<LogosInvalidParamsPathSegment>(items.len())?;
            d.path = buf;
            f.list_dst = buf.cast();
            f.i = 0;
            f.pc = 2;
            if items.is_empty() {
                return Ok(None);
            }
            let dst = f.list_dst.cast::<LogosInvalidParamsPathSegment>();
            f.i = 1;
            Ok(Some(OutFrame::new(
                c_out_logos_invalid_params_path_segment_t,
                &items[0],
                dst.cast(),
                f.depth + 2,
            )))
        }
        _ => {
            let items = f.v.get("path").and_then(Value::as_array).ok_or("path must be array")?;
            if f.i < items.len() {
                // SAFETY: `f.i < items.len()`, allocated by `arena.list`.
                let dst = unsafe { f.list_dst.cast::<LogosInvalidParamsPathSegment>().add(f.i) };
                let idx = f.i;
                f.i += 1;
                return Ok(Some(OutFrame::new(
                    c_out_logos_invalid_params_path_segment_t,
                    &items[idx],
                    dst.cast(),
                    f.depth + 2,
                )));
            }
            Ok(None)
        }
    }
}
