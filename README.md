# logos-sdk-rust

The Rust SDK for Logos modules: a crate set that lets a module author write a Logos module in Rust
alone, exporting the INTERFACE §2.6 symbols of logos-core-nim's C ABI with no Nim runtime inside.

Licensed under either of MIT (`LICENSE-MIT`) or Apache 2.0 (`LICENSE-APACHE-v2`), at your option.

## Status

R1 of `tier5-plans/stepSDK-plan.md` §7.1: the runtime pieces a rendered module will stand on. No
renderer yet (R2) and no provider or consumer surface (R3 to R5). What R1 covers, and what each
check shows, is in [`docs/R1.md`](docs/R1.md).

## Layout

| Path | What |
|---|---|
| `crates/logos-sdk` | the SDK's runtime: `abi` (the `logos_types.h` mirror), `cbor`, `failure`, `diag`, `alloc`, `arena`, `wipe`, `panic`. No dependency beyond `std` |
| `tools/sdk-checks` | the checks that need inputs from outside the crate: the C layout probe, core's oracle vectors, the differential run |
| `tests/abi-probe`, `tests/c/abi_host.c` | a test library with C entries over the runtime, and the C host that drives it through core's header |
| `nix/cbor_verdicts.nim` | the Nim kit's side of the differential run, built inside core's own `lcn-gen` derivation |

## Building and checking

Everything is built through the flake: Rust 1.100.0 and the MSRV 1.85 from rust-overlay, nixpkgs
from core's input, cargo offline with the committed `Cargo.lock`.

```bash
nix flake check
```

Each check is also an attribute, for example `nix build '.#checks.x86_64-linux."test-1.85.0"'`.
Core comes in as `logos-core-nim` at `ce16e2e`; on another machine pass its clone with
`--override-input logos-core-nim 'git+file:///path/to/logos-core-nim?rev=ce16e2ea3fd00ee6349c8d2b48aaceaf64d52ff2'`.
