//! `shapes_module` rendered with `--sdk-path ::sdk_reexport::sdk` (G603), compiled in a crate
//! whose only dependency is the re-export: the output names the SDK by that path alone.

/// The hooks the module file forwards to, named through the re-export as well.
pub type Hooks = sdk_reexport::sdk::module::Unimplemented;

#[rustfmt::skip]
#[path = "../rendered/shapes_module_types.rs"]
pub mod shapes_module_types;
#[rustfmt::skip]
#[path = "../rendered/shapes_module_probe.rs"]
pub mod shapes_module_probe;
#[rustfmt::skip]
#[path = "../rendered/shapes_module_module.rs"]
pub mod shapes_module_module;
#[rustfmt::skip]
#[path = "../rendered/shapes_module_provider.rs"]
pub mod shapes_module_provider;
#[rustfmt::skip]
#[path = "../rendered/shapes_module_client.rs"]
pub mod shapes_module_client;

#[cfg(test)]
mod tests {
    use super::shapes_module_probe::{layout, DECLARATIONS};

    #[test]
    fn compiles_and_describes() {
        assert!(!DECLARATIONS.is_empty());
        assert!(!layout().is_empty());
    }
}
