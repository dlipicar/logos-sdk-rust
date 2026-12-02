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
use goldens::shapes_module_provider::{Provider, Runtime as ShapesRuntime};
use goldens::shapes_module_types::C;
use goldens::shapes_module_types::shapes::{
    PickRequest, PickResponse, PingRequest, PingResponse, ReflectRequest, ReflectResponse,
};
use logos_sdk::abi::{LogosResponseOwner, LogosSchemaCommitment};
use logos_sdk::async_provider::{ConfinedHooks, ConfinedModuleInit, ConfinedServices, Invocation};
use logos_sdk::consumer::{PreparedCall, RouteSet};
use logos_sdk::failure::{ErrorCode, Failure};
use logos_sdk::panic::FAILED_MESSAGE;
use logos_sdk::provider::{ModuleInit, SharedRuntime};
use logos_sdk::typed::{BoundedBytes, BoundedText, to_cbor};
use logos_sdk::wipe::{Sensitive, Wipe};
use runtime::{Instance, Runtime, within};
use std::alloc::{GlobalAlloc, Layout, System};
use std::ffi::{CString, c_char, c_void};
use std::future::Future;
use std::pin::Pin;
use std::ptr::null;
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

    /// Keeps the module thread until the gate opens. Then an amount of 1 panics.
    fn post(self: Rc<Self>, _: Invocation, request: PostRequest) -> Answer<PostResponse> {
        self.0.waiting.fetch_add(1, Ordering::SeqCst);
        self.0.wait_gate();
        assert_ne!(request.amount, 1, "a probe's panic");
        Box::pin(async { Err(Failure::new(ErrorCode::NotReady, "kept the thread")) })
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

/// `seal`'s typed call. A null address with `len` is refused.
fn seal(inst: &Ledgers, data: *const u8, len: usize) -> (ErrorCode, String) {
    let (mut out, mut out_len) = (null::<u8>(), 0usize);
    let (out_at, out_len_at) = (&raw mut out, &raw mut out_len);
    let params: [*const c_void; 4] = [
        (&raw const data).cast(),
        (&raw const len).cast(),
        (&raw const out_at).cast(),
        (&raw const out_len_at).cast(),
    ];
    // SAFETY: `seal`'s four arguments, all alive until it returns.
    let (r, owner) = unsafe { inst.call_with(2, &params) };
    if let Some(release) = owner.release {
        // SAFETY: the owner's own release, once.
        unsafe { release(owner.state) };
    }
    r
}

struct Shapes;

impl Provider for Shapes {
    fn init(_: ModuleInit) -> Result<Self, Failure> {
        unreachable!()
    }
    fn pick(&self, _: PickRequest) -> Result<PickResponse, Failure> {
        unreachable!()
    }
    fn ping(&self, _: PingRequest) -> Result<PingResponse, Failure> {
        unreachable!()
    }
    fn reflect(&self, _: ReflectRequest) -> Result<ReflectResponse, Failure> {
        unreachable!()
    }
}

/// `reflect`'s typed call with the payload in one member and a null pointer in a later one: the
/// message, and the blocks that the conversion left unwiped. Its requests are not marked, but its
/// converters and those of a marked request are the same code.
fn reflect(set: impl FnOnce(&mut [usize; 60], &CString)) -> (String, usize) {
    let secret = CString::new(SECRET).unwrap();
    let text = c"x".as_ptr();
    let commitment = LogosSchemaCommitment {
        commitment_model: text,
        hash_profile: text,
        hash_suite: text,
        schema_root: [0; 32],
    };
    // Zeroed bytes are a valid value of every other struct here: no entries, the first arm, false.
    let zeroed = [0u64; 64];
    let at = zeroed.as_ptr() as usize;
    // Every argument is a word: an integer, a presence flag or an address.
    let mut args = [0usize; 60];
    args[2] = text as usize;
    for pointer in [3, 8, 13, 14, 21, 26, 27, 28, 29] {
        args[pointer] = at;
    }
    args[12] = &raw const commitment as usize;
    // The outputs, which a refused call does not write.
    for a in &mut args[30..] {
        *a = at;
    }
    set(&mut args, &secret);
    let params = args.each_ref().map(|a| std::ptr::from_ref(a).cast::<c_void>());
    let mut owner = LogosResponseOwner::EMPTY;
    unwiped(); // `CString::new` may have freed a block.
    // SAFETY: the arguments are as `reflect`'s C function has them, and alive until it returns.
    let r = unsafe {
        let r = <ShapesRuntime<Shapes> as SharedRuntime>::call(&Shapes, 2, &mut owner, &params);
        runtime::answer(&r)
    };
    let left = unwiped();
    assert_eq!(r.0, ErrorCode::InvalidParams, "{}", r.1);
    (r.1, left)
}

fn wait_request() -> WaitRequest {
    WaitRequest { channel: 1, millis: 1, value: 1 }
}

/// Every converter that fails after it read the payload.
fn failing_conversions() {
    let null_text = "a null text pointer";
    let left = [
        (
            "members",
            "a null pointer",
            reflect(|a, s| {
                a[2] = s.as_ptr() as usize;
                a[3] = 0;
            }),
        ),
        (
            "a struct of texts",
            null_text,
            reflect(|a, s| {
                let c = LogosSchemaCommitment {
                    commitment_model: s.as_ptr(),
                    hash_profile: null(),
                    hash_suite: null(),
                    schema_root: [0; 32],
                };
                a[12] = Box::leak(Box::new(c)) as *const _ as usize;
            }),
        ),
        (
            "a list type",
            null_text,
            reflect(|a, s| {
                let items: &[*const c_char] = Box::leak(Box::new([s.as_ptr(), null()]));
                let names = C::logos_shapes_Names_t { items: items.as_ptr(), count: 2 };
                a[21] = Box::leak(Box::new(names)) as *const _ as usize;
            }),
        ),
        (
            "a struct's list member",
            null_text,
            reflect(|a, s| {
                let items: &[*const c_char] = Box::leak(Box::new([s.as_ptr(), null()]));
                let dir = C::logos_shapes_Entry_AR_Dir_t {
                    entries: items.as_ptr(),
                    entries_count: 2,
                    kind: null(),
                    path: null(),
                };
                let entry = C::logos_shapes_Entry_t {
                    kind: 0,
                    value: C::logos_shapes_Entry_t_value { arm_Dir: dir },
                };
                a[24] = Box::leak(Box::new(entry)) as *const _ as usize;
                a[25] = 1;
            }),
        ),
        (
            "a list of structs",
            null_text,
            reflect(|a, s| {
                let dir = |path| C::logos_shapes_Entry_t {
                    kind: 0,
                    value: C::logos_shapes_Entry_t_value {
                        arm_Dir: C::logos_shapes_Entry_AR_Dir_t {
                            entries: null(),
                            entries_count: 0,
                            kind: c"dir".as_ptr(),
                            path,
                        },
                    },
                };
                a[24] = Box::leak(Box::new([dir(s.as_ptr()), dir(null())])) as *const _ as usize;
                a[25] = 2;
            }),
        ),
    ];
    for (what, message, (said, left)) in left {
        assert_eq!((said.as_str(), left), (message, 0), "{what}");
    }
}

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
    assert_eq!(seal(&inst, SECRET.as_ptr(), SECRET.len()).0, ErrorCode::Ok);
    assert_eq!(unwiped(), 0, "a typed call");
    let long = SECRET.repeat(11);
    assert_eq!(seal(&inst, long.as_ptr(), long.len()).0, ErrorCode::InvalidParams);
    assert_eq!(unwiped(), 0, "a typed call refused for its parameters");
    drop(Sensitive::new(long));
    failing_conversions();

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
    let typed = inst.spawn(|i| seal(i, SECRET.as_ptr(), SECRET.len()));
    let deferred = inst.submit_with(c"seal", leaked).0;
    std::thread::sleep(std::time::Duration::from_millis(50));
    inst.runtime.open_gate();
    assert_eq!(within(&panics, "post").0, ErrorCode::Module);
    let failed = (ErrorCode::Module, FAILED_MESSAGE.to_owned());
    assert_eq!(within(&queued, "a queued dispatch"), failed);
    assert_eq!(within(&typed, "a queued typed call"), failed);
    assert_eq!(within(&deferred, "a queued invocation"), failed);
    drop(inst);
    assert_eq!(unwiped(), 0, "entries of a failed instance");

    // Entries whose futures exist when another one panics, and which never run.
    let inst = Ledgers::new(&BINDING);
    let post = to_cbor(&PostRequest { amount: 0, key: BoundedText::new("k").unwrap() });
    let keeps = inst.spawn(move |i| i.dispatch_with("post", &post));
    inst.runtime.wait_for_waiting(1);
    let panics = inst.submit_with(c"wait", to_cbor(&wait_request()).leak()).0;
    let deferred = inst.submit_with(c"seal", leaked).0;
    let typed = inst.spawn(|i| seal(i, SECRET.as_ptr(), SECRET.len()));
    std::thread::sleep(std::time::Duration::from_millis(50));
    inst.runtime.open_gate();
    assert_eq!(within(&keeps, "post").0, ErrorCode::NotReady);
    assert_eq!(within(&panics, "wait").0, ErrorCode::Module);
    assert_eq!(within(&deferred, "a waiting invocation"), failed);
    assert_eq!(within(&typed, "a waiting typed call"), failed);
    drop(inst);
    assert_eq!(unwiped(), 0, "futures of a failed instance");

    // A completion's response, before and after the instance failed. No handler gets the second.
    for (fails, handled) in [(false, 1), (true, 0)] {
        let inst = Ledgers::new(&BINDING);
        let rt = inst.runtime;
        *rt.response.lock().unwrap() = leaked;
        rt.gate_calls.store(true, Ordering::SeqCst);
        let probe = to_cbor(&ProbeRequest { channel: 1, value: 1 });
        assert_eq!(inst.dispatch_with("probe", &probe).0, ErrorCode::NotReady);
        if fails {
            assert_eq!(inst.dispatch_with("wait", &to_cbor(&wait_request())).0, ErrorCode::Module);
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
