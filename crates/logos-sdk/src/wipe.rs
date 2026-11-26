//! Erasure of storage that may hold a marked payload [SPEC INTERFACE §1.4.1] [G276].
//!
//! - [`secure_zero`] zeroes memory with volatile writes and a compiler fence, so the zeroing is
//!   not removed before a free: the kit's `secureZero` (`base/wipe.nim`), without `zeroize`
//!   [IMPL] (stepSDK-plan §3.1: no dependency).
//! - [`Wipe`] zeroes a value's bytes and leaves it empty. Heap buffers are zeroed to their
//!   capacity: bytes beyond the length may hold what a shorter length left behind.
//! - [`Sensitive`] holds a marked value, wipes it on drop and never prints it: it has a `Debug`
//!   that shows no value and no `Display` (Fable P7).
//!
//! Wipes are explicit calls except in [`Sensitive`]'s `Drop`: a value tree is wiped by its last
//! holder only, and in Rust that holder is its owner.

use std::sync::atomic::{Ordering, compiler_fence};

/// Zeroes `len` bytes at `ptr`; nothing when `ptr` is null or `len` is zero.
///
/// # Safety
///
/// `ptr` must be null or valid for writes of `len` bytes.
pub unsafe fn secure_zero(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    for i in 0..len {
        // SAFETY: `ptr..ptr + len` is writable, per this function's contract.
        unsafe { std::ptr::write_volatile(ptr.add(i), 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

/// Zeroes a byte slice.
pub fn zero_bytes(bytes: &mut [u8]) {
    // SAFETY: a mutable slice is writable over its length.
    unsafe { secure_zero(bytes.as_mut_ptr(), bytes.len()) };
}

/// A value whose bytes can be erased in place.
pub trait Wipe {
    /// Zeroes the value's storage, heap parts included, and leaves it empty or zero.
    fn wipe(&mut self);
}

macro_rules! wipe_plain {
    ($($t:ty),*) => {$(
        impl Wipe for $t {
            fn wipe(&mut self) {
                // SAFETY: a plain value has no padding or heap parts, and all-zero bytes are a
                // valid value of each of these types.
                unsafe { secure_zero((self as *mut $t).cast::<u8>(), size_of::<$t>()) };
            }
        }
    )*};
}

wipe_plain!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, bool);

impl<const N: usize> Wipe for [u8; N] {
    fn wipe(&mut self) {
        zero_bytes(self);
    }
}

impl Wipe for Vec<u8> {
    fn wipe(&mut self) {
        let cap = self.capacity();
        // SAFETY: the allocation holds `cap` bytes; writing zeros there is valid whatever the
        // length, and the length is set to zero afterwards.
        unsafe {
            secure_zero(self.as_mut_ptr(), cap);
            self.set_len(0);
        }
    }
}

impl Wipe for String {
    fn wipe(&mut self) {
        // SAFETY: the bytes are zeroed and then the string is emptied, so it never holds
        // invalid UTF-8 afterwards (zero bytes are valid UTF-8 in any case).
        unsafe { self.as_mut_vec().wipe() };
    }
}

impl<T: Wipe> Wipe for Option<T> {
    fn wipe(&mut self) {
        if let Some(v) = self {
            v.wipe();
        }
        *self = None;
    }
}

impl<T: Wipe> Wipe for Box<T> {
    fn wipe(&mut self) {
        (**self).wipe();
    }
}

/// Wipes each element, then the vector's own storage. For element types that are not plain
/// bytes the spare capacity holds no value, only bytes earlier elements left behind, so it is
/// zeroed too.
pub fn wipe_vec<T: Wipe>(v: &mut Vec<T>) {
    for item in v.iter_mut() {
        item.wipe();
    }
    let cap_bytes = v.capacity() * size_of::<T>();
    v.clear();
    // SAFETY: the allocation holds `capacity * size_of::<T>()` bytes and no live elements
    // remain after `clear`, so zeroing it disturbs no value.
    unsafe { secure_zero(v.as_mut_ptr().cast::<u8>(), cap_bytes) };
}

/// A marked value [SPEC INTERFACE §1.2.1]: wiped when dropped, and never printed.
///
/// `Sensitive` gives the value only through [`expose`](Sensitive::expose) and friends, so a log
/// line or a panic message cannot show it by accident. Moving the value out with
/// [`into_inner`](Sensitive::into_inner) hands the duty to wipe it to the caller.
pub struct Sensitive<T: Wipe>(Option<T>);

impl<T: Wipe> Sensitive<T> {
    /// Marks `value`.
    pub fn new(value: T) -> Self {
        Sensitive(Some(value))
    }

    /// The value.
    pub fn expose(&self) -> &T {
        self.0.as_ref().expect("a Sensitive value is present until it is dropped")
    }

    /// The value, mutably.
    pub fn expose_mut(&mut self) -> &mut T {
        self.0.as_mut().expect("a Sensitive value is present until it is dropped")
    }

    /// Takes the value out, unwiped: the caller now wipes it.
    pub fn into_inner(mut self) -> T {
        self.0.take().expect("a Sensitive value is present until it is dropped")
    }
}

impl<T: Wipe> Drop for Sensitive<T> {
    fn drop(&mut self) {
        if let Some(v) = &mut self.0 {
            v.wipe();
        }
    }
}

impl<T: Wipe> std::fmt::Debug for Sensitive<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sensitive(..)")
    }
}

impl<T: Wipe + Clone> Clone for Sensitive<T> {
    fn clone(&self) -> Self {
        Sensitive(self.0.clone())
    }
}

impl<T: Wipe + PartialEq> PartialEq for Sensitive<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T: Wipe + Eq> Eq for Sensitive<T> {}

impl<T: Wipe> Wipe for Sensitive<T> {
    fn wipe(&mut self) {
        self.0.wipe();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secure_zero_null_and_empty_are_no_ops() {
        // SAFETY: null is allowed, and so is a zero length.
        unsafe {
            secure_zero(std::ptr::null_mut(), 16);
            let mut b = [7u8; 4];
            secure_zero(b.as_mut_ptr(), 0);
            assert_eq!(b, [7; 4]);
        }
    }

    #[test]
    fn vec_wipe_zeroes_to_capacity() {
        let mut v: Vec<u8> = Vec::with_capacity(32);
        v.extend_from_slice(&[0xAA; 32]);
        v.truncate(4);
        let ptr = v.as_ptr();
        let cap = v.capacity();
        v.wipe();
        assert!(v.is_empty());
        assert_eq!(v.capacity(), cap);
        // SAFETY: the allocation is still owned by `v` and holds `cap` initialized bytes.
        let all = unsafe { std::slice::from_raw_parts(ptr, cap) };
        assert!(all.iter().all(|&b| b == 0), "every byte to the capacity is zero");
    }

    #[test]
    fn string_and_option_wipe() {
        let mut s = String::from("secret");
        s.wipe();
        assert!(s.is_empty());
        let mut o = Some(vec![1u8, 2, 3]);
        o.wipe();
        assert!(o.is_none());
        let mut n = 0xdead_beef_u64;
        n.wipe();
        assert_eq!(n, 0);
        let mut a = [9u8; 32];
        a.wipe();
        assert_eq!(a, [0; 32]);
    }

    #[test]
    fn wipe_vec_of_values() {
        let mut v = vec![vec![1u8; 8], vec![2u8; 8]];
        wipe_vec(&mut v);
        assert!(v.is_empty());
    }

    #[test]
    fn sensitive_prints_nothing() {
        let s = Sensitive::new(String::from("hunter2"));
        let shown = format!("{s:?} {:?}", vec![Sensitive::new(vec![1u8, 2])]);
        assert!(!shown.contains("hunter2"));
        assert_eq!(shown, "Sensitive(..) [Sensitive(..)]");
        assert_eq!(s.expose(), "hunter2");
        assert_eq!(s.clone(), s);
        assert_eq!(s.into_inner(), "hunter2");
    }

    #[test]
    fn sensitive_wipes_on_drop() {
        struct Probe(std::rc::Rc<std::cell::Cell<bool>>);
        impl Wipe for Probe {
            fn wipe(&mut self) {
                self.0.set(true);
            }
        }
        let flag = std::rc::Rc::new(std::cell::Cell::new(false));
        drop(Sensitive::new(Probe(flag.clone())));
        assert!(flag.get());
        let flag2 = std::rc::Rc::new(std::cell::Cell::new(false));
        let inner = Sensitive::new(Probe(flag2.clone())).into_inner();
        assert!(!flag2.get(), "into_inner hands the value out unwiped");
        drop(inner);
    }
}
