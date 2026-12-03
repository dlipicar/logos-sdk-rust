//! The canonical encoder (INTERFACE §4.4): shortest heads, definite lengths, map entries sorted
//! by their encoded keys, bytewise (no length-first sort).

use super::value::Value;
use crate::wipe::Wipe;

/// Where encoded bytes go: an output buffer, or a [`SizeSink`] that only counts them.
pub trait Sink {
    /// Appends `bytes`.
    fn put(&mut self, bytes: &[u8]);
}

impl Sink for Vec<u8> {
    fn put(&mut self, bytes: &[u8]) {
        self.extend_from_slice(bytes);
    }
}

/// A sink that counts the bytes written to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SizeSink(pub usize);

impl Sink for SizeSink {
    fn put(&mut self, bytes: &[u8]) {
        self.0 += bytes.len();
    }
}

/// The size of the shortest head for `arg`.
pub fn head_size(arg: u64) -> usize {
    match arg {
        0..=23 => 1,
        24..=0xff => 2,
        0x100..=0xffff => 3,
        0x1_0000..=0xffff_ffff => 5,
        _ => 9,
    }
}

/// The shortest head for `arg` (INTERFACE §4.4 item 2).
pub fn write_head(s: &mut dyn Sink, major: u8, arg: u64) {
    let m = major << 5;
    match head_size(arg) {
        1 => s.put(&[m | arg as u8]),
        2 => s.put(&[m | 24, arg as u8]),
        3 => {
            let b = (arg as u16).to_be_bytes();
            s.put(&[m | 25, b[0], b[1]]);
        }
        5 => {
            let b = (arg as u32).to_be_bytes();
            s.put(&[m | 26, b[0], b[1], b[2], b[3]]);
        }
        _ => {
            let b = arg.to_be_bytes();
            s.put(&[m | 27, b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
        }
    }
}

/// An unsigned integer.
pub fn write_uint(s: &mut dyn Sink, n: u64) {
    write_head(s, 0, n);
}

/// A signed integer.
pub fn write_int(s: &mut dyn Sink, n: i64) {
    if n >= 0 { write_head(s, 0, n as u64) } else { write_head(s, 1, !(n as u64)) }
}

/// A byte string.
pub fn write_bytes(s: &mut dyn Sink, b: &[u8]) {
    write_head(s, 2, b.len() as u64);
    s.put(b);
}

/// A text string.
pub fn write_text(s: &mut dyn Sink, t: &str) {
    write_head(s, 3, t.len() as u64);
    s.put(t.as_bytes());
}

/// `false` or `true`.
pub fn write_bool(s: &mut dyn Sink, b: bool) {
    s.put(&[if b { 0xf5 } else { 0xf4 }]);
}

/// The head of an array of `n` items.
pub fn write_array_head(s: &mut dyn Sink, n: usize) {
    write_head(s, 4, n as u64);
}

/// The head of a map of `n` entries.
pub fn write_map_head(s: &mut dyn Sink, n: usize) {
    write_head(s, 5, n as u64);
}

/// Runs `write` once to size the output and once to fill a buffer of exactly that size, so the
/// buffer is never reallocated: no stale copy of a payload is left behind [G276]. `write` must
/// write the same bytes both times.
pub fn encode_exact(write: impl Fn(&mut dyn Sink)) -> Vec<u8> {
    let mut size = SizeSink(0);
    write(&mut size);
    let mut out = Vec::with_capacity(size.0);
    write(&mut out);
    debug_assert_eq!(out.len(), size.0, "an encoder wrote different bytes on its second run");
    out
}

/// Bytewise lexicographic order (INTERFACE §4.4 item 1: no length-first sort).
pub fn cmp_bytes(a: &[u8], b: &[u8]) -> std::cmp::Ordering {
    a.cmp(b)
}

/// A value that has no encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodeError {
    /// A map with two equal keys: it has no deterministic encoding.
    DuplicateKey,
}

impl std::fmt::Display for EncodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("duplicate CBOR map key")
    }
}

impl std::error::Error for EncodeError {}

/// The size of `v`'s encoding, without recursion.
pub fn encoded_size(v: &Value) -> usize {
    let mut total = 0usize;
    let mut stack = vec![v];
    while let Some(v) = stack.pop() {
        match v {
            Value::Uint(n) | Value::Nint(n) => total += head_size(*n),
            Value::Bool(_) => total += 1,
            Value::Bytes(b) | Value::Text { bytes: b, .. } => {
                total += head_size(b.len() as u64) + b.len()
            }
            Value::Array(items) => {
                total += head_size(items.len() as u64);
                stack.extend(items.iter());
            }
            Value::Map(entries) => {
                total += head_size(entries.len() as u64);
                for (k, v) in entries {
                    stack.push(k);
                    stack.push(v);
                }
            }
        }
    }
    total
}

enum Task<'a> {
    Value(&'a Value),
    /// An encoded map key, zeroed once written.
    Key(Vec<u8>),
}

fn wipe_tasks(stack: &mut Vec<Task<'_>>) {
    for t in stack.iter_mut() {
        if let Task::Key(k) = t {
            k.wipe();
        }
    }
    stack.clear();
}

/// Writes `v` into `out`, which must have room. Without recursion over arrays and map values; a
/// map's keys are encoded first, each into its own buffer of exact size (a recursion through
/// keys only), and its entries are then written in the order of those encodings.
fn write_value(v: &Value, out: &mut Vec<u8>) -> Result<(), EncodeError> {
    let mut stack = vec![Task::Value(v)];
    while let Some(task) = stack.pop() {
        let v = match task {
            Task::Key(mut k) => {
                out.extend_from_slice(&k);
                // [G276] A key may be payload: its own encoding is zeroed.
                k.wipe();
                continue;
            }
            Task::Value(v) => v,
        };
        match v {
            Value::Uint(n) => write_head(out, 0, *n),
            Value::Nint(n) => write_head(out, 1, *n),
            Value::Bool(b) => write_bool(out, *b),
            Value::Bytes(b) => write_bytes(out, b),
            Value::Text { bytes, .. } => {
                write_head(out, 3, bytes.len() as u64);
                out.extend_from_slice(bytes);
            }
            Value::Array(items) => {
                write_array_head(out, items.len());
                stack.extend(items.iter().rev().map(Task::Value));
            }
            Value::Map(entries) => {
                write_map_head(out, entries.len());
                let mut keys: Vec<(Vec<u8>, &Value)> = Vec::with_capacity(entries.len());
                for (k, val) in entries {
                    match encode(k) {
                        Ok(kb) => keys.push((kb, val)),
                        Err(e) => {
                            for (kb, _) in keys.iter_mut() {
                                kb.wipe();
                            }
                            wipe_tasks(&mut stack);
                            return Err(e);
                        }
                    }
                }
                keys.sort_by(|a, b| cmp_bytes(&a.0, &b.0));
                if keys.windows(2).any(|w| w[0].0 == w[1].0) {
                    for (kb, _) in keys.iter_mut() {
                        kb.wipe();
                    }
                    wipe_tasks(&mut stack);
                    return Err(EncodeError::DuplicateKey);
                }
                for (kb, val) in keys.into_iter().rev() {
                    stack.push(Task::Value(val));
                    stack.push(Task::Key(kb));
                }
            }
        }
    }
    Ok(())
}

/// The canonical encoding of `v`, in one allocation of exactly its size [G276].
pub fn encode(v: &Value) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::with_capacity(encoded_size(v));
    if let Err(e) = write_value(v, &mut out) {
        out.wipe();
        return Err(e);
    }
    Ok(out)
}

/// Appends `v`'s encoding to `out`. When `out` has no room for it, `out` is moved once into
/// storage of the final size and its old storage is zeroed [G276].
pub fn encode_into(v: &Value, out: &mut Vec<u8>) -> Result<(), EncodeError> {
    let need = out.len() + encoded_size(v);
    if out.capacity() < need {
        let mut grown = Vec::with_capacity(need);
        grown.extend_from_slice(out);
        out.wipe();
        *out = grown;
    }
    let mark = out.len();
    if let Err(e) = write_value(v, out) {
        crate::wipe::zero_bytes(&mut out[mark..]);
        out.truncate(mark);
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::hex;
    use super::*;

    #[test]
    fn heads_are_shortest() {
        for (n, want) in [
            (0u64, "00"),
            (23, "17"),
            (24, "1818"),
            (255, "18ff"),
            (256, "190100"),
            (65535, "19ffff"),
            (65536, "1a00010000"),
            (u32::MAX as u64, "1affffffff"),
            (u32::MAX as u64 + 1, "1b0000000100000000"),
            (u64::MAX, "1bffffffffffffffff"),
        ] {
            let mut out = Vec::new();
            write_uint(&mut out, n);
            assert_eq!(hex(&out), want);
            assert_eq!(head_size(n), out.len());
        }
        let mut out = Vec::new();
        write_int(&mut out, i64::MIN);
        assert_eq!(hex(&out), "3b7fffffffffffffff");
    }

    #[test]
    fn map_keys_sorted_bytewise() {
        // 0a < 6162 ("b") < 626161 ("aa"): bytewise on the encodings.
        let v = Value::Map(vec![
            (Value::text("aa"), Value::Uint(1)),
            (Value::text("b"), Value::Uint(2)),
            (Value::Uint(10), Value::Uint(3)),
        ]);
        assert_eq!(hex(&encode(&v).unwrap()), "a30a0361620262616101");
    }

    #[test]
    fn duplicate_keys_refused() {
        let v = Value::Array(vec![Value::Map(vec![
            (Value::text("a"), Value::Uint(1)),
            (Value::text("a"), Value::Uint(2)),
        ])]);
        assert_eq!(encode(&v), Err(EncodeError::DuplicateKey));
        let mut out = vec![1, 2];
        assert_eq!(encode_into(&v, &mut out), Err(EncodeError::DuplicateKey));
        assert_eq!(out, vec![1, 2]);
    }

    #[test]
    fn exact_sizes() {
        let v = Value::Map(vec![
            (Value::text("k"), Value::Array(vec![Value::Bytes(vec![0; 300]), Value::int(-500)])),
            (Value::Map(vec![(Value::Uint(1), Value::Bool(true))]), Value::Bool(false)),
        ]);
        let e = encode(&v).unwrap();
        assert_eq!(e.len(), encoded_size(&v));
        assert_eq!(e.capacity(), e.len(), "one allocation of the final size");
        let back = super::super::decode(&e, &super::super::DecodeOptions::STRICT).unwrap();
        assert_eq!(encode(&back).unwrap(), e);
        let mut out = vec![0xaa];
        encode_into(&v, &mut out).unwrap();
        assert_eq!(&out[1..], &e[..]);
        assert_eq!(out.capacity(), out.len());
    }

    #[test]
    fn encode_exact_sizes_once() {
        let out = encode_exact(|s| {
            write_map_head(s, 1);
            write_text(s, "n");
            write_int(s, -1);
        });
        assert_eq!(hex(&out), "a1616e20");
        assert_eq!(out.capacity(), out.len());
    }

    #[test]
    fn deep_arrays_encode_without_recursion() {
        // Miri's stack does not overflow, and it takes hours for the whole depth.
        let depth = if cfg!(miri) { 1_000 } else { 100_000 };
        let mut v = Value::Uint(1);
        for _ in 0..depth {
            v = Value::Array(vec![v]);
        }
        let e = encode(&v).unwrap();
        assert_eq!(e.len(), depth + 1);
        assert_eq!(encoded_size(&v), depth + 1);
        v.wipe();
    }
}
