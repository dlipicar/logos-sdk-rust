//! Every packaged description's rendered output (stepSDK-plan §6.4, §7.1 R2): the goldens
//! `logos-sdk-gen` writes for the descriptions core commits at the pinned revision, compiled in
//! edition 2024. The checks re-render each one and compare bytes, run its layout probe against
//! the C compiler's, and run its validators against the Nim kit's.
//!
//! `goldens-2021` compiles the same files in edition 2021 (G603). The crate is also built as a
//! `cdylib` and a `staticlib`: the export check reads each binding's symbols from them.

use logos_sdk::cbor::Value;
use logos_sdk::schema::Node;

/// A declaration of a golden: its name, its schema node and its round trip.
pub type Declaration = (&'static str, &'static Node, fn(&Value) -> Option<Vec<u8>>);

/// The bindings among them: the goldens with a module file and export lists.
pub const BINDINGS: &[&str] = &[
    "beacon_module",
    "conform_probe_module",
    "coverage_module",
    "fetch_fake_module",
    "gauge_module",
    "idle_module",
    "ledger_module",
    "logos_runtime_control",
    "meter_module",
    "metrics_only_module",
    "quiet_module",
    "sensor_module",
    "shapes_module",
    "tally_module",
    "tuner_module",
];

/// Each golden's header stem and the core path of the description it is rendered from.
pub const DESCRIPTIONS: &[(&str, &str)] = &[
    ("beacon_module", "logos_sdk_common/testing/generated/beacon_module.lcnbd"),
    ("conform_probe", "logos_sdk_common/testing/generated/conform_probe.lcnbd"),
    ("conform_probe_module", "logos_sdk_common/testing/generated/conform_probe_module.lcnbd"),
    ("coverage_module", "logos_sdk_common/testing/generated/coverage_module.lcnbd"),
    ("demo", "sdk/tests/generated/demo.lcnbd"),
    ("fetch_fake_module", "sdk/src/logos_sdk/testing/generated/fetch_fake_module.lcnbd"),
    ("gauge_module", "sdk/tests/generated/gauge_module.lcnbd"),
    ("idle_module", "sdk/tests/generated/idle_module.lcnbd"),
    ("lcn_NS_description", "sdk/src/logos_sdk/codegen/lcn_NS_description.lcnbd"),
    ("lcn_NS_storage_fetch", "sdk/src/logos_sdk/contracts/generated/lcn_NS_storage_fetch.lcnbd"),
    ("ledger_module", "sdk/src/logos_sdk/testing/generated/ledger_module.lcnbd"),
    ("logos", "sdk/src/logos_sdk/codegen/logos_common.lcnbd"),
    ("logos_runtime_control", "sdk/src/logos_sdk/kit/logos_runtime_control.lcnbd"),
    ("meter_module", "sdk/src/logos_sdk/testing/generated/meter_module.lcnbd"),
    ("metrics_only_module", "sdk/tests/generated/metrics_only_module.lcnbd"),
    ("metrics_provider", "sdk/tests/generated/metrics_provider.lcnbd"),
    ("quiet_module", "sdk/tests/generated/quiet_module.lcnbd"),
    ("recursive", "sdk/tests/generated/recursive.lcnbd"),
    ("sensor_module", "sdk/src/logos_sdk/testing/generated/sensor_module.lcnbd"),
    ("shapes_module", "sdk/src/logos_sdk/testing/generated/shapes_module.lcnbd"),
    ("tally_module", "sdk/tests/generated/tally_module.lcnbd"),
    ("tuner_module", "sdk/src/logos_sdk/testing/generated/tuner_module.lcnbd"),
];

/// A golden's layout probe and its declarations.
pub type Golden = (fn() -> String, &'static [Declaration]);

/// A golden's layout probe and its declarations, by stem.
pub fn golden(stem: &str) -> Option<Golden> {
    let g: Golden = match stem {
        "beacon_module" => (beacon_module_probe::layout, beacon_module_probe::DECLARATIONS),
        "conform_probe" => (conform_probe_probe::layout, conform_probe_probe::DECLARATIONS),
        "conform_probe_module" => {
            (conform_probe_module_probe::layout, conform_probe_module_probe::DECLARATIONS)
        }
        "coverage_module" => (coverage_module_probe::layout, coverage_module_probe::DECLARATIONS),
        "demo" => (demo_probe::layout, demo_probe::DECLARATIONS),
        "fetch_fake_module" => {
            (fetch_fake_module_probe::layout, fetch_fake_module_probe::DECLARATIONS)
        }
        "gauge_module" => (gauge_module_probe::layout, gauge_module_probe::DECLARATIONS),
        "idle_module" => (idle_module_probe::layout, idle_module_probe::DECLARATIONS),
        "lcn_NS_description" => {
            (lcn_NS_description_probe::layout, lcn_NS_description_probe::DECLARATIONS)
        }
        "lcn_NS_storage_fetch" => {
            (lcn_NS_storage_fetch_probe::layout, lcn_NS_storage_fetch_probe::DECLARATIONS)
        }
        "ledger_module" => (ledger_module_probe::layout, ledger_module_probe::DECLARATIONS),
        "logos" => (logos_probe::layout, logos_probe::DECLARATIONS),
        "logos_runtime_control" => {
            (logos_runtime_control_probe::layout, logos_runtime_control_probe::DECLARATIONS)
        }
        "meter_module" => (meter_module_probe::layout, meter_module_probe::DECLARATIONS),
        "metrics_only_module" => {
            (metrics_only_module_probe::layout, metrics_only_module_probe::DECLARATIONS)
        }
        "metrics_provider" => {
            (metrics_provider_probe::layout, metrics_provider_probe::DECLARATIONS)
        }
        "quiet_module" => (quiet_module_probe::layout, quiet_module_probe::DECLARATIONS),
        "recursive" => (recursive_probe::layout, recursive_probe::DECLARATIONS),
        "sensor_module" => (sensor_module_probe::layout, sensor_module_probe::DECLARATIONS),
        "shapes_module" => (shapes_module_probe::layout, shapes_module_probe::DECLARATIONS),
        "tally_module" => (tally_module_probe::layout, tally_module_probe::DECLARATIONS),
        "tuner_module" => (tuner_module_probe::layout, tuner_module_probe::DECLARATIONS),
        _ => return None,
    };
    Some(g)
}

/// The hooks every golden module file forwards to: none, so each symbol exists to be exported
/// and checked.
pub type Hooks = logos_sdk::module::Unimplemented;

#[rustfmt::skip]
#[path = "../rendered/beacon_module/beacon_module_types.rs"]
pub mod beacon_module_types;
#[rustfmt::skip]
#[path = "../rendered/beacon_module/beacon_module_probe.rs"]
pub mod beacon_module_probe;

#[rustfmt::skip]
#[path = "../rendered/conform_probe/conform_probe_types.rs"]
pub mod conform_probe_types;
#[rustfmt::skip]
#[path = "../rendered/conform_probe/conform_probe_probe.rs"]
pub mod conform_probe_probe;

#[rustfmt::skip]
#[path = "../rendered/conform_probe_module/conform_probe_module_types.rs"]
pub mod conform_probe_module_types;
#[rustfmt::skip]
#[path = "../rendered/conform_probe_module/conform_probe_module_probe.rs"]
pub mod conform_probe_module_probe;

#[rustfmt::skip]
#[path = "../rendered/coverage_module/coverage_module_types.rs"]
pub mod coverage_module_types;
#[rustfmt::skip]
#[path = "../rendered/coverage_module/coverage_module_probe.rs"]
pub mod coverage_module_probe;

#[rustfmt::skip]
#[path = "../rendered/demo/demo_types.rs"]
pub mod demo_types;
#[rustfmt::skip]
#[path = "../rendered/demo/demo_probe.rs"]
pub mod demo_probe;

#[rustfmt::skip]
#[path = "../rendered/fetch_fake_module/fetch_fake_module_types.rs"]
pub mod fetch_fake_module_types;
#[rustfmt::skip]
#[path = "../rendered/fetch_fake_module/fetch_fake_module_probe.rs"]
pub mod fetch_fake_module_probe;

#[rustfmt::skip]
#[path = "../rendered/gauge_module/gauge_module_types.rs"]
pub mod gauge_module_types;
#[rustfmt::skip]
#[path = "../rendered/gauge_module/gauge_module_probe.rs"]
pub mod gauge_module_probe;

#[rustfmt::skip]
#[path = "../rendered/idle_module/idle_module_types.rs"]
pub mod idle_module_types;
#[rustfmt::skip]
#[path = "../rendered/idle_module/idle_module_probe.rs"]
pub mod idle_module_probe;

#[allow(non_snake_case)]
#[rustfmt::skip]
#[path = "../rendered/lcn_NS_description/lcn_NS_description_types.rs"]
pub mod lcn_NS_description_types;
#[allow(non_snake_case)]
#[rustfmt::skip]
#[path = "../rendered/lcn_NS_description/lcn_NS_description_probe.rs"]
pub mod lcn_NS_description_probe;

#[allow(non_snake_case)]
#[rustfmt::skip]
#[path = "../rendered/lcn_NS_storage_fetch/lcn_NS_storage_fetch_types.rs"]
pub mod lcn_NS_storage_fetch_types;
#[allow(non_snake_case)]
#[rustfmt::skip]
#[path = "../rendered/lcn_NS_storage_fetch/lcn_NS_storage_fetch_probe.rs"]
pub mod lcn_NS_storage_fetch_probe;

#[rustfmt::skip]
#[path = "../rendered/ledger_module/ledger_module_types.rs"]
pub mod ledger_module_types;
#[rustfmt::skip]
#[path = "../rendered/ledger_module/ledger_module_probe.rs"]
pub mod ledger_module_probe;

#[rustfmt::skip]
#[path = "../rendered/logos/logos_types.rs"]
pub mod logos_types;
#[rustfmt::skip]
#[path = "../rendered/logos/logos_probe.rs"]
pub mod logos_probe;

#[rustfmt::skip]
#[path = "../rendered/logos_runtime_control/logos_runtime_control_types.rs"]
pub mod logos_runtime_control_types;
#[rustfmt::skip]
#[path = "../rendered/logos_runtime_control/logos_runtime_control_probe.rs"]
pub mod logos_runtime_control_probe;

#[rustfmt::skip]
#[path = "../rendered/meter_module/meter_module_types.rs"]
pub mod meter_module_types;
#[rustfmt::skip]
#[path = "../rendered/meter_module/meter_module_probe.rs"]
pub mod meter_module_probe;

#[rustfmt::skip]
#[path = "../rendered/metrics_only_module/metrics_only_module_types.rs"]
pub mod metrics_only_module_types;
#[rustfmt::skip]
#[path = "../rendered/metrics_only_module/metrics_only_module_probe.rs"]
pub mod metrics_only_module_probe;

#[rustfmt::skip]
#[path = "../rendered/metrics_provider/metrics_provider_types.rs"]
pub mod metrics_provider_types;
#[rustfmt::skip]
#[path = "../rendered/metrics_provider/metrics_provider_probe.rs"]
pub mod metrics_provider_probe;

#[rustfmt::skip]
#[path = "../rendered/quiet_module/quiet_module_types.rs"]
pub mod quiet_module_types;
#[rustfmt::skip]
#[path = "../rendered/quiet_module/quiet_module_probe.rs"]
pub mod quiet_module_probe;

#[rustfmt::skip]
#[path = "../rendered/recursive/recursive_types.rs"]
pub mod recursive_types;
#[rustfmt::skip]
#[path = "../rendered/recursive/recursive_probe.rs"]
pub mod recursive_probe;

#[rustfmt::skip]
#[path = "../rendered/sensor_module/sensor_module_types.rs"]
pub mod sensor_module_types;
#[rustfmt::skip]
#[path = "../rendered/sensor_module/sensor_module_probe.rs"]
pub mod sensor_module_probe;

#[rustfmt::skip]
#[path = "../rendered/shapes_module/shapes_module_types.rs"]
pub mod shapes_module_types;
#[rustfmt::skip]
#[path = "../rendered/shapes_module/shapes_module_probe.rs"]
pub mod shapes_module_probe;

#[rustfmt::skip]
#[path = "../rendered/tally_module/tally_module_types.rs"]
pub mod tally_module_types;
#[rustfmt::skip]
#[path = "../rendered/tally_module/tally_module_probe.rs"]
pub mod tally_module_probe;

#[rustfmt::skip]
#[path = "../rendered/tuner_module/tuner_module_types.rs"]
pub mod tuner_module_types;
#[rustfmt::skip]
#[path = "../rendered/tuner_module/tuner_module_probe.rs"]
pub mod tuner_module_probe;

#[rustfmt::skip]
#[path = "../rendered/beacon_module/beacon_module_module.rs"]
pub mod beacon_module_module;
#[rustfmt::skip]
#[path = "../rendered/beacon_module/beacon_module_provider.rs"]
pub mod beacon_module_provider;

#[rustfmt::skip]
#[path = "../rendered/conform_probe_module/conform_probe_module_module.rs"]
pub mod conform_probe_module_module;
#[rustfmt::skip]
#[path = "../rendered/conform_probe_module/conform_probe_module_provider.rs"]
pub mod conform_probe_module_provider;

#[rustfmt::skip]
#[path = "../rendered/coverage_module/coverage_module_module.rs"]
pub mod coverage_module_module;
#[rustfmt::skip]
#[path = "../rendered/coverage_module/coverage_module_provider.rs"]
pub mod coverage_module_provider;

#[rustfmt::skip]
#[path = "../rendered/fetch_fake_module/fetch_fake_module_module.rs"]
pub mod fetch_fake_module_module;
#[rustfmt::skip]
#[path = "../rendered/fetch_fake_module/fetch_fake_module_provider.rs"]
pub mod fetch_fake_module_provider;

#[rustfmt::skip]
#[path = "../rendered/gauge_module/gauge_module_module.rs"]
pub mod gauge_module_module;
#[rustfmt::skip]
#[path = "../rendered/gauge_module/gauge_module_provider.rs"]
pub mod gauge_module_provider;

#[rustfmt::skip]
#[path = "../rendered/idle_module/idle_module_module.rs"]
pub mod idle_module_module;
#[rustfmt::skip]
#[path = "../rendered/idle_module/idle_module_provider.rs"]
pub mod idle_module_provider;

#[rustfmt::skip]
#[path = "../rendered/ledger_module/ledger_module_module.rs"]
pub mod ledger_module_module;
#[rustfmt::skip]
#[path = "../rendered/ledger_module/ledger_module_provider.rs"]
pub mod ledger_module_provider;

#[rustfmt::skip]
#[path = "../rendered/logos_runtime_control/logos_runtime_control_module.rs"]
pub mod logos_runtime_control_module;
#[rustfmt::skip]
#[path = "../rendered/logos_runtime_control/logos_runtime_control_provider.rs"]
pub mod logos_runtime_control_provider;

#[rustfmt::skip]
#[path = "../rendered/meter_module/meter_module_module.rs"]
pub mod meter_module_module;
#[rustfmt::skip]
#[path = "../rendered/meter_module/meter_module_provider.rs"]
pub mod meter_module_provider;

#[rustfmt::skip]
#[path = "../rendered/metrics_only_module/metrics_only_module_module.rs"]
pub mod metrics_only_module_module;
#[rustfmt::skip]
#[path = "../rendered/metrics_only_module/metrics_only_module_provider.rs"]
pub mod metrics_only_module_provider;

#[rustfmt::skip]
#[path = "../rendered/quiet_module/quiet_module_module.rs"]
pub mod quiet_module_module;
#[rustfmt::skip]
#[path = "../rendered/quiet_module/quiet_module_provider.rs"]
pub mod quiet_module_provider;

#[rustfmt::skip]
#[path = "../rendered/sensor_module/sensor_module_module.rs"]
pub mod sensor_module_module;
#[rustfmt::skip]
#[path = "../rendered/sensor_module/sensor_module_provider.rs"]
pub mod sensor_module_provider;

#[rustfmt::skip]
#[path = "../rendered/shapes_module/shapes_module_module.rs"]
pub mod shapes_module_module;
#[rustfmt::skip]
#[path = "../rendered/shapes_module/shapes_module_provider.rs"]
pub mod shapes_module_provider;

#[rustfmt::skip]
#[path = "../rendered/tally_module/tally_module_module.rs"]
pub mod tally_module_module;
#[rustfmt::skip]
#[path = "../rendered/tally_module/tally_module_provider.rs"]
pub mod tally_module_provider;

#[rustfmt::skip]
#[path = "../rendered/tuner_module/tuner_module_module.rs"]
pub mod tuner_module_module;
#[rustfmt::skip]
#[path = "../rendered/tuner_module/tuner_module_provider.rs"]
pub mod tuner_module_provider;

#[rustfmt::skip]
#[path = "../rendered/beacon_module/beacon_module_client.rs"]
pub mod beacon_module_client;

#[rustfmt::skip]
#[path = "../rendered/conform_probe_module/conform_probe_module_client.rs"]
pub mod conform_probe_module_client;

#[rustfmt::skip]
#[path = "../rendered/coverage_module/coverage_module_client.rs"]
pub mod coverage_module_client;

#[rustfmt::skip]
#[path = "../rendered/fetch_fake_module/fetch_fake_module_client.rs"]
pub mod fetch_fake_module_client;

#[rustfmt::skip]
#[path = "../rendered/gauge_module/gauge_module_client.rs"]
pub mod gauge_module_client;

#[rustfmt::skip]
#[path = "../rendered/idle_module/idle_module_client.rs"]
pub mod idle_module_client;

#[rustfmt::skip]
#[path = "../rendered/ledger_module/ledger_module_client.rs"]
pub mod ledger_module_client;

#[rustfmt::skip]
#[path = "../rendered/logos_runtime_control/logos_runtime_control_client.rs"]
pub mod logos_runtime_control_client;

#[rustfmt::skip]
#[path = "../rendered/meter_module/meter_module_client.rs"]
pub mod meter_module_client;

#[rustfmt::skip]
#[path = "../rendered/metrics_only_module/metrics_only_module_client.rs"]
pub mod metrics_only_module_client;

#[rustfmt::skip]
#[path = "../rendered/quiet_module/quiet_module_client.rs"]
pub mod quiet_module_client;

#[rustfmt::skip]
#[path = "../rendered/sensor_module/sensor_module_client.rs"]
pub mod sensor_module_client;

#[rustfmt::skip]
#[path = "../rendered/shapes_module/shapes_module_client.rs"]
pub mod shapes_module_client;

#[rustfmt::skip]
#[path = "../rendered/tally_module/tally_module_client.rs"]
pub mod tally_module_client;

#[rustfmt::skip]
#[path = "../rendered/tuner_module/tuner_module_client.rs"]
pub mod tuner_module_client;
