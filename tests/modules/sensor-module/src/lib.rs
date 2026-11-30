//! Confined-mode + async-provider Rust `sensor_module` conformance fixture
//! (stepSDK-plan §6.2, §6.4, §7.1 R4).
//!
//! Uses `!Send` `Cell<u64>` state on the confined module thread and exercises both
//! `_MODULE_async_api` and typed C `_CALL_*` functions through `ConfinedHooks`.

#[rustfmt::skip]
#[path = "../../../goldens/rendered/sensor_module/sensor_module_types.rs"]
pub mod sensor_module_types;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/sensor_module/sensor_module_provider.rs"]
pub mod sensor_module_provider;
#[rustfmt::skip]
#[path = "generated/sensor_module_module.rs"]
pub mod sensor_module_module;

/// Bridges exported C symbols (including `_MODULE_async_api`) to the confined Rust runtime.
pub type Hooks =
    logos_sdk::async_provider::ConfinedHooks<sensor_module_provider::ConfinedRuntime<imp::Sensor>>;

#[forbid(unsafe_code)]
mod imp {
    use super::sensor_module_provider::ConfinedProvider;
    use super::sensor_module_types::metrics_provider::{SnapshotRequest, SnapshotResponse};
    use super::sensor_module_types::sensor::control::{ConfigureRequest, ConfigureResponse};
    use logos_sdk::async_provider::{ConfinedModuleInit, Invocation};
    use logos_sdk::failure::Failure;
    use std::cell::Cell;
    use std::future::Future;
    use std::pin::Pin;
    use std::rc::Rc;

    #[derive(Debug)]
    pub struct Sensor {
        limit: Cell<u64>,
        configured: Cell<u64>,
    }

    impl ConfinedProvider for Sensor {
        fn init(_init: ConfinedModuleInit) -> Result<Self, Failure> {
            Ok(Sensor { limit: Cell::new(0), configured: Cell::new(0) })
        }

        fn configure(
            self: Rc<Self>,
            _inv: Invocation,
            request: ConfigureRequest,
        ) -> Pin<Box<dyn Future<Output = Result<ConfigureResponse, Failure>> + 'static>> {
            Box::pin(async move {
                self.limit.set(request.settings.limit.0);
                self.configured.set(self.configured.get() + 1);
                Ok(ConfigureResponse {})
            })
        }

        fn snapshot(
            self: Rc<Self>,
            _inv: Invocation,
            _request: SnapshotRequest,
        ) -> Pin<Box<dyn Future<Output = Result<SnapshotResponse, Failure>> + 'static>> {
            Box::pin(async move { Ok(SnapshotResponse { count: self.configured.get() }) })
        }
    }
}
