//! `logos-sdk`: the runtime of the Rust SDK for Logos modules (stepSDK-plan §3; I183).
//!
//! A module written with this SDK is a `cdylib` that exports the INTERFACE §2.6 symbols itself,
//! with no Nim runtime inside it. Step R1 builds the foundation every later step stands on:
//!
//! - [`abi`]: the fixed ABI types of `logos_types.h`, layout-checked against the C compiler;
//! - [`cbor`]: our own Logos deterministic-CBOR codec [G619];
//! - [`failure`] and [`diag`]: invocation failures, their normalization and the per-thread
//!   diagnostics a `logos_result_t` points to;
//! - [`alloc`] and [`arena`]: response buffers, the call arena and response owners;
//! - [`wipe`]: erasure of marked payloads and [`Sensitive`](wipe::Sensitive);
//! - [`panic`]: the panic policy's catch and the failed state it keeps [G611].
//!
//! The renderer (R2), the provider (R3, R4) and the consumer (R5) come later.
//!
//! The SDK depends on nothing but `std` [IMPL]. Its own code needs `unsafe` at the ABI; a
//! module's code does not (G621).

pub mod abi;
pub mod alloc;
pub mod arena;
pub mod cbor;
pub mod diag;
pub mod failure;
pub mod panic;
pub mod wipe;
