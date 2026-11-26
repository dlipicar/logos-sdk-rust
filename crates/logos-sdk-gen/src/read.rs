//! Reading a description [G601]: the format and version first, by name; then the model; then
//! the context against the SDK's own pins, which are the context of the common schema's
//! description the SDK ships (`logos_sdk::COMMON_DESCRIPTION`).

use crate::model::{Context, Description};
use crate::reader;
use logos_sdk::cbor::{self, DecodeOptions, Value};

/// The format this renderer reads.
pub const FORMAT: &str = "logos-binding-description";
/// [G601] The one format version this renderer accepts until version 1 freezes.
pub const VERSION: u64 = 1;

/// The model of a description, refused unless it is format version 1 under the SDK's pins.
pub fn read(bytes: &[u8]) -> Result<Description, String> {
    let d = read_unpinned(bytes)?;
    let pins = pins()?;
    check_context(&d.context, &pins)?;
    Ok(d)
}

/// The model, before its context is checked.
fn read_unpinned(bytes: &[u8]) -> Result<Description, String> {
    let v = cbor::decode(bytes, &DecodeOptions::STRICT)
        .map_err(|e| format!("not Logos deterministic CBOR: {e}"))?;
    check_version(&v)?;
    reader::read(&v)
}

/// [G601] `format` and `version` before anything else: another version is refused by name.
pub fn check_version(v: &Value) -> Result<(), String> {
    match v.get("format").and_then(Value::as_str) {
        Some(FORMAT) => {}
        Some(f) => return Err(format!("not a binding description: its format is {f:?}")),
        None => return Err("not a binding description: no format".into()),
    }
    match v.get("version").and_then(Value::as_u64) {
        Some(VERSION) => Ok(()),
        Some(n) => Err(format!(
            "description format version {n}: this renderer reads version {VERSION} only"
        )),
        None => Err("the description has no format version".into()),
    }
}

/// The SDK's pins: the context of the common schema's description it ships.
pub fn pins() -> Result<Context, String> {
    let common = read_unpinned(logos_sdk::COMMON_DESCRIPTION)
        .map_err(|e| format!("the SDK's common description: {e}"))?;
    Ok(common.context)
}

/// The description's context is the SDK's, field for field.
pub fn check_context(c: &Context, pins: &Context) -> Result<(), String> {
    let mut wrong = Vec::new();
    if c.spec_revision != pins.spec_revision {
        wrong.push(format!("spec revision {} (the SDK's {})", c.spec_revision, pins.spec_revision));
    }
    if c.commitment_model != pins.commitment_model {
        wrong.push(format!("commitment model {}", c.commitment_model));
    }
    if c.hash_profile != pins.hash_profile {
        wrong.push(format!("hash profile {}", c.hash_profile));
    }
    if c.hash_suite != pins.hash_suite {
        wrong.push(format!("hash suite {}", c.hash_suite));
    }
    if c.common_root != pins.common_root {
        wrong.push("another common schema root".into());
    }
    if c.c_mapping_revision != pins.c_mapping_revision {
        wrong.push(format!("C mapping revision {}", c.c_mapping_revision));
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(format!("described under other pins: {}", wrong.join(", ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use logos_sdk::cbor::encode;

    fn with_version(n: u64) -> Vec<u8> {
        let mut v = cbor::decode(logos_sdk::COMMON_DESCRIPTION, &DecodeOptions::STRICT).unwrap();
        if let Value::Map(entries) = &mut v {
            for (k, x) in entries.iter_mut() {
                if k.as_str() == Some("version") {
                    *x = Value::Uint(n);
                }
            }
        }
        encode(&v).unwrap()
    }

    #[test]
    fn the_common_description_reads() {
        let d = read(logos_sdk::COMMON_DESCRIPTION).unwrap();
        assert_eq!(d.c.stem, "logos");
        assert_eq!(d.context.c_mapping_revision, logos_sdk::abi::LOGOS_C_MAPPING_REVISION);
        assert_eq!(d.context.commitment_model, logos_sdk::abi::LOGOS_C_CONTEXT_MODEL);
        assert_eq!(d.context.hash_profile, logos_sdk::abi::LOGOS_C_CONTEXT_PROFILE);
        assert_eq!(d.context.hash_suite, logos_sdk::abi::LOGOS_C_CONTEXT_SUITE);
    }

    #[test]
    fn another_version_is_refused_by_name() {
        assert!(read(&with_version(1)).is_ok());
        let e = read(&with_version(2)).unwrap_err();
        assert_eq!(e, "description format version 2: this renderer reads version 1 only");
    }

    #[test]
    fn other_pins_are_refused() {
        let mut c = pins().unwrap();
        c.common_root[0] ^= 1;
        let e = check_context(&c, &pins().unwrap()).unwrap_err();
        assert!(e.contains("another common schema root"), "{e}");
    }
}
