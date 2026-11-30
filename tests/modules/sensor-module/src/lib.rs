//! Shared-mode Rust `sensor_module` conformance fixture (stepSDK-plan §6.2, §7.1 R3).

#[rustfmt::skip]
#[path = "../../../goldens/rendered/sensor_module/sensor_module_types.rs"]
pub mod sensor_module_types;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/sensor_module/sensor_module_provider.rs"]
pub mod sensor_module_provider;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/sensor_module/sensor_module_module.rs"]
pub mod sensor_module_module;

/// Bridges exported C symbols to the shared-mode Rust provider runtime.
pub type Hooks = logos_sdk::provider::SharedHooks<sensor_module_provider::Runtime<imp::Sensor>>;

#[forbid(unsafe_code)]
mod imp {
    use super::sensor_module_provider::Provider;
    use super::sensor_module_types::metrics_provider::{SnapshotRequest, SnapshotResponse};
    use super::sensor_module_types::sensor::control::{ConfigureRequest, ConfigureResponse};
    use logos_sdk::failure::Failure;
    use logos_sdk::provider::ModuleInit;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[derive(Debug)]
    pub struct Sensor {
        limit: AtomicU64,
        configured: AtomicU64,
    }

    impl Provider for Sensor {
        fn init(_init: ModuleInit) -> Result<Self, Failure> {
            Ok(Sensor { limit: AtomicU64::new(0), configured: AtomicU64::new(0) })
        }

        fn configure(&self, request: ConfigureRequest) -> Result<ConfigureResponse, Failure> {
            self.limit.store(request.settings.limit.0, Ordering::SeqCst);
            self.configured.fetch_add(1, Ordering::SeqCst);
            Ok(ConfigureResponse {})
        }

        fn snapshot(&self, _request: SnapshotRequest) -> Result<SnapshotResponse, Failure> {
            Ok(SnapshotResponse { count: self.configured.load(Ordering::SeqCst) })
        }
    }
}
