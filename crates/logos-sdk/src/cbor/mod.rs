//! Logos deterministic CBOR [SPEC INTERFACE §4.4], our own codec [G619].
//!
//! The profile is narrow: major types 0 to 5 plus `false` and `true`, shortest arguments,
//! definite lengths, map keys sorted by their encoded bytes, no duplicate keys. No floats, tags,
//! `null`, `undefined` or other simple values (INTERFACE §4.4 item 5).
//!
//! - [`decode`] accepts only the unique deterministic encoding of a value, so
//!   `encode(decode(b)) == b` on success. It is written after the kit's `cbor/decode.nim` at
//!   `ce16e2e`: two iterative passes, the same checks in the same order, the same offsets and the
//!   same messages, so its verdicts equal the kit's byte for byte (the differential run,
//!   `tools/sdk-checks`). It checks the depth limit before it descends (INTERFACE §4.5.1) and
//!   keeps text as bytes when asked, for the validator to refuse with a path (stepSDK-plan §3.2).
//! - [`encode`] writes the canonical encoding of a [`Value`]: shortest heads and map entries in
//!   encoded-key order. [`Sink`] and the `write_*` functions are what generated encoders use:
//!   they write fields in their precomputed canonical order, so they sort nothing, and they run
//!   once over a [`SizeSink`] to size their output exactly first.
//!
//! [G276] Payloads may be marked, so nothing here leaves an unwiped copy it made: a failed decode
//! wipes the partial tree, outputs are allocated once at their final size, and map-key buffers
//! are zeroed when the map is written.

mod decode;
mod encode;
mod value;

pub use decode::{
    DEFAULT_MAX_DEPTH, DecodeError, DecodeErrorKind, DecodeOptions, MIN_MAX_DEPTH, decode,
};
pub use encode::{
    EncodeError, Sink, SizeSink, cmp_bytes, encode, encode_exact, encode_into, encoded_size,
    head_size, write_array_head, write_bool, write_bytes, write_head, write_int, write_map_head,
    write_text, write_uint,
};
pub use value::Value;

/// Lower-case hex of `bytes`, for diagnostics and the checks' reports.
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(DIGITS[(b >> 4) as usize] as char);
        s.push(DIGITS[(b & 15) as usize] as char);
    }
    s
}

/// The bytes of a hex string (either case), or `None` when it is not one.
pub fn unhex(s: &str) -> Option<Vec<u8>> {
    let s = s.as_bytes();
    if s.len() % 2 != 0 {
        return None;
    }
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    };
    s.chunks(2).map(|p| Some(digit(p[0])? << 4 | digit(p[1])?)).collect()
}
