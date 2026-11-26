//! The codec on core's oracle vectors (`sdk/tests/vectors/cbor/decode.json` at `ce16e2e`, written
//! by the independent `oracle/dcbor.py`), as core's `test_cbor.nim` runs them for the Nim kit and
//! spike 3 ran them (stepSDK-plan §3.6, §15.3).

use crate::json;
use logos_sdk::cbor::{self, DecodeError, DecodeErrorKind, DecodeOptions, Value};
use logos_sdk::failure::{ErrorCode, Failure, InvalidParamsReason};
use std::collections::BTreeMap;

pub struct Vector {
    pub expect: String,
    pub bytes: Vec<u8>,
    pub note: String,
}

pub fn load(path: &str) -> Result<Vec<Vector>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let doc = json::parse(&text)?;
    let list = doc.get("vectors").and_then(|v| v.as_array()).ok_or("no `vectors` array")?;
    list.iter()
        .map(|v| {
            let field = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_owned);
            let hex = field("hex").ok_or("a vector without `hex`")?;
            Ok(Vector {
                expect: field("expect").ok_or("a vector without `expect`")?,
                bytes: cbor::unhex(&hex).ok_or_else(|| format!("bad hex {hex}"))?,
                note: field("note").unwrap_or_default(),
            })
        })
        .collect()
}

fn class(r: &Result<Value, DecodeError>) -> &'static str {
    match r {
        Ok(_) => "ok",
        Err(e) => match e.kind {
            DecodeErrorKind::Malformed => "malformed",
            DecodeErrorKind::NonDeterministic => "non-deterministic",
            DecodeErrorKind::InvalidUtf8 => "invalid-utf8",
            DecodeErrorKind::TooDeep => "too-deep",
        },
    }
}

/// The INVALID_PARAMS a dispatch answers for a refused request (the kit's `decodePayload` and
/// `toFailure`): the detail's reason, or none past the depth limit.
fn payload_reason(class: &str) -> Option<Option<InvalidParamsReason>> {
    match class {
        "malformed" => Some(Some(InvalidParamsReason::MalformedCbor)),
        "non-deterministic" => Some(Some(InvalidParamsReason::NonDeterministicCbor)),
        "too-deep" => Some(None),
        _ => None,
    }
}

pub fn run(path: &str) -> Result<bool, String> {
    let vectors = load(path)?;
    let (mut pass, mut fail) = (0u32, 0u32);
    let mut by: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    fn bad(what: String, fail: &mut u32) {
        *fail += 1;
        println!("FAIL {what}");
    }
    for v in &vectors {
        let r = cbor::decode(&v.bytes, &DecodeOptions::STRICT);
        let mut good = class(&r) == v.expect;
        if good && v.expect == "ok" {
            // Every ok vector re-encodes byte for byte.
            good = cbor::encode(r.as_ref().unwrap()).ok().as_deref() == Some(&v.bytes[..]);
        }
        if good && v.expect == "invalid-utf8" {
            // The payload path keeps the text, marked, for the validator (stepSDK-plan §3.2).
            good = matches!(cbor::decode(&v.bytes, &DecodeOptions::PAYLOAD),
                Ok(ref x) if cbor::encode(x).ok().as_deref() == Some(&v.bytes[..]));
        }
        if good {
            if let Some(reason) = payload_reason(&v.expect) {
                let e = cbor::decode(&v.bytes, &DecodeOptions::PAYLOAD).unwrap_err();
                let f = Failure::invalid_payload(ErrorCode::InvalidParams, &e);
                good = f.code() == ErrorCode::InvalidParams
                    && f.message().is_none()
                    && f.detail().map(|d| (d.reason, d.path.is_some()))
                        == reason.map(|r| (r, false));
            }
        }
        let e = by.entry(v.expect.clone()).or_default();
        if good {
            pass += 1;
            e.0 += 1;
        } else {
            e.1 += 1;
            bad(
                format!("{} {} ({}): got {}", v.expect, cbor::hex(&v.bytes), v.note, class(&r)),
                &mut fail,
            );
        }
    }
    // Each prohibited value alone, nested and as a map key (test_cbor.nim's own cases).
    for item in ["c000", "d81800", "f6", "f7", "f0", "f820"] {
        for w in [
            item.to_string(),
            format!("81{item}"),
            format!("8181{item}"),
            format!("a16161{item}"),
            format!("a1{item}00"),
        ] {
            let r = cbor::decode(&cbor::unhex(&w).unwrap(), &DecodeOptions::STRICT);
            if class(&r) == "non-deterministic" {
                pass += 1
            } else {
                bad(format!("prohibited {w}: got {}", class(&r)), &mut fail);
            }
        }
    }
    // Depth: 1024 nested arrays decode, 1025 do not (the kit's default, G59); 128 and 129 at
    // the floor.
    for (depth, limit, want) in
        [(1024, 1024, "ok"), (1025, 1024, "too-deep"), (128, 128, "ok"), (129, 128, "too-deep")]
    {
        let mut d = vec![0x81u8; depth - 1];
        d.push(0x80);
        let o = DecodeOptions { max_depth: limit, ..DecodeOptions::STRICT };
        let r = cbor::decode(&d, &o);
        if class(&r) == want {
            pass += 1
        } else {
            bad(format!("depth {depth} at limit {limit}: got {}", class(&r)), &mut fail);
        }
    }
    // U+0000 is UTF-8, so the codec keeps it; the validator refuses it in a tstr (IF l.476).
    let r = cbor::decode(&[0x61, 0x00], &DecodeOptions::STRICT);
    if class(&r) == "ok" {
        pass += 1
    } else {
        bad(format!("U+0000 at the codec: got {}", class(&r)), &mut fail);
    }
    println!("vectors: {} from {path}", vectors.len());
    for (k, (p, f)) in &by {
        println!("{k}: {p} pass, {f} fail");
    }
    println!("{}: {pass} pass, {fail} fail", if fail == 0 { "PASSED" } else { "FAILED" });
    Ok(fail == 0)
}
