//! Minimal Logos Rust module template (stepSDK-plan §3.3, §7.1 R6).
//!
//! Author code stays 100% safe (`#![deny(unsafe_code)]`); only the generated C-ABI glue under
//! `mod generated` carries `#[allow(unsafe_code)]`.

#![deny(unsafe_code)]

#[allow(unsafe_code)]
#[rustfmt::skip]
mod generated {
    // Include files written by `logos-sdk-gen render --out src/generated <stem>.lcnbd`:
    //   pub mod my_module_types;
    //   pub mod my_module_provider;
    //   pub mod my_module_module;
    //
    // Shared mode:
    //   pub type Hooks = logos_sdk::provider::SharedHooks<
    //       my_module_provider::Runtime<crate::MyModule>,
    //   >;
    //
    // Confined + async mode (render with `--async-api`):
    //   pub type Hooks = logos_sdk::async_provider::ConfinedHooks<
    //       my_module_provider::ConfinedRuntime<crate::MyModule>,
    //   >;
}
