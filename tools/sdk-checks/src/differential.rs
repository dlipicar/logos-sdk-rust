//! The differential run (stepSDK-plan §3.6, Fable R9): the same inputs through the Nim kit's
//! decoder (`nix/cbor_verdicts.nim`, built inside core's own `lcn-gen` derivation at `ce16e2e`)
//! and through ours, with the verdicts compared byte for byte.
//!
//! - `diff-gen` writes the inputs, one hex line each, from a fixed seed: core's oracle vectors;
//!   mutations of each; random values written by a loose encoder that, node by node, sometimes
//!   breaks a rule (a longer head, an indefinite length, entries out of order or duplicated, a
//!   tag, a float, another simple value, invalid UTF-8); nesting around both depth limits; and
//!   random bytes.
//! - `diff-run` writes our verdict for each input under three option sets: strict, the payload
//!   path (invalid UTF-8 kept), and the depth floor (128). A verdict is `ok <hex of the
//!   re-encoding>` or the kit's error text: kind, offset and message.
//! - `diff-compare` compares the two outputs line by line and reports the verdicts' spread.

use logos_sdk::cbor::{self, DecodeOptions, MIN_MAX_DEPTH, Value};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;

/// splitmix64: small, fixed, and the same on every target.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next() % n }
    }

    fn chance(&mut self, per_mille: u64) -> bool {
        self.below(1000) < per_mille
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }
}

/// Bytes that start interesting heads.
const SPECIAL: [u8; 32] = [
    0x00, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1f, 0x20, 0x38, 0x3f, 0x40, 0x58, 0x5f, 0x60, 0x78,
    0x7f, 0x80, 0x98, 0x9f, 0xa0, 0xb8, 0xbf, 0xc0, 0xd8, 0xdf, 0xf4, 0xf5, 0xf6, 0xf8, 0xf9, 0xff,
];

const UINTS: [u64; 14] = [
    0,
    1,
    23,
    24,
    255,
    256,
    65535,
    65536,
    0xffff_ffff,
    0x1_0000_0000,
    u64::MAX,
    i64::MAX as u64,
    1000,
    100_000,
];

fn mutate(rng: &mut Rng, input: &[u8]) -> Vec<u8> {
    let mut d = input.to_vec();
    let ops = 1 + rng.below(3);
    for _ in 0..ops {
        let len = d.len() as u64;
        match rng.below(8) {
            0 if len > 0 => {
                let i = rng.below(len) as usize;
                d[i] ^= 1 << rng.below(8);
            }
            1 if len > 0 => {
                let i = rng.below(len) as usize;
                d[i] = *rng.pick(&SPECIAL);
            }
            2 if len > 0 => d.truncate(rng.below(len) as usize),
            3 => {
                let i = rng.below(len + 1) as usize;
                let b = if rng.chance(500) { *rng.pick(&SPECIAL) } else { rng.next() as u8 };
                d.insert(i, b);
            }
            4 if len > 0 => {
                d.remove(rng.below(len) as usize);
            }
            5 if len > 1 => {
                let a = rng.below(len) as usize;
                let b = (a + 1 + rng.below(len - a as u64) as usize).min(d.len());
                let slice = d[a..b].to_vec();
                let at = rng.below(d.len() as u64 + 1) as usize;
                d.splice(at..at, slice);
            }
            6 if len > 1 => {
                let (a, b) = (rng.below(len) as usize, rng.below(len) as usize);
                d.swap(a, b);
            }
            _ => d.push(rng.next() as u8),
        }
    }
    d
}

fn random_text(rng: &mut Rng) -> Vec<u8> {
    let pieces: [&[u8]; 9] =
        [b"a", b"key", b"\x00", "é".as_bytes(), "€".as_bytes(), "😀".as_bytes(), b"Z", b" ", b"~"];
    let mut t = Vec::new();
    for _ in 0..rng.below(6) {
        let piece = *rng.pick::<&[u8]>(&pieces);
        t.extend_from_slice(piece);
    }
    t
}

fn random_value(rng: &mut Rng, depth: u32) -> Value {
    let kinds = if depth >= 4 { 5 } else { 7 };
    match rng.below(kinds) {
        0 => Value::Uint(if rng.chance(500) {
            *rng.pick(&UINTS)
        } else {
            // A random magnitude: 64 random bits, shifted right by 0 to 63.
            let shift = rng.below(64);
            rng.next() >> shift
        }),
        1 => Value::Nint(if rng.chance(500) { *rng.pick(&UINTS) } else { rng.below(100_000) }),
        2 => Value::Bytes((0..rng.below(40)).map(|_| rng.next() as u8).collect()),
        3 => Value::Text { bytes: random_text(rng), valid: true },
        4 => Value::Bool(rng.chance(500)),
        5 => Value::Array((0..rng.below(5)).map(|_| random_value(rng, depth + 1)).collect()),
        _ => {
            let mut entries: Vec<(Value, Value)> = Vec::new();
            for _ in 0..rng.below(5) {
                let k = if rng.chance(700) {
                    Value::Text { bytes: random_text(rng), valid: true }
                } else {
                    Value::Uint(rng.below(30))
                };
                if !entries.iter().any(|(e, _)| *e == k) {
                    entries.push((k, random_value(rng, depth + 1)));
                }
            }
            Value::Map(entries)
        }
    }
}

/// How often the loose encoder breaks a rule at a node, per mille.
struct Loose {
    defect: u64,
}

fn loose_head(rng: &mut Rng, l: &Loose, out: &mut Vec<u8>, major: u8, arg: u64) {
    if rng.chance(l.defect) {
        // A longer head than the shortest.
        let widths: &[u8] = match arg {
            0..=23 => &[24, 25, 26, 27],
            24..=0xff => &[25, 26, 27],
            0x100..=0xffff => &[26, 27],
            0x1_0000..=0xffff_ffff => &[27],
            _ => &[],
        };
        if let Some(&ai) = (!widths.is_empty()).then(|| rng.pick(widths)) {
            out.push(major << 5 | ai);
            let n = 1usize << (ai - 24);
            out.extend_from_slice(&arg.to_be_bytes()[8 - n..]);
            return;
        }
    }
    cbor::write_head(out, major, arg);
}

fn loose(rng: &mut Rng, l: &Loose, v: &Value, out: &mut Vec<u8>) {
    if rng.chance(l.defect / 2) {
        // Something outside the profile, at this node.
        match rng.below(6) {
            0 => out.extend_from_slice(&[0xc0 | rng.below(24) as u8]), // a tag before the item
            1 => {
                out.extend_from_slice(&[0xf9, 0x3c, 0x00]); // a float in its place
                return;
            }
            2 => {
                out.push(*rng.pick(&[0xf6u8, 0xf7, 0xe0, 0xf0, 0xf3]));
                return;
            }
            3 => {
                out.extend_from_slice(&[0xf8, 32 + rng.below(200) as u8]);
                return;
            }
            4 => {
                out.extend_from_slice(&[0x62, 0xc3, 0x28]); // invalid UTF-8
                return;
            }
            _ => {
                out.extend_from_slice(&[0x61, 0xff]);
                return;
            }
        }
    }
    match v {
        Value::Uint(n) => loose_head(rng, l, out, 0, *n),
        Value::Nint(n) => loose_head(rng, l, out, 1, *n),
        Value::Bool(b) => out.push(if *b { 0xf5 } else { 0xf4 }),
        Value::Bytes(b) | Value::Text { bytes: b, .. } => {
            let major = if matches!(v, Value::Bytes(_)) { 2 } else { 3 };
            if rng.chance(l.defect / 2) {
                // Indefinite, in chunks.
                out.push(major << 5 | 31);
                let mid = rng.below(b.len() as u64 + 1) as usize;
                for part in [&b[..mid], &b[mid..]] {
                    loose_head(rng, l, out, major, part.len() as u64);
                    out.extend_from_slice(part);
                }
                out.push(0xff);
            } else {
                loose_head(rng, l, out, major, b.len() as u64);
                out.extend_from_slice(b);
            }
        }
        Value::Array(items) => {
            let indefinite = rng.chance(l.defect / 2);
            if indefinite {
                out.push(0x9f);
            } else {
                loose_head(rng, l, out, 4, items.len() as u64);
            }
            for i in items {
                loose(rng, l, i, out);
            }
            if indefinite {
                out.push(0xff);
            }
        }
        Value::Map(entries) => {
            let mut encoded: Vec<(Vec<u8>, &Value)> = entries
                .iter()
                .map(|(k, val)| {
                    let mut kb = Vec::new();
                    loose(rng, l, k, &mut kb);
                    (kb, val)
                })
                .collect();
            encoded.sort_by(|a, b| a.0.cmp(&b.0));
            if encoded.len() >= 2 && rng.chance(l.defect) {
                let (a, b) = (
                    rng.below(encoded.len() as u64) as usize,
                    rng.below(encoded.len() as u64) as usize,
                );
                encoded.swap(a, b);
            }
            if !encoded.is_empty() && rng.chance(l.defect / 3) {
                let dup = encoded[rng.below(encoded.len() as u64) as usize].clone();
                encoded.push(dup);
                encoded.sort_by(|a, b| a.0.cmp(&b.0));
            }
            let indefinite = rng.chance(l.defect / 2);
            if indefinite {
                out.push(0xbf);
            } else {
                loose_head(rng, l, out, 5, encoded.len() as u64);
            }
            for (kb, val) in encoded {
                out.extend_from_slice(&kb);
                loose(rng, l, val, out);
            }
            if indefinite {
                out.push(0xff);
            }
        }
    }
}

fn nested(rng: &mut Rng, depth: usize) -> Vec<u8> {
    let mut d = Vec::new();
    let mut closers = 0usize;
    for _ in 0..depth.saturating_sub(1) {
        match rng.below(10) {
            0 => {
                d.push(0x9f);
                closers += 1;
            }
            1..=3 => d.extend_from_slice(&[0xa1, 0x61, b'k']),
            _ => d.push(0x81),
        }
    }
    d.push(if rng.chance(500) { 0x80 } else { 0xa0 });
    d.extend(std::iter::repeat_n(0xff, closers));
    d
}

/// The inputs, from core's oracle vectors and a fixed seed.
pub fn generate(vectors: &[Vec<u8>], seed: u64, scale: u64) -> Vec<Vec<u8>> {
    let mut rng = Rng(seed);
    let mut inputs: Vec<Vec<u8>> = vectors.to_vec();
    for v in vectors {
        for _ in 0..40 * scale {
            inputs.push(mutate(&mut rng, v));
        }
    }
    for defect in [0u64, 20, 60, 150] {
        for _ in 0..12_000 * scale {
            let v = random_value(&mut rng, 0);
            let mut out = Vec::new();
            loose(&mut rng, &Loose { defect }, &v, &mut out);
            if rng.chance(100) {
                out = mutate(&mut rng, &out);
            }
            inputs.push(out);
        }
    }
    for limit in [MIN_MAX_DEPTH, cbor::DEFAULT_MAX_DEPTH] {
        for _ in 0..200 * scale {
            let depth = limit - 4 + rng.below(9) as usize;
            inputs.push(nested(&mut rng, depth));
        }
    }
    for _ in 0..10_000 * scale {
        let n = rng.below(24) as usize;
        let d = (0..n)
            .map(|_| if rng.chance(300) { *rng.pick(&SPECIAL) } else { rng.next() as u8 })
            .collect();
        inputs.push(d);
    }
    inputs
}

/// The three option sets, in output order.
pub fn modes() -> [DecodeOptions; 3] {
    [
        DecodeOptions::STRICT,
        DecodeOptions::PAYLOAD,
        DecodeOptions { max_depth: MIN_MAX_DEPTH, ..DecodeOptions::STRICT },
    ]
}

/// One input's verdict line.
pub fn verdict_line(data: &[u8]) -> String {
    let mut line = String::new();
    for (i, o) in modes().iter().enumerate() {
        if i > 0 {
            line.push_str(" | ");
        }
        match cbor::decode(data, o) {
            Ok(v) => {
                let e = cbor::encode(&v).expect("a decoded value encodes");
                let _ = write!(line, "ok {}", cbor::hex(&e));
            }
            Err(e) => {
                let _ = write!(line, "{e}");
            }
        }
    }
    line
}

pub fn run(inputs: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(inputs).map_err(|e| format!("{inputs}: {e}"))?;
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for line in text.lines() {
        let data = cbor::unhex(line.trim()).ok_or_else(|| format!("bad hex line {line}"))?;
        writeln!(out, "{}", verdict_line(&data)).map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())
}

/// A verdict's kind and message, with the offset and the re-encoding left out.
fn shape(verdict: &str) -> String {
    if verdict.starts_with("ok") {
        return "ok".into();
    }
    match (verdict.split_once(" at "), verdict.split_once(": ")) {
        (Some((kind, _)), Some((_, msg))) => format!("{kind}: {msg}"),
        _ => verdict.to_string(),
    }
}

pub fn compare(inputs: &str, ours: &str, kits: &str) -> Result<bool, String> {
    let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let (inputs, ours, kits) = (read(inputs)?, read(ours)?, read(kits)?);
    let (inputs, ours, kits): (Vec<_>, Vec<_>, Vec<_>) =
        (inputs.lines().collect(), ours.lines().collect(), kits.lines().collect());
    if ours.len() != inputs.len() || kits.len() != inputs.len() {
        println!(
            "FAIL line counts differ: {} inputs, {} ours, {} the kit's",
            inputs.len(),
            ours.len(),
            kits.len()
        );
        return Ok(false);
    }
    let names = ["strict", "payload", "floor-128"];
    let mut spread: Vec<BTreeMap<String, u64>> = vec![BTreeMap::new(); 3];
    let mut disagreements = 0u64;
    let mut verdicts = 0u64;
    for ((input, o), k) in inputs.iter().zip(&ours).zip(&kits) {
        let (os, ks): (Vec<_>, Vec<_>) = (o.split(" | ").collect(), k.split(" | ").collect());
        if os.len() != 3 || ks.len() != 3 {
            println!("FAIL malformed verdict line for {input}");
            disagreements += 1;
            continue;
        }
        for m in 0..3 {
            verdicts += 1;
            if os[m] != ks[m] {
                disagreements += 1;
                if disagreements <= 20 {
                    println!("FAIL {} {input}\n  ours:  {}\n  kit's: {}", names[m], os[m], ks[m]);
                }
            }
            *spread[m].entry(shape(ks[m])).or_default() += 1;
        }
    }
    let distinct: std::collections::BTreeSet<_> = inputs.iter().collect();
    println!(
        "inputs: {} ({} distinct), verdicts compared: {verdicts}, disagreements: {disagreements}",
        inputs.len(),
        distinct.len()
    );
    for (m, s) in spread.iter().enumerate() {
        println!("== {} ({} verdict shapes)", names[m], s.len());
        for (shape, n) in s {
            println!("  {n:>7}  {shape}");
        }
    }
    println!("{}", if disagreements == 0 { "PASSED" } else { "FAILED" });
    Ok(disagreements == 0)
}
