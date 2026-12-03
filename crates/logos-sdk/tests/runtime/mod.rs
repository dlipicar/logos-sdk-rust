//! The Runtime's side of the tests that enter a module instance through its hooks: a Runtime
//! Control binding, an invocation context and deferred invocations that the tests observe.

#![allow(dead_code, missing_debug_implementations, reason = "each test crate uses some of it")]

use logos_sdk::abi::{
    LOGOS_ASYNC_CALL_ABI_VERSION, LOGOS_ASYNC_PROVIDER_ABI_VERSION,
    LOGOS_INVOCATION_CONTEXT_ABI_VERSION, LOGOS_MODULE_INIT_ABI_VERSION, LOGOS_OK,
    LOGOS_ROUTE_VTABLE_ABI_VERSION, LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION, LogosAsyncCall,
    LogosAsyncCallVtable, LogosAsyncCallbacks, LogosAsyncOptions, LogosCallerView, LogosErrorCode,
    LogosEventHandler, LogosInvocationAccess, LogosInvocationContext, LogosInvocationContextVtable,
    LogosModuleContext, LogosModuleInitInput, LogosProviderInvocation, LogosResponseOwner,
    LogosResult, LogosRouteEndHandler, LogosRouteHandle, LogosRouteVtable,
    LogosRuntimeControlBinding, LogosRuntimeControlVtable, LogosSubscriptionEndHandler,
    LogosSubscriptionId,
};
use logos_sdk::cbor::{Sink, Value, write_bytes};
use logos_sdk::consumer::Route;
use logos_sdk::failure::ErrorCode;
use logos_sdk::module::{Binding, Hooks};
use logos_sdk::schema::{Node, Size};
use logos_sdk::typed::{Encode, FromValid, Typed};
use std::any::Any;
use std::ffi::{CStr, CString, c_char, c_void};
use std::future::Future;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::Thread;
use std::time::{Duration, Instant};

/// How long a call may take before a test calls it hung.
pub const HUNG: Duration = Duration::from_secs(10);

// The Runtime's side ---------------------------------------------------------------------------

type During = Box<dyn FnOnce() + Send>;

/// One instance's Runtime: the state of its Runtime Control binding and invocation access, which
/// the module reaches too. Leaked, so a use after destroy is counted rather than undefined.
pub struct Runtime {
    pub binding: LogosRuntimeControlBinding,
    /// The context of every invocation.
    pub context: LogosInvocationContext,
    /// The invocation that had the context is over.
    pub context_ended: AtomicBool,
    /// Uses of the context that began or went on after that.
    pub late_context_uses: AtomicUsize,
    pub reports: AtomicUsize,
    /// The instance, for a module that is re-entered on its own thread.
    pub module: AtomicPtr<LogosModuleContext>,
    /// `_MODULE_destroy` returned: the binding is no longer the module's.
    pub destroyed: AtomicBool,
    /// Submitted calls complete only when they are released, CANCELLED.
    pub hold_calls: AtomicBool,
    /// Submitted calls complete only once the gate is open.
    pub gate_calls: AtomicBool,
    /// What they complete with.
    pub response: Mutex<&'static [u8]>,
    /// Submitted calls.
    pub submissions: AtomicUsize,
    /// Completions that returned.
    pub completed: AtomicUsize,
    /// What destroy did, in order.
    pub log: Mutex<Vec<&'static str>>,
    /// The Runtime's operations that began or went on after that.
    pub late_uses: AtomicUsize,
    /// The Runtime's operation, by name, that counts as waiting and waits for the gate, once.
    pub holds: Mutex<Option<&'static str>>,
    /// What the Runtime's operation, by name, runs first, once.
    pub during: Mutex<Option<(&'static str, During)>>,
    /// The last subscription's handler and its state, until the route's release.
    pub subscriber: Mutex<Option<(LogosEventHandler, usize)>>,
    /// What a module gives the test for its threads that outlive it.
    pub lent: Mutex<Option<Box<dyn Any + Send>>>,
    /// Handlers that reached a wait.
    pub waiting: AtomicUsize,
    /// What a lane job, or the held operation, waits for.
    pub gate: (Mutex<bool>, Condvar),
}

// SAFETY: `binding` is written once, before the instance exists, and only read afterwards.
unsafe impl Send for Runtime {}
// SAFETY: As above.
unsafe impl Sync for Runtime {}

/// What the tests leak on purpose stays reachable from here, so that Miri's leaks are the SDK's.
fn leak<T>(value: T) -> *mut T {
    static LEAKED: Mutex<Vec<AtomicPtr<()>>> = Mutex::new(Vec::new());
    let value = Box::into_raw(Box::new(value));
    LEAKED.lock().unwrap().push(AtomicPtr::new(value.cast()));
    value
}

impl Runtime {
    pub fn new() -> &'static Runtime {
        let rt = leak(Runtime {
            binding: LogosRuntimeControlBinding { vtable: &RC_VTABLE, state: std::ptr::null_mut() },
            context: LogosInvocationContext {
                vtable: &CONTEXT_VTABLE,
                state: std::ptr::null_mut(),
            },
            context_ended: AtomicBool::new(false),
            late_context_uses: AtomicUsize::new(0),
            reports: AtomicUsize::new(0),
            module: AtomicPtr::default(),
            destroyed: AtomicBool::new(false),
            hold_calls: AtomicBool::new(false),
            gate_calls: AtomicBool::new(false),
            response: Mutex::new(&[]),
            submissions: AtomicUsize::new(0),
            completed: AtomicUsize::new(0),
            log: Mutex::default(),
            late_uses: AtomicUsize::new(0),
            holds: Mutex::default(),
            during: Mutex::default(),
            subscriber: Mutex::default(),
            lent: Mutex::default(),
            waiting: AtomicUsize::new(0),
            gate: (Mutex::new(false), Condvar::new()),
        });
        // SAFETY: just made and never freed. The module's pointer is the one that all else comes from, for a
        // write through a reference of ours would end it.
        unsafe {
            (*rt).binding.state = rt.cast();
            (*rt).context.state = rt.cast();
            &*rt
        }
    }

    pub fn wait_for_waiting(&self, n: usize) {
        wait_for(&self.waiting, n, "the handler did not start");
    }

    pub fn wait_for_completion(&self) {
        wait_for(&self.completed, 1, "no call completed");
    }

    pub fn wait_for_report(&self) {
        wait_for(&self.reports, 1, "no failure was reported");
    }

    /// What each of the Runtime's operations begins with.
    fn operation(&self, name: &'static str) {
        if self.holds.lock().unwrap().take_if(|held| *held == name).is_some() {
            self.waiting.fetch_add(1, Ordering::SeqCst);
            self.wait_gate();
        }
        let during = self.during.lock().unwrap().take_if(|(operation, _)| *operation == name);
        if let Some((_, f)) = during {
            f();
        }
        if self.destroyed.load(Ordering::SeqCst) {
            self.late_uses.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// Delivers one event to the last subscription.
    pub fn deliver(&self) {
        let (handler, user_data) = self.subscriber.lock().unwrap().unwrap();
        // SAFETY: the route that has the subscription is not released.
        unsafe {
            handler(c"probe.tick_event".as_ptr(), [0xA0].as_ptr(), 1, user_data as *mut c_void)
        };
    }

    /// What the module lent.
    pub fn lent<T: 'static>(&self) -> T {
        *self.lent.lock().unwrap().take().unwrap().downcast().unwrap()
    }

    pub fn open_gate(&self) {
        *self.gate.0.lock().unwrap() = true;
        self.gate.1.notify_all();
    }

    pub fn wait_gate(&self) {
        let mut g = self.gate.0.lock().unwrap();
        while !*g {
            g = self.gate.1.wait(g).unwrap();
        }
    }
}

fn wait_for(count: &AtomicUsize, n: usize, otherwise: &str) {
    let until = Instant::now() + HUNG;
    while count.load(Ordering::SeqCst) < n {
        assert!(Instant::now() < until, "{otherwise}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

struct PreparedCall {
    runtime: &'static Runtime,
    callbacks: LogosAsyncCallbacks,
    held: AtomicBool,
}

impl PreparedCall {
    /// What makes the submitted call's one completion.
    fn completion(&self) -> impl FnOnce(ErrorCode) + Send + 'static {
        let (complete, user_data) =
            (self.callbacks.complete.unwrap(), self.callbacks.user_data as usize);
        let rt = self.runtime;
        move |code: ErrorCode| {
            if code == ErrorCode::Ok && rt.gate_calls.load(Ordering::SeqCst) {
                rt.wait_gate();
            }
            let r = LogosResult { code: code.raw(), ..LogosResult::OK };
            let (user_data, response) = (user_data as *mut c_void, *rt.response.lock().unwrap());
            // SAFETY: the callbacks the module gave, called once.
            unsafe {
                complete(
                    user_data,
                    r,
                    response.as_ptr(),
                    response.len(),
                    LogosResponseOwner::EMPTY,
                );
            }
            rt.completed.fetch_add(1, Ordering::SeqCst);
        }
    }
}

unsafe extern "C" fn call_submit(call: *mut LogosAsyncCall) {
    // SAFETY: `state` is the `PreparedCall` that `rc_prepare` made, not yet released.
    let call = unsafe { &*(*call).state.cast::<PreparedCall>() };
    call.runtime.submissions.fetch_add(1, Ordering::SeqCst);
    if call.runtime.hold_calls.load(Ordering::SeqCst) {
        call.held.store(true, Ordering::SeqCst);
        return;
    }
    let complete = call.completion();
    std::thread::spawn(move || complete(ErrorCode::Ok));
}

unsafe extern "C" fn call_cancel(_: *mut LogosAsyncCall) {}

unsafe extern "C" fn call_release(call: *mut LogosAsyncCall) {
    // SAFETY: released once, as `rc_prepare` made it.
    let call = unsafe { Box::from_raw((*call).state.cast::<PreparedCall>()) };
    call.runtime.operation("release");
    call.runtime.log.lock().unwrap().push("release");
    if call.held.load(Ordering::SeqCst) {
        call.completion()(ErrorCode::Cancelled);
    }
}

static CALL_VTABLE: LogosAsyncCallVtable = LogosAsyncCallVtable {
    abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
    struct_size: size_of::<LogosAsyncCallVtable>(),
    submit: Some(call_submit),
    cancel: Some(call_cancel),
    release: Some(call_release),
};

/// Prepares a call for a binding or a route.
///
/// # Safety
///
/// The pointers are the SDK's `prepare_call` arguments.
unsafe fn prepare(
    rt: &'static Runtime,
    callbacks: *const LogosAsyncCallbacks,
    out_call: *mut LogosAsyncCall,
) -> LogosResult {
    rt.operation("prepare");
    // SAFETY: per caller contract.
    unsafe {
        let state = Box::into_raw(Box::new(PreparedCall {
            runtime: rt,
            callbacks: callbacks.read(),
            held: AtomicBool::new(false),
        }));
        out_call.write(LogosAsyncCall { vtable: &CALL_VTABLE, state: state.cast() });
    }
    LogosResult::OK
}

unsafe extern "C" fn rc_prepare(
    rc: *const LogosRuntimeControlBinding,
    method: *const c_char,
    _: *const u8,
    _: usize,
    _: *const LogosAsyncOptions,
    callbacks: *const LogosAsyncCallbacks,
    out_call: *mut LogosAsyncCall,
) -> LogosResult {
    // SAFETY: the test's binding; the rest is the SDK's call.
    unsafe {
        let rt = runtime_of(rc);
        if CStr::from_ptr(method) == c"report_failure" {
            rt.reports.fetch_add(1, Ordering::SeqCst);
        }
        prepare(rt, callbacks, out_call)
    }
}

unsafe fn runtime_of(rc: *const LogosRuntimeControlBinding) -> &'static Runtime {
    // SAFETY: the binding's state is the test's leaked `Runtime`.
    unsafe { &*(*rc).state.cast::<Runtime>() }
}

unsafe extern "C" fn rc_call(
    rc: *const LogosRuntimeControlBinding,
    _: *const c_char,
    _: *const u8,
    _: usize,
    out: *mut *mut u8,
    out_len: *mut usize,
) -> LogosResult {
    // SAFETY: the test's binding, and the SDK's outputs.
    unsafe {
        runtime_of(rc).operation("call");
        *out = Box::into_raw(Box::new([0xA0u8])).cast();
        *out_len = 1;
    }
    LogosResult::OK
}
unsafe extern "C" fn rc_release_response(
    rc: *const LogosRuntimeControlBinding,
    response: *mut u8,
    _: usize,
) {
    // SAFETY: the test's binding, and a response of `rc_call`.
    unsafe {
        runtime_of(rc).operation("release_response");
        drop(Box::from_raw(response.cast::<[u8; 1]>()));
    }
}
unsafe extern "C" fn rc_subscribe(
    _: *const LogosRuntimeControlBinding,
    _: *const c_char,
    _: Option<LogosEventHandler>,
    _: *mut c_void,
    _: *mut LogosSubscriptionId,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_unsubscribe(
    _: *const LogosRuntimeControlBinding,
    _: LogosSubscriptionId,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_materialize(
    rc: *const LogosRuntimeControlBinding,
    _: *const c_char,
    _: *const [u8; 32],
    _: *const u8,
    _: usize,
    out: *mut LogosRouteHandle,
) -> LogosResult {
    // SAFETY: the test's binding, and the SDK's output.
    unsafe {
        runtime_of(rc).operation("materialize");
        out.write(LogosRouteHandle { vtable: &ROUTE_VTABLE, state: (*rc).state });
    }
    LogosResult::OK
}
unsafe extern "C" fn rc_connect(
    _: *const LogosRuntimeControlBinding,
    _: *const u8,
    _: usize,
    _: *const [u8; 32],
    _: *mut LogosRuntimeControlBinding,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_release(_: *mut LogosRuntimeControlBinding) {}
unsafe extern "C" fn rc_observe(
    _: *const LogosRuntimeControlBinding,
    _: Option<LogosSubscriptionEndHandler>,
    _: *mut c_void,
) -> LogosResult {
    LogosResult::OK
}

unsafe fn runtime_of_route(route: *mut LogosRouteHandle) -> &'static Runtime {
    // SAFETY: the handle's state is the test's leaked `Runtime`.
    unsafe { &*(*route).state.cast::<Runtime>() }
}

unsafe extern "C" fn route_call(
    route: *mut LogosRouteHandle,
    _: *const c_char,
    _: *const u8,
    _: usize,
    out: *mut *mut u8,
    out_len: *mut usize,
) -> LogosResult {
    // SAFETY: a test's handle, and the SDK's outputs.
    unsafe {
        runtime_of_route(route).operation("route call");
        *out = Box::into_raw(Box::new([0xA0u8])).cast();
        *out_len = 1;
    }
    LogosResult::OK
}
unsafe extern "C" fn route_release_response(
    route: *mut LogosRouteHandle,
    response: *mut u8,
    _: usize,
) {
    // SAFETY: a test's handle, and a response of `route_call`.
    unsafe {
        runtime_of_route(route).operation("release_response");
        drop(Box::from_raw(response.cast::<[u8; 1]>()));
    }
}
unsafe extern "C" fn route_subscribe(
    route: *mut LogosRouteHandle,
    _: *const c_char,
    handler: Option<LogosEventHandler>,
    user_data: *mut c_void,
    out: *mut LogosSubscriptionId,
) -> LogosResult {
    // SAFETY: a test's handle, and the SDK's output.
    unsafe {
        let rt = runtime_of_route(route);
        rt.operation("subscribe");
        *rt.subscriber.lock().unwrap() = Some((handler.unwrap(), user_data as usize));
        *out = 1;
    }
    LogosResult::OK
}
unsafe extern "C" fn route_unsubscribe(
    route: *mut LogosRouteHandle,
    _: LogosSubscriptionId,
) -> LogosResult {
    // SAFETY: a test's handle.
    unsafe { runtime_of_route(route) }.operation("unsubscribe");
    LogosResult::OK
}
unsafe extern "C" fn route_release(route: *mut LogosRouteHandle) {
    // SAFETY: a test's handle.
    let rt = unsafe { runtime_of_route(route) };
    rt.operation("route release");
    *rt.subscriber.lock().unwrap() = None;
    rt.log.lock().unwrap().push("route release");
}
unsafe extern "C" fn route_prepare(
    route: *mut LogosRouteHandle,
    _: *const c_char,
    _: *const u8,
    _: usize,
    _: *const LogosAsyncOptions,
    callbacks: *const LogosAsyncCallbacks,
    out_call: *mut LogosAsyncCall,
) -> LogosResult {
    // SAFETY: a test's handle; the rest is the SDK's call.
    unsafe { prepare(runtime_of_route(route), callbacks, out_call) }
}
unsafe extern "C" fn route_observe_end(
    _: *mut LogosRouteHandle,
    _: Option<LogosRouteEndHandler>,
    _: *mut c_void,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn route_observe_subscription_end(
    _: *mut LogosRouteHandle,
    _: Option<LogosSubscriptionEndHandler>,
    _: *mut c_void,
) -> LogosResult {
    LogosResult::OK
}

static ROUTE_VTABLE: LogosRouteVtable = LogosRouteVtable {
    abi_version: LOGOS_ROUTE_VTABLE_ABI_VERSION,
    struct_size: size_of::<LogosRouteVtable>(),
    call: Some(route_call),
    release_response: Some(route_release_response),
    subscribe: Some(route_subscribe),
    unsubscribe: Some(route_unsubscribe),
    release: Some(route_release),
    prepare_call: Some(route_prepare),
    observe_end: Some(route_observe_end),
    observe_subscription_end: Some(route_observe_subscription_end),
};

static RC_VTABLE: LogosRuntimeControlVtable = LogosRuntimeControlVtable {
    abi_version: LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION,
    struct_size: size_of::<LogosRuntimeControlVtable>(),
    call: Some(rc_call),
    release_response: Some(rc_release_response),
    subscribe: Some(rc_subscribe),
    unsubscribe: Some(rc_unsubscribe),
    materialize_route: Some(rc_materialize),
    connect_remote: Some(rc_connect),
    release: Some(rc_release),
    prepare_call: Some(rc_prepare),
    observe_subscription_end: Some(rc_observe),
};

unsafe extern "C" fn current(state: *mut c_void) -> *const LogosInvocationContext {
    // SAFETY: the invocation access's state is the test's leaked `Runtime`.
    let rt = unsafe { &*state.cast::<Runtime>() };
    rt.operation("current");
    &rt.context
}

unsafe extern "C" fn publish(
    state: *mut c_void,
    _: *const c_char,
    _: *const u8,
    _: usize,
) -> LogosErrorCode {
    // SAFETY: the publish state is the test's leaked `Runtime`.
    unsafe { &*state.cast::<Runtime>() }.operation("publish");
    LOGOS_OK
}

/// A context operation. On a lane's thread it waits for the gate.
unsafe extern "C" fn context_is_cancelled(ctx: *const LogosInvocationContext) -> bool {
    // SAFETY: the context's state is the test's leaked `Runtime`.
    let rt = unsafe { &*(*ctx).state.cast::<Runtime>() };
    if std::thread::current().name().is_some_and(|n| n.starts_with("lcn-lane")) {
        rt.waiting.fetch_add(1, Ordering::SeqCst);
        rt.wait_gate();
    }
    rt.operation("context");
    if rt.context_ended.load(Ordering::SeqCst) {
        rt.late_context_uses.fetch_add(1, Ordering::SeqCst);
    }
    false
}

unsafe extern "C" fn context_caller(
    ctx: *const LogosInvocationContext,
    _: *mut LogosCallerView,
) -> LogosResult {
    // SAFETY: as above.
    unsafe { context_is_cancelled(ctx) };
    logos_sdk::diag::fail(ErrorCode::NotReady, "no caller")
}

unsafe extern "C" fn context_publish(
    ctx: *const LogosInvocationContext,
    _: *const c_char,
    _: *const u8,
    _: usize,
) -> LogosResult {
    // SAFETY: as above.
    unsafe { context_is_cancelled(ctx) };
    LogosResult::OK
}

static CONTEXT_VTABLE: LogosInvocationContextVtable = LogosInvocationContextVtable {
    abi_version: LOGOS_INVOCATION_CONTEXT_ABI_VERSION,
    struct_size: size_of::<LogosInvocationContextVtable>(),
    caller: Some(context_caller),
    is_cancelled: Some(context_is_cancelled),
    publish: Some(context_publish),
};

/// `_MODULE_dispatch` on a live instance, on this thread: the result's code and message.
pub unsafe fn dispatch_on<H: Hooks>(
    binding: &'static Binding,
    ctx: *mut LogosModuleContext,
    method: &str,
    params: &[u8],
) -> (ErrorCode, String) {
    let name = CString::new(method).unwrap();
    let (mut out, mut len) = (std::ptr::null_mut(), 0);
    // SAFETY: the instance is the caller's, and the arguments are valid for the call.
    unsafe {
        let r = H::dispatch(
            binding,
            ctx,
            name.as_ptr(),
            params.as_ptr(),
            params.len(),
            &mut out,
            &mut len,
        );
        let a = answer(&r);
        H::free(binding, ctx, out.cast());
        a
    }
}

/// A `_CALL_` function on a live instance, on this thread. The probes read no parameters.
pub unsafe fn call_on<H: Hooks>(
    binding: &'static Binding,
    ctx: *mut LogosModuleContext,
    method: usize,
) -> (ErrorCode, String) {
    let mut owner = LogosResponseOwner::EMPTY;
    // SAFETY: the instance is the caller's, and the arguments are valid for the call.
    unsafe { answer(&H::call(binding, method, ctx, &mut owner, &[])) }
}

/// A live instance, entered from any thread. Dropped, it is destroyed.
pub struct Instance<H: Hooks> {
    pub runtime: &'static Runtime,
    binding: &'static Binding,
    ctx: *mut LogosModuleContext,
    _hooks: PhantomData<fn() -> H>,
}

// SAFETY: a module's entries may be called from any thread (INTERFACE §2.8).
unsafe impl<H: Hooks> Send for Instance<H> {}
// SAFETY: As above.
unsafe impl<H: Hooks> Sync for Instance<H> {}

impl<H: Hooks + 'static> Instance<H> {
    pub fn new(binding: &'static Binding) -> Arc<Self> {
        let (r, runtime, ctx) = Self::init(binding, std::ptr::null());
        assert_eq!(r, ErrorCode::Ok);
        runtime.module.store(ctx, Ordering::SeqCst);
        Arc::new(Instance { runtime, binding, ctx, _hooks: PhantomData })
    }

    /// `_MODULE_init` with a state directory, which the probes refuse: the Runtime that the module had.
    pub fn refused(binding: &'static Binding) -> &'static Runtime {
        let (r, runtime, ctx) = Self::init(binding, c"/nowhere".as_ptr());
        assert_eq!((r, ctx), (ErrorCode::NotReady, std::ptr::null_mut()));
        runtime.destroyed.store(true, Ordering::SeqCst);
        runtime
    }

    fn init(
        binding: &'static Binding,
        state_dir: *const c_char,
    ) -> (ErrorCode, &'static Runtime, *mut LogosModuleContext) {
        let runtime = Runtime::new();
        let input = LogosModuleInitInput {
            abi_version: LOGOS_MODULE_INIT_ABI_VERSION,
            struct_size: size_of::<LogosModuleInitInput>(),
            runtime_control: &runtime.binding,
            publish_user_data: runtime.binding.state,
            publish: Some(publish),
            state_dir,
            configuration_cbor: std::ptr::null(),
            configuration_cbor_len: 0,
            invocation_access: LogosInvocationAccess {
                state: runtime.binding.state,
                current: Some(current),
            },
        };
        let mut ctx: *mut LogosModuleContext = std::ptr::null_mut();
        // SAFETY: a valid initialization input.
        let r = unsafe { H::init(binding, &input, &mut ctx) };
        (ErrorCode::from_raw(r.code).unwrap(), runtime, ctx)
    }

    /// `_MODULE_dispatch`: the result's code and message.
    pub fn dispatch(&self, method: &str) -> (ErrorCode, String) {
        self.dispatch_with(method, &[0xA0])
    }

    /// `_MODULE_dispatch` with these parameters.
    pub fn dispatch_with(&self, method: &str, params: &[u8]) -> (ErrorCode, String) {
        // SAFETY: the instance is live.
        unsafe { dispatch_on::<H>(self.binding, self.ctx, method, params) }
    }

    /// The `_CALL_` function of `BINDING.methods[method]`.
    pub fn call(&self, method: usize) -> (ErrorCode, String) {
        // SAFETY: the instance is live.
        unsafe { call_on::<H>(self.binding, self.ctx, method) }
    }

    /// The same with these parameters, each the address of an argument: the result's code and
    /// message, and the response owner the call left.
    ///
    /// # Safety
    ///
    /// The addresses are of the method's argument types, and what they lead to is valid.
    pub unsafe fn call_with(
        &self,
        method: usize,
        params: &[*const c_void],
    ) -> ((ErrorCode, String), LogosResponseOwner) {
        let mut owner = LogosResponseOwner::EMPTY;
        // SAFETY: the instance is live; the parameters are the caller's.
        let r = unsafe { answer(&H::call(self.binding, method, self.ctx, &mut owner, params)) };
        (r, owner)
    }

    /// Runs `f` on a thread of its own; the receiver gets its answer.
    pub fn spawn<T: Send + 'static>(
        self: &Arc<Self>,
        f: impl FnOnce(&Self) -> T + Send + 'static,
    ) -> mpsc::Receiver<T> {
        let (tx, rx) = mpsc::channel();
        let me = Arc::clone(self);
        std::thread::spawn(move || {
            let r = f(&me);
            drop(me);
            let _ = tx.send(r);
        });
        rx
    }
}

/// Destroys the instance on a thread of its own, while one of the module's waits for the gate. Destroy must
/// not return before the gate opens. `ended` says that the module's uses have ended, which is when it waits;
/// the time after that is for a destroy that would not.
pub fn destroy_waits_for_the_gate<H: Hooks + 'static>(
    inst: Arc<Instance<H>>,
    ended: impl Fn() -> bool,
) {
    let rt = inst.runtime;
    let (tx, destroyed) = mpsc::channel();
    std::thread::spawn(move || {
        drop(inst);
        tx.send(()).unwrap();
    });
    let until = Instant::now() + HUNG;
    while !ended() && !rt.destroyed.load(Ordering::SeqCst) {
        assert!(Instant::now() < until, "destroy does not end the uses");
        std::thread::yield_now();
    }
    let waits = destroyed.recv_timeout(Duration::from_millis(100)).is_err();
    rt.open_gate();
    assert!(waits, "destroy did not wait");
    within(&destroyed, "destroy");
}

/// Bytes of any length, a request and a response.
struct Bytes(Vec<u8>);

impl Encode for Bytes {
    fn encode(&self, s: &mut dyn Sink) {
        write_bytes(s, &self.0);
    }
}

impl FromValid for Bytes {
    fn from_valid(_: &Value) -> Option<Self> {
        None
    }
}

impl Typed for Bytes {
    fn schema() -> &'static Node {
        &Node::Bytes(Size::ANY)
    }
}

/// Waits for `f` on this thread, as a lane's job may.
fn block_on<T>(f: impl Future<Output = T>) -> T {
    struct Unpark(Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
    let mut f = std::pin::pin!(f);
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut Context::from_waker(&waker)) {
            return v;
        }
        std::thread::park();
    }
}

/// [SPEC INTERFACE l.2005, l.2040] Destroys the instance while a thread that it does not join prepares a call
/// on `route`, whose outcome the thread waits for. The marked request is erased between the preparation and the
/// submission, which takes longer than destroy needs to its sweep. The wait ends whichever comes first.
pub fn destroy_ends_a_wait_for_an_outcome<H: Hooks + 'static>(
    inst: Arc<Instance<H>>,
    route: &Route,
    ended: impl Fn() -> bool,
) {
    let runtime = inst.runtime;
    runtime.hold_calls.store(true, Ordering::SeqCst);
    *runtime.holds.lock().unwrap() = Some("prepare");
    let (route, (tx, outcome)) = (route.clone(), mpsc::channel());
    std::thread::spawn(move || {
        let request = Bytes(vec![0; if cfg!(miri) { 4 << 10 } else { 4 << 20 }]);
        let call = route.call_async_typed::<Bytes, Bytes>("probe", &request, None, true, false);
        tx.send(block_on(call).map(drop).map_err(|f| f.code())).unwrap();
    });
    runtime.wait_for_waiting(1);
    destroy_waits_for_the_gate(inst, ended);
    let code = match runtime.submissions.load(Ordering::SeqCst) {
        0 => ErrorCode::NotReady,
        _ => ErrorCode::Cancelled,
    };
    assert_eq!(within(&outcome, "the wait for an outcome"), Err(code));
}

impl<H: Hooks> Drop for Instance<H> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        // SAFETY: the last user of the instance is gone, and destroy runs once.
        unsafe { H::destroy(self.binding, self.ctx) };
        self.runtime.destroyed.store(true, Ordering::SeqCst);
    }
}

pub unsafe fn answer(r: &LogosResult) -> (ErrorCode, String) {
    let message = if r.message.is_null() {
        String::new()
    } else {
        // SAFETY: a result's message is a NUL-terminated string in this thread's buffer, or in
        // storage its owner holds.
        unsafe { CStr::from_ptr(r.message) }.to_str().unwrap().to_owned()
    };
    (ErrorCode::from_raw(r.code).unwrap(), message)
}

pub fn within<T>(rx: &mpsc::Receiver<T>, what: &str) -> T {
    rx.recv_timeout(HUNG).unwrap_or_else(|_| panic!("{what} hung"))
}

/// A deferred invocation's Runtime side: what its completion said.
#[repr(C)]
#[allow(dead_code, reason = "the module reads `raw` through its address")]
pub struct Deferred {
    raw: LogosProviderInvocation,
    runtime: &'static Runtime,
    tx: mpsc::Sender<(ErrorCode, String)>,
    pub released: AtomicBool,
}

unsafe extern "C" fn deferred_complete(
    inv: *mut LogosProviderInvocation,
    result: LogosResult,
    _: *const u8,
    _: usize,
    mut owner: LogosResponseOwner,
) {
    // SAFETY: `inv` is the first field of its leaked `Deferred`; the owner is cleared once.
    unsafe {
        let d = &*inv.cast::<Deferred>();
        d.runtime.operation("complete");
        d.tx.send(answer(&result)).unwrap();
        owner.clear();
    }
}

unsafe extern "C" fn deferred_release(inv: *mut LogosProviderInvocation) {
    // SAFETY: as in `deferred_complete`.
    let d = unsafe { &*inv.cast::<Deferred>() };
    d.runtime.operation("execution_release");
    assert!(!d.released.swap(true, Ordering::SeqCst), "released twice");
}

impl<H: Hooks + 'static> Instance<H> {
    /// `_MODULE_async_api.submit`: the receiver gets the completion's result.
    pub fn submit(
        &self,
        method: &'static CStr,
    ) -> (mpsc::Receiver<(ErrorCode, String)>, &'static Deferred) {
        self.submit_with(method, &[0xA0])
    }

    /// `_MODULE_async_api.request_cancel`.
    pub fn request_cancel(&self, d: &'static Deferred) {
        let api = H::async_api(self.binding).unwrap();
        // SAFETY: the instance is live and the invocation is leaked.
        unsafe { (api.request_cancel.unwrap())(self.ctx, (&raw const *d).cast_mut().cast()) };
    }

    /// `_MODULE_async_api.submit` with these parameters, which the module may read until it
    /// releases the invocation.
    pub fn submit_with(
        &self,
        method: &'static CStr,
        params: &'static [u8],
    ) -> (mpsc::Receiver<(ErrorCode, String)>, &'static Deferred) {
        let (tx, rx) = mpsc::channel();
        let d = leak(Deferred {
            raw: LogosProviderInvocation {
                abi_version: LOGOS_ASYNC_PROVIDER_ABI_VERSION,
                struct_size: size_of::<LogosProviderInvocation>(),
                method: method.as_ptr(),
                params_cbor: params.as_ptr(),
                params_cbor_len: params.len(),
                context: &self.runtime.context,
                complete: Some(deferred_complete),
                execution_release: Some(deferred_release),
            },
            runtime: self.runtime,
            tx,
            released: AtomicBool::new(false),
        });
        // SAFETY: the instance is live and the invocation is leaked.
        unsafe {
            (H::async_api(self.binding).unwrap().submit.unwrap())(self.ctx, d.cast());
            (rx, &*d)
        }
    }
}
