//! Storage that crosses the ABI: the C allocator, and dispatch response buffers.
//!
//! Response buffers and arenas come from the C allocator, declared here with `extern "C"` (no
//! `libc`, stepSDK-plan §3.1), so `_MODULE_free` and an owner's release work from any thread and
//! concurrently (IF §2.7.1, §2.8).
//!
//! A dispatch response buffer starts 16 bytes into its block, after its length, so
//! [`free_response`] can zero it before freeing [G276]: the kit's `storeResponse` and `kitFree`.

use crate::failure::Failure;
use crate::wipe::secure_zero;
use std::ffi::c_void;

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn calloc(count: usize, size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

/// `malloc`.
pub fn c_malloc(size: usize) -> *mut c_void {
    // SAFETY: `malloc` has no preconditions; a null result is handled by the caller.
    unsafe { malloc(size) }
}

/// `calloc(1, size)`.
pub fn c_calloc(size: usize) -> *mut c_void {
    // SAFETY: as for `malloc`.
    unsafe { calloc(1, size) }
}

/// `free`.
///
/// # Safety
///
/// `ptr` is null or came from [`c_malloc`] or [`c_calloc`] and has not been freed.
pub unsafe fn c_free(ptr: *mut c_void) {
    // SAFETY: per this function's contract.
    unsafe { free(ptr) }
}

/// [IMPL] The header before a dispatch response buffer: its length, padded to 16 bytes so the
/// buffer keeps the allocator's alignment.
pub const RESPONSE_HEADER: usize = 16;

/// [SPEC INTERFACE §2.7] Copies a dispatch response into a buffer from the C allocator that
/// [`free_response`] releases, and returns its pointer and length.
pub fn store_response(response: &[u8]) -> Result<(*mut u8, usize), Failure> {
    let n = response.len();
    let Some(total) = n.checked_add(RESPONSE_HEADER) else {
        return Err(Failure::module("out of memory for the response"));
    };
    let base = c_malloc(total).cast::<u8>();
    if base.is_null() {
        return Err(Failure::module("out of memory for the response"));
    }
    // SAFETY: `base` holds `total` bytes: the length word first, the copy after the header.
    unsafe {
        base.cast::<u64>().write_unaligned(n as u64);
        let buffer = base.add(RESPONSE_HEADER);
        std::ptr::copy_nonoverlapping(response.as_ptr(), buffer, n);
        Ok((buffer, n))
    }
}

/// [SPEC INTERFACE §2.7] `_MODULE_free`'s work: zeroes and releases a dispatch response buffer;
/// null is a no-op. Thread-safe: the buffers come from the C allocator.
///
/// # Safety
///
/// `ptr` is null or a buffer [`store_response`] returned that has not been freed.
pub unsafe fn free_response(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    // SAFETY: `ptr` is `RESPONSE_HEADER` bytes into a block from `store_response`, whose first
    // word is the buffer's length.
    unsafe {
        let base = ptr.cast::<u8>().sub(RESPONSE_HEADER);
        let n = base.cast::<u64>().read_unaligned() as usize;
        secure_zero(base, RESPONSE_HEADER + n);
        c_free(base.cast::<c_void>());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_and_free() {
        let (p, n) = store_response(b"\xa1\x61\x61\x01").unwrap();
        assert_eq!(n, 4);
        // SAFETY: `p` points to `n` bytes just stored.
        assert_eq!(unsafe { std::slice::from_raw_parts(p, n) }, b"\xa1\x61\x61\x01");
        // A buffer freed on another thread, as the ABI allows.
        let addr = p as usize;
        std::thread::spawn(move || {
            // SAFETY: the buffer came from `store_response` and is freed once.
            unsafe { free_response(addr as *mut c_void) }
        })
        .join()
        .unwrap();
        // SAFETY: null is a no-op.
        unsafe { free_response(std::ptr::null_mut()) };
    }

    #[test]
    fn empty_response() {
        let (p, n) = store_response(b"").unwrap();
        assert!(!p.is_null());
        assert_eq!(n, 0);
        // SAFETY: as above.
        unsafe { free_response(p.cast()) };
    }
}
