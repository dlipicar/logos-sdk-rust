//! Confined instances entered through their ABI hooks: what every waiter gets when the instance
//! fails [G611, G612], and how the instance uses what the Runtime lends it.

mod runtime;

use logos_sdk::abi::{LogosResponseOwner, LogosResult};
use logos_sdk::async_provider::{
    CallTypedFuture, ConfinedHooks, ConfinedModuleInit, ConfinedRuntime, ConfinedServices,
    DispatchFuture, Invocation,
};
use logos_sdk::consumer::{PreparedCall, Route, RouteSet};
use logos_sdk::failure::{ErrorCode, Failure};
use logos_sdk::lanes::{DestroyPolicy, FullQueuePolicy, LaneConfig, LanePool};
use logos_sdk::module::Binding;
use logos_sdk::panic::FAILED_MESSAGE;
use logos_sdk::provider::ConfigurationRoots;
use runtime::{
    Instance, Runtime, call_on, destroy_ends_a_wait_for_an_outcome, destroy_waits_for_the_gate,
    dispatch_on, within,
};
use std::ffi::c_void;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

// The module ------------------------------------------------------------------------------------

type Answer = Result<Vec<u8>, Failure>;

/// A value another thread sends to a task on the module thread.
struct Oneshot(Mutex<(Option<Answer>, Option<Waker>)>);

impl Oneshot {
    fn new() -> Arc<Self> {
        Arc::new(Oneshot(Mutex::new((None, None))))
    }

    fn send(&self, v: Answer) {
        let waker = {
            let mut g = self.0.lock().unwrap();
            g.0.get_or_insert(v);
            g.1.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

struct Receive(Arc<Oneshot>);

impl Future for Receive {
    type Output = Answer;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut g = self.0.0.lock().unwrap();
        match g.0.take() {
            Some(v) => Poll::Ready(v),
            None => {
                g.1 = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// Waits until it is dropped.
struct Forever<'a>(&'a Runtime);

impl Future for Forever<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        self.0.waiting.fetch_add(1, Ordering::SeqCst);
        Poll::Pending
    }
}

/// An author's executor's waker.
enum ProbeWaker {
    Panics,
    Counts(&'static Runtime),
}

impl Wake for ProbeWaker {
    fn wake(self: Arc<Self>) {
        match &*self {
            ProbeWaker::Panics => panic!("a probe's panic"),
            ProbeWaker::Counts(rt) => rt.waiting.fetch_add(1, Ordering::SeqCst),
        };
    }
}

struct Probe {
    runtime: &'static Runtime,
    services: ConfinedServices,
    lane: Arc<LanePool>,
    /// A lane whose jobs outlive the instance.
    detached: Arc<LanePool>,
    slot: Arc<Oneshot>,
    calls: Mutex<Vec<(PreparedCall, RouteSet)>>,
}

/// What a detached lane's job may hold of its instance.
#[derive(Clone)]
struct Lent {
    services: ConfinedServices,
    set: Arc<RouteSet>,
    route: Route,
    lane: Arc<LanePool>,
}

fn lend(
    runtime: &Runtime,
    services: &ConfinedServices,
    lane: &Arc<LanePool>,
) -> Result<(), Failure> {
    let set = RouteSet::new_confined(services)?;
    *runtime.lent.lock().unwrap() = Some(Box::new(Lent {
        route: set.materialize("r", [0; 32], &[0xA0], None)?,
        set: Arc::new(set),
        services: services.clone(),
        lane: Arc::clone(lane),
    }));
    Ok(())
}

/// Runs `job` on the lane.
fn detach(lane: &Arc<LanePool>, job: impl FnOnce() + Send + 'static) -> mpsc::Receiver<()> {
    let (tx, rx) = mpsc::channel();
    let run = Box::new(move || {
        job();
        let _ = tx.send(());
    });
    lane.submit(lane.alloc_job_id(), "detached", &|| false, None, run, Box::new(|_| {})).unwrap();
    rx
}

impl Probe {
    fn lane_job(&self, method: &str, job: impl FnOnce() -> Answer + Send + 'static) -> Receive {
        let slot = Oneshot::new();
        let (run, abort) = (Arc::clone(&slot), Arc::clone(&slot));
        let id = self.lane.alloc_job_id();
        self.lane
            .submit(
                id,
                method,
                &|| false,
                None,
                Box::new(move || run.send(job())),
                Box::new(move |f| abort.send(Err(f))),
            )
            .unwrap();
        Receive(slot)
    }

    async fn handle(self: Rc<Self>, method: String, inv: Invocation) -> Answer {
        let rt = self.runtime;
        match method.as_str() {
            "echo" => Ok(vec![0xA0]),
            "hold" => {
                Forever(rt).await;
                unreachable!()
            }
            "panic" => panic!("a probe's panic"),
            "lane_panic" => self.lane_job("lane_panic", || panic!("a probe's panic")).await,
            "lane_hold" => {
                self.lane_job("lane_hold", move || {
                    rt.waiting.fetch_add(1, Ordering::SeqCst);
                    rt.wait_gate();
                    Ok(vec![0xA0])
                })
                .await
            }
            "cancel_panic" => {
                inv.set_cancel_hook(Box::new(|| panic!("a probe's panic")));
                Forever(rt).await;
                unreachable!()
            }
            // The hook answers the call, so it holds it.
            "cancel_hook" | "late_cancel_hook" => {
                let state = Arc::new(());
                *rt.lent.lock().unwrap() = Some(Box::new(Arc::clone(&state)));
                if method == "late_cancel_hook" {
                    inv.complete_err(Failure::bare(ErrorCode::NotReady));
                }
                let i = inv.clone();
                inv.set_cancel_hook(Box::new(move || {
                    i.complete_err(Failure::bare(ErrorCode::Cancelled));
                    drop(state);
                }));
                Ok(vec![0xA0])
            }
            "waker_panic" => {
                for waker in [ProbeWaker::Panics, ProbeWaker::Counts(rt)] {
                    let waker = Waker::from(Arc::new(waker));
                    let mut cancelled = inv.cancelled();
                    let polled = Pin::new(&mut cancelled).poll(&mut Context::from_waker(&waker));
                    assert!(polled.is_pending());
                }
                Forever(rt).await;
                unreachable!()
            }
            "lane_context" => {
                self.lane_job("lane_context", move || {
                    inv.is_cancelled();
                    let after = inv.publish_scoped_encoded(c"probe.tick_event", &[0xA0]);
                    assert_eq!(after.unwrap_err().code(), ErrorCode::NotReady);
                    rt.waiting.fetch_add(1, Ordering::SeqCst);
                    Ok(vec![0xA0])
                })
                .await
            }
            "detached_panic" => {
                let services = self.services.clone();
                self.detached
                    .submit(
                        self.detached.alloc_job_id(),
                        "detached_panic",
                        &|| false,
                        None,
                        Box::new(move || {
                            rt.waiting.fetch_add(1, Ordering::SeqCst);
                            rt.wait_gate();
                            panic!("a probe's panic")
                        }),
                        // Runs once the panic was dealt with.
                        Box::new(move |_| {
                            assert!(services.fail_state().is_failed());
                            rt.waiting.fetch_add(1, Ordering::SeqCst);
                        }),
                    )
                    .unwrap();
                Ok(vec![0xA0])
            }
            "lend" => {
                lend(rt, &self.services, &self.detached)?;
                Ok(vec![0xA0])
            }
            "detached_complete" | "detached_context" => {
                let i = inv.clone();
                detach(&self.detached, move || match method.as_str() {
                    "detached_complete" => i.complete_ok(vec![0xA0], false),
                    _ => drop(i.is_cancelled()),
                });
                inv.cancelled().await;
                Err(Failure::new(ErrorCode::Cancelled, "cancelled"))
            }
            "lane_echo" => self.lane_job("lane_echo", || Ok(vec![0xA0])).await,
            // Ends the wait of the "reentered" that entered it.
            "send" => {
                self.slot.send(Ok(vec![0xA0]));
                Ok(vec![0xA0])
            }
            // What a direct subscriber does that this handler's publication reached.
            "reentered" => {
                let ctx = rt.module.load(Ordering::SeqCst);
                type H = ConfinedHooks<Probe>;
                // SAFETY: the instance is live: this is its handler.
                let nested = unsafe {
                    [
                        dispatch_on::<H>(&BINDING, ctx, "echo", &[0xA0]),
                        dispatch_on::<H>(&BINDING, ctx, "lane_echo", &[0xA0]),
                        call_on::<H>(&BINDING, ctx, 2),
                    ]
                };
                assert_eq!(nested.map(|(code, _)| code), [ErrorCode::Ok; 3]);
                // The second of these takes the first's wake of this task, which is on the stack.
                let mut waits = Receive(Arc::clone(&self.slot));
                let mut entered = false;
                std::future::poll_fn(move |cx| {
                    let r = Pin::new(&mut waits).poll(cx);
                    if !std::mem::replace(&mut entered, true) {
                        // SAFETY: as above.
                        unsafe {
                            dispatch_on::<H>(&BINDING, ctx, "send", &[0xA0]);
                            dispatch_on::<H>(&BINDING, ctx, "echo", &[0xA0]);
                        }
                    }
                    r
                })
                .await
            }
            "post_panic" => {
                self.services.poster().post(|| panic!("a probe's panic"));
                Ok(vec![0xA0])
            }
            // A consumer's call, whose completion handler panics.
            "completion_panic" => {
                let set = RouteSet::new_confined(&self.services)?;
                let call =
                    set.prepare_rc_raw("probe", &[0xA0], None, |_| panic!("a probe's panic"))?;
                call.submit();
                self.calls.lock().unwrap().push((call, set));
                Ok(vec![0xA0])
            }
            "reentered_hold" => {
                let ctx = rt.module.load(Ordering::SeqCst);
                // SAFETY: as above.
                unsafe { dispatch_on::<ConfinedHooks<Probe>>(&BINDING, ctx, "hold", &[0xA0]) };
                Forever(rt).await;
                unreachable!()
            }
            "late_failure" => {
                self.services.record_panic("another thread's");
                Ok(vec![0xA0])
            }
            other => Err(Failure::module(format!("no probe named {other}"))),
        }
    }
}

impl ConfinedRuntime for Probe {
    const HAS_EVENTS: bool = false;
    const CONFIG_ROOTS: Option<ConfigurationRoots> = None;
    const CONFIG_LIVE: bool = false;

    fn init(init: ConfinedModuleInit) -> Result<Self, Failure> {
        // SAFETY: the binding is the test's, whose state is its leaked `Runtime`.
        let runtime = unsafe { &*(*init.services.runtime_control()).state.cast::<Runtime>() };
        let lane = init.services.add_lane(LaneConfig {
            name: "probe".into(),
            workers: 2,
            queue_bound: 8,
            on_full: FullQueuePolicy::Wait,
            on_destroy: DestroyPolicy::Join,
        })?;
        let detached = init.services.add_lane(LaneConfig {
            name: "detached".into(),
            on_destroy: DestroyPolicy::Detach,
            ..LaneConfig::default()
        })?;
        if init.state_dir.is_some() {
            lend(runtime, &init.services, &detached)?;
            return Err(Failure::bare(ErrorCode::NotReady));
        }
        Ok(Probe {
            runtime,
            services: init.services,
            lane,
            detached,
            slot: Oneshot::new(),
            calls: Mutex::default(),
        })
    }

    fn destroy(&self) {
        let _ = &self.services;
    }

    fn dispatch_async(
        self: Rc<Self>,
        method: String,
        _params: Vec<u8>,
        inv: Invocation,
    ) -> DispatchFuture {
        Box::pin(async move { Ok((self.handle(method, inv).await?, false)) })
    }

    unsafe fn call_typed(
        self: Rc<Self>,
        method: usize,
        inv: Invocation,
        _: *mut LogosResponseOwner,
        _: &[*const c_void],
    ) -> CallTypedFuture {
        Box::pin(async move {
            match self.handle(BINDING.methods[method].to_owned(), inv).await {
                Ok(_) => LogosResult::OK,
                Err(f) => logos_sdk::diag::failure_result(&f),
            }
        })
    }
}

static BINDING: Binding = Binding {
    module: c"probe_module",
    exports: &[],
    call_surface: None,
    methods: &["hold", "panic", "echo", "late_failure"],
};

type ProbeInstance = Instance<ConfinedHooks<Probe>>;

// Failure: every waiter is answered -------------------------------------------------------------

/// [G611, G612] A panic in one call answers the calls in flight MODULE_ERROR: the instance runs
/// none of its handlers again, so nothing else would.
#[test]
fn a_panic_answers_every_call_in_flight() {
    let inst = ProbeInstance::new(&BINDING);
    let dispatch = inst.spawn(|i| i.dispatch("hold"));
    let typed = inst.spawn(|i| i.call(0));
    let (deferred, _) = inst.submit(c"hold");
    inst.runtime.wait_for_waiting(3);

    let failed = inst.dispatch("panic");
    assert_eq!(failed, (ErrorCode::Module, "panic in `panic`".into()), "the panic's own call");
    let failed = (ErrorCode::Module, FAILED_MESSAGE.to_owned());
    assert_eq!(within(&dispatch, "a dispatch in flight"), failed);
    assert_eq!(within(&typed, "a typed call in flight"), failed);
    assert_eq!(within(&deferred, "a deferred invocation in flight"), failed);
    assert_eq!(inst.dispatch("echo"), failed, "a later call");
    let runtime = inst.runtime;
    drop(inst);
    assert_eq!(runtime.reports.load(Ordering::SeqCst), 1);
}

/// [SPEC INTERFACE §2.4] A typed call's future that ends with OK has written the outputs, so a failure
/// of the instance since then is later than the answer. A dispatch writes its outputs last.
#[test]
fn a_written_answer_stands() {
    let inst = ProbeInstance::new(&BINDING);
    assert_eq!(inst.call(3), (ErrorCode::Ok, String::new()));
    let failed = (ErrorCode::Module, FAILED_MESSAGE.to_owned());
    assert_eq!(inst.dispatch("echo"), failed, "a later call");
    let inst = ProbeInstance::new(&BINDING);
    assert_eq!(inst.dispatch("late_failure"), failed);
}

/// [G611] A panic in a lane job answers the job's own call, whichever entry it came through, and
/// the other calls in flight.
#[test]
fn a_lane_panic_answers_its_own_call() {
    for deferred in [false, true] {
        let inst = ProbeInstance::new(&BINDING);
        let other = inst.spawn(|i| i.dispatch("hold"));
        inst.runtime.wait_for_waiting(1);
        let own = if deferred {
            inst.submit(c"lane_panic").0
        } else {
            inst.spawn(|i| i.dispatch("lane_panic"))
        };
        assert_eq!(
            within(&own, "the lane job's own call"),
            (ErrorCode::Module, "panic in `lane_panic`".into())
        );
        assert_eq!(
            within(&other, "a call in flight"),
            (ErrorCode::Module, FAILED_MESSAGE.to_owned())
        );
        let runtime = inst.runtime;
        drop(inst);
        assert_eq!(runtime.reports.load(Ordering::SeqCst), 1);
    }
}

/// [G612] A lane job that was running when the instance failed runs to its end; its call answers
/// MODULE_ERROR.
#[test]
fn a_call_with_a_running_lane_job_is_answered() {
    let inst = ProbeInstance::new(&BINDING);
    let held = inst.spawn(|i| i.dispatch("lane_hold"));
    inst.runtime.wait_for_waiting(1);
    assert_eq!(inst.dispatch("panic").0, ErrorCode::Module);
    inst.runtime.open_gate();
    assert_eq!(
        within(&held, "a call with a running lane job"),
        (ErrorCode::Module, FAILED_MESSAGE.to_owned())
    );
}

/// [SPEC INTERFACE §2.9.2, §2.9.3] A call answered while its lane job runs: the job's use of the
/// invocation context in progress ends first, and the job begins no other.
#[test]
fn a_context_is_not_used_after_its_call() {
    let inst = ProbeInstance::new(&BINDING);
    let held = inst.spawn(|i| {
        let r = i.dispatch("lane_context");
        i.runtime.context_ended.store(true, Ordering::SeqCst);
        r
    });
    inst.runtime.wait_for_waiting(1);
    assert_eq!(inst.dispatch("panic").0, ErrorCode::Module);
    assert!(
        held.recv_timeout(Duration::from_millis(100)).is_err(),
        "the call returned while the Runtime was still in a use of its context"
    );
    inst.runtime.open_gate();
    assert_eq!(within(&held, "the call"), (ErrorCode::Module, FAILED_MESSAGE.to_owned()));
    inst.runtime.wait_for_waiting(2);
    assert_eq!(inst.runtime.late_context_uses.load(Ordering::SeqCst), 0);
}

/// A call that was answered is not cancelled any more. Its cancel hook, which may hold the invocation to answer
/// it, goes with the answer.
#[test]
fn an_answered_call_frees_its_cancel_hook() {
    for method in [c"cancel_hook", c"late_cancel_hook"] {
        for deferred in [true, false] {
            let inst = ProbeInstance::new(&BINDING);
            let runtime = inst.runtime;
            if deferred {
                within(&inst.submit(method).0, "the answer");
            } else {
                inst.dispatch(method.to_str().unwrap());
            }
            drop(inst);
            let state: Arc<()> = runtime.lent();
            assert_eq!(Arc::strong_count(&state), 1, "{method:?}, deferred: {deferred}");
        }
    }
}

/// [SPEC INTERFACE §2.9.2] A deferred invocation's ownership is released once no thread of the
/// module uses its context.
#[test]
fn a_deferred_context_is_released_after_its_last_use() {
    let inst = ProbeInstance::new(&BINDING);
    let (held, deferred) = inst.submit(c"lane_context");
    inst.runtime.wait_for_waiting(1);
    assert_eq!(inst.dispatch("panic").0, ErrorCode::Module);
    assert_eq!(within(&held, "the invocation"), (ErrorCode::Module, FAILED_MESSAGE.to_owned()));
    assert!(!deferred.released.load(Ordering::SeqCst), "released during a use of its context");
    inst.runtime.open_gate();
    inst.runtime.wait_for_waiting(2);
    assert!(deferred.released.load(Ordering::SeqCst), "never released");
}

/// [SPEC INTERFACE §2.8] A detached lane's job that panics after destroy has no binding to report
/// its failure on.
#[test]
fn a_detached_job_reports_nothing_after_destroy() {
    let inst = ProbeInstance::new(&BINDING);
    let runtime = inst.runtime;
    assert_eq!(inst.dispatch("detached_panic").0, ErrorCode::Ok);
    runtime.wait_for_waiting(1);
    drop(inst);
    runtime.open_gate();
    runtime.wait_for_waiting(2);
    assert_eq!(runtime.late_uses.load(Ordering::SeqCst), 0);
}

/// [G611, G612] A panic in a callback that answers no call fails the instance too.
#[test]
fn a_callback_panic_fails_the_instance() {
    for method in ["post_panic", "completion_panic"] {
        let inst = ProbeInstance::new(&BINDING);
        inst.dispatch(method);
        inst.runtime.wait_for_report();
        let failed = (ErrorCode::Module, FAILED_MESSAGE.to_owned());
        assert_eq!(inst.dispatch("echo"), failed, "{method}");
    }

    let inst = ProbeInstance::new(&BINDING);
    let (cancelled, d) = inst.submit(c"cancel_panic");
    inst.runtime.wait_for_waiting(1);
    inst.request_cancel(d);
    let failed = (ErrorCode::Module, FAILED_MESSAGE.to_owned());
    assert_eq!(within(&cancelled, "the cancelled call"), failed);
    inst.runtime.wait_for_report();
}

/// [G611, G612] So does one in a waker that the Runtime's cancellation, or a teardown's, wakes. The
/// invocation's other waiters are woken all the same.
#[test]
fn a_waker_panic_fails_the_instance() {
    let failed = (ErrorCode::Module, FAILED_MESSAGE.to_owned());
    let inst = ProbeInstance::new(&BINDING);
    let (cancelled, d) = inst.submit(c"waker_panic");
    inst.runtime.wait_for_waiting(1);
    inst.request_cancel(d);
    inst.runtime.wait_for_waiting(2);
    assert_eq!(within(&cancelled, "the cancelled call"), failed);
    inst.runtime.wait_for_report();

    let inst = ProbeInstance::new(&BINDING);
    let runtime = inst.runtime;
    let (cancelled, _) = inst.submit(c"waker_panic");
    runtime.wait_for_waiting(1);
    drop(inst);
    runtime.wait_for_waiting(2);
    assert_eq!(within(&cancelled, "the call of a destroyed instance"), failed);
}

/// [SPEC INTERFACE §2.8] "Direct publication is a re-entrancy boundary": an entry that comes on the
/// module thread itself runs there [G337], and a failure still answers the call it came from.
#[test]
fn an_entry_on_the_module_thread_runs_inline() {
    let inst = ProbeInstance::new(&BINDING);
    let outer = inst.spawn(|i| i.dispatch("reentered"));
    assert_eq!(within(&outer, "a re-entered handler"), (ErrorCode::Ok, String::new()));

    let outer = inst.spawn(|i| i.dispatch("reentered_hold"));
    inst.runtime.wait_for_waiting(1);
    assert_eq!(inst.dispatch("panic").0, ErrorCode::Module);
    let failed = (ErrorCode::Module, FAILED_MESSAGE.to_owned());
    assert_eq!(within(&outer, "a re-entered handler of a failed instance"), failed);
}

/// [G337, G338] Destroy stops a module thread that a handler entered again.
#[test]
fn destroy_ends_an_entry_on_the_module_thread() {
    let inst = ProbeInstance::new(&BINDING);
    let (deferred, _) = inst.submit(c"reentered_hold");
    inst.runtime.wait_for_waiting(1);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        drop(inst);
        tx.send(()).unwrap();
    });
    within(&rx, "destroy");
    assert_eq!(within(&deferred, "a deferred invocation").0, ErrorCode::NotReady);
}

// Destroy and what outlives it -------------------------------------------------------------------

/// An instance, its Runtime, and what it lent.
fn lending() -> (Arc<ProbeInstance>, &'static Runtime, Lent) {
    let inst = ProbeInstance::new(&BINDING);
    let runtime = inst.runtime;
    inst.dispatch("lend");
    (inst, runtime, runtime.lent())
}

fn log(runtime: &Runtime) -> Vec<&'static str> {
    runtime.log.lock().unwrap().clone()
}

/// [SPEC INTERFACE l.1956-1961] Destroy waits for the operation on a binding or a route that a detached
/// lane's job is in, and no other begins.
#[test]
fn destroy_waits_for_a_detached_jobs_operation() {
    type Use = fn(&Lent) -> Result<(), Failure>;
    // Each with the Runtime's operation that holds it.
    let uses: [(&str, Use); 9] = [
        ("call", |l| l.set.call_rc_raw("probe", &[0xA0]).map(drop)),
        ("release_response", |l| l.set.call_rc_raw("probe", &[0xA0]).map(drop)),
        ("prepare", |l| l.set.prepare_rc_raw("probe", &[0xA0], None, |_| {}).map(drop)),
        ("materialize", |l| l.set.materialize("r", [0; 32], &[0xA0], None).map(drop)),
        ("route call", |l| l.route.call_raw("probe", &[0xA0]).map(drop)),
        ("release_response", |l| l.route.call_raw("probe", &[0xA0]).map(drop)),
        ("prepare", |l| l.route.prepare_raw("probe", &[0xA0], None, false, |_| {}).map(drop)),
        ("subscribe", |l| {
            l.route.subscribe_raw(c"probe.tick_event", Box::new(|_| {}), None).map(drop)
        }),
        ("unsubscribe", |l| {
            l.route.subscribe_raw(c"probe.tick_event", Box::new(|_| {}), None)?.unsubscribe()
        }),
    ];
    for (operation, operate) in uses {
        let (inst, runtime, lent) = lending();
        *runtime.holds.lock().unwrap() = Some(operation);
        let l = lent.clone();
        let job = detach(&lent.lane, move || drop(operate(&l)));
        runtime.wait_for_waiting(1);
        destroy_waits_for_the_gate(inst, || lent.services.runtime_control().is_null());
        within(&job, operation);
        assert_eq!(operate(&lent).unwrap_err().code(), ErrorCode::NotReady, "{operation}");
        let new = RouteSet::new_confined(&lent.services);
        assert_eq!(new.map(drop).unwrap_err().code(), ErrorCode::NotReady);
        drop(lent);
        assert_eq!(runtime.late_uses.load(Ordering::SeqCst), 0, "{operation}");
    }
}

/// A route set that is made while destroy ends the uses is made or refused as every use is, whichever comes
/// first.
#[test]
fn a_set_made_at_destroy_is_refused_as_a_use_is() {
    for _ in 0..if cfg!(miri) { 10 } else { 400 } {
        let (inst, _, Lent { services, .. }) = lending();
        let (tx, made) = mpsc::channel();
        std::thread::spawn(move || {
            loop {
                let made = RouteSet::new_confined(&services).map(drop).map_err(|f| f.code());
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

/// The end of the uses is the instance's: while destroy waits for one, none begins on a route that is not
/// released yet.
#[test]
fn no_operation_begins_while_destroy_waits() {
    let (inst, runtime, lent) = lending();
    *runtime.holds.lock().unwrap() = Some("call");
    let l = lent.clone();
    let job = detach(&lent.lane, move || drop(l.set.call_rc_raw("probe", &[0xA0])));
    runtime.wait_for_waiting(1);
    destroy_waits_for_the_gate(inst, || {
        let ended = lent.services.runtime_control().is_null();
        if ended {
            let late = lent.route.prepare_raw("probe", &[0xA0], None, false, |_| {});
            assert_eq!(late.map(drop).unwrap_err().code(), ErrorCode::NotReady);
        }
        ended
    });
    within(&job, "the call");
    assert_eq!(log(runtime), ["route release"]);
}

/// [SPEC INTERFACE §2.9.2, l.1956-1961] The same for a deferred invocation: its completion, its release, and
/// a use of its context, after which the release is due.
#[test]
fn destroy_waits_for_a_detached_jobs_invocation() {
    // A lane's use of a context waits for the gate without being held.
    for held in [Some("complete"), Some("execution_release"), None] {
        let (inst, runtime, Lent { services, .. }) = lending();
        *runtime.holds.lock().unwrap() = held;
        let (method, expected) = match held {
            Some(_) => (c"detached_complete", ErrorCode::Ok),
            None => (c"detached_context", ErrorCode::NotReady),
        };
        let (answer, deferred) = inst.submit(method);
        runtime.wait_for_waiting(1);
        destroy_waits_for_the_gate(inst, || services.runtime_control().is_null());
        assert_eq!(within(&answer, "the completion").0, expected);
        assert!(deferred.released.load(Ordering::SeqCst), "{held:?}: not released");
        assert_eq!(runtime.late_uses.load(Ordering::SeqCst), 0, "{held:?}");
    }
}

/// [SPEC INTERFACE l.1961, l.2005] A detached lane's job may hold the last reference to a route set, so the
/// module's `destroy` closes it not. The SDK does.
#[test]
fn destroy_closes_the_sets_that_are_open() {
    let (inst, runtime, lent) = lending();
    let state = Arc::new(());
    let held = Arc::clone(&state);
    let call = lent.set.prepare_rc_raw("probe", &[0xA0], None, move |_| drop(held)).unwrap();
    drop(inst);
    assert_eq!(log(runtime), ["release", "route release"]);
    assert_eq!(Arc::strong_count(&state), 1, "the unsubmitted call's handler is still there");
    drop((call, lent));
    assert_eq!(log(runtime).len(), 2);
    assert_eq!(runtime.late_uses.load(Ordering::SeqCst), 0);
}

/// Nor does an instance whose `init` failed leave one open.
#[test]
fn a_failed_init_closes_the_sets_that_are_open() {
    let runtime = ProbeInstance::refused(&BINDING);
    assert_eq!(log(runtime), ["route release"]);
    let lent: Lent = runtime.lent();
    let late = lent.set.call_rc_raw("probe", &[0xA0]);
    assert_eq!(late.unwrap_err().code(), ErrorCode::NotReady);
    drop(lent);
    assert_eq!(runtime.late_uses.load(Ordering::SeqCst), 0);
}

/// [SPEC INTERFACE l.2041] A job that waits for the outcome of a prepared call is in no use of the Runtime:
/// destroy cancels the call, and does not wait for a provider.
#[test]
fn destroy_ends_a_detached_jobs_wait_for_an_outcome() {
    let (inst, runtime, lent) = lending();
    runtime.hold_calls.store(true, Ordering::SeqCst);
    let (l, (tx, outcome)) = (lent.clone(), mpsc::channel());
    let job = detach(&lent.lane, move || {
        let done = move |r: Result<Vec<u8>, Failure>| tx.send(r.unwrap_err().code()).unwrap();
        let call = l.set.prepare_rc_raw("probe", &[0xA0], None, done).unwrap();
        call.submit();
        runtime.waiting.fetch_add(1, Ordering::SeqCst);
        assert_eq!(outcome.recv(), Ok(ErrorCode::Cancelled));
    });
    runtime.wait_for_waiting(1);
    drop(inst);
    within(&job, "the wait for an outcome");
}

/// The same before the submission. An [`AsyncCall`](logos_sdk::consumer::AsyncCall) ends, and a handler is
/// dropped with the channel that the job waits on.
#[test]
fn destroy_ends_a_detached_jobs_wait_before_the_submission() {
    for _ in 0..4 {
        let (inst, _, lent) = lending();
        let ended = || lent.services.runtime_control().is_null();
        destroy_ends_a_wait_for_an_outcome(inst, &lent.route, ended);
    }

    let (inst, runtime, lent) = lending();
    let (l, (tx, outcome)) = (lent.clone(), mpsc::channel());
    let job = detach(&lent.lane, move || {
        let done = move |r: Result<Vec<u8>, Failure>| tx.send(r).unwrap();
        let call = l.route.prepare_raw("probe", &[0xA0], None, false, done).unwrap();
        runtime.waiting.fetch_add(1, Ordering::SeqCst);
        runtime.wait_gate();
        call.submit();
        assert_eq!(outcome.recv(), Err(mpsc::RecvError));
        assert_eq!(runtime.submissions.load(Ordering::SeqCst), 0);
    });
    runtime.wait_for_waiting(1);
    drop(inst);
    runtime.open_gate();
    within(&job, "the wait for an outcome");
}

/// [SPEC INTERFACE l.1957, l.2005, l.2043] A set whose last reference is dropped inside a completion handler
/// of one of its calls is closed before destroy returns.
#[test]
fn destroy_closes_a_set_dropped_in_an_own_completion() {
    let (inst, runtime, Lent { services, set, route, .. }) = lending();
    drop(route);
    let (tx, rx) = mpsc::channel();
    let s = Arc::clone(&set);
    let done = move |_| {
        drop(s);
        tx.send(()).unwrap();
    };
    let call = set.prepare_rc_raw("probe", &[0xA0], None, done).unwrap();
    drop(set);
    *runtime.holds.lock().unwrap() = Some("route release");
    call.submit();
    within(&rx, "the completion");
    destroy_waits_for_the_gate(inst, || services.runtime_control().is_null());
    assert_eq!(log(runtime), ["release", "route release"]);
    drop(call);
    assert_eq!(runtime.late_uses.load(Ordering::SeqCst), 0);
}

/// [SPEC INTERFACE l.1957] A set that is dropped inside an event handler cannot wait for that handler. Destroy
/// does.
#[test]
fn destroy_waits_for_a_handler_that_dropped_its_set() {
    let (inst, runtime, Lent { services, set, route, .. }) = lending();
    let set = Mutex::new(Some(set));
    let returned = Arc::new(AtomicBool::new(false));
    let done = Arc::clone(&returned);
    let on_event = Box::new(move |_: Vec<u8>| {
        drop(set.lock().unwrap().take());
        runtime.waiting.fetch_add(1, Ordering::SeqCst);
        runtime.wait_gate();
        done.store(true, Ordering::SeqCst);
    });
    route.subscribe_raw(c"probe.tick_event", on_event, None).unwrap();
    runtime.deliver();
    runtime.wait_for_waiting(1);
    assert_eq!(log(runtime), ["route release"]);
    destroy_waits_for_the_gate(inst, || services.runtime_control().is_null());
    assert!(returned.load(Ordering::SeqCst), "the handler was running");
}
