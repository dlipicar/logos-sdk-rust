//! The strict deterministic decoder, after the kit's `cbor/decode.nim` at `ce16e2e`.
//!
//! Two passes, both iterative (the kit's G59):
//! 1. well-formedness (RFC 8949 Appendix C), indefinite lengths included, so a malformed item is
//!    reported as `malformed-cbor` wherever it occurs, and the depth limit;
//! 2. decoding under the deterministic rules (INTERFACE §4.4): any violation is
//!    `non-deterministic-cbor`.
//!
//! Invalid UTF-8 is reported apart (`invalid-utf8`), or kept with `valid = false` when asked.
//! The kit's options for data outside the module boundary (floats, tags and every simple value)
//! have no counterpart here: a module payload never asks for them.

use super::value::Value;
use crate::wipe::Wipe;

/// [G59] The payload depth limit: arrays and maps on any path, at most this many.
pub const DEFAULT_MAX_DEPTH: usize = 1024;
/// [SPEC INTERFACE §4.5.1] The lowest conforming depth limit.
pub const MIN_MAX_DEPTH: usize = 128;

/// How a decode fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DecodeErrorKind {
    /// Not a single well-formed CBOR data item.
    Malformed,
    /// Well-formed, but not Logos deterministic CBOR (INTERFACE §4.4).
    NonDeterministic,
    /// A text string that is not UTF-8 (INTERFACE §4.5).
    InvalidUtf8,
    /// Arrays and maps nested deeper than the limit (INTERFACE §4.5.1).
    TooDeep,
}

impl DecodeErrorKind {
    /// The kit's name for the kind.
    pub fn name(self) -> &'static str {
        match self {
            DecodeErrorKind::Malformed => "malformed-cbor",
            DecodeErrorKind::NonDeterministic => "non-deterministic-cbor",
            DecodeErrorKind::InvalidUtf8 => "invalid-utf8",
            DecodeErrorKind::TooDeep => "too-deep",
        }
    }
}

/// A refused input: the kind, the byte offset of the offending item, and the kit's message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodeError {
    /// What was refused.
    pub kind: DecodeErrorKind,
    /// The byte offset of the offending item.
    pub offset: usize,
    msg: &'static str,
    limit: usize,
}

impl DecodeError {
    fn new(kind: DecodeErrorKind, offset: usize, msg: &'static str) -> DecodeError {
        DecodeError { kind, offset, msg, limit: 0 }
    }

    fn too_deep(offset: usize, limit: usize) -> DecodeError {
        DecodeError { kind: DecodeErrorKind::TooDeep, offset, msg: "", limit }
    }
}

/// The kit's `$` of a `CborError`: `<kind> at <offset>: <message>`.
impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at {}: ", self.kind.name(), self.offset)?;
        if self.kind == DecodeErrorKind::TooDeep {
            write!(f, "arrays and maps nested deeper than {}", self.limit)
        } else {
            f.write_str(self.msg)
        }
    }
}

impl std::error::Error for DecodeError {}

/// Decoding options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeOptions {
    /// [SPEC INTERFACE §4.5.1] Arrays and maps on any path, at most this many. A root container
    /// is depth one; scalars and byte-string contents add none.
    pub max_depth: usize,
    /// Keep invalid text with `valid = false` instead of failing: the payload path, where the
    /// schema check refuses it with a path (INTERFACE §4.5; stepSDK-plan §3.2).
    pub keep_invalid_utf8: bool,
}

impl DecodeOptions {
    /// The default: depth 1024, invalid UTF-8 refused.
    pub const STRICT: DecodeOptions =
        DecodeOptions { max_depth: DEFAULT_MAX_DEPTH, keep_invalid_utf8: false };
    /// A module payload's: depth 1024, invalid UTF-8 kept for the validator (the kit's
    /// `decodePayload`).
    pub const PAYLOAD: DecodeOptions =
        DecodeOptions { max_depth: DEFAULT_MAX_DEPTH, keep_invalid_utf8: true };
}

impl Default for DecodeOptions {
    fn default() -> Self {
        DecodeOptions::STRICT
    }
}

use DecodeErrorKind::{InvalidUtf8, Malformed, NonDeterministic};

fn fail<T>(kind: DecodeErrorKind, offset: usize, msg: &'static str) -> Result<T, DecodeError> {
    Err(DecodeError::new(kind, offset, msg))
}

struct Head {
    major: u8,
    ai: u8,
    arg: u64,
    next: usize,
}

fn read_head(d: &[u8], pos: usize) -> Result<Head, DecodeError> {
    if pos >= d.len() {
        return fail(Malformed, pos, "truncated");
    }
    let ib = d[pos];
    let (major, ai) = (ib >> 5, ib & 0x1f);
    if ai < 24 || ai == 31 {
        return Ok(Head { major, ai, arg: ai as u64, next: pos + 1 });
    }
    if ai >= 28 {
        return fail(Malformed, pos, "reserved additional information");
    }
    let size = 1usize << (ai - 24);
    if d.len() - pos - 1 < size {
        return fail(Malformed, pos, "truncated head");
    }
    let mut arg = 0u64;
    for i in 1..=size {
        arg = (arg << 8) | d[pos + i] as u64;
    }
    Ok(Head { major, ai, arg, next: pos + 1 + size })
}

// Pass 1: well-formedness -----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum WfKind {
    /// An array or map with a known number of items left.
    Definite,
    /// An indefinite array or map.
    Indefinite,
    /// An indefinite byte or text string.
    Chunks,
}

struct WfFrame {
    kind: WfKind,
    left: u64,
    count: u64,
    is_map: bool,
    major: u8,
}

fn check_well_formed(d: &[u8], o: &DecodeOptions) -> Result<(), DecodeError> {
    let mut stack: Vec<WfFrame> = Vec::new();
    let mut pos = 0usize;
    let mut containers = 0usize;
    // The previous head was a tag that holds no frame.
    let mut tag_pending = false;
    loop {
        let start = pos;
        let h = read_head(d, pos)?;
        pos = h.next;
        let after_tag = tag_pending;
        tag_pending = false;
        let mut complete = true;
        let mut break_here = false;
        if let Some(top) = stack.last() {
            if top.kind == WfKind::Chunks {
                if h.major == 7 && h.ai == 31 {
                    break_here = true;
                } else if h.major != top.major || h.ai == 31 {
                    return fail(Malformed, start, "invalid chunk in indefinite string");
                }
            }
        }
        if !break_here {
            match h.major {
                0 | 1 => {
                    if h.ai == 31 {
                        return fail(Malformed, start, "indefinite integer");
                    }
                }
                2 | 3 => {
                    if h.ai == 31 {
                        // Chunks are definite strings, so this adds one frame at most.
                        stack.push(WfFrame {
                            kind: WfKind::Chunks,
                            left: 0,
                            count: 0,
                            is_map: false,
                            major: h.major,
                        });
                        complete = false;
                    } else {
                        if h.arg > (d.len() - pos) as u64 {
                            return fail(Malformed, start, "truncated string");
                        }
                        pos += h.arg as usize;
                    }
                }
                4 | 5 => {
                    let is_map = h.major == 5;
                    if containers + 1 > o.max_depth {
                        return Err(DecodeError::too_deep(start, o.max_depth));
                    }
                    if h.ai == 31 {
                        stack.push(WfFrame {
                            kind: WfKind::Indefinite,
                            left: 0,
                            count: 0,
                            is_map,
                            major: 0,
                        });
                        containers += 1;
                        complete = false;
                    } else {
                        // The kit computes `arg * 2` with wrapping and checks this next; checked
                        // first here, so the product cannot overflow. The verdict is the same.
                        if is_map && h.arg > i64::MAX as u64 {
                            return fail(Malformed, start, "truncated map");
                        }
                        let left = if is_map { h.arg * 2 } else { h.arg };
                        if left > (d.len() - pos) as u64 {
                            return fail(Malformed, start, "truncated container");
                        }
                        if left > 0 {
                            stack.push(WfFrame {
                                kind: WfKind::Definite,
                                left,
                                count: 0,
                                is_map,
                                major: 0,
                            });
                            containers += 1;
                            complete = false;
                        }
                    }
                }
                6 => {
                    if h.ai == 31 {
                        return fail(Malformed, start, "indefinite tag");
                    }
                    // Pass 2 refuses any tag, so its content takes the tag's slot: a chain of
                    // tags costs no memory and needs no bound.
                    tag_pending = true;
                    complete = false;
                }
                _ => {
                    if h.ai == 31 {
                        let in_indefinite =
                            matches!(stack.last(), Some(f) if f.kind == WfKind::Indefinite);
                        if !in_indefinite || after_tag {
                            return fail(Malformed, start, "unexpected break");
                        }
                        break_here = true;
                    } else if h.ai == 24 && h.arg < 32 {
                        return fail(Malformed, start, "two-byte simple value below 32");
                    }
                }
            }
        }
        if break_here {
            let frame = stack.pop().expect("a break closes an open frame");
            if frame.kind == WfKind::Indefinite {
                containers -= 1;
                if frame.is_map && frame.count % 2 == 1 {
                    return fail(Malformed, start, "indefinite map with a key and no value");
                }
            }
            complete = true;
        }
        // Close every container this item completes.
        while complete {
            let Some(top) = stack.last_mut() else { break };
            match top.kind {
                WfKind::Definite => {
                    top.left -= 1;
                    if top.left == 0 {
                        stack.pop();
                        containers -= 1;
                    } else {
                        complete = false;
                    }
                }
                WfKind::Indefinite => {
                    top.count += 1;
                    complete = false;
                }
                WfKind::Chunks => complete = false,
            }
        }
        if complete && stack.is_empty() {
            break;
        }
    }
    if pos != d.len() {
        return fail(Malformed, pos, "trailing bytes after the data item");
    }
    Ok(())
}

// Pass 2: deterministic decoding ----------------------------------------------------------------

struct Frame {
    node: Value,
    start: usize,
    left: u64,
    key: Option<Value>,
    key_span: (usize, usize),
    prev_key: Option<(usize, usize)>,
}

/// What a failed decode leaves behind: the open containers and the item being attached, wiped
/// by [`decode`] [G276].
#[derive(Default)]
struct Decoding {
    stack: Vec<Frame>,
    item: Option<Value>,
}

impl Decoding {
    fn wipe(&mut self) {
        for f in self.stack.iter_mut() {
            f.node.wipe();
            f.key.wipe();
        }
        self.stack.clear();
        self.item.wipe();
    }
}

fn decode_into(d: &[u8], o: &DecodeOptions, st: &mut Decoding) -> Result<Value, DecodeError> {
    let mut pos = 0usize;
    loop {
        let start = pos;
        let h = read_head(d, pos)?;
        pos = h.next;
        if h.ai == 31 {
            return fail(NonDeterministic, start, "indefinite-length item");
        }
        let shortest = match h.ai {
            24 => h.arg >= 24,
            25 => h.arg > 0xff,
            26 => h.arg > 0xffff,
            27 => h.arg > 0xffff_ffff,
            _ => true,
        };
        if h.major != 7 && !shortest {
            return fail(NonDeterministic, start, "argument not in shortest form");
        }
        // Pass 1 already bounded the depth; this keeps pass 2 safe on its own.
        if (h.major == 4 || h.major == 5) && st.stack.len() + 1 > o.max_depth {
            return Err(DecodeError::too_deep(start, o.max_depth));
        }
        if h.major == 6 {
            // [SPEC INTERFACE §4.4 item 5] no tag at any depth
            return fail(NonDeterministic, start, "tag");
        }
        st.item = match h.major {
            0 => Some(Value::Uint(h.arg)),
            1 => Some(Value::Nint(h.arg)),
            2 => {
                let n = h.arg as usize;
                let v = Value::Bytes(d[pos..pos + n].to_vec());
                pos += n;
                Some(v)
            }
            3 => {
                let n = h.arg as usize;
                let bytes = &d[pos..pos + n];
                // Checked before the copy, so a refused text leaves none [G276].
                let valid = std::str::from_utf8(bytes).is_ok();
                if !valid && !o.keep_invalid_utf8 {
                    return fail(InvalidUtf8, start, "text string is not UTF-8");
                }
                pos += n;
                Some(Value::Text { bytes: bytes.to_vec(), valid })
            }
            4 => {
                // A container's capacity is its count, which pass 1 bounded by the bytes left,
                // so it is never grown, and never copied, while it fills [G276].
                let cap = (h.arg as usize).min(d.len() - pos);
                let node = Value::Array(Vec::with_capacity(cap));
                if h.arg == 0 {
                    Some(node)
                } else {
                    st.stack.push(Frame {
                        node,
                        start,
                        left: h.arg,
                        key: None,
                        key_span: (0, 0),
                        prev_key: None,
                    });
                    None
                }
            }
            5 => {
                let cap = (h.arg as usize).min((d.len() - pos) / 2);
                let node = Value::Map(Vec::with_capacity(cap));
                if h.arg == 0 {
                    Some(node)
                } else {
                    st.stack.push(Frame {
                        node,
                        start,
                        left: h.arg * 2,
                        key: None,
                        key_span: (0, 0),
                        prev_key: None,
                    });
                    None
                }
            }
            _ => match h.ai {
                // [SPEC INTERFACE §4.4 item 5] no floating-point item at any depth
                25..=27 => return fail(NonDeterministic, start, "floating-point data item"),
                _ => match h.arg {
                    20 => Some(Value::Bool(false)),
                    21 => Some(Value::Bool(true)),
                    // [SPEC INTERFACE §4.4 item 5] of the simple values, only false and true
                    _ => {
                        return fail(
                            NonDeterministic,
                            start,
                            "simple value other than false and true",
                        );
                    }
                },
            },
        };
        let mut item_start = start;
        // Attach the finished item, then every container it completes.
        while st.item.is_some() {
            let Some(top) = st.stack.last_mut() else {
                if pos != d.len() {
                    return fail(Malformed, pos, "trailing bytes after the data item");
                }
                return Ok(st.item.take().expect("checked above"));
            };
            let v = st.item.take().expect("checked above");
            match &mut top.node {
                Value::Array(items) => items.push(v),
                Value::Map(entries) => {
                    if top.left % 2 == 0 {
                        if let Some((ps, pe)) = top.prev_key {
                            match d[ps..pe].cmp(&d[item_start..pos]) {
                                std::cmp::Ordering::Equal => {
                                    st.item = Some(v);
                                    return fail(NonDeterministic, item_start, "duplicate map key");
                                }
                                std::cmp::Ordering::Greater => {
                                    st.item = Some(v);
                                    return fail(
                                        NonDeterministic,
                                        item_start,
                                        "map keys out of order",
                                    );
                                }
                                std::cmp::Ordering::Less => {}
                            }
                        }
                        top.key = Some(v);
                        top.key_span = (item_start, pos);
                    } else {
                        let key = top.key.take().expect("a map value follows its key");
                        entries.push((key, v));
                        top.prev_key = Some(top.key_span);
                    }
                }
                _ => unreachable!("only arrays and maps are open"),
            }
            top.left -= 1;
            if top.left == 0 {
                let f = st.stack.pop().expect("the top frame is open");
                item_start = f.start;
                st.item = Some(f.node);
            }
        }
    }
}

/// Decodes exactly one data item. Accepts only the unique deterministic encoding of the value,
/// so `encode(decode(data)) == data` on success. [G276] A decode that fails wipes the partial
/// tree it built: nothing above it saw the tree, which may hold payload bytes.
pub fn decode(data: &[u8], options: &DecodeOptions) -> Result<Value, DecodeError> {
    check_well_formed(data, options)?;
    let mut st = Decoding::default();
    let result = decode_into(data, options, &mut st);
    if result.is_err() {
        st.wipe();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::super::{encode, unhex};
    use super::*;

    fn verdict(h: &str) -> String {
        match decode(&unhex(h).unwrap(), &DecodeOptions::STRICT) {
            Ok(v) => format!("ok {}", super::super::hex(&encode(&v).unwrap())),
            Err(e) => e.to_string(),
        }
    }

    #[test]
    fn messages_are_the_kits() {
        assert_eq!(verdict(""), "malformed-cbor at 0: truncated");
        assert_eq!(verdict("1c"), "malformed-cbor at 0: reserved additional information");
        assert_eq!(verdict("19ff"), "malformed-cbor at 0: truncated head");
        assert_eq!(verdict("0000"), "malformed-cbor at 1: trailing bytes after the data item");
        assert_eq!(verdict("1817"), "non-deterministic-cbor at 0: argument not in shortest form");
        assert_eq!(verdict("a2616101616101"), "non-deterministic-cbor at 4: duplicate map key");
        assert_eq!(verdict("a2616201616101"), "non-deterministic-cbor at 4: map keys out of order");
        assert_eq!(verdict("c000"), "non-deterministic-cbor at 0: tag");
        assert_eq!(
            verdict("f6"),
            "non-deterministic-cbor at 0: simple value other than false and true"
        );
        assert_eq!(verdict("f93c00"), "non-deterministic-cbor at 0: floating-point data item");
        assert_eq!(verdict("9f00ff"), "non-deterministic-cbor at 0: indefinite-length item");
        assert_eq!(verdict("61ff"), "invalid-utf8 at 0: text string is not UTF-8");
        assert_eq!(verdict("ff"), "malformed-cbor at 0: unexpected break");
        assert_eq!(verdict("f818"), "malformed-cbor at 0: two-byte simple value below 32");
        assert_eq!(
            verdict("bf00ff"),
            "malformed-cbor at 2: indefinite map with a key and no value"
        );
        assert_eq!(verdict("5f6100ff"), "malformed-cbor at 1: invalid chunk in indefinite string");
        assert_eq!(verdict("1f"), "malformed-cbor at 0: indefinite integer");
        assert_eq!(verdict("df00"), "malformed-cbor at 0: indefinite tag");
        assert_eq!(verdict("42ff"), "malformed-cbor at 0: truncated string");
        assert_eq!(verdict("8200"), "malformed-cbor at 0: truncated container");
        assert_eq!(verdict("bb8000000000000000"), "malformed-cbor at 0: truncated map");
        assert_eq!(verdict("a201f502f4"), "ok a201f502f4");
    }

    #[test]
    fn depth_limit_before_descending() {
        let nest = |n: usize| {
            let mut d = vec![0x81u8; n - 1];
            d.push(0x80);
            d
        };
        assert!(decode(&nest(1024), &DecodeOptions::STRICT).is_ok());
        let e = decode(&nest(1025), &DecodeOptions::STRICT).unwrap_err();
        assert_eq!(e.to_string(), "too-deep at 1024: arrays and maps nested deeper than 1024");
        let floor = DecodeOptions { max_depth: MIN_MAX_DEPTH, ..DecodeOptions::STRICT };
        assert!(decode(&nest(128), &floor).is_ok());
        assert_eq!(decode(&nest(129), &floor).unwrap_err().kind, DecodeErrorKind::TooDeep);
    }

    #[test]
    fn payload_keeps_invalid_utf8_and_nul() {
        let v = decode(&[0x61, 0xff], &DecodeOptions::PAYLOAD).unwrap();
        assert_eq!(v, Value::Text { bytes: vec![0xff], valid: false });
        // U+0000 is UTF-8, so the codec keeps it; the validator refuses it in a tstr (IF l.476).
        let v = decode(&[0x61, 0x00], &DecodeOptions::STRICT).unwrap();
        assert_eq!(v, Value::Text { bytes: vec![0], valid: true });
    }

    #[test]
    fn huge_counts_do_not_allocate() {
        // A count far above the input's size is refused by pass 1 before pass 2 sizes anything.
        assert_eq!(verdict("9b00ffffffffffffff"), "malformed-cbor at 0: truncated container");
    }
}
