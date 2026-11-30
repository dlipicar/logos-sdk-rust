//! Shared-mode Rust `idle_module` lifecycle-only conformance fixture (stepSDK-plan R3).

#[rustfmt::skip]
#[path = "../../../goldens/rendered/idle_module/idle_module_types.rs"]
pub mod idle_module_types;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/idle_module/idle_module_provider.rs"]
pub mod idle_module_provider;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/idle_module/idle_module_module.rs"]
pub mod idle_module_module;

/// Bridges exported C symbols to the shared-mode Rust provider runtime.
pub type Hooks = logos_sdk::provider::SharedHooks<idle_module_provider::Runtime<imp::Idle>>;

#[forbid(unsafe_code)]
mod imp {
    use super::idle_module_provider::Provider;
    use logos_sdk::failure::Failure;
    use logos_sdk::provider::ModuleInit;

    #[derive(Debug)]
    pub struct Idle;

    impl Provider for Idle {
        fn init(_init: ModuleInit) -> Result<Self, Failure> {
            Ok(Idle)
        }
    }
}
