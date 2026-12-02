//! [SPEC INTERFACE §1.4.1] No buffer that held a marked payload is freed unwiped: the generated
//! confined provider of `ledger_module`, whose `seal` is marked both ways, entered through its
//! hooks under an allocator that reads each block before it is freed.

#[path = "../../../crates/logos-sdk/tests/runtime/mod.rs"]
mod runtime;

use goldens::ledger_module_module::BINDING;
use goldens::ledger_module_provider::{ConfinedProvider, ConfinedRuntime};
use goldens::ledger_module_types::ledger::{
    PostRequest, PostResponse, ProbeRequest, ProbeResponse, SealRequest, SealResponse, WaitRequest,
    WaitResponse,
};
use logos_sdk::async_provider::{ConfinedHooks, ConfinedModuleInit, ConfinedServices, Invocation};
use logos_sdk::consumer::{PreparedCall, RouteSet};
use logos_sdk::failure::{ErrorCode, Failure};
use logos_sdk::panic::FAILED_MESSAGE;
use logos_sdk::typed::{BoundedBytes, BoundedText, to_cbor};
use logos_sdk::wipe::{Sensitive, Wipe};
use runtime::{Instance, Runtime, within};
use std::alloc::{GlobalAlloc, Layout, System};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

const SECRET: [u8; 24] = *b"\xC5the marked payload\xC5\x3A\xC5\x3A\xC5";

/// Blocks freed with [`SECRET`] in them.
static UNWIPED: AtomicUsize = AtomicUsize::new(0);

struct Reading;

// SAFETY: every block is the system allocator's, with its layout. `realloc` is the default one,
// which frees the old block through `dealloc`.
unsafe impl GlobalAlloc for Reading {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as the caller's.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        // The block's `layout.size()` bytes, read as the raw memory they are.
        let held = (0..(layout.size() + 1).saturating_sub(SECRET.len())).any(|at| {
            (0..SECRET.len()).all(|i| {
                // SAFETY: `at + i` is inside the block.
                unsafe { p.add(at + i).read_volatile() == SECRET[i] }
            })
        });
        if held {
            UNWIPED.fetch_add(1, Ordering::SeqCst);
        }
        // SAFETY: as the caller's.
        unsafe { System.dealloc(p, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Reading = Reading;

type Answer<T> = Pin<Box<dyn Future<Output = Result<T, Failure>> + 'static>>;

struct Ledger(&'static Runtime, ConfinedServices, Mutex<Vec<(PreparedCall, RouteSet)>>);

/// Completion handlers that ran.
static COMPLETIONS: AtomicUsize = AtomicUsize::new(0);

impl ConfinedProvider for Ledger {
    fn init(init: ConfinedModuleInit) -> Result<Self, Failure> {
        // SAFETY: the binding is the test's, whose state is its leaked `Runtime`.
        let runtime = unsafe { &*(*init.services.runtime_control()).state.cast::<Runtime>() };
        Ok(Ledger(runtime, init.services, Mutex::default()))
    }

    /// Keeps the module thread until the gate opens, then panics.
    fn post(self: Rc<Self>, _: Invocation, _: PostRequest) -> Answer<PostResponse> {
        self.0.waiting.fetch_add(1, Ordering::SeqCst);
        self.0.wait_gate();
        panic!("a probe's panic")
    }

    /// A consumer's call.
    fn probe(self: Rc<Self>, _: Invocation, _: ProbeRequest) -> Answer<ProbeResponse> {
        Box::pin(async move {
            let set = RouteSet::new_confined(&self.1)?;
            let call = set.prepare_rc_raw("probe", &[0xA0], None, |r| {
                COMPLETIONS.fetch_add(1, Ordering::SeqCst);
                r.unwrap().wipe();
            })?;
            call.submit();
            self.2.lock().unwrap().push((call, set));
            Err(Failure::new(ErrorCode::NotReady, "submitted"))
        })
    }

    fn seal(
        self: Rc<Self>,
        _: Invocation,
        request: Sensitive<SealRequest>,
    ) -> Answer<Sensitive<SealResponse>> {
        Box::pin(async move {
            Ok(Sensitive::new(SealResponse { sealed: request.expose().secret.clone() }))
        })
    }

    fn wait(self: Rc<Self>, _: Invocation, _: WaitRequest) -> Answer<WaitResponse> {
        panic!("a probe's panic")
    }
}

type Ledgers = Instance<ConfinedHooks<ConfinedRuntime<Ledger>>>;

/// A block freed since the last look held the payload.
fn unwiped() -> usize {
    UNWIPED.swap(0, Ordering::SeqCst)
}

#[test]
fn marked_payloads_are_wiped() {
    drop(SECRET.to_vec());
    assert_eq!(unwiped(), 1, "the allocator sees an unwiped block");

    let mut request = SealRequest { secret: BoundedBytes::new(SECRET.to_vec()).unwrap() };
    let mut params = to_cbor(&request);
    request.wipe();
    drop(request);
    // Not `seal`'s request: the payload, and an unknown key.
    let mut invalid = Vec::with_capacity(params.len() + 16);
    invalid.extend_from_slice(&params);
    invalid[0] = 0xA2;
    invalid.extend_from_slice(b"\x67unknown\x01");
    // Not CBOR: the map's second entry is missing.
    let mut malformed = params.clone();
    malformed[0] = 0xA2;
    assert_eq!(unwiped(), 0, "the test's own buffers");

    let inst = Ledgers::new(&BINDING);
    assert_eq!(inst.dispatch_with("seal", &params).0, ErrorCode::Ok);
    assert_eq!(unwiped(), 0, "a dispatch");
    assert_eq!(inst.dispatch_with("seal", &invalid).0, ErrorCode::InvalidParams);
    assert_eq!(unwiped(), 0, "a dispatch refused for its parameters");
    assert_eq!(inst.dispatch_with("seal", &malformed).0, ErrorCode::InvalidParams);
    assert_eq!(unwiped(), 0, "a dispatch whose parameters are malformed");
    assert_eq!(inst.dispatch_with("sealed", &params).0, ErrorCode::MethodNotFound);
    assert_eq!(unwiped(), 0, "a dispatch of an unknown method");
    let leaked: &'static [u8] = params.clone().leak();
    assert_eq!(within(&inst.submit_with(c"seal", leaked).0, "seal").0, ErrorCode::Ok);
    assert_eq!(unwiped(), 0, "a deferred invocation");

    // Entries queued behind a panic never reach a handler.
    let post = to_cbor(&PostRequest { amount: 1, key: BoundedText::new("k").unwrap() });
    let panics = inst.spawn(move |i| i.dispatch_with("post", &post));
    inst.runtime.wait_for_waiting(1);
    let copy = params.clone();
    let queued = inst.spawn(move |i| {
        let mut copy = copy;
        let r = i.dispatch_with("seal", &copy);
        copy.wipe();
        r
    });
    let deferred = inst.submit_with(c"seal", leaked).0;
    std::thread::sleep(std::time::Duration::from_millis(50));
    inst.runtime.open_gate();
    assert_eq!(within(&panics, "post").0, ErrorCode::Module);
    let failed = (ErrorCode::Module, FAILED_MESSAGE.to_owned());
    assert_eq!(within(&queued, "a queued dispatch"), failed);
    assert_eq!(within(&deferred, "a queued invocation"), failed);
    drop(inst);
    assert_eq!(unwiped(), 0, "entries of a failed instance");

    // A completion's response, before and after the instance failed. No handler gets the second.
    for (fails, handled) in [(false, 1), (true, 0)] {
        let inst = Ledgers::new(&BINDING);
        let rt = inst.runtime;
        *rt.response.lock().unwrap() = leaked;
        rt.gate_calls.store(true, Ordering::SeqCst);
        let probe = to_cbor(&ProbeRequest { channel: 1, value: 1 });
        assert_eq!(inst.dispatch_with("probe", &probe).0, ErrorCode::NotReady);
        if fails {
            let wait = to_cbor(&WaitRequest { channel: 1, millis: 1, value: 1 });
            assert_eq!(inst.dispatch_with("wait", &wait).0, ErrorCode::Module);
        }
        rt.open_gate();
        rt.wait_for_completion();
        assert_eq!(COMPLETIONS.swap(0, Ordering::SeqCst), handled);
        assert_eq!(unwiped(), 0, "a completion, the instance failed: {fails}");
    }

    params.wipe();
    invalid.wipe();
    malformed.wipe();
}
