//! Shared-mode instances entered through their ABI hooks: the panics that answer no call [G611],
//! and the order of destroy.

mod runtime;

use logos_sdk::consumer::{PreparedCall, RouteSet};
use logos_sdk::failure::{ErrorCode, Failure};
use logos_sdk::module::Binding;
use logos_sdk::panic::FAILED_MESSAGE;
use logos_sdk::provider::{ConfigurationRoots, ModuleInit, Services, SharedHooks, SharedRuntime};
use runtime::Instance;
use std::sync::Mutex;

struct Probe {
    services: Services,
    calls: Mutex<Vec<(PreparedCall, RouteSet)>>,
}

impl SharedRuntime for Probe {
    const DECLARES_EVENTS: bool = false;
    const CONFIG_ROOTS: Option<ConfigurationRoots> = None;
    type Instance = Probe;

    fn create(init: ModuleInit) -> Result<Probe, Failure> {
        Ok(Probe { services: init.services, calls: Mutex::default() })
    }

    fn dispatch(probe: &Probe, bare: &str, _: &[u8]) -> Result<Vec<u8>, Failure> {
        match bare {
            "echo" => {}
            // A consumer's call, whose completion handler panics.
            "completion_panic" => {
                let set = RouteSet::new(probe.services)?;
                let call =
                    set.prepare_rc_raw("probe", &[0xA0], None, |_| panic!("a probe's panic"))?;
                call.submit();
                probe.calls.lock().unwrap().push((call, set));
            }
            other => return Err(Failure::module(format!("no probe named {other}"))),
        }
        Ok(vec![0xA0])
    }
}

static BINDING: Binding =
    Binding { module: c"probe_module", exports: &[], call_surface: None, methods: &[] };

type ProbeInstance = Instance<SharedHooks<Probe>>;

/// [G611, G612] A panic in a callback that answers no call fails the instance too.
#[test]
fn a_callback_panic_fails_the_instance() {
    let inst = ProbeInstance::new(&BINDING);
    inst.dispatch("completion_panic");
    inst.runtime.wait_for_report();
    let failed = (ErrorCode::Module, FAILED_MESSAGE.to_owned());
    assert_eq!(inst.dispatch("echo"), failed);
}
