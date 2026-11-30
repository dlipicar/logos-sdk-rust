//! Shared-mode Rust `metrics_only_module` interface-only conformance fixture (stepSDK-plan R3).

#[rustfmt::skip]
#[path = "../../../goldens/rendered/metrics_only_module/metrics_only_module_types.rs"]
pub mod metrics_only_module_types;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/metrics_only_module/metrics_only_module_provider.rs"]
pub mod metrics_only_module_provider;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/metrics_only_module/metrics_only_module_module.rs"]
pub mod metrics_only_module_module;

/// Bridges exported C symbols to the shared-mode Rust provider runtime.
pub type Hooks =
    logos_sdk::provider::SharedHooks<metrics_only_module_provider::Runtime<imp::MetricsOnly>>;

#[forbid(unsafe_code)]
mod imp {
    use super::metrics_only_module_provider::Provider;
    use super::metrics_only_module_types::metrics_provider::{SnapshotRequest, SnapshotResponse};
    use logos_sdk::failure::Failure;
    use logos_sdk::provider::ModuleInit;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[derive(Debug)]
    pub struct MetricsOnly {
        calls: AtomicU64,
    }

    impl Provider for MetricsOnly {
        fn init(_init: ModuleInit) -> Result<Self, Failure> {
            Ok(MetricsOnly { calls: AtomicU64::new(0) })
        }

        fn snapshot(&self, _request: SnapshotRequest) -> Result<SnapshotResponse, Failure> {
            let n = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
            Ok(SnapshotResponse { count: n })
        }
    }
}
