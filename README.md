# logos-sdk-rust

The Rust SDK for Logos modules: a crate set that lets a module author write a Logos module in Rust
alone, exporting the INTERFACE §2.6 symbols of logos-core-nim's C ABI with no Nim runtime inside.

Licensed under either of MIT (`LICENSE-MIT`) or Apache 2.0 (`LICENSE-APACHE-v2`), at your option.

## Status

R1 and R2 of `tier5-plans/stepSDK-plan.md` §7.1: the runtime pieces a rendered module stands on,
and `logos-sdk-gen`, the renderer from a binding description to Rust types, codec, validators and
export lists. No provider or consumer surface yet (R3 to R5). What each covers, and what each
check shows, is in [`docs/R1.md`](docs/R1.md) and [`docs/R2.md`](docs/R2.md).

## Layout

| Path | What |
|---|---|
| `crates/logos-sdk` | the SDK's runtime: `abi` (the `logos_types.h` mirror), `cbor`, `failure`, `diag`, `alloc`, `arena`, `wipe`, `panic`; what rendered code stands on: `schema` (the validator), `typed` (the codec traits, bounded strings), `common` (the common types, rendered). No dependency beyond `std` |
| `crates/logos-sdk-gen` | the renderer, with its generated description reader |
| `tests/goldens`, `tests/goldens-2021`, `tests/sdk-path`, `tests/sdk-reexport` | the renderer's output for every packaged description, compiled in both editions and under `--sdk-path` |
| `tools/sdk-checks` | the checks that need inputs from outside the crates: the C layout probes, core's oracle vectors, the decoder and validator differential runs |
| `tests/abi-probe`, `tests/c/abi_host.c` | a test library with C entries over the runtime, and the C host that drives it through core's header |
| `nix/cbor_verdicts.nim`, `nix/desc_tools.nim` | the Nim kit's side of the differential runs and the contract headers, built inside core's own `lcn-gen` derivation |

## Building and checking

Everything is built through the flake: Rust 1.100.0 and the MSRV 1.85 from rust-overlay, nixpkgs
from core's input, cargo offline with the committed `Cargo.lock`.

```bash
nix flake check
```

Each check is also an attribute, for example `nix build '.#checks.x86_64-linux."test-1.85.0"'`.
Core comes in as `logos-core-nim` at SDK-1's `159ee44`; on another machine pass its clone with
`--override-input logos-core-nim 'git+file:///path/to/logos-core-nim?rev=159ee4446c915bfdc34c2f9f39e761c2a8fd6c77'`.

To render a description:

```bash
nix run .#logos-sdk-gen -- render --out src/generated path/to/module.lcnbd
```
