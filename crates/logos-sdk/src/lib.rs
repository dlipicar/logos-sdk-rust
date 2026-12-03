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
//! Step R2 adds what the renderer's output stands on:
//!
//! - [`schema`]: the static schema graph a rendered description holds, and its validator;
//! - [`typed`]: the traits rendered types implement, and the constrained strings;
//! - [`common`]: the common schema's types, rendered from `logos_common.lcnbd`;
//! - [`module`]: what a rendered module file's exported symbols forward to.
//!
//! The later steps add the module's two sides (`docs/MODULE-KIT.md`):
//!
//! - [`provider`]: shared mode's provider, and what both modes check of the ABI;
//! - [`async_provider`], [`executor`] and [`lanes`]: confined mode's;
//! - [`service`] and [`report`]: handed-off releases, and the report of a failure;
//! - [`consumer`] and [`runtime_control`]: routes, prepared calls and subscriptions.
//!
//! The SDK depends on nothing but `std` [IMPL]. Its own code needs `unsafe` at the ABI; a
//! module's code does not (G621).

pub mod abi;
pub mod alloc;
pub mod arena;
pub mod async_provider;
mod bindings;
pub mod cbor;
pub mod consumer;
pub mod convert;
pub mod diag;
pub mod executor;
pub mod failure;
pub mod lanes;
pub mod module;
pub mod panic;
pub mod provider;
pub mod report;
pub mod schema;
pub mod service;
mod threads;
pub mod typed;
pub mod wipe;

/// [SPEC COMMITMENT §9] The common schema's types, rendered from [`COMMON_DESCRIPTION`] by
/// `logos-sdk-gen render --sdk-path crate`; the checks re-render it and compare bytes.
#[rustfmt::skip]
#[path = "generated/logos_types.rs"]
pub mod common;

/// [SPEC RUNTIME §9.3] Runtime Control contract types, rendered from `logos_runtime_control.lcnbd`
/// by `logos-sdk-gen render --sdk-path crate` (stepSDK-plan §3.4 S4, §3.5).
#[rustfmt::skip]
#[path = "generated/logos_runtime_control_types.rs"]
pub mod runtime_control;

/// The common schema's description, `logos_common.lcnbd`, as `lcn-gen describe --common` writes
/// it at the core revision the SDK pins; a check compares it with core's. Its context is the
/// SDK's pins: the renderer reads a description only under them.
pub static COMMON_DESCRIPTION: &[u8] = include_bytes!("generated/logos_common.lcnbd");

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::AtomicPtr;

    /// What a test leaks on purpose stays reachable from here, so that Miri's leaks are the SDK's.
    pub(crate) fn leak<T>(value: T) -> &'static T {
        static LEAKED: Mutex<Vec<AtomicPtr<()>>> = Mutex::new(Vec::new());
        let value: &'static T = Box::leak(Box::new(value));
        LEAKED.lock().unwrap().push(AtomicPtr::new((&raw const *value).cast_mut().cast()));
        value
    }
}
