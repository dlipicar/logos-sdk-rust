//! Shared-mode Rust `coverage_module` conformance fixture (stepSDK-plan §6.2, §7.1 R3).

#[rustfmt::skip]
#[path = "../../../goldens/rendered/coverage_module/coverage_module_types.rs"]
pub mod coverage_module_types;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/coverage_module/coverage_module_provider.rs"]
pub mod coverage_module_provider;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/coverage_module/coverage_module_module.rs"]
pub mod coverage_module_module;

/// Bridges exported C symbols to the shared-mode Rust provider runtime.
pub type Hooks = logos_sdk::provider::SharedHooks<coverage_module_provider::Runtime<imp::Coverage>>;

#[forbid(unsafe_code)]
mod imp {
    use super::coverage_module_provider::Provider;
    use super::coverage_module_types::coverage::{MarkRequest, MarkResponse};
    use logos_sdk::failure::Failure;
    use logos_sdk::provider::ModuleInit;
    use logos_sdk::wipe::Sensitive;

    #[derive(Debug)]
    pub struct Coverage;

    impl Provider for Coverage {
        fn init(_init: ModuleInit) -> Result<Self, Failure> {
            Ok(Coverage)
        }

        fn mark(&self, request: Sensitive<MarkRequest>) -> Result<MarkResponse, Failure> {
            let _ = request.expose();
            Ok(MarkResponse { accepted: true })
        }
    }
}
