//! Shared-mode instances entered through their ABI hooks: the panics that answer no call [G611],
//! and the order of destroy.

mod runtime;

use logos_sdk::consumer::{PreparedCall, RouteSet};
use logos_sdk::failure::{ErrorCode, Failure};
use logos_sdk::module::Binding;
use logos_sdk::panic::FAILED_MESSAGE;
use logos_sdk::provider::{ConfigurationRoots, ModuleInit, Services, SharedHooks, SharedRuntime};
use logos_sdk::service::RcEndCallbackGuard;
use runtime::{
    Instance, Runtime, destroy_ends_a_wait_for_an_outcome, destroy_waits_for_the_gate, within,
};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, mpsc};

/// What a thread of the module's may hold of its instance.
type Lent = (Services, Arc<RouteSet>);

struct Probe {
    services: Services,
    calls: Mutex<Vec<(PreparedCall, RouteSet)>>,
}

fn lend(services: &Services) -> Result<(), Failure> {
    let lent: Lent = (services.clone(), Arc::new(RouteSet::new(services.clone())?));
    // SAFETY: the binding is the test's, whose state is its leaked `Runtime`.
    let runtime = unsafe { &*(*services.runtime_control()).state.cast::<Runtime>() };
    *runtime.lent.lock().unwrap() = Some(Box::new(lent));
    Ok(())
}

impl SharedRuntime for Probe {
    const DECLARES_EVENTS: bool = false;
    const CONFIG_ROOTS: Option<ConfigurationRoots> = None;
    type Instance = Probe;

    fn create(init: ModuleInit) -> Result<Probe, Failure> {
        if init.state_dir.is_some() {
            lend(&init.services)?;
            return Err(Failure::bare(ErrorCode::NotReady));
        }
        Ok(Probe { services: init.services, calls: Mutex::default() })
    }

    fn destroy(probe: Probe) {
        // SAFETY: the binding is the test's, whose state is its leaked `Runtime`.
        let runtime = unsafe { &*(*probe.services.runtime_control()).state.cast::<Runtime>() };
        runtime.log.lock().unwrap().push("author's destroy");
    }

    fn dispatch(probe: &Probe, bare: &str, _: &[u8]) -> Result<Vec<u8>, Failure> {
        match bare {
            "echo" => {}
            "panic" => panic!("a probe's panic"),
            // A consumer's call, whose completion handler panics.
            "completion_panic" => {
                let set = RouteSet::new(probe.services.clone())?;
                let call =
                    set.prepare_rc_raw("probe", &[0xA0], None, |_| panic!("a probe's panic"))?;
                call.submit();
                probe.calls.lock().unwrap().push((call, set));
            }
            "lend" => {
                lend(&probe.services)?;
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

/// [G609] The author's `destroy` comes before the release of the calls that are still prepared, as
/// in confined mode.
#[test]
fn destroy_releases_after_the_author() {
    let inst = ProbeInstance::new(&BINDING);
    let runtime = inst.runtime;
    runtime.hold_calls.store(true, Ordering::SeqCst);
    inst.dispatch("lend");
    // A clone of the services that outlives the instance.
    let lent: Lent = runtime.lent();
    assert_eq!(inst.dispatch("panic").0, ErrorCode::Module);
    drop(inst);
    let log = runtime.log.lock().unwrap().clone();
    assert_eq!(log, ["author's destroy", "release"]);
    drop(lent);
}

/// (Fable S10) The report of a failure inside a Runtime Control end callback is left for the service thread.
/// Destroy waits for it.
#[test]
fn destroy_waits_for_a_deferred_report() {
    let inst = ProbeInstance::new(&BINDING);
    let runtime = inst.runtime;
    *runtime.holds.lock().unwrap() = Some("prepare");
    {
        let _in_callback = RcEndCallbackGuard::enter();
        assert_eq!(inst.dispatch("panic").0, ErrorCode::Module);
    }
    runtime.wait_for_waiting(1);
    destroy_waits_for_the_gate(inst, || true);
    assert_eq!(runtime.reports.load(Ordering::SeqCst), 1);
    assert_eq!(runtime.late_uses.load(Ordering::SeqCst), 0);
}

type Use = fn(&Lent) -> Result<(), Failure>;

/// [SPEC INTERFACE l.1956-1961] Destroy waits for the use of the Runtime that a thread it does not join is
/// in, a detached lane's for one, and no other begins.
#[test]
fn destroy_waits_for_a_detached_threads_use() {
    let uses: [(&str, Use); 6] = [
        ("publish", |(services, _)| services.publish_encoded(c"probe.tick_event", &[0xA0])),
        ("current", |(services, _)| services.caller().map(drop)),
        ("context", |(services, _)| services.caller().map(drop)),
        ("context", |(services, _)| services.publish_scoped_encoded(c"probe.tick_event", &[0xA0])),
        ("context", |(services, _)| match services.is_cancelled() {
            true => Ok(()),
            false => Err(Failure::bare(ErrorCode::NotReady)),
        }),
        ("call", |(_, set)| set.call_rc_raw("probe", &[0xA0]).map(drop)),
    ];
    for (operation, use_) in uses {
        let inst = ProbeInstance::new(&BINDING);
        let runtime = inst.runtime;
        inst.dispatch("lend");
        let lent: Lent = runtime.lent();
        let state = Arc::new(());
        let held = Arc::clone(&state);
        let call = lent.1.prepare_rc_raw("probe", &[0xA0], None, move |_| drop(held)).unwrap();
        *runtime.holds.lock().unwrap() = Some(operation);
        let (l, (tx, job)) = (lent.clone(), mpsc::channel());
        std::thread::spawn(move || {
            drop(use_(&l));
            drop(l);
            tx.send(()).unwrap();
        });
        runtime.wait_for_waiting(1);
        destroy_waits_for_the_gate(inst, || lent.0.runtime_control().is_null());
        within(&job, operation);
        let log = runtime.log.lock().unwrap().clone();
        assert_eq!(log, ["author's destroy", "release"], "{operation}");
        assert_eq!(Arc::strong_count(&state), 1, "the unsubmitted call's handler is still there");
        assert_eq!(use_(&lent).unwrap_err().code(), ErrorCode::NotReady, "{operation}");
        drop((call, lent));
        assert_eq!(runtime.late_uses.load(Ordering::SeqCst), 0, "{operation}");
    }
}

/// A call on the Runtime Control binding may re-enter the module. The first close there does it all: it releases
/// nothing that the call uses.
#[test]
fn a_close_inside_a_runtime_control_call_goes_on() {
    for operation in ["call", "release_response"] {
        let inst = ProbeInstance::new(&BINDING);
        let runtime = inst.runtime;
        inst.dispatch("lend");
        let (_services, set): Lent = runtime.lent();
        let route = set.materialize("r", [0; 32], &[0xA0], None).unwrap();
        let s = Arc::clone(&set);
        *runtime.during.lock().unwrap() = Some((operation, Box::new(move || s.close())));
        let (s, (tx, called)) = (Arc::clone(&set), mpsc::channel());
        std::thread::spawn(move || tx.send(s.call_rc_raw("probe", &[0xA0])).unwrap());
        assert_eq!(within(&called, "the call"), Ok(vec![0xA0]));
        assert_eq!(*runtime.log.lock().unwrap(), ["route release"]);
        let late = set.call_rc_raw("probe", &[0xA0]).unwrap_err();
        assert_eq!(late.code(), ErrorCode::InvalidParams, "the set is closed");
        drop((inst, route, set));
        assert_eq!(runtime.late_uses.load(Ordering::SeqCst), 0);
    }
}

/// A thread that outlives the instance may wait for a call's outcome. Destroy ends that wait.
#[test]
fn destroy_ends_a_detached_threads_wait_for_an_outcome() {
    for _ in 0..4 {
        let inst = ProbeInstance::new(&BINDING);
        inst.dispatch("lend");
        let (services, set): Lent = inst.runtime.lent();
        let route = set.materialize("r", [0; 32], &[0xA0], None).unwrap();
        let ended = || services.runtime_control().is_null();
        destroy_ends_a_wait_for_an_outcome(inst, &route, ended);
    }
}

/// A route set that is made while destroy ends the uses is made or refused as every use is, whichever comes
/// first.
#[test]
fn a_set_made_at_destroy_is_refused_as_a_use_is() {
    for _ in 0..if cfg!(miri) { 10 } else { 400 } {
        let inst = ProbeInstance::new(&BINDING);
        inst.dispatch("lend");
        let (services, _set): Lent = inst.runtime.lent();
        let (tx, made) = mpsc::channel();
        std::thread::spawn(move || {
            loop {
                let made = RouteSet::new(services.clone()).map(drop).map_err(|f| f.code());
                tx.send(made).unwrap();
                if made.is_err() {
                    break;
                }
            }
        });
        assert_eq!(within(&made, "the first set"), Ok(()));
        drop(inst);
        let refused = loop {
            if let Err(code) = within(&made, "the refusal") {
                break code;
            }
        };
        assert_eq!(refused, ErrorCode::NotReady);
    }
}

/// Nor does a use begin after an `init` that failed.
#[test]
fn a_failed_init_ends_the_uses() {
    let runtime = ProbeInstance::refused(&BINDING);
    let (services, set): Lent = runtime.lent();
    let late = [
        services.publish_encoded(c"probe.tick_event", &[0xA0]),
        set.call_rc_raw("probe", &[0xA0]).map(drop),
    ];
    assert_eq!(late.map(|r| r.unwrap_err().code()), [ErrorCode::NotReady; 2]);
    assert_eq!(runtime.late_uses.load(Ordering::SeqCst), 0);
}
