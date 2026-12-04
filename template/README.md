# Logos Rust Module Template

See [`../docs/MODULE-KIT.md`](../docs/MODULE-KIT.md) for the complete authoring, testing, and
packaging guide.

Quick start:
1. Place your CDDL contract under `contracts/<name>.cddl`.
2. Run `lcn-common describe --out:generated --module:<name> contracts/<name>.cddl`.
3. Run `logos-sdk-gen render [--async-api] --out src/generated generated/<name>.lcnbd`.
4. Implement `Provider` (shared) or `ConfinedProvider` (confined) in `src/lib.rs` under
   `#![deny(unsafe_code)]`.
5. Package with `logos-sdk-rust.lib.mkLogosRustModule` to run `logos-module-check`,
   `logos-rust-lint`, and `lcn-conform check`; give it a `target` to build for Android or iOS
   (MODULE-KIT §8).
