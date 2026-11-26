//! Response owners and the call arena [SPEC INTERFACE §2.4, §2.7, §2.7.1] (I72).
//!
//! A typed provider call writes its response into C outputs from one [`CallArena`], after the
//! kit's `callrt.nim`:
//!
//! - blocks come from the C allocator and are chained through their first word; each block's
//!   16-byte header keeps the payload aligned for every member type, and its second word is the
//!   payload's size, so the release zeroes the whole block before freeing it [G276];
//! - on success the arena becomes the response owner: its state is the newest block and its
//!   release frees the chain with the C allocator only, so a caller may clear owners on any
//!   thread, concurrently. A response that allocated nothing gets the empty owner;
//! - on failure the arena is released before the call returns (here, when it is dropped).
//!
//! Empty byte strings and lists [IMPL, as the kit]: an empty output points to static storage,
//! never null; an input with zero length or count may have any pointer, null included. Every
//! other null input pointer is refused, and so is a length or count above 2^31 - 1.
//!
//! [`owner_from_box`] gives an owner over any Rust value, for responses and diagnostics an
//! asynchronous completion hands over (IF §2.9).

use crate::abi::LogosResponseOwner;
use crate::alloc::{c_calloc, c_free};
use crate::cbor::Value;
use crate::wipe::secure_zero;
use std::ffi::{CStr, c_char, c_void};
use std::sync::atomic::{AtomicIsize, Ordering};

/// The block header: the link to the previous block, then the payload's size.
const BLOCK_HEADER: usize = 16;

/// [IMPL] The largest byte-string length or list count a typed input may state.
pub const MAX_COUNT: usize = i32::MAX as usize;

static LIVE_BLOCKS: AtomicIsize = AtomicIsize::new(0);

/// Arena blocks allocated and not yet released, across all threads (for tests).
pub fn live_blocks() -> isize {
    LIVE_BLOCKS.load(Ordering::SeqCst)
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    static FAIL_COUNTDOWN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Test hook: the `n`th arena allocation from now on this thread fails as if out of memory; 0
/// disables it.
#[cfg(any(test, feature = "test-hooks"))]
pub fn fail_arena_allocation(n: usize) {
    FAIL_COUNTDOWN.with(|c| c.set(n));
}

#[repr(C, align(16))]
struct Empty([u8; 16]);

/// What empty byte strings and lists point to; never written.
static EMPTY: Empty = Empty([0; 16]);

/// A pointer to static, 16-aligned storage for an empty output.
pub fn empty<T>() -> *const T {
    debug_assert!(align_of::<T>() <= 16);
    EMPTY.0.as_ptr().cast::<T>()
}

/// The storage behind one typed response.
#[derive(Debug)]
pub struct CallArena {
    /// The newest block; each block's first word links the previous one.
    head: *mut c_void,
}

impl Default for CallArena {
    fn default() -> Self {
        CallArena::new()
    }
}

/// The owner's release: the C allocator only, so any thread may call it, and distinct owners
/// concurrently [SPEC INTERFACE §2.7.1]. Each block is zeroed first: it may hold a marked
/// response.
unsafe extern "C" fn release_blocks(state: *mut c_void) {
    let mut p = state.cast::<u8>();
    while !p.is_null() {
        // SAFETY: `p` is a block from `CallArena::alloc`: its first word links the previous block
        // and its second is the payload's size; the block is not used again after this.
        unsafe {
            let next = p.cast::<*mut u8>().read();
            let size = p.add(8).cast::<u64>().read() as usize;
            secure_zero(p, BLOCK_HEADER + size);
            c_free(p.cast::<c_void>());
            p = next;
        }
        LIVE_BLOCKS.fetch_sub(1, Ordering::SeqCst);
    }
}

impl CallArena {
    /// An arena that holds nothing.
    pub fn new() -> Self {
        CallArena { head: std::ptr::null_mut() }
    }

    /// Whether it holds nothing.
    pub fn is_empty(&self) -> bool {
        self.head.is_null()
    }

    /// `size` zeroed bytes owned by the arena, aligned to 16.
    pub fn alloc(&mut self, size: usize) -> Result<*mut u8, String> {
        #[cfg(any(test, feature = "test-hooks"))]
        {
            let hit = FAIL_COUNTDOWN.with(|c| match c.get() {
                0 => false,
                n => {
                    c.set(n - 1);
                    n == 1
                }
            });
            if hit {
                return Err("out of memory for the response (test hook)".into());
            }
        }
        let Some(total) = size.checked_add(BLOCK_HEADER) else {
            return Err(format!("a response allocation of {size} bytes"));
        };
        let p = c_calloc(total).cast::<u8>();
        if p.is_null() {
            return Err("out of memory for the response".into());
        }
        // SAFETY: `p` holds `total >= 16` bytes, aligned for a pointer and a `u64`.
        unsafe {
            p.cast::<*mut c_void>().write(self.head);
            p.add(8).cast::<u64>().write(size as u64);
        }
        self.head = p.cast::<c_void>();
        LIVE_BLOCKS.fetch_add(1, Ordering::SeqCst);
        // SAFETY: the payload starts after the header, inside the block.
        Ok(unsafe { p.add(BLOCK_HEADER) })
    }

    /// Frees everything the arena holds (a failed call).
    pub fn release(&mut self) {
        let head = std::mem::replace(&mut self.head, std::ptr::null_mut());
        // SAFETY: `head` is this arena's chain, which nothing else owns.
        unsafe { release_blocks(head) };
    }

    /// [SPEC INTERFACE §2.4, §2.7.1] Transfers the arena to a response owner: the empty owner
    /// when it holds nothing.
    pub fn into_owner(mut self) -> LogosResponseOwner {
        let head = std::mem::replace(&mut self.head, std::ptr::null_mut());
        if head.is_null() {
            return LogosResponseOwner::EMPTY;
        }
        LogosResponseOwner { state: head, release: Some(release_blocks) }
    }

    /// [SPEC INTERFACE §2.2] A NUL-terminated copy of `s`. Text containing U+0000 has no
    /// canonical C value.
    pub fn text(&mut self, s: &str) -> Result<*const c_char, String> {
        if s.contains('\0') {
            return Err("a text value contains U+0000".into());
        }
        let p = self.alloc(s.len() + 1)?;
        // SAFETY: `p` holds `len + 1` zeroed bytes; the last stays the terminator.
        unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
        Ok(p.cast::<c_char>())
    }

    /// [SPEC INTERFACE §2.2, §2.3] An unbounded or ranged byte string's pointer and length; an
    /// empty one points to static storage.
    pub fn bytes(&mut self, b: &[u8]) -> Result<(*const u8, usize), String> {
        if b.is_empty() {
            return Ok((empty::<u8>(), 0));
        }
        let p = self.alloc(b.len())?;
        // SAFETY: `p` holds `b.len()` bytes.
        unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len()) };
        Ok((p, b.len()))
    }

    /// [SPEC INTERFACE §2.3] Zeroed storage for `n` list elements; an empty list points to
    /// static storage. All-zero bytes must be a valid `T` (true of every C mirror).
    pub fn list<T>(&mut self, n: usize) -> Result<*mut T, String> {
        if n == 0 {
            return Ok(empty::<T>().cast_mut());
        }
        let Some(size) = n.checked_mul(size_of::<T>()) else {
            return Err(format!("a list of {n} elements"));
        };
        debug_assert!(align_of::<T>() <= 16);
        Ok(self.alloc(size)?.cast::<T>())
    }

    /// [SPEC INTERFACE §2.3] Zeroed storage for a recursive pointer's target.
    pub fn boxed<T>(&mut self) -> Result<*mut T, String> {
        debug_assert!(align_of::<T>() <= 16);
        Ok(self.alloc(size_of::<T>().max(1))?.cast::<T>())
    }
}

impl Drop for CallArena {
    fn drop(&mut self) {
        self.release();
    }
}

/// [SPEC INTERFACE §2.2] A positive exact-size byte string, into its array.
pub fn fill<const N: usize>(b: &[u8], dst: &mut [u8; N]) -> Result<(), String> {
    if b.len() != N {
        return Err(format!("a byte string of {} bytes for {N}", b.len()));
    }
    dst.copy_from_slice(b);
    Ok(())
}

/// [SPEC INTERFACE §3.1] An accepted text argument: NUL-terminated. Its UTF-8 is checked by the
/// validator with the rest of the request, so text that is not UTF-8 is kept, marked.
///
/// # Safety
///
/// `p` is null or a NUL-terminated string valid for the call.
pub unsafe fn in_text(p: *const c_char) -> Result<Value, String> {
    if p.is_null() {
        return Err("a null text pointer".into());
    }
    // SAFETY: per this function's contract.
    let bytes = unsafe { CStr::from_ptr(p) }.to_bytes().to_vec();
    let valid = std::str::from_utf8(&bytes).is_ok();
    Ok(Value::Text { bytes, valid })
}

/// A byte string's length or a list's count, with its pointer: at most [`MAX_COUNT`], and a
/// nonzero one needs a pointer.
pub fn counted<T>(p: *const T, n: usize) -> Result<usize, String> {
    if n > MAX_COUNT {
        return Err(format!("a length or count of {n}"));
    }
    if n > 0 && p.is_null() {
        return Err("a null pointer with a nonzero length or count".into());
    }
    Ok(n)
}

/// [SPEC INTERFACE §2.2] An unbounded or ranged byte string.
///
/// # Safety
///
/// When `n` is nonzero, `p` points to `n` readable bytes.
pub unsafe fn in_bytes(p: *const u8, n: usize) -> Result<Value, String> {
    let len = counted(p, n)?;
    if len == 0 {
        return Ok(Value::Bytes(Vec::new()));
    }
    // SAFETY: per this function's contract, checked non-null by `counted`.
    Ok(Value::Bytes(unsafe { std::slice::from_raw_parts(p, len) }.to_vec()))
}

/// A struct, array or recursive target passed by pointer.
pub fn present<T>(p: *const T) -> Result<*const T, String> {
    if p.is_null() { Err("a null pointer".into()) } else { Ok(p) }
}

/// The owner of a boxed Rust value: its release drops the box, on any thread. A panic in the
/// value's drop is caught and the rest leaked: an owner's release must not unwind across the ABI
/// (IF §2.7.1).
pub fn owner_from_box<T: Send + 'static>(value: Box<T>) -> LogosResponseOwner {
    unsafe extern "C" fn release<T>(state: *mut c_void) {
        // SAFETY: `state` is the box `owner_from_box` leaked, released once by the owner's rule.
        let b = unsafe { Box::from_raw(state.cast::<T>()) };
        crate::panic::drop_quietly(b);
    }
    LogosResponseOwner { state: Box::into_raw(value).cast::<c_void>(), release: Some(release::<T>) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // The live-block count is process-wide; tests that read it run one at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn owner_releases_on_other_threads() {
        let _g = SERIAL.lock().unwrap();
        let before = live_blocks();
        let mut owners = Vec::new();
        for i in 0..32 {
            let mut a = CallArena::new();
            let t = a.text(&format!("item {i}")).unwrap();
            let (b, n) = a.bytes(&[i as u8; 40]).unwrap();
            let l = a.list::<u64>(5).unwrap();
            // SAFETY: the storage is the arena's and alive until its owner is cleared.
            unsafe {
                assert_eq!(CStr::from_ptr(t).to_str().unwrap(), format!("item {i}"));
                assert_eq!(std::slice::from_raw_parts(b, n), &[i as u8; 40]);
                assert_eq!(std::slice::from_raw_parts(l, 5), &[0u64; 5]);
            }
            assert_eq!(l as usize % 16, 0);
            owners.push(a.into_owner());
        }
        assert_eq!(live_blocks() - before, 96);
        let handles: Vec<_> = owners
            .into_iter()
            .map(|o| {
                let raw = (o.state as usize, o.release);
                std::thread::spawn(move || {
                    let mut o = LogosResponseOwner { state: raw.0 as *mut c_void, release: raw.1 };
                    // SAFETY: each owner is cleared once, on its own thread.
                    unsafe {
                        o.clear();
                        o.clear();
                    }
                    assert!(o.is_empty());
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(live_blocks(), before);
    }

    #[test]
    fn empty_outputs_and_owner() {
        let _g = SERIAL.lock().unwrap();
        let mut a = CallArena::new();
        let (b, n) = a.bytes(&[]).unwrap();
        assert!(!b.is_null() && n == 0);
        assert!(!a.list::<u32>(0).unwrap().is_null());
        assert!(a.is_empty());
        assert!(a.into_owner().is_empty());
        assert!(CallArena::new().text("a\0b").is_err());
    }

    #[test]
    fn failure_releases_by_drop() {
        let _g = SERIAL.lock().unwrap();
        let before = live_blocks();
        {
            let mut a = CallArena::new();
            a.text("x").unwrap();
            fail_arena_allocation(2);
            a.bytes(&[1]).unwrap();
            assert!(a.bytes(&[2]).is_err(), "the hook fails the second allocation");
            assert_eq!(live_blocks() - before, 2);
        }
        assert_eq!(live_blocks(), before);
        fail_arena_allocation(0);
    }

    #[test]
    fn inputs() {
        assert!(counted::<u8>(std::ptr::null(), 0).is_ok());
        assert!(counted::<u8>(std::ptr::null(), 1).is_err());
        assert!(counted(&0u8, MAX_COUNT + 1).is_err());
        // SAFETY: null with a zero length is allowed; the text is NUL-terminated.
        unsafe {
            assert_eq!(in_bytes(std::ptr::null(), 0).unwrap(), Value::Bytes(vec![]));
            assert!(in_text(std::ptr::null()).is_err());
            let bad = in_text(c"\xff".as_ptr()).unwrap();
            assert_eq!(bad, Value::Text { bytes: vec![0xff], valid: false });
        }
        let mut dst = [0u8; 4];
        assert!(fill(&[1, 2, 3], &mut dst).is_err());
        assert!(fill(&[1, 2, 3, 4], &mut dst).is_ok());
        assert!(present::<u8>(std::ptr::null()).is_err());
    }

    #[test]
    fn boxed_owner() {
        struct Flag(std::sync::Arc<std::sync::atomic::AtomicBool>);
        impl Drop for Flag {
            fn drop(&mut self) {
                self.0.store(true, Ordering::SeqCst);
            }
        }
        let f = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let o = owner_from_box(Box::new(Flag(f.clone())));
        let raw = (o.state as usize, o.release);
        std::thread::spawn(move || {
            let mut o = LogosResponseOwner { state: raw.0 as *mut c_void, release: raw.1 };
            // SAFETY: cleared once, here.
            unsafe { o.clear() };
        })
        .join()
        .unwrap();
        assert!(f.load(Ordering::SeqCst));
    }
}
