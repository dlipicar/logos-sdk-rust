# logos-sdk-rust

The Rust SDK for Logos modules: a crate set that lets a module author write a Logos module in Rust
alone, exporting the INTERFACE §2.6 symbols of logos-core-nim's C ABI with no Nim runtime inside.

Licensed under either of MIT (`LICENSE-MIT`) or Apache 2.0 (`LICENSE-APACHE-v2`), at your option.

## Status

What a module author uses, described in [`docs/MODULE-KIT.md`](docs/MODULE-KIT.md):

- `logos-sdk-gen` renders a binding description to Rust types, codec, validators, provider, client
  and export lists.
- Providers run in shared mode (handlers on the calling thread) or confined mode (one module thread,
  `async` handlers, blocking lanes, `_MODULE_async_api`).
- Consumers open routes and call them, synchronously or not, and subscribe to events.
- `lib.mkLogosRustModule` builds and checks a module in its own flake, for this host or, with a
  `target`, for Android and iOS (MODULE-KIT §8).

The steps are those of `tier5-plans/stepSDK-plan.md` §7.1. [`docs/R1.md`](docs/R1.md) and
[`docs/R2.md`](docs/R2.md) are the records of the first two, the runtime pieces and the renderer, as
they were then.

## Layout

| Path | What |
|---|---|
| `crates/logos-sdk` | the SDK's runtime: `abi` (the `logos_types.h` mirror), `cbor`, `failure`, `diag`, `alloc`, `arena`, `wipe`, `panic`; what rendered code stands on: `schema` (the validator), `typed` (the codec traits, bounded strings), `convert`, `module`, `common` and `runtime_control` (rendered types); the providers: `provider` (shared mode), `async_provider` (confined mode), `executor`, `lanes`, `service`, `report` (`report_failure`, prepared calls' releases); the consumer: `consumer`. No dependency beyond `std` |
| `crates/logos-sdk-gen` | the renderer, with its generated description reader |
| `crates/logos-sdk/tests` | instances of both modes entered through their ABI hooks, against a mock Runtime |
| `tests/modules` | the test modules, each a `cdylib` |
| `tests/hosted` | the end-to-end run of those modules and the Nim ones under `logosd` |
| `tests/goldens`, `tests/goldens-2021`, `tests/sdk-path`, `tests/sdk-reexport` | the renderer's output for every packaged description, compiled in both editions and under `--sdk-path` |
| `tools/sdk-checks` | the checks that need inputs from outside the crates: the C layout probes, logos-sdk-common's oracle vectors, the decoder and validator differential runs |
| `tools/logos-module-check.py`, `tools/logos-rust-lint.py` | the checks of a built module and of an author's sources (stepSDK-plan §4.4, §3.7) |
| `tests/abi-probe`, `tests/c` | a test library with C entries over the runtime, and the C hosts that drive it and a module's exports through `logos_types.h` |
| `nix/mkLogosRustModule.nix`, `template` | the packaging helper, and a module to start from |
| `nix/mobile.nix`, `nix/build-ios-module.sh` | the helper's builds for Android (a derivation) and iOS (an app that runs Xcode) |
| `nix/cbor_verdicts.nim`, `nix/desc_tools.nim` | the Nim side of the differential runs and the contract headers, built inside logos-sdk-common's `lcn-common` derivation |

## Building and checking

Everything is built through the flake: Rust 1.100.0 and the MSRV 1.85 from rust-overlay, nixpkgs
from logos-sdk-common's input, cargo offline with the committed `Cargo.lock`.

```bash
nix flake check
```

Each check is also an attribute, for example `nix build '.#checks.x86_64-linux."test-1.85.0"'`:

| Check | What it runs |
|---|---|
| `test-*` | the workspace's build and tests |
| `fmt`, `clippy`, `rustLint` | the formatting and the lints; `logos-rust-lint` on the template |
| `goldensCurrent` | the committed rendered files against a fresh rendering |
| `layout-*`, `golden-layout-*`, `abi-host-*`, `exports-*` | layouts and exports against the C compiler and the C hosts |
| `oracle`, `differential`, `validators` | the codec and the validators against logos-sdk-common's vectors and code |
| `conform-*`, `module-check-*` | `lcn-conform` and `logos-module-check` on the test modules |
| `hosted` | the test modules under `logosd` |
| `meter-module-android-x86_64`, `meter-module-android-arm64` | `meter_module` built for Android by `mkLogosRustModule`, and its audit (x86_64 Linux only) |
| `meter-module-android-x86_64-planted` | the same with a `#[no_mangle]` function planted in the SDK crate, which it must not export |
| `meter-module-host-planted` | `meter_module` built for this host by `mkLogosRustModule` with that planted function, and `logos-module-check`'s exact exports (Linux and macOS) |

Those with a `*` run on Rust 1.100.0 and on 1.85.0. The inputs are `logos-sdk-common`,
`logos-sdk-nim` (the Nim modules of the hosted run) and `logosd-nim` (the daemon), from GitHub's
`logos-co`, at the revisions in `flake.lock`.

On a Mac with Xcode, the same module for iOS devices and the simulator, each library audited:

```bash
nix run .#build-ios-meter-module -- build/ios
```

To render a description:

```bash
nix run .#logos-sdk-gen -- render --out src/generated path/to/module.lcnbd
```
