//! The CBOR data model of the Logos profile (RFC 8949 §2, INTERFACE §4.4).

use crate::wipe::{Wipe, secure_zero};

/// One Logos deterministic-CBOR data item.
///
/// A decoded map keeps its entries in canonical order (keys sorted by their encoded bytes); the
/// encoder sorts any order. `Text` keeps its bytes as they arrived: `valid` is false only when
/// decoded with [`keep_invalid_utf8`](super::DecodeOptions::keep_invalid_utf8), and the schema
/// check refuses such text at its path (INTERFACE §4.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// Major type 0.
    Uint(u64),
    /// Major type 1: the value is `-1 - n`.
    Nint(u64),
    /// Major type 2.
    Bytes(Vec<u8>),
    /// Major type 3.
    Text {
        /// The text's bytes, UTF-8 when `valid`.
        bytes: Vec<u8>,
        /// Whether `bytes` is UTF-8.
        valid: bool,
    },
    /// Major type 4.
    Array(Vec<Value>),
    /// Major type 5.
    Map(Vec<(Value, Value)>),
    /// `false` (0xf4) or `true` (0xf5).
    Bool(bool),
}

impl Value {
    /// A text value.
    pub fn text(s: &str) -> Value {
        Value::Text { bytes: s.as_bytes().to_vec(), valid: true }
    }

    /// An integer value: `Uint` when `n >= 0`, else `Nint`.
    pub fn int(n: i64) -> Value {
        if n >= 0 { Value::Uint(n as u64) } else { Value::Nint(!(n as u64)) }
    }

    /// The integer as an `i128`: every CBOR integer fits.
    pub fn as_i128(&self) -> Option<i128> {
        match *self {
            Value::Uint(n) => Some(n as i128),
            Value::Nint(n) => Some(-1 - n as i128),
            _ => None,
        }
    }

    /// The integer as an `i64`, when it fits.
    pub fn as_i64(&self) -> Option<i64> {
        self.as_i128().and_then(|n| i64::try_from(n).ok())
    }

    /// The unsigned integer.
    pub fn as_u64(&self) -> Option<u64> {
        match *self {
            Value::Uint(n) => Some(n),
            _ => None,
        }
    }

    /// The byte string.
    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Value::Bytes(b) => Some(b),
            _ => None,
        }
    }

    /// The text, when it is UTF-8.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Text { bytes, valid: true } => std::str::from_utf8(bytes).ok(),
            _ => None,
        }
    }

    /// The array's items.
    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(items) => Some(items),
            _ => None,
        }
    }

    /// The map's entries.
    pub fn as_map(&self) -> Option<&[(Value, Value)]> {
        match self {
            Value::Map(entries) => Some(entries),
            _ => None,
        }
    }

    /// The boolean.
    pub fn as_bool(&self) -> Option<bool> {
        match *self {
            Value::Bool(b) => Some(b),
            _ => None,
        }
    }

    /// The value of a map's text key `key`.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.as_map()?
            .iter()
            .find(|(k, _)| matches!(k, Value::Text { bytes, .. } if bytes == key.as_bytes()))
            .map(|(_, v)| v)
    }
}

/// Zeroes an integer or boolean in place. The wipe below does this before it moves a value: a
/// move copies it, and the stack it moves to may grow, freeing its old buffer unzeroed.
fn wipe_scalar(v: &mut Value) {
    match v {
        Value::Uint(n) | Value::Nint(n) => n.wipe(),
        Value::Bool(b) => b.wipe(),
        Value::Bytes(_) | Value::Text { .. } | Value::Array(_) | Value::Map(_) => {}
    }
}

impl Wipe for Value {
    /// Zeroes every byte string, text, integer and the containers' own storage, without
    /// recursion: nesting costs heap, not call stack (INTERFACE §4.5.1). The value is left as
    /// `Uint(0)`.
    fn wipe(&mut self) {
        wipe_scalar(self);
        let mut stack = vec![std::mem::replace(self, Value::Uint(0))];
        while let Some(mut v) = stack.pop() {
            match &mut v {
                Value::Uint(n) | Value::Nint(n) => n.wipe(),
                Value::Bool(b) => b.wipe(),
                Value::Bytes(b) | Value::Text { bytes: b, .. } => b.wipe(),
                Value::Array(items) => {
                    items.iter_mut().for_each(wipe_scalar);
                    let cap = items.capacity() * size_of::<Value>();
                    stack.append(items);
                    // SAFETY: no live element remains after `append`; the buffer holds `cap`
                    // bytes, whose old contents are zeroed.
                    unsafe { secure_zero(items.as_mut_ptr().cast::<u8>(), cap) };
                }
                Value::Map(entries) => {
                    for (k, val) in entries.iter_mut() {
                        wipe_scalar(k);
                        wipe_scalar(val);
                    }
                    let cap = entries.capacity() * size_of::<(Value, Value)>();
                    for (k, val) in entries.drain(..) {
                        stack.push(k);
                        stack.push(val);
                    }
                    // SAFETY: as for arrays.
                    unsafe { secure_zero(entries.as_mut_ptr().cast::<u8>(), cap) };
                }
            }
        }
        let cap = stack.capacity() * size_of::<Value>();
        // SAFETY: `stack` is empty; its buffer held the values moved through it.
        unsafe { secure_zero(stack.as_mut_ptr().cast::<u8>(), cap) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers() {
        assert_eq!(Value::int(0), Value::Uint(0));
        assert_eq!(Value::int(-1), Value::Nint(0));
        assert_eq!(Value::int(i64::MIN), Value::Nint(i64::MAX as u64));
        assert_eq!(Value::Nint(u64::MAX).as_i128(), Some(-(1i128 << 64)));
        assert_eq!(Value::Nint(u64::MAX).as_i64(), None);
        assert_eq!(Value::Uint(u64::MAX).as_i64(), None);
        assert_eq!(Value::int(i64::MIN).as_i64(), Some(i64::MIN));
    }

    #[test]
    fn accessors() {
        let m = Value::Map(vec![(Value::text("a"), Value::Bool(true))]);
        assert_eq!(m.get("a"), Some(&Value::Bool(true)));
        assert_eq!(m.get("b"), None);
        let bad = Value::Text { bytes: vec![0xff], valid: false };
        assert_eq!(bad.as_str(), None);
        assert_eq!(Value::text("x").as_str(), Some("x"));
    }

    #[test]
    fn wipe_deep_without_recursion() {
        // Miri's stack does not overflow, and it takes hours for the whole depth.
        let depth = if cfg!(miri) { 1_000 } else { 200_000 };
        let mut v = Value::Bytes(vec![1, 2, 3]);
        for _ in 0..depth {
            v = Value::Array(vec![v, Value::Uint(7)]);
        }
        v.wipe();
        assert_eq!(v, Value::Uint(0));
    }
}
