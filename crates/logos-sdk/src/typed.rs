//! Typed values (stepSDK-plan §3.6): the traits the rendered types implement, the constrained
//! strings they use, and decoding a payload into one of them.
//!
//! `logos-sdk-gen` writes, for every declaration of a described document, a Rust type with an
//! [`Encode`], a [`FromValid`], a [`Typed`] and a [`Wipe`] implementation: the code a derive macro
//! would write, so the SDK needs no proc-macro. An encoder writes map fields in the order the
//! description precomputes, so encoding needs no sort. A value is built only from a decoded
//! value its schema node has validated, so building cannot fail on a value the schema accepts.

use crate::cbor::{self, DecodeError, DecodeOptions, Sink, Value};
use crate::schema::{self, Node};
use crate::wipe::{Wipe, secure_zero};
use std::fmt;

/// A rendered type's encoder: its deterministic encoding (INTERFACE §4.4).
pub trait Encode {
    /// Writes the encoding to `s`. It writes the same bytes every time it is called.
    fn encode(&self, s: &mut dyn Sink);
}

/// A rendered type built from a value its schema node accepts.
pub trait FromValid: Sized {
    /// The value `v` stands for; `None` only for a value the type's schema refuses.
    fn from_valid(v: &Value) -> Option<Self>;
}

/// A rendered declaration's type: its encoding, its building and its schema node.
pub trait Typed: Encode + FromValid {
    /// The declaration's schema node, as the description carries it.
    fn schema() -> &'static Node;
}

/// The encoding of `v`, in a buffer of exactly its size [G276].
pub fn to_cbor<T: Encode + ?Sized>(v: &T) -> Vec<u8> {
    cbor::encode_exact(|s| v.encode(s))
}

/// Why a payload is not a value of a type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeFailure {
    /// The bytes are not Logos deterministic CBOR (INTERFACE §4.5).
    Malformed(DecodeError),
    /// The value does not match the schema: the path to the first offending item (INTERFACE
    /// §5.1), without an unknown key's segment when marked [G278].
    Mismatch(Vec<Value>),
}

impl fmt::Display for DecodeFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeFailure::Malformed(e) => write!(f, "{e}"),
            DecodeFailure::Mismatch(path) => write!(f, "schema mismatch at {path:?}"),
        }
    }
}

impl std::error::Error for DecodeFailure {}

/// `bytes` as a value of `T`: decoded as a module payload is (invalid UTF-8 kept for the
/// validator, stepSDK-plan §3.2), validated against `T`'s schema, then built.
pub fn decode<T: Typed>(bytes: &[u8], marked: bool) -> Result<T, DecodeFailure> {
    let v = cbor::decode(bytes, &DecodeOptions::PAYLOAD).map_err(DecodeFailure::Malformed)?;
    from_value(&v, marked)
}

/// A decoded value as a value of `T`: validated against `T`'s schema, then built.
pub fn from_value<T: Typed>(v: &Value, marked: bool) -> Result<T, DecodeFailure> {
    schema::validate(T::schema(), v, marked).map_err(DecodeFailure::Mismatch)?;
    // A value the schema accepts always builds; a renderer bug is reported as a mismatch at the
    // root rather than a panic.
    T::from_valid(v).ok_or(DecodeFailure::Mismatch(Vec::new()))
}

/// The encoding of the `T` that `v` stands for, when `v` is a valid value of `T`: the checks'
/// round trip, which must give back `v`'s own encoding.
pub fn round_trip<T: Typed>(v: &Value) -> Option<Vec<u8>> {
    schema::validate(T::schema(), v, false).ok()?;
    T::from_valid(v).map(|t| to_cbor(&t))
}

/// Zeroes the storage of a vector whose elements the caller has wiped, and empties it: a
/// rendered type's wipe of a list, which wipes each element by its own node first.
pub fn wipe_storage<T>(v: &mut Vec<T>) {
    let cap_bytes = v.capacity() * size_of::<T>();
    v.clear();
    // SAFETY: the allocation holds `capacity * size_of::<T>()` bytes and no live elements
    // remain after `clear`, so zeroing it disturbs no value.
    unsafe { secure_zero(v.as_mut_ptr().cast::<u8>(), cap_bytes) };
}

/// A value that breaks its type's bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundError {
    /// The length in bytes is outside the bounds.
    Length {
        /// The value's length.
        len: u64,
        /// The fewest bytes.
        min: u64,
        /// The most bytes.
        max: u64,
    },
    /// A text holds U+0000 (INTERFACE l.476).
    Nul,
}

impl fmt::Display for BoundError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BoundError::Length { len, min, max } => {
                write!(f, "{len} bytes, outside the bounds {min}..={max}")
            }
            BoundError::Nul => f.write_str("a text holds U+0000"),
        }
    }
}

impl std::error::Error for BoundError {}

fn check_len(len: usize, min: u64, max: u64) -> Result<(), BoundError> {
    let len = len as u64;
    if min <= len && len <= max { Ok(()) } else { Err(BoundError::Length { len, min, max }) }
}

/// A `tstr .size (MIN..MAX)`: MIN to MAX bytes of UTF-8 with no U+0000, checked when made.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BoundedText<const MIN: u64, const MAX: u64>(String);

impl<const MIN: u64, const MAX: u64> BoundedText<MIN, MAX> {
    /// `s`, when it is within the bounds and holds no U+0000.
    pub fn new(s: impl Into<String>) -> Result<Self, BoundError> {
        let s = s.into();
        if s.as_bytes().contains(&0) {
            return Err(BoundError::Nul);
        }
        check_len(s.len(), MIN, MAX)?;
        Ok(BoundedText(s))
    }

    /// The text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The text, moved out: the duty to wipe it goes with it.
    pub fn into_string(self) -> String {
        self.0
    }
}

impl<const MIN: u64, const MAX: u64> std::ops::Deref for BoundedText<MIN, MAX> {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl<const MIN: u64, const MAX: u64> AsRef<str> for BoundedText<MIN, MAX> {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl<const MIN: u64, const MAX: u64> TryFrom<String> for BoundedText<MIN, MAX> {
    type Error = BoundError;
    fn try_from(s: String) -> Result<Self, BoundError> {
        Self::new(s)
    }
}

impl<const MIN: u64, const MAX: u64> TryFrom<&str> for BoundedText<MIN, MAX> {
    type Error = BoundError;
    fn try_from(s: &str) -> Result<Self, BoundError> {
        Self::new(s)
    }
}

impl<const MIN: u64, const MAX: u64> fmt::Debug for BoundedText<MIN, MAX> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl<const MIN: u64, const MAX: u64> fmt::Display for BoundedText<MIN, MAX> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Wiping leaves the text empty, whatever MIN is: a wiped value is dropped, not used.
impl<const MIN: u64, const MAX: u64> Wipe for BoundedText<MIN, MAX> {
    fn wipe(&mut self) {
        self.0.wipe();
    }
}

/// A `bstr .size (MIN..MAX)`: MIN to MAX bytes, checked when made. An exact size is `[u8; N]`.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BoundedBytes<const MIN: u64, const MAX: u64>(Vec<u8>);

impl<const MIN: u64, const MAX: u64> BoundedBytes<MIN, MAX> {
    /// `b`, when it is within the bounds.
    pub fn new(b: impl Into<Vec<u8>>) -> Result<Self, BoundError> {
        let b = b.into();
        check_len(b.len(), MIN, MAX)?;
        Ok(BoundedBytes(b))
    }

    /// The bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// The bytes, moved out: the duty to wipe them goes with them.
    pub fn into_vec(self) -> Vec<u8> {
        self.0
    }
}

impl<const MIN: u64, const MAX: u64> std::ops::Deref for BoundedBytes<MIN, MAX> {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl<const MIN: u64, const MAX: u64> AsRef<[u8]> for BoundedBytes<MIN, MAX> {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl<const MIN: u64, const MAX: u64> TryFrom<Vec<u8>> for BoundedBytes<MIN, MAX> {
    type Error = BoundError;
    fn try_from(b: Vec<u8>) -> Result<Self, BoundError> {
        Self::new(b)
    }
}

impl<const MIN: u64, const MAX: u64> TryFrom<&[u8]> for BoundedBytes<MIN, MAX> {
    type Error = BoundError;
    fn try_from(b: &[u8]) -> Result<Self, BoundError> {
        Self::new(b)
    }
}

impl<const MIN: u64, const MAX: u64> fmt::Debug for BoundedBytes<MIN, MAX> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

/// Wiping leaves the bytes empty, whatever MIN is: a wiped value is dropped, not used.
impl<const MIN: u64, const MAX: u64> Wipe for BoundedBytes<MIN, MAX> {
    fn wipe(&mut self) {
        self.0.wipe();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds() {
        assert!(BoundedText::<1, 3>::new("abc").is_ok());
        assert_eq!(
            BoundedText::<1, 3>::new("abcd"),
            Err(BoundError::Length { len: 4, min: 1, max: 3 })
        );
        assert_eq!(BoundedText::<0, 9>::new("a\0"), Err(BoundError::Nul));
        assert!(BoundedBytes::<2, 2>::new(vec![1, 2]).is_ok());
        assert!(BoundedBytes::<2, 2>::new(vec![1]).is_err());
    }

    #[test]
    fn storage_wiped() {
        let mut v = vec![String::from("secret")];
        for s in v.iter_mut() {
            s.wipe();
        }
        wipe_storage(&mut v);
        assert!(v.is_empty());
    }
}
