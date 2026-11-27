//! The validator differential (stepSDK-plan §6.4, §7.1 R2): every golden declaration's
//! rendered schema against the Nim kit's validator on the same values, verdict for verdict and
//! path for path, and the rendered codec's round trip on every value both accept.
//!
//! - `val-gen DESCDIR SEED N` writes the inputs, `N` per declaration from a fixed seed: values
//!   the schema accepts, built from the rendered schema node by node, and mutations of them (a
//!   scalar past its bounds or of another type, text with U+0000 or invalid UTF-8, a field
//!   dropped or an unknown one added, a list or tuple a position longer or shorter), each in or
//!   out of the marked scope (G278). An input line is `DESCDIR/<stem>.lcnbd <declaration> <m|u>
//!   <hex>`, the line `nix/desc_tools.nim verdicts` reads.
//! - `val-run INPUTS` writes our verdict for each line (`ok`, `err <hex of the path>`, or
//!   `malformed`), and fails when a value the schema accepts outside the marked scope does not
//!   round-trip through its rendered type to its own encoding.
//! - `val-compare INPUTS OURS KITS` compares the two verdict files line by line.

use goldens::{DESCRIPTIONS, Declaration, golden};
use logos_sdk::cbor::{self, DecodeOptions, Value};
use logos_sdk::schema::{self, Literal, Node};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// splitmix64, as the decoder differential's.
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
}

/// Containers below this depth are built as small as the schema allows.
const CAP: usize = 6;

fn uint_upto(r: &mut Rng, max: u64) -> u64 {
    match r.below(6) {
        0 => 0,
        1 => max,
        2 => max / 2,
        3 => r.below(24.min(max.saturating_add(1))),
        _ => {
            if max == u64::MAX {
                r.next()
            } else {
                r.below(max + 1)
            }
        }
    }
}

/// A length within `min..=max`, kept small.
fn length(r: &mut Rng, min: u64, max: u64) -> u64 {
    let top = max.min(min.saturating_add(40));
    match r.below(4) {
        0 => min,
        1 => top,
        _ => min + r.below(top - min + 1),
    }
}

fn text_of(r: &mut Rng, len: u64) -> Vec<u8> {
    let mut t = Vec::new();
    while (t.len() as u64) < len {
        if len - t.len() as u64 >= 2 && r.chance(150) {
            t.extend_from_slice("é".as_bytes());
        } else {
            t.push(b'a' + r.below(26) as u8);
        }
    }
    t
}

fn literal(l: &Literal) -> Value {
    match l {
        Literal::Bool(b) => Value::Bool(*b),
        Literal::Uint(n) => Value::Uint(*n),
        Literal::Nint(n) => Value::Nint(*n),
        Literal::Text(t) => Value::text(t),
    }
}

/// The least nesting a value of `n` needs, within `budget` steps; `None` past it.
fn height(n: &'static Node, budget: u32) -> Option<u32> {
    if budget == 0 {
        return None;
    }
    Some(match n {
        Node::Map(fields) => {
            let mut h = 0;
            for f in fields.iter().filter(|f| !f.optional) {
                h = h.max(height(f.node, budget - 1)?);
            }
            h + 1
        }
        Node::List(_) => 1,
        Node::Tuple(items) => {
            let mut h = 0;
            for i in *items {
                h = h.max(height(i, budget - 1)?);
            }
            h + 1
        }
        Node::Choice(arms, _) => arms.iter().filter_map(|a| height(a, budget - 1)).min()?,
        Node::Ref(t) => height(t, budget - 1)?,
        _ => 0,
    })
}

/// A value `n` accepts, unless a choice's plan sends it to another arm.
fn valid(n: &'static Node, r: &mut Rng, depth: usize) -> Value {
    let deep = depth >= CAP;
    match n {
        Node::Bool => Value::Bool(r.chance(500)),
        Node::Uint(max) => Value::Uint(uint_upto(r, *max)),
        Node::Int(top) => {
            if r.chance(500) {
                Value::Uint(uint_upto(r, *top))
            } else {
                Value::Nint(uint_upto(r, *top))
            }
        }
        Node::Text(s) => {
            let len = length(r, s.min, s.max);
            Value::Text { bytes: text_of(r, len), valid: true }
        }
        Node::Bytes(s) => {
            let len = length(r, s.min, s.max);
            Value::Bytes((0..len).map(|_| r.next() as u8).collect())
        }
        Node::Literal(l) => literal(l),
        Node::Map(fields) => {
            let mut entries = Vec::new();
            for f in *fields {
                if !f.optional || (!deep && r.chance(600)) {
                    entries.push((Value::text(f.name), valid(f.node, r, depth + 1)));
                }
            }
            Value::Map(entries)
        }
        Node::List(e) => {
            let n = if deep { 0 } else { r.below(4) };
            Value::Array((0..n).map(|_| valid(e, r, depth + 1)).collect())
        }
        Node::Tuple(items) => Value::Array(items.iter().map(|i| valid(i, r, depth + 1)).collect()),
        Node::Choice(arms, _) => {
            let arm = if deep {
                (0..arms.len()).min_by_key(|&i| height(arms[i], 8).unwrap_or(u32::MAX)).unwrap_or(0)
            } else {
                r.below(arms.len() as u64) as usize
            };
            valid(arms[arm], r, depth)
        }
        Node::Ref(t) => valid(t, r, depth),
    }
}

/// Every position of `v`, by its index path.
fn positions(v: &Value, at: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
    out.push(at.clone());
    match v {
        Value::Array(items) => {
            for (i, x) in items.iter().enumerate() {
                at.push(i);
                positions(x, at, out);
                at.pop();
            }
        }
        Value::Map(entries) => {
            for (i, (_, x)) in entries.iter().enumerate() {
                at.push(i);
                positions(x, at, out);
                at.pop();
            }
        }
        _ => {}
    }
}

fn at_mut<'a>(v: &'a mut Value, path: &[usize]) -> &'a mut Value {
    match path.split_first() {
        None => v,
        Some((&i, rest)) => match v {
            Value::Array(items) => at_mut(&mut items[i], rest),
            Value::Map(entries) => at_mut(&mut entries[i].1, rest),
            _ => unreachable!("a position path follows containers"),
        },
    }
}

const UNKNOWN_KEYS: [&str; 4] = ["a", "kind", "zz", "value"];

fn other_scalar(r: &mut Rng) -> Value {
    match r.below(7) {
        0 => Value::Uint(0),
        1 => Value::Nint(0),
        2 => Value::text("x"),
        3 => Value::Bytes(Vec::new()),
        4 => Value::Bool(true),
        5 => Value::Array(Vec::new()),
        _ => Value::Map(Vec::new()),
    }
}

/// One change to the value at a random position.
fn mutate(v: &mut Value, r: &mut Rng) {
    let mut all = Vec::new();
    positions(v, &mut Vec::new(), &mut all);
    let path = all[r.below(all.len() as u64) as usize].clone();
    let x = at_mut(v, &path);
    if r.chance(200) {
        *x = other_scalar(r);
        return;
    }
    match x {
        Value::Uint(n) => {
            *x = match r.below(4) {
                0 => Value::Uint(n.saturating_add(1)),
                1 => Value::Uint(u64::MAX),
                2 => Value::Nint(*n),
                _ => Value::Uint(n.wrapping_sub(1)),
            }
        }
        Value::Nint(n) => {
            *x = match r.below(3) {
                0 => Value::Nint(n.saturating_add(1)),
                1 => Value::Nint(u64::MAX),
                _ => Value::Uint(*n),
            }
        }
        Value::Text { bytes, valid } => match r.below(6) {
            0 => bytes.push(b'a'),
            1 => {
                bytes.pop();
            }
            2 => bytes.push(0),
            3 => {
                bytes.push(0xc3);
                *valid = false;
            }
            4 => bytes.extend(std::iter::repeat_n(b'b', 70)),
            _ => bytes.clear(),
        },
        Value::Bytes(b) => match r.below(4) {
            0 => b.push(7),
            1 => {
                b.pop();
            }
            2 => b.extend(std::iter::repeat_n(0, 70)),
            _ => *x = Value::text("b"),
        },
        Value::Bool(b) => *b = !*b,
        Value::Array(items) => match r.below(3) {
            0 if !items.is_empty() => {
                items.pop();
            }
            1 if !items.is_empty() => {
                let last = items[items.len() - 1].clone();
                items.push(last);
            }
            _ => items.push(Value::Uint(0)),
        },
        Value::Map(entries) => match r.below(3) {
            0 if !entries.is_empty() => {
                let i = r.below(entries.len() as u64) as usize;
                entries.remove(i);
            }
            1 if !entries.is_empty() => {
                let i = r.below(entries.len() as u64) as usize;
                entries[i].1 = other_scalar(r);
            }
            _ => {
                let k = UNKNOWN_KEYS[r.below(UNKNOWN_KEYS.len() as u64) as usize];
                if !entries.iter().any(|(key, _)| key.as_str() == Some(k)) {
                    entries.push((Value::text(k), Value::Uint(1)));
                }
            }
        },
    }
}

fn declarations() -> Result<Vec<(&'static str, &'static [Declaration])>, String> {
    DESCRIPTIONS
        .iter()
        .map(|&(stem, _)| {
            golden(stem).map(|(_, d)| (stem, d)).ok_or_else(|| format!("no golden {stem}"))
        })
        .collect()
}

/// The inputs: `per` values for each declaration of each golden.
pub fn generate(descdir: &str, seed: u64, per: u64) -> Result<String, String> {
    let mut r = Rng(seed);
    let mut out = String::new();
    for (stem, decls) in declarations()? {
        for &(name, node, _) in decls {
            for i in 0..per {
                let mut v = valid(node, &mut r, 0);
                if i % 3 != 0 {
                    for _ in 0..1 + r.below(2) {
                        mutate(&mut v, &mut r);
                    }
                }
                let bytes = cbor::encode(&v).map_err(|e| e.to_string())?;
                let marked = if r.chance(500) { 'm' } else { 'u' };
                let _ =
                    writeln!(out, "{descdir}/{stem}.lcnbd {name} {marked} {}", cbor::hex(&bytes));
            }
        }
    }
    Ok(out)
}

struct Line<'a> {
    stem: &'a str,
    name: &'a str,
    marked: bool,
    bytes: Vec<u8>,
}

fn parse(line: &str) -> Result<Line<'_>, String> {
    let f: Vec<&str> = line.split_whitespace().collect();
    if f.len() != 4 {
        return Err(format!("a malformed input line: {line}"));
    }
    let file = f[0].rsplit('/').next().unwrap_or(f[0]);
    let stem = file.strip_suffix(".lcnbd").ok_or_else(|| format!("not a description: {line}"))?;
    Ok(Line {
        stem,
        name: f[1],
        marked: f[2] == "m",
        bytes: cbor::unhex(f[3]).ok_or_else(|| format!("not hex: {line}"))?,
    })
}

/// Our verdicts, and the round trips' failures.
pub fn run(inputs: &str) -> Result<bool, String> {
    let text = std::fs::read_to_string(inputs).map_err(|e| format!("{inputs}: {e}"))?;
    let mut index: BTreeMap<(&str, &str), &Declaration> = BTreeMap::new();
    for (stem, decls) in declarations()? {
        for d in decls {
            index.insert((stem, d.0), d);
        }
    }
    let mut out = String::with_capacity(text.len() / 4);
    let mut failed = 0usize;
    for line in text.lines() {
        let l = parse(line)?;
        let &&(_, node, round_trip) =
            index.get(&(l.stem, l.name)).ok_or_else(|| format!("no declaration: {line}"))?;
        let Ok(v) = cbor::decode(&l.bytes, &DecodeOptions::PAYLOAD) else {
            out.push_str("malformed\n");
            continue;
        };
        match schema::validate(node, &v, l.marked) {
            Ok(()) => {
                out.push_str("ok\n");
                if !l.marked && round_trip(&v).as_deref() != Some(&l.bytes[..]) {
                    failed += 1;
                    eprintln!("FAIL round trip: {line}");
                }
            }
            Err(path) => {
                let p = cbor::encode(&Value::Array(path)).map_err(|e| e.to_string())?;
                let _ = writeln!(out, "err {}", cbor::hex(&p));
            }
        }
    }
    print!("{out}");
    Ok(failed == 0)
}

/// The two verdict files, line by line, and how the verdicts spread.
pub fn compare(inputs: &str, ours: &str, kits: &str) -> Result<bool, String> {
    let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let (inputs, ours, kits) = (read(inputs)?, read(ours)?, read(kits)?);
    let (i, o, k): (Vec<&str>, Vec<&str>, Vec<&str>) =
        (inputs.lines().collect(), ours.lines().collect(), kits.lines().collect());
    if i.len() != o.len() || i.len() != k.len() {
        println!("FAIL {} inputs, {} of our verdicts, {} of the kit's", i.len(), o.len(), k.len());
        return Ok(false);
    }
    let mut differ = 0usize;
    let mut spread: BTreeMap<&str, usize> = BTreeMap::new();
    for ((input, a), b) in i.iter().zip(&o).zip(&k) {
        *spread.entry(a.split(' ').next().unwrap_or("")).or_default() += 1;
        if a != b {
            differ += 1;
            if differ <= 20 {
                println!("FAIL {input}\n     ours {a}\n     kit  {b}");
            }
        }
    }
    let spread: Vec<String> = spread.iter().map(|(v, n)| format!("{n} {v}")).collect();
    println!("inputs {} ({})", i.len(), spread.join(", "));
    println!("{}: {differ} verdicts differ", if differ == 0 { "PASSED" } else { "FAILED" });
    Ok(differ == 0)
}
