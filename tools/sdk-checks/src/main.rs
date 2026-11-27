//! `sdk-checks`: the checks that need inputs from outside the crates (stepSDK-plan §6.4): R1's,
//! and R2's on the goldens.
//!
//! ```text
//! sdk-checks layout-c                      the C layout probe, to stdout
//! sdk-checks layout-rust                   Rust's figures, in the probe's output format
//! sdk-checks layout-coverage HEADER        every type and macro of HEADER is checked
//! sdk-checks oracle DECODE.json            the codec on core's oracle vectors
//! sdk-checks diff-gen DECODE.json SEED N   the differential run's inputs (scale N), to stdout
//! sdk-checks diff-run INPUTS               our verdicts, to stdout
//! sdk-checks diff-compare INPUTS OURS KITS the comparison and its report
//! sdk-checks layout-of STEM                a golden's figures, in its C probe's format
//! sdk-checks val-gen DESCDIR SEED N        the validator differential's inputs, to stdout
//! sdk-checks val-run INPUTS                our verdicts, to stdout; fails on a round trip
//! sdk-checks val-compare INPUTS OURS KITS  the comparison and its report
//! ```

mod differential;
mod json;
mod layout;
mod oracle;
mod validators;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let result: Result<bool, String> = match a.as_slice() {
        ["layout-c"] => {
            print!("{}", layout::c_program());
            Ok(true)
        }
        ["layout-rust"] => {
            print!("{}", layout::rust_table());
            Ok(true)
        }
        ["layout-coverage", header] => {
            std::fs::read_to_string(header).map_err(|e| format!("{header}: {e}")).map(|h| {
                let missing = layout::uncovered(&h);
                for m in &missing {
                    println!("FAIL not checked: {m}");
                }
                println!(
                    "{}: every type and macro name of the header is checked",
                    if missing.is_empty() { "PASSED" } else { "FAILED" }
                );
                missing.is_empty()
            })
        }
        ["oracle", path] => oracle::run(path),
        ["diff-gen", path, seed, scale] => (|| {
            let vectors: Vec<Vec<u8>> = oracle::load(path)?.into_iter().map(|v| v.bytes).collect();
            let seed = seed.parse::<u64>().map_err(|e| e.to_string())?;
            let scale = scale.parse::<u64>().map_err(|e| e.to_string())?;
            let mut out = String::new();
            for i in differential::generate(&vectors, seed, scale) {
                out.push_str(&logos_sdk::cbor::hex(&i));
                out.push('\n');
            }
            print!("{out}");
            Ok(true)
        })(),
        ["diff-run", inputs] => differential::run(inputs).map(|()| true),
        ["diff-compare", inputs, ours, kits] => differential::compare(inputs, ours, kits),
        ["layout-of", stem] => goldens::golden(stem)
            .map(|(layout, _)| {
                print!("{}", layout());
                true
            })
            .ok_or_else(|| format!("no golden {stem}")),
        ["val-gen", descdir, seed, per] => (|| {
            let seed = seed.parse::<u64>().map_err(|e| e.to_string())?;
            let per = per.parse::<u64>().map_err(|e| e.to_string())?;
            print!("{}", validators::generate(descdir, seed, per)?);
            Ok(true)
        })(),
        ["val-run", inputs] => validators::run(inputs),
        ["val-compare", inputs, ours, kits] => validators::compare(inputs, ours, kits),
        _ => Err("usage: see the header of tools/sdk-checks/src/main.rs".into()),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("sdk-checks: {e}");
            ExitCode::from(2)
        }
    }
}
