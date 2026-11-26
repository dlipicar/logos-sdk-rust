//! R1's test library: the SDK's runtime pieces behind C entries, so `tests/c/abi_host.c` can
//! check them from the C side, across threads, as a host would (stepSDK-plan §6.4). Not a
//! module: no renderer exists in R1, so these entries are written by hand.

use logos_sdk::abi::{LogosErrorCode, LogosResponseOwner, LogosResult};
use logos_sdk::arena::{self, CallArena};
use logos_sdk::diag;
use logos_sdk::failure::{
    ErrorCode, Failure, InvalidParamsDetail, InvalidParamsReason, PathSegment,
};
use logos_sdk::panic::{FailState, Guarded, guard_call, guard_destroy, guard_init};
use std::ffi::{c_char, c_int, c_void};

/// The detail a probe failure carries.
const DETAIL_NONE: c_int = 0;
const DETAIL_MALFORMED: c_int = 1;
const DETAIL_AT_PATH: c_int = 2;
const DETAIL_BAD_KEY: c_int = 3;

/// A failure with `code`, the message `msg[..len]` when `msg` is not null, and a detail.
///
/// # Safety
///
/// `msg` is null or points to `len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe_fail(
    code: c_int,
    msg: *const u8,
    len: usize,
    detail: c_int,
) -> LogosResult {
    diag::enter();
    let Some(code) = ErrorCode::from_raw(LogosErrorCode(code)) else {
        return diag::fail(ErrorCode::Module, "an unknown code");
    };
    let mut f = if msg.is_null() {
        Failure::bare(code)
    } else {
        // SAFETY: the caller's contract.
        let bytes = unsafe { std::slice::from_raw_parts(msg, len) };
        match std::str::from_utf8(bytes) {
            Ok(s) => Failure::new(code, s),
            Err(_) => return diag::fail(ErrorCode::Module, "the probe's message is not UTF-8"),
        }
    };
    let key = |s: &str| PathSegment::Key(s.into());
    match detail {
        DETAIL_NONE => {}
        DETAIL_MALFORMED => {
            f = f.with_detail(InvalidParamsDetail::new(InvalidParamsReason::MalformedCbor))
        }
        DETAIL_AT_PATH => {
            f = f.with_detail(InvalidParamsDetail::at(
                InvalidParamsReason::SchemaMismatch,
                vec![key("a"), PathSegment::Index(2)],
            ))
        }
        DETAIL_BAD_KEY => {
            f = f.with_detail(InvalidParamsDetail::at(
                InvalidParamsReason::SchemaMismatch,
                vec![key("a\0b")],
            ))
        }
        _ => return diag::fail(ErrorCode::Module, "an unknown detail"),
    }
    diag::failure_result(&f)
}

/// `LOGOS_OK`, after the entry's `enter` (which zeroes this thread's last diagnostics).
#[unsafe(no_mangle)]
pub extern "C" fn probe_ok() -> LogosResult {
    diag::enter();
    diag::ok_result()
}

/// A dispatch response holding `data[..len]`.
///
/// # Safety
///
/// `data` points to `len` readable bytes (or is anything when `len` is 0); `out` and `out_len`
/// are writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe_store(
    data: *const u8,
    len: usize,
    out: *mut *mut u8,
    out_len: *mut usize,
) -> LogosResult {
    diag::enter();
    let bytes: &[u8] = if len == 0 {
        &[]
    } else {
        // SAFETY: the caller's contract.
        unsafe { std::slice::from_raw_parts(data, len) }
    };
    match logos_sdk::alloc::store_response(bytes) {
        Ok((p, n)) => {
            // SAFETY: the caller's contract.
            unsafe {
                *out = p;
                *out_len = n;
            }
            diag::ok_result()
        }
        Err(f) => diag::failure_result(&f),
    }
}

/// `_MODULE_free`'s work.
///
/// # Safety
///
/// `ptr` is null or a buffer `probe_store` returned, not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe_free(ptr: *mut c_void) {
    diag::enter();
    // SAFETY: the caller's contract.
    unsafe { logos_sdk::alloc::free_response(ptr) }
}

/// A typed response in a call arena: `texts` copies of `text` and a list of `n` u64 values
/// `0..n`, transferred to `*owner`. `*first_text` and `*list` point into it. On a failure the
/// arena is released and `*owner` is the empty owner.
///
/// # Safety
///
/// `text` is a NUL-terminated string; the out pointers are writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe_arena(
    text: *const c_char,
    texts: usize,
    n: usize,
    owner: *mut LogosResponseOwner,
    first_text: *mut *const c_char,
    list: *mut *const u64,
) -> LogosResult {
    diag::enter();
    // SAFETY: the caller's contract.
    unsafe { *owner = LogosResponseOwner::EMPTY };
    let build = || -> Result<(CallArena, *const c_char, *const u64), String> {
        let mut a = CallArena::new();
        // SAFETY: the caller's contract.
        let t = unsafe { arena::in_text(text)? };
        let s = t.as_str().ok_or("not text")?;
        let mut first = std::ptr::null();
        for i in 0..texts {
            let p = a.text(s)?;
            if i == 0 {
                first = p;
            }
        }
        let l = a.list::<u64>(n)?;
        for i in 0..n {
            // SAFETY: `l` holds `n` values.
            unsafe { l.add(i).write(i as u64) };
        }
        Ok((a, first, l))
    };
    match build() {
        Ok((a, t, l)) => {
            // SAFETY: the caller's contract.
            unsafe {
                *first_text = t;
                *list = l;
                *owner = a.into_owner();
            }
            diag::ok_result()
        }
        Err(e) => diag::failure_result(&Failure::module(e)),
    }
}

/// The arena's next `n`th allocation on this thread fails (the kit's `failArenaAllocation`).
#[unsafe(no_mangle)]
pub extern "C" fn probe_fail_arena_allocation(n: usize) {
    arena::fail_arena_allocation(n);
}

/// The arena blocks allocated and not yet released, process-wide.
#[unsafe(no_mangle)]
pub extern "C" fn probe_live_blocks() -> isize {
    arena::live_blocks()
}

struct Boxed {
    bytes: Vec<u8>,
    bomb: bool,
}

impl Drop for Boxed {
    fn drop(&mut self) {
        logos_sdk::wipe::zero_bytes(&mut self.bytes);
        if self.bomb {
            panic!("a panic in a response's drop");
        }
    }
}

/// The owner of a boxed Rust value; with `bomb`, its drop panics.
///
/// # Safety
///
/// `owner` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe_box_owner(bomb: c_int, owner: *mut LogosResponseOwner) {
    diag::enter();
    let b = Box::new(Boxed { bytes: vec![7; 64], bomb: bomb != 0 });
    // SAFETY: the caller's contract.
    unsafe { *owner = arena::owner_from_box(b) };
}

/// A module instance's failed state.
#[unsafe(no_mangle)]
pub extern "C" fn probe_instance_new() -> *mut FailState {
    Box::into_raw(Box::new(FailState::new()))
}

/// # Safety
///
/// `inst` came from `probe_instance_new` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe_instance_free(inst: *mut FailState) {
    // SAFETY: the caller's contract.
    drop(unsafe { Box::from_raw(inst) });
}

/// Whether the instance failed, and its first reason copied into `buf` (NUL-terminated).
///
/// # Safety
///
/// `inst` is live; `buf` holds `cap >= 1` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe_instance_reason(
    inst: *const FailState,
    buf: *mut u8,
    cap: usize,
) -> c_int {
    // SAFETY: the caller's contract.
    let state = unsafe { &*inst };
    let r = state.reason().unwrap_or("");
    let n = r.len().min(cap - 1);
    // SAFETY: `buf` holds `cap` bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(r.as_ptr(), buf, n);
        *buf.add(n) = 0;
    }
    c_int::from(state.is_failed())
}

struct Bomb;

impl Drop for Bomb {
    fn drop(&mut self) {
        panic!("a panic payload whose drop panics");
    }
}

/// A call on `inst`: `how` 0 returns OK, 1 panics, 2 panics with a payload whose drop panics,
/// 3 returns NOT_AUTHORISED. `*guarded` is what the guard saw: 0 ran, 1 already failed, 2 the
/// first panic, 3 a later panic.
///
/// # Safety
///
/// `inst` is live; `guarded` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe_call(
    inst: *const FailState,
    how: c_int,
    guarded: *mut c_int,
) -> LogosResult {
    diag::enter();
    // SAFETY: the caller's contract.
    let state = unsafe { &*inst };
    let (r, g) = guard_call(state, "probe", || match how {
        0 => diag::ok_result(),
        1 => panic!("the author's code panicked"),
        2 => std::panic::panic_any(Bomb),
        _ => diag::fail(ErrorCode::NotAuthorised, "refused"),
    });
    let g = match g {
        Guarded::Ran => 0,
        Guarded::AlreadyFailed => 1,
        Guarded::FirstPanic => 2,
        Guarded::LaterPanic => 3,
    };
    // SAFETY: the caller's contract.
    unsafe { *guarded = g };
    r
}

/// `init` through the guard: `how` 0 succeeds, 1 panics, 2 fails with NOT_AUTHORISED.
#[unsafe(no_mangle)]
pub extern "C" fn probe_init(how: c_int) -> LogosResult {
    diag::enter();
    match guard_init(|| match how {
        0 => Ok(()),
        1 => panic!("init panicked"),
        _ => Err(Failure::new(ErrorCode::NotAuthorised, "bad configuration")),
    }) {
        Ok(()) => diag::ok_result(),
        Err(f) => diag::failure_result(&f),
    }
}

/// `destroy` through the guard; with `panic`, the body panics. Returns 1 when destroy completed.
#[unsafe(no_mangle)]
pub extern "C" fn probe_destroy(panic: c_int) -> c_int {
    diag::enter();
    guard_destroy("probe_module", || {
        if panic != 0 {
            panic!("destroy panicked");
        }
    });
    1
}
