//! Consumer runtime: Runtime Control client, `RouteSet`, `Route`, `Subscription`, general
//! `PreparedCall` and runtime-neutral `AsyncCall` futures
//! [SPEC INTERFACE §2.5, §2.7, §2.8, §2.9.1, §5.2; RUNTIME §9.3; DECISIONS G339, G464]
//! (stepSDK-plan §3.5, §7.1 R5).

use crate::abi::{
    LOGOS_ASYNC_CALL_ABI_VERSION, LOGOS_ROUTE_VTABLE_ABI_VERSION, LogosAsyncCall,
    LogosAsyncCallVtable, LogosAsyncCallbacks, LogosAsyncOptions, LogosErrorCode,
    LogosResponseOwner, LogosResult, LogosRouteHandle, LogosRouteVtable,
    LogosRuntimeControlBinding, LogosSubscriptionId,
};
use crate::async_provider::ConfinedServices;
use crate::bindings::BindingUse;
use crate::cbor::{self, DecodeOptions};
use crate::common::logos::SchemaCommitment;
use crate::executor::{Poster, is_on_any_module_thread};
use crate::failure::{ErrorCode, Failure};
use crate::panic::{self, FAILED_MESSAGE, FailState};
use crate::provider::{Event, Services, check_runtime_control, read_status};
use crate::report::{CallbackState, HandoffFn, ReleaseSet, swept};
use crate::runtime_control::logos::runtime::RouteId;
use crate::runtime_control::logos::runtime_control::{
    CloseRouteRequest, CloseRouteResponse, EstablishRouteRequest, EstablishRouteResponse,
    ProviderRequirementCardinality, Reason, RenewRouteRequest, RenewRouteResponse, RouteAccess,
    RouteRecord, RouteState,
};
use crate::schema;
use crate::service::{
    CompletionGuard, InOperation, Marks, ServiceThread, is_in_any_completion, is_in_any_operation,
    is_in_completion, is_in_rc_end_callback,
};
use crate::threads::{self, Worker};
use crate::typed::{self, BoundedText, Typed};
use crate::wipe::{Sensitive, Wipe};
use std::cell::Cell;
use std::collections::{BTreeMap, VecDeque};
use std::ffi::{CStr, CString, c_char, c_void};
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Weak};
use std::task::{Context, Poll, Waker};
use std::thread::ThreadId;

/// [DECISIONS G339] Default subscription delivery queue bound (1024 waiting events).
pub const MAX_SUBSCRIPTION_DELIVERIES: usize = 1024;

static NEXT_REQ_KEY: AtomicU64 = AtomicU64::new(1);
static NEXT_HANDLE_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    /// The routes whose event handlers or end callbacks this thread is inside (IF l.1934-1940).
    static ACTIVE_ROUTES: Marks = const { Marks::new() };

    /// The subscription whose handler this thread is executing, which may unsubscribe it (IF
    /// l.1934-1940), or null: the innermost handler's alone. Only its address says which one it is:
    /// identifiers are the Runtime's, any value is one, and two routes may have equal ones.
    static ACTIVE_SUB: Cell<*const SubShared> = const { Cell::new(std::ptr::null()) };
}

struct RouteCallbackGuard {
    route_id: u64,
    prev_sub: *const SubShared,
}

impl RouteCallbackGuard {
    /// The route's end handler.
    fn enter(route_id: u64) -> Self {
        Self::mark(route_id, std::ptr::null())
    }

    /// One of the subscription's handlers.
    fn enter_subscription(sub: &SubShared) -> Self {
        Self::mark(sub.route_id, sub)
    }

    fn mark(route_id: u64, sub: *const SubShared) -> Self {
        ACTIVE_ROUTES.with(|c| c.enter(route_id));
        let prev_sub = ACTIVE_SUB.with(|c| c.replace(sub));
        RouteCallbackGuard { route_id, prev_sub }
    }
}

impl Drop for RouteCallbackGuard {
    fn drop(&mut self) {
        ACTIVE_ROUTES.with(|c| c.leave(self.route_id));
        ACTIVE_SUB.with(|c| c.set(self.prev_sub));
    }
}

fn is_in_route_handler(route_id: u64) -> bool {
    ACTIVE_ROUTES.with(|c| c.has(route_id))
}

fn fresh_request_key() -> BoundedText<1, 128> {
    let n = NEXT_REQ_KEY.fetch_add(1, Ordering::Relaxed);
    BoundedText::<1, 128>::new(format!("rs-{n}")).expect("short ASCII request key")
}

/// Validates a `LogosRouteHandle` returned by `materialize_route` (I66 order).
unsafe fn check_route_handle(h: &LogosRouteHandle) -> Result<(), Failure> {
    if h.vtable.is_null() {
        return Err(Failure::module("route handle: null vtable"));
    }
    if h.state.is_null() {
        return Err(Failure::module("route handle: null state"));
    }
    // SAFETY: `h.vtable` is non-null.
    let (ver, size) = unsafe { ((*h.vtable).abi_version, (*h.vtable).struct_size) };
    if ver != LOGOS_ROUTE_VTABLE_ABI_VERSION {
        return Err(Failure::new(
            ErrorCode::VersionMismatch,
            format!("route handle: unsupported version {ver}"),
        ));
    }
    if size < size_of::<LogosRouteVtable>() {
        return Err(Failure::new(
            ErrorCode::VersionMismatch,
            format!("route handle: struct_size {size} below {}", size_of::<LogosRouteVtable>()),
        ));
    }
    // SAFETY: extent covers `LogosRouteVtable`.
    let vt = unsafe { &*h.vtable };
    if vt.call.is_none()
        || vt.release_response.is_none()
        || vt.subscribe.is_none()
        || vt.unsubscribe.is_none()
        || vt.release.is_none()
        || vt.prepare_call.is_none()
        || vt.observe_end.is_none()
        || vt.observe_subscription_end.is_none()
    {
        return Err(Failure::module("route handle: missing required vtable op"));
    }
    Ok(())
}

unsafe fn check_async_call_vtable(c: &LogosAsyncCall) -> Result<(), Failure> {
    if c.vtable.is_null() || c.state.is_null() {
        return Err(Failure::module("prepared call: null vtable or state"));
    }
    // SAFETY: `c.vtable` is non-null.
    let (ver, size) = unsafe { ((*c.vtable).abi_version, (*c.vtable).struct_size) };
    if ver != LOGOS_ASYNC_CALL_ABI_VERSION || size < size_of::<LogosAsyncCallVtable>() {
        return Err(Failure::new(
            ErrorCode::VersionMismatch,
            format!("prepared call: unsupported vtable version {ver} / size {size}"),
        ));
    }
    // SAFETY: extent covers `LogosAsyncCallVtable`.
    let vt = unsafe { &*c.vtable };
    if vt.submit.is_none() || vt.cancel.is_none() || vt.release.is_none() {
        return Err(Failure::module("prepared call: missing vtable op"));
    }
    Ok(())
}

/// Encodes and validates an outbound request `Req` against `Req::schema()`.
pub fn encode_checked_request<Req: Typed>(req: &Req, marked: bool) -> Result<Vec<u8>, Failure> {
    let mut bytes = typed::to_cbor(req);
    let mut v = match cbor::decode(&bytes, &DecodeOptions::PAYLOAD) {
        Ok(v) => v,
        Err(_) => {
            bytes.wipe();
            return Err(Failure::new(
                ErrorCode::InvalidParams,
                "the request does not encode as Logos CBOR",
            ));
        }
    };
    let ok = schema::validate(Req::schema(), &v, marked).is_ok();
    if marked {
        v.wipe();
    }
    if !ok {
        bytes.wipe();
        return Err(Failure::new(
            ErrorCode::InvalidParams,
            "the request does not match its schema",
        ));
    }
    Ok(bytes)
}

/// Decodes and validates a provider response `Resp` against `Resp::schema()`.
pub fn decode_checked_response<Resp: Typed>(bytes: &[u8], marked: bool) -> Result<Resp, Failure> {
    let mut v = cbor::decode(bytes, &DecodeOptions::PAYLOAD)
        .map_err(|_| Failure::module("provider response is not Logos deterministic CBOR"))?;
    let valid = schema::validate(Resp::schema(), &v, marked).is_ok();
    let parsed = if valid { Resp::from_valid(&v) } else { None };
    if marked {
        v.wipe();
    }
    parsed.ok_or_else(|| Failure::module("provider response does not match its schema"))
}

// General PreparedCall & AsyncCall (stepSDK-plan §3.5 Cases 1-4) -------------------------------

/// Raw prepared-call outcome delivered from the Runtime completion callback.
pub type RawCallResult = Result<Vec<u8>, Failure>;

struct PreparedCallInner {
    call_id: u64,
    releases: Arc<ReleaseSet>,
    handoff: HandoffFn,
    released: AtomicBool,
}

/// A prepared asynchronous call on a [`Route`] or Runtime Control binding
/// [SPEC INTERFACE §2.9.1] (stepSDK-plan §3.5).
///
/// Tracks its underlying C handle inside the owning [`RouteSet`]'s [`ReleaseSet`] so:
/// - releasing from inside its own completion callback hands off release to the module/service
///   thread (Case 1, IF l.2043);
/// - active `submit` and `cancel` calls complete before `release` runs (Case 4, IF l.2039);
/// - even a forgotten `PreparedCall` is released during `RouteSet::close()` / destroy (Case 3,
///   IF l.2005).
///
/// Dropping it releases it, and the release of a submitted call cancels the call if it has no outcome
/// yet (IF l.2041): the provider may never get it. Keep it until its completion ran, or until `destroy`.
/// The release of a call that was never submitted drops its handler unrun.
pub struct PreparedCall {
    inner: Arc<PreparedCallInner>,
}

impl std::fmt::Debug for PreparedCall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreparedCall").field("id", &self.inner.call_id).finish()
    }
}

impl PreparedCall {
    /// Submits this prepared call once (INTERFACE §2.9.1). Calling a second time is a no-op.
    ///
    /// Returning says nothing about the outcome, and dropping the call before its completion ran cancels
    /// it (IF l.2041).
    pub fn submit(&self) {
        #[cfg(test)]
        tests::before_submit();
        self.inner.releases.submit_id(self.inner.call_id);
    }

    /// Requests local cancellation of this prepared call (safe before or after `submit`).
    pub fn cancel(&self) {
        self.inner.releases.cancel_id(self.inner.call_id);
    }

    /// Releases this prepared call explicitly, as dropping it does. That cancels a submitted call that has
    /// no outcome yet (IF l.2041).
    ///
    /// If called from inside the call's own completion callback (Case 1), hands the release off
    /// to the instance's module/service thread so it never deadlocks on IF l.2043.
    ///
    /// Anywhere else the call's completion callback has returned when this returns, also where another thread's
    /// release or a close came first (IF l.2041, l.2045). Only where somebody may be waiting for this thread, it
    /// does not wait for that one: inside another call's completion, a route's handler, or an operation that
    /// re-entered the module.
    pub fn release(&self) {
        let again = self.inner.released.swap(true, Ordering::SeqCst);
        let (id, releases) = (self.inner.call_id, &self.inner.releases);
        if is_in_completion(id) {
            if !again {
                let releases = Arc::clone(releases);
                let _ = (self.inner.handoff)(Box::new(move || {
                    releases.release_id(id);
                }));
            }
        } else if !releases.release_id(id) && !may_be_waited_for() {
            releases.wait_for_release(id);
        }
    }
}

/// Whether a release, a close or `destroy` may be waiting for this thread, of whatever set or instance: the
/// completion that a release waits for may close another set.
fn may_be_waited_for() -> bool {
    ACTIVE_ROUTES.with(Marks::any) || is_in_any_completion() || is_in_any_operation()
}

impl Drop for PreparedCall {
    fn drop(&mut self) {
        self.release();
    }
}

/// Who gets a prepared call's outcome.
enum OnDone {
    /// An author's handler, which a failed instance does not run.
    Handler(Box<dyn FnOnce(RawCallResult) + Send + 'static>),
    /// The [`AsyncCall`] of a task, which wakes whatever became of the instance.
    Task(Arc<AsyncWaiter>),
}

struct CompletionBox {
    call_id: u64,
    fail: Arc<FailState>,
    /// The completion takes it.
    on_done: Option<OnDone>,
}

/// No completion ran, for the call was released unsubmitted [SPEC INTERFACE l.2040]. A handler is dropped with
/// this. A task would wait for ever, so it ends as one whose preparation came after the sweep: NOT_READY [IMPL].
/// CANCELLED is the outcome of a submitted call [SPEC INTERFACE l.2024, l.2041], which a provider may have seen.
impl Drop for CompletionBox {
    fn drop(&mut self) {
        if let Some(OnDone::Task(waiter)) = self.on_done.take() {
            let f = if self.fail.is_failed() { Failure::module(FAILED_MESSAGE) } else { swept() };
            waiter.complete(Err(f), &self.fail);
        }
    }
}

unsafe extern "C" fn consumer_complete_trampoline(
    user_data: *mut c_void,
    result: LogosResult,
    response_cbor: *const u8,
    response_cbor_len: usize,
    mut owner: LogosResponseOwner,
) {
    let _ = panic::catch(|| {
        if user_data.is_null() {
            // SAFETY: clearing Runtime-provided owner.
            unsafe { owner.clear() };
            return;
        }
        // SAFETY: `user_data` came from `Box::into_raw(Box::new(CompletionBox))`; `complete` runs
        // at most once per prepared call.
        let mut cb = unsafe { Box::from_raw(user_data.cast::<CompletionBox>()) };
        let outcome = if result.code == ErrorCode::Ok.raw() {
            if response_cbor_len == 0 {
                Ok(Vec::new())
            } else if response_cbor.is_null() {
                Err(Failure::module("async call completed OK with null response buffer"))
            } else {
                // SAFETY: `response_cbor` is valid until `owner.clear()` below.
                let slice = unsafe { std::slice::from_raw_parts(response_cbor, response_cbor_len) };
                Ok(slice.to_vec())
            }
        } else {
            // SAFETY: `result` diagnostics stay valid until `owner.clear()` below.
            match unsafe { read_status(result) } {
                Ok(()) => Err(Failure::module("async call failed with unknown status")),
                Err(f) => Err(f),
            }
        };
        // Clear owner IMMEDIATELY after copying bytes / diagnostics (IF §2.7.1, §2.9.1).
        // SAFETY: `owner` is owned by this completion callback.
        unsafe { owner.clear() };

        let _guard = CompletionGuard::enter(cb.call_id);
        // Wiped if nobody takes it, marked or not.
        let outcome = outcome.map(Sensitive::new);
        match cb.on_done.take() {
            Some(OnDone::Handler(f)) => cb
                .fail
                .guard_callback("completion handler", || f(outcome.map(Sensitive::into_inner))),
            Some(OnDone::Task(waiter)) if cb.fail.is_failed() => {
                waiter.complete(Err(Failure::module(FAILED_MESSAGE)), &cb.fail);
            }
            Some(OnDone::Task(waiter)) => {
                waiter.complete(outcome.map(Sensitive::into_inner), &cb.fail);
            }
            None => {}
        }
    });
}

/// Shared waiter state behind [`AsyncCall`].
struct AsyncWaiter {
    marked: bool,
    state: Mutex<AsyncWaiterState>,
}

struct AsyncWaiterState {
    result: Option<RawCallResult>,
    waker: Option<Waker>,
}

impl AsyncWaiter {
    fn new(marked: bool) -> Arc<Self> {
        Arc::new(AsyncWaiter {
            marked,
            state: Mutex::new(AsyncWaiterState { result: None, waker: None }),
        })
    }

    fn complete(&self, outcome: RawCallResult, fail: &FailState) {
        let waker = {
            let mut g = self.state.lock().unwrap_or_else(|p| p.into_inner());
            g.result = Some(outcome);
            g.waker.take()
        };
        if let Some(w) = waker {
            fail.wake(w);
        }
    }
}

impl Drop for AsyncWaiter {
    fn drop(&mut self) {
        // Case 2 (stepSDK-plan §3.5): a stored result never taken is wiped on drop when marked.
        if self.marked {
            let mut g = self.state.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(Ok(ref mut bytes)) = g.result {
                bytes.wipe();
            }
        }
    }
}

/// Runtime-neutral future for an asynchronous typed provider call (stepSDK-plan §3.5).
///
/// Works on the SDK's confined executor, `tokio`, or any `std::task::Waker`-based executor.
/// Dropping the future cancels and releases the underlying prepared call (handing off release
/// automatically if dropped inside its own completion callback, Case 1).
pub struct AsyncCall<Resp> {
    call: Option<PreparedCall>,
    waiter: Option<Arc<AsyncWaiter>>,
    immediate: Option<Result<Resp, Failure>>,
    decode: fn(&[u8]) -> Result<Resp, Failure>,
    marked: bool,
    _marker: PhantomData<fn() -> Resp>,
}

impl<Resp> std::fmt::Debug for AsyncCall<Resp> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AsyncCall").finish()
    }
}

impl<Resp> AsyncCall<Resp> {
    /// Creates an immediately-failing future (e.g. request encoding or `prepare_call` failed).
    pub fn immediate_err(f: Failure) -> Self {
        AsyncCall {
            call: None,
            waiter: None,
            immediate: Some(Err(f)),
            decode: |_| Err(Failure::module("unreachable")),
            marked: false,
            _marker: PhantomData,
        }
    }

    /// Requests cancellation of this in-flight async call (`&self` so Drop waits for active
    /// `cancel`, Case 4).
    pub fn cancel(&self) {
        if let Some(c) = &self.call {
            c.cancel();
        }
    }
}

impl<Resp> Unpin for AsyncCall<Resp> {}

impl<Resp> Future for AsyncCall<Resp> {
    type Output = Result<Resp, Failure>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if let Some(res) = self.immediate.take() {
            return Poll::Ready(res);
        }
        let Some(waiter) = &self.waiter else {
            return Poll::Ready(Err(Failure::module("AsyncCall polled after completion")));
        };
        // Cloned and dropped outside the lock, for either runs the author's code. The old one may be the last of a
        // task that holds the route set: its close waits for this call's completion, which takes the lock.
        let waker = cx.waker().clone();
        let (raw, old) = {
            let mut g = waiter.state.lock().unwrap_or_else(|p| p.into_inner());
            match g.result.take() {
                Some(r) => (Some(r), None),
                None => (None, g.waker.replace(waker)),
            }
        };
        drop(old);
        let Some(raw) = raw else {
            return Poll::Pending;
        };
        let out = match raw {
            Ok(mut bytes) => {
                let decoded = (self.decode)(&bytes);
                if self.marked {
                    bytes.wipe();
                }
                decoded
            }
            Err(f) => Err(f),
        };
        Poll::Ready(out)
    }
}

// Subscriptions with G339 1024 delivery bound --------------------------------------------------

/// Callback invoked for each delivered event payload.
pub type EventCallback = Box<dyn Fn(Vec<u8>) + Send + Sync + 'static>;

/// Delivers one event to the author's handler, or names the event that does not decode.
type Deliver = Box<dyn Fn(Vec<u8>) -> Result<(), &'static CStr> + Send + Sync + 'static>;

/// Callback invoked once when a subscription ends (by Runtime, G339 overflow, or a typed event that
/// does not decode).
pub type SubscriptionEndCallback = Box<dyn FnOnce(ErrorCode) + Send + 'static>;

/// Callback invoked when a route ends.
pub type RouteEndCallback = Box<dyn Fn(ErrorCode) + Send + Sync + 'static>;

struct SubQueue {
    /// The Runtime has the subscription, and its id is known. Nothing is delivered before that.
    admitted: bool,
    events: VecDeque<Vec<u8>>,
    overflowed: bool,
    runtime_end: Option<ErrorCode>,
    closed: bool,
    unsubscription: Unsubscription,
}

impl SubQueue {
    /// Takes no event any more, and drops those that wait (IF l.1408). No event is marked [SPEC INTERFACE
    /// §1.2.1], so none is wiped.
    fn close(&mut self) {
        self.closed = true;
        self.events.clear();
    }
}

/// How far the subscription's unsubscription at the Runtime is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Unsubscription {
    /// None was made, or the last one failed.
    Open,
    /// One waits for the Runtime's answer. No other begins.
    Running,
    /// The Runtime answered OK.
    Done,
}

struct SubShared {
    route_id: u64,
    fail: Arc<FailState>,
    sub_id: AtomicU64,
    delivery_bound: usize,
    route_weak: Weak<RouteInner>,
    deliver: Deliver,
    on_end: Mutex<Option<SubscriptionEndCallback>>,
    end_fired: AtomicBool,
    queue: Mutex<SubQueue>,
    cv: Condvar,
    worker: Arc<Worker>,
}

impl SubShared {
    fn id(&self) -> LogosSubscriptionId {
        self.sub_id.load(Ordering::SeqCst)
    }

    /// Whether this thread is executing one of this subscription's handlers.
    fn in_own_handler(&self) -> bool {
        ACTIVE_SUB.with(|c| std::ptr::eq(c.get(), self))
    }

    fn lock_queue(&self) -> MutexGuard<'_, SubQueue> {
        self.queue.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Asks the Runtime to unsubscribe, after the caller made the state `Running`. The subscription closes
    /// when the answer is OK. After a failure the next unsubscription asks again.
    fn ask_runtime(&self) -> Result<(), Failure> {
        let route = self.route_weak.upgrade();
        let answer = route.map_or(Ok(()), |route| route.raw_unsubscribe(self.id()));
        let mut g = self.lock_queue();
        g.unsubscription = Unsubscription::Open;
        if answer.is_ok() {
            g.unsubscription = Unsubscription::Done;
            g.close();
        }
        self.cv.notify_all();
        answer
    }

    /// The author's unsubscription. Until the Runtime answered OK the subscription is the author's, and
    /// the SDK promises them that it loses no event without an end [IMPL]: nothing changes before that.
    fn unsubscribe(&self) -> Result<(), Failure> {
        let asks = {
            let mut g = self.lock_queue();
            match g.unsubscription {
                Unsubscription::Running => {
                    return Err(Failure::new(
                        ErrorCode::NotReady,
                        "another unsubscription of this subscription is in progress",
                    ));
                }
                Unsubscription::Done => false,
                Unsubscription::Open => {
                    g.unsubscription = Unsubscription::Running;
                    true
                }
            }
        };
        if asks {
            self.ask_runtime()?;
        }
        self.worker.join();
        Ok(())
    }

    /// Ends the subscription without the Runtime's answer: its route's release ends it there (IF l.1961),
    /// or it was never admitted.
    fn stop(&self) {
        self.lock_queue().close();
        self.cv.notify_all();
        self.worker.join();
    }

    /// Ends the subscription past its bound: at the Runtime too, unless the author asks it already.
    fn end_overflowed(&self) {
        {
            let mut g = self.lock_queue();
            if g.unsubscription != Unsubscription::Open {
                return;
            }
            g.unsubscription = Unsubscription::Running;
        }
        let _ = self.ask_runtime();
    }

    /// Ends the subscription at an event that does not decode: it cannot be delivered, and neither may
    /// those behind it (IF l.1472). Not after the author's own unsubscription, whose answer decides when
    /// one is in progress, nor after the route's release.
    fn end_undecodable(&self, event: &CStr) {
        {
            let mut g = self.lock_queue();
            while g.unsubscription == Unsubscription::Running && !g.closed {
                g = self.cv.wait(g).unwrap_or_else(|p| p.into_inner());
            }
            if g.closed {
                return;
            }
            g.close();
            g.unsubscription = Unsubscription::Running;
        }
        // The subscription stays ended if this fails.
        let _ = self.ask_runtime();
        let event = event.to_string_lossy();
        panic::log_line(&format!("the event {event} does not decode: its subscription ends"));
        self.fire_end_once(ErrorCode::Module);
    }

    fn fire_end_once(&self, reason: ErrorCode) {
        if self.end_fired.swap(true, Ordering::SeqCst) {
            return;
        }
        let cb = self.on_end.lock().unwrap_or_else(|p| p.into_inner()).take();
        if let Some(f) = cb {
            let _guard = RouteCallbackGuard::enter_subscription(self);
            self.fail.guard_callback("subscription end handler", move || f(reason));
        }
    }

    fn push_event(&self, bytes: Vec<u8>) {
        let mut g = self.queue.lock().unwrap_or_else(|p| p.into_inner());
        if g.closed || g.overflowed || g.runtime_end.is_some() {
            return;
        }
        if g.events.len() >= self.delivery_bound {
            // [G339] Exceeded delivery bound: stop accepting, let already-queued events drain,
            // then end subscription MODULE_ERROR.
            g.overflowed = true;
            self.cv.notify_all();
            return;
        }
        g.events.push_back(bytes);
        self.cv.notify_one();
    }

    /// Records an end that the Runtime reports. False when the subscription had ended before: the
    /// report is another one's, which has got the identifier since.
    fn signal_runtime_end(&self, reason: ErrorCode) -> bool {
        let mut g = self.queue.lock().unwrap_or_else(|p| p.into_inner());
        if g.closed || g.overflowed || g.runtime_end.is_some() {
            return false;
        }
        g.runtime_end = Some(reason);
        self.cv.notify_all();
        true
    }
}

fn subscription_delivery_loop(sub: Arc<SubShared>) {
    panic::guard_thread();
    loop {
        let step = {
            let mut g = sub.queue.lock().unwrap_or_else(|p| p.into_inner());
            while !g.closed
                && (!g.admitted
                    || (g.events.is_empty() && !g.overflowed && g.runtime_end.is_none()))
            {
                g = sub.cv.wait(g).unwrap_or_else(|p| p.into_inner());
            }
            if let Some(ev) = g.events.pop_front() {
                Ok(ev)
            } else if g.overflowed {
                Err(Some(ErrorCode::Module))
            } else if let Some(rc) = g.runtime_end {
                Err(Some(rc))
            } else {
                Err(None)
            }
        };
        match step {
            Ok(bytes) => {
                let mut delivered = Ok(());
                {
                    let _guard = RouteCallbackGuard::enter_subscription(&sub);
                    sub.fail.guard_callback("event handler", || delivered = (sub.deliver)(bytes));
                }
                if let Err(event) = delivered {
                    sub.end_undecodable(event);
                    break;
                }
            }
            Err(Some(reason)) => {
                if reason == ErrorCode::Module {
                    sub.end_overflowed();
                }
                sub.fire_end_once(reason);
                break;
            }
            Err(None) => break,
        }
    }
}

/// Active event subscription on a [`Route`]. Unsubscribes on [`Subscription::unsubscribe`] or
/// [`RouteSet::close`].
#[derive(Clone)]
pub struct Subscription {
    inner: Arc<SubShared>,
}

impl std::fmt::Debug for Subscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subscription").field("sub_id", &self.inner.id()).finish()
    }
}

impl Subscription {
    /// Subscription identifier assigned by the Runtime.
    pub fn id(&self) -> LogosSubscriptionId {
        self.inner.id()
    }

    /// Unsubscribes from the event. After a success no handler of the subscription begins, the events that
    /// still wait are dropped, and another call answers OK. **After a failure nothing has changed**: events
    /// go on reaching the handler, and the next call asks the Runtime again.
    ///
    /// It is refused with `NOT_READY` while another unsubscription of the same subscription waits for the
    /// Runtime's answer. A handler on the same route may unsubscribe its own subscription only; for another
    /// one it is refused with `NOT_READY` too (IF l.1934-1940).
    pub fn unsubscribe(&self) -> Result<(), Failure> {
        if is_in_route_handler(self.inner.route_id) && !self.inner.in_own_handler() {
            return Err(Failure::new(
                ErrorCode::NotReady,
                "unsubscribe refused inside another handler on its route (INTERFACE l.1937)",
            ));
        }
        self.inner.unsubscribe()
    }
}

// Route ----------------------------------------------------------------------------------------

struct RouteInner {
    id: u64,
    raw: *mut LogosRouteHandle,
    /// The operation in progress on `raw`. Every use of the handle holds it, so the handle's
    /// operations are serialized whatever threads they come from [SPEC INTERFACE §2.8].
    operation: Mutex<Operation>,
    operation_done: Condvar,
    /// The release has begun; nothing else begins.
    released: AtomicBool,
    releases: Arc<ReleaseSet>,
    handoff: HandoffFn,
    /// The instance's: a panic in one of the route's handlers fails it.
    fail: Arc<FailState>,
    on_end: Option<RouteEndCallback>,
    subs: Mutex<RouteSubs>,
    /// Keeps raw user_data pointer for `observe_end` / `observe_subscription_end` alive until
    /// `raw_release` returns (so the Runtime finishes all end callbacks before we free it!).
    cb_state: Mutex<Option<usize>>,
}

/// Making it cannot panic, and must not: the Runtime's handle has no owner that releases it before its
/// [`RouteInner`] exists.
#[derive(Default)]
struct RouteSubs {
    /// Every subscription until the release, which waits for their handlers. The identifier of one that
    /// is gone may be another's later.
    all: Vec<Arc<SubShared>>,
    /// The ends reported for none of `all` while a `subscribe` runs: one may be that of the subscription
    /// it makes, which is not in `all` yet. `None` otherwise.
    early_ends: Option<BTreeMap<LogosSubscriptionId, ErrorCode>>,
}

#[derive(Default)]
struct Operation {
    /// The thread it runs on.
    thread: Option<ThreadId>,
    /// `vtable.release` has returned, and `raw` is freed.
    freed: bool,
}

/// The right to one operation on a route handle, given up when dropped. The operation is a use of the
/// instance's [`Bindings`](crate::bindings::Bindings), which ends after it. A release is not one: destroy makes
/// it too.
struct OperationGuard<'a> {
    route: &'a RouteInner,
    _binding: Option<BindingUse<'a>>,
}

impl Drop for OperationGuard<'_> {
    fn drop(&mut self) {
        let mut g = self.route.operation.lock().unwrap_or_else(|p| p.into_inner());
        g.thread = None;
        self.route.operation_done.notify_all();
    }
}

// SAFETY: a route handle is not thread-safe (IF §2.8), but may be used from any thread: `raw` is
// heap-pinned and only used under an `OperationGuard`, one at a time, until `release_once` frees
// it after `vtable.release` returned (which waits for all handlers/end callbacks).
unsafe impl Send for RouteInner {}
// SAFETY: As above.
unsafe impl Sync for RouteInner {}

struct RouteCbState {
    route_id: u64,
    inner: Weak<RouteInner>,
}

unsafe extern "C" fn route_end_trampoline(reason: LogosErrorCode, user_data: *mut c_void) {
    let _ = panic::catch(|| {
        if user_data.is_null() {
            return;
        }
        // SAFETY: `user_data` points to `RouteCbState` which lives until `vtable.release` returns.
        let st = unsafe { &*user_data.cast::<RouteCbState>() };
        if let Some(inner) = st.inner.upgrade() {
            let code = ErrorCode::from_raw(reason).unwrap_or(ErrorCode::Module);
            let _guard = RouteCallbackGuard::enter(st.route_id);
            if let Some(cb) = &inner.on_end {
                inner.fail.guard_callback("route end handler", || cb(code));
            }
        }
    });
}

unsafe extern "C" fn route_sub_end_trampoline(
    sub_id: LogosSubscriptionId,
    reason: LogosErrorCode,
    user_data: *mut c_void,
) {
    let _ = panic::catch(|| {
        if user_data.is_null() {
            return;
        }
        // SAFETY: `user_data` points to `RouteCbState` which lives until `vtable.release` returns.
        let st = unsafe { &*user_data.cast::<RouteCbState>() };
        if let Some(inner) = st.inner.upgrade() {
            let code = ErrorCode::from_raw(reason).unwrap_or(ErrorCode::Module);
            let mut subs = inner.subs.lock().unwrap_or_else(|p| p.into_inner());
            if !subs.all.iter().any(|s| s.id() == sub_id && s.signal_runtime_end(code)) {
                if let Some(ends) = &mut subs.early_ends {
                    ends.entry(sub_id).or_insert(code);
                }
            }
        }
    });
}

struct SubEventCbState {
    sub: Weak<SubShared>,
}

unsafe extern "C" fn sub_event_trampoline(
    _event_name: *const c_char,
    cbor_data: *const u8,
    cbor_data_len: usize,
    user_data: *mut c_void,
) {
    let _ = panic::catch(|| {
        if user_data.is_null() {
            return;
        }
        // SAFETY: `user_data` points to `SubEventCbState` kept alive until unsubscribe/release.
        let st = unsafe { &*user_data.cast::<SubEventCbState>() };
        let Some(sub) = st.sub.upgrade() else {
            return;
        };
        let bytes = if cbor_data_len == 0 || cbor_data.is_null() {
            Vec::new()
        } else {
            // SAFETY: `cbor_data` holds `cbor_data_len` bytes for the duration of this callback.
            unsafe { std::slice::from_raw_parts(cbor_data, cbor_data_len) }.to_vec()
        };
        sub.push_event(bytes);
    });
}

impl RouteInner {
    fn new(
        handle: LogosRouteHandle,
        releases: Arc<ReleaseSet>,
        handoff: HandoffFn,
        fail: Arc<FailState>,
        on_end: Option<RouteEndCallback>,
    ) -> Self {
        RouteInner {
            id: NEXT_HANDLE_ID.fetch_add(1, Ordering::Relaxed),
            raw: Box::into_raw(Box::new(handle)),
            operation: Mutex::default(),
            operation_done: Condvar::new(),
            released: AtomicBool::new(false),
            releases,
            handoff,
            fail,
            on_end,
            subs: Mutex::default(),
            cb_state: Mutex::new(None),
        }
    }

    /// Waits for the handle's other operations and begins one. Refused once the release has begun,
    /// on a thread whose own operation is still in progress (a call that re-entered the module), which
    /// could only wait for itself, and once destroy has ended the instance's uses of its routes.
    fn begin_operation(&self) -> Result<OperationGuard<'_>, Failure> {
        let mut g = self.operation.lock().unwrap_or_else(|p| p.into_inner());
        loop {
            if self.released.load(Ordering::SeqCst) {
                return Err(Failure::new(ErrorCode::NotReady, "route handle has been released"));
            }
            match g.thread {
                None => {
                    g.thread = Some(std::thread::current().id());
                    drop(g);
                    let mut operation = OperationGuard { route: self, _binding: None };
                    operation._binding = Some(self.fail.bindings.begin_use()?);
                    return Ok(operation);
                }
                Some(t) if t == std::thread::current().id() => {
                    return Err(Failure::new(
                        ErrorCode::NotReady,
                        "route operation refused inside another operation on its handle \
                         (INTERFACE l.1935)",
                    ));
                }
                Some(_) => {
                    g = self.operation_done.wait(g).unwrap_or_else(|p| p.into_inner());
                }
            }
        }
    }

    /// Whether this thread is inside an operation on the handle.
    fn in_operation(&self) -> bool {
        let g = self.operation.lock().unwrap_or_else(|p| p.into_inner());
        g.thread == Some(std::thread::current().id())
    }

    fn raw_unsubscribe(&self, sub_id: LogosSubscriptionId) -> Result<(), Failure> {
        let _operation = match self.begin_operation() {
            Ok(g) => g,
            // The release ends every subscription.
            Err(_) if self.released.load(Ordering::SeqCst) => return Ok(()),
            Err(f) => return Err(f),
        };
        // SAFETY: `self.raw` passed `check_route_handle` and stays alive until `release_once`.
        let r = unsafe {
            let vt = &*(*self.raw).vtable;
            let unsub = vt.unsubscribe.expect("checked");
            unsub(self.raw, sub_id)
        };
        // SAFETY: `r` is the status returned by `unsubscribe`.
        unsafe { read_status(r) }
    }

    /// Releases the handle, waiting for the operation in progress. Another thread's release is
    /// waited for as well: whoever called may go on to free what the handle's callbacks use.
    fn release_once(&self) {
        let me = std::thread::current().id();
        let first = !self.released.swap(true, Ordering::SeqCst);
        {
            let mut g = self.operation.lock().unwrap_or_else(|p| p.into_inner());
            // Operations that wait are refused now: a subscription's worker may be one of them,
            // and it is joined below.
            self.operation_done.notify_all();
            while g.thread.is_some() && !g.freed {
                if g.thread == Some(me) {
                    if !first {
                        return;
                    }
                    panic::fatal("a route was released inside an operation on its handle");
                }
                g = self.operation_done.wait(g).unwrap_or_else(|p| p.into_inner());
            }
            if g.freed {
                return;
            }
            g.thread = Some(me);
        }
        let _operation = OperationGuard { route: self, _binding: None };
        let _inside = InOperation::enter();
        // Every subscription's handlers return before the route handle's release (IF §2.5), which ends the
        // subscription at the Runtime (IF l.1961), whatever became of an unsubscription.
        let subs: Vec<Arc<SubShared>> = {
            let mut g = self.subs.lock().unwrap_or_else(|p| p.into_inner());
            std::mem::take(&mut g.all)
        };
        for s in subs {
            s.stop();
            if s.worker.is_current() {
                // A set closed by the subscription's own handler: a later close waits for it.
                self.releases.keep_worker(Arc::clone(&s.worker));
            }
        }
        // SAFETY: `self.raw` is pinned and `release` waits for all active handlers/end callbacks.
        let release_fn = unsafe { (*(*self.raw).vtable).release };
        if let Some(f) = release_fn {
            let _ = panic::catch(|| {
                // SAFETY: called once per route handle.
                unsafe { f(self.raw) };
            });
        }
        // Now that `release` returned, no end callback can run again; free `RouteCbState` & `raw`.
        if let Some(addr) = self.cb_state.lock().unwrap_or_else(|p| p.into_inner()).take() {
            // SAFETY: allocated by `Box::into_raw(Box::new(RouteCbState))`.
            unsafe { drop(Box::from_raw(addr as *mut RouteCbState)) };
        }
        // SAFETY: allocated by `Box::into_raw(Box::new(LogosRouteHandle))`.
        unsafe { drop(Box::from_raw(self.raw)) };
        self.operation.lock().unwrap_or_else(|p| p.into_inner()).freed = true;
    }
}

/// A materialized route's handle is gone by now: its [`RouteSet`] holds it until it has released it. So
/// the references that the callbacks above take are never the last to a handle in use, whatever the
/// module drops meanwhile, and no release runs inside one [SPEC INTERFACE §2.5].
impl Drop for RouteInner {
    fn drop(&mut self) {
        self.release_once();
    }
}

/// Materialized route to a provider module [SPEC INTERFACE §2.5, §2.8, §2.9.1].
///
/// It may be shared between threads. Its operations are serialized, as §2.8 asks of one handle's
/// caller: one waits for another thread's, a synchronous call's whole duration included. Submitting
/// or cancelling a prepared call is no operation of the route. Work that must not wait for a
/// blocking call elsewhere (the module thread's) uses a route of its own.
#[derive(Clone)]
pub struct Route {
    inner: Arc<RouteInner>,
    /// Keep `SubEventCbState` boxes alive for the route's lifetime so late events before
    /// `vtable.release` returns never see freed `user_data`.
    sub_cbs: Arc<Mutex<Vec<usize>>>,
}

impl std::fmt::Debug for Route {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Route").field("id", &self.inner.id).finish()
    }
}

impl Route {
    fn check_usable(&self) -> Result<(), Failure> {
        if is_in_route_handler(self.inner.id) {
            return Err(Failure::new(
                ErrorCode::NotReady,
                "route operation refused inside its own handler (INTERFACE l.1934)",
            ));
        }
        if self.inner.released.load(Ordering::SeqCst) {
            return Err(Failure::new(ErrorCode::NotReady, "route handle has been released"));
        }
        Ok(())
    }

    /// Synchronous blocking call on this route.
    ///
    /// Refused with `ErrorCode::NotReady` if called from inside this route's own handler OR from
    /// a confined module thread (stepSDK-plan §3.3).
    ///
    /// The response is a copy the caller owns: a marked one is the caller's to wipe, as
    /// [`call_typed`](Route::call_typed) does [SPEC INTERFACE §1.4.1].
    pub fn call_raw(&self, method: &str, params: &[u8]) -> Result<Vec<u8>, Failure> {
        self.check_usable()?;
        if is_on_any_module_thread() {
            return Err(Failure::new(
                ErrorCode::NotReady,
                "synchronous route call refused on confined module thread",
            ));
        }
        let c_method = CString::new(method)
            .map_err(|_| Failure::new(ErrorCode::InvalidParams, "method contains NUL"))?;
        let _operation = self.inner.begin_operation()?;
        let mut out_ptr: *mut u8 = std::ptr::null_mut();
        let mut out_len: usize = 0;
        // SAFETY: `self.inner.raw` passed `check_route_handle`.
        let r = unsafe {
            let vt = &*(*self.inner.raw).vtable;
            let call = vt.call.expect("checked");
            call(
                self.inner.raw,
                c_method.as_ptr(),
                params.as_ptr(),
                params.len(),
                &mut out_ptr,
                &mut out_len,
            )
        };
        if r.code != ErrorCode::Ok.raw() {
            // SAFETY: `r` is the status returned by `vtable.call`.
            return match unsafe { read_status(r) } {
                Ok(()) => Err(Failure::module("route call failed")),
                Err(f) => Err(f),
            };
        }
        let bytes = if out_len == 0 {
            Vec::new()
        } else if out_ptr.is_null() {
            return Err(Failure::module("route call returned null buffer with nonzero length"));
        } else {
            // SAFETY: `out_ptr` has `out_len` readable bytes until `release_response`.
            unsafe { std::slice::from_raw_parts(out_ptr, out_len) }.to_vec()
        };
        if !out_ptr.is_null() {
            // SAFETY: releasing Runtime-allocated response buffer via `release_response`.
            unsafe {
                let vt = &*(*self.inner.raw).vtable;
                let rel = vt.release_response.expect("checked");
                rel(self.inner.raw, out_ptr, out_len);
            }
        }
        Ok(bytes)
    }

    /// Synchronous typed call on this route.
    pub fn call_typed<Req: Typed, Resp: Typed>(
        &self,
        method: &str,
        req: &Req,
        sensitive_req: bool,
        sensitive_resp: bool,
    ) -> Result<Resp, Failure> {
        let mut req_bytes = encode_checked_request(req, sensitive_req)?;
        let res = self.call_raw(method, &req_bytes);
        if sensitive_req {
            req_bytes.wipe();
        }
        let mut resp_bytes = res?;
        let out = decode_checked_response::<Resp>(&resp_bytes, sensitive_resp);
        if sensitive_resp {
            resp_bytes.wipe();
        }
        out
    }

    /// Prepares an asynchronous raw CBOR call on this route (callback form). `on_done` owns the
    /// response it gets: a marked one is its to wipe. A failed instance does not run it.
    pub fn prepare_raw(
        &self,
        method: &str,
        params: &[u8],
        timeout_ms: Option<u64>,
        marked: bool,
        on_done: impl FnOnce(RawCallResult) + Send + 'static,
    ) -> Result<PreparedCall, Failure> {
        // A response that `on_done` does not get is wiped either way.
        let _ = marked;
        self.prepare(method, params, timeout_ms, OnDone::Handler(Box::new(on_done)))
    }

    fn prepare(
        &self,
        method: &str,
        params: &[u8],
        timeout_ms: Option<u64>,
        on_done: OnDone,
    ) -> Result<PreparedCall, Failure> {
        self.check_usable()?;
        let c_method = CString::new(method)
            .map_err(|_| Failure::new(ErrorCode::InvalidParams, "method contains NUL"))?;
        // Before the operation, so that a failed preparation drops what the handler captured after it: that may
        // be the last reference to the route set, or close it, and no close waits for it.
        let mut callback = None;
        let _operation = self.inner.begin_operation()?;
        let preparing = self.inner.releases.prepare()?;
        let call_id = preparing.id;
        let state =
            CompletionBox { call_id, fail: Arc::clone(&self.inner.fail), on_done: Some(on_done) };
        let user_data = callback.insert(CallbackState::new(state)).user_data();
        let opts = LogosAsyncOptions {
            abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
            struct_size: size_of::<LogosAsyncOptions>(),
            has_timeout: timeout_ms.is_some(),
            timeout_ms: timeout_ms.unwrap_or(0),
        };
        let callbacks = LogosAsyncCallbacks {
            abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
            struct_size: size_of::<LogosAsyncCallbacks>(),
            complete: Some(consumer_complete_trampoline),
            user_data,
        };
        let mut raw_call = LogosAsyncCall { vtable: std::ptr::null(), state: std::ptr::null_mut() };
        // SAFETY: `self.inner.raw` passed `check_route_handle`.
        let r = unsafe {
            let vt = &*(*self.inner.raw).vtable;
            let prep = vt.prepare_call.expect("checked");
            prep(
                self.inner.raw,
                c_method.as_ptr(),
                params.as_ptr(),
                params.len(),
                &opts,
                &callbacks,
                &mut raw_call,
            )
        };
        if r.code != ErrorCode::Ok.raw() {
            // SAFETY: reading returned status.
            return match unsafe { read_status(r) } {
                Ok(()) => Err(Failure::module("prepare_call failed")),
                Err(f) => Err(f),
            };
        }
        // SAFETY: validating returned `raw_call`.
        unsafe { check_async_call_vtable(&raw_call)? };
        preparing.register(raw_call, &mut callback)?;
        Ok(PreparedCall {
            inner: Arc::new(PreparedCallInner {
                call_id,
                releases: Arc::clone(&self.inner.releases),
                handoff: Arc::clone(&self.inner.handoff),
                released: AtomicBool::new(false),
            }),
        })
    }

    /// Prepares an asynchronous typed call on this route (callback form).
    pub fn prepare_typed<Req: Typed, Resp: Typed + 'static>(
        &self,
        method: &str,
        req: &Req,
        timeout_ms: Option<u64>,
        sensitive_req: bool,
        sensitive_resp: bool,
        on_done: impl FnOnce(Result<Resp, Failure>) + Send + 'static,
    ) -> Result<PreparedCall, Failure> {
        let mut req_bytes = encode_checked_request(req, sensitive_req)?;
        let res = self.prepare_raw(method, &req_bytes, timeout_ms, sensitive_resp, move |raw| {
            let decoded = match raw {
                Ok(mut b) => {
                    let r = decode_checked_response::<Resp>(&b, sensitive_resp);
                    if sensitive_resp {
                        b.wipe();
                    }
                    r
                }
                Err(f) => Err(f),
            };
            on_done(decoded);
        });
        if sensitive_req {
            req_bytes.wipe();
        }
        res
    }

    /// Starts an asynchronous typed call on this route, returning a runtime-neutral [`AsyncCall`]
    /// future.
    pub fn call_async_typed<Req: Typed, Resp: Typed + 'static>(
        &self,
        method: &str,
        req: &Req,
        timeout_ms: Option<u64>,
        sensitive_req: bool,
        sensitive_resp: bool,
    ) -> AsyncCall<Resp> {
        let mut req_bytes = match encode_checked_request(req, sensitive_req) {
            Ok(b) => b,
            Err(f) => return AsyncCall::immediate_err(f),
        };
        let waiter = AsyncWaiter::new(sensitive_resp);
        let on_done = OnDone::Task(Arc::clone(&waiter));
        let prep = self.prepare(method, &req_bytes, timeout_ms, on_done);
        if sensitive_req {
            req_bytes.wipe();
        }
        let call = match prep {
            Ok(c) => c,
            Err(f) => return AsyncCall::immediate_err(f),
        };
        call.submit();
        let decode: fn(&[u8]) -> Result<Resp, Failure> = if sensitive_resp {
            |b| decode_checked_response::<Resp>(b, true)
        } else {
            |b| decode_checked_response::<Resp>(b, false)
        };
        AsyncCall {
            call: Some(call),
            waiter: Some(waiter),
            immediate: None,
            decode,
            marked: sensitive_resp,
            _marker: PhantomData,
        }
    }

    /// Starts an asynchronous sensitive-response call, wrapping the response in [`Sensitive<Resp>`].
    pub fn call_async_sensitive<Req: Typed, Resp: Typed + Wipe + 'static>(
        &self,
        method: &str,
        req: &Req,
        timeout_ms: Option<u64>,
        sensitive_req: bool,
    ) -> AsyncCall<Sensitive<Resp>> {
        let mut req_bytes = match encode_checked_request(req, sensitive_req) {
            Ok(b) => b,
            Err(f) => return AsyncCall::immediate_err(f),
        };
        let waiter = AsyncWaiter::new(true);
        let on_done = OnDone::Task(Arc::clone(&waiter));
        let prep = self.prepare(method, &req_bytes, timeout_ms, on_done);
        if sensitive_req {
            req_bytes.wipe();
        }
        let call = match prep {
            Ok(c) => c,
            Err(f) => return AsyncCall::immediate_err(f),
        };
        call.submit();
        AsyncCall {
            call: Some(call),
            waiter: Some(waiter),
            immediate: None,
            decode: |b| decode_checked_response::<Resp>(b, true).map(Sensitive::new),
            marked: true,
            _marker: PhantomData,
        }
    }

    /// Subscribes to raw CBOR event `event_id` with G339's 1024-event delivery bound.
    pub fn subscribe_raw(
        &self,
        event_id: &CStr,
        on_event: EventCallback,
        on_end: Option<SubscriptionEndCallback>,
    ) -> Result<Subscription, Failure> {
        self.subscribe_raw_bounded(event_id, MAX_SUBSCRIPTION_DELIVERIES, on_event, on_end)
    }

    /// Subscribes to raw CBOR event `event_id` with an explicit delivery bound.
    pub fn subscribe_raw_bounded(
        &self,
        event_id: &CStr,
        delivery_bound: usize,
        on_event: EventCallback,
        on_end: Option<SubscriptionEndCallback>,
    ) -> Result<Subscription, Failure> {
        let deliver: Deliver = Box::new(move |bytes| {
            on_event(bytes);
            Ok(())
        });
        self.subscribe_deliver(event_id, delivery_bound, deliver, on_end)
    }

    fn subscribe_deliver(
        &self,
        event_id: &CStr,
        delivery_bound: usize,
        deliver: Deliver,
        on_end: Option<SubscriptionEndCallback>,
    ) -> Result<Subscription, Failure> {
        self.check_usable()?;
        // Held until the subscription is recorded, so a release finds it.
        let _operation = self.inner.begin_operation()?;
        let bound = delivery_bound.max(1);
        let placeholder_sub = Arc::new(SubShared {
            route_id: self.inner.id,
            fail: Arc::clone(&self.inner.fail),
            sub_id: AtomicU64::new(0),
            delivery_bound: bound,
            route_weak: Arc::downgrade(&self.inner),
            deliver,
            on_end: Mutex::new(on_end),
            end_fired: AtomicBool::new(false),
            queue: Mutex::new(SubQueue {
                admitted: false,
                events: VecDeque::new(),
                overflowed: false,
                runtime_end: None,
                closed: false,
                unsubscription: Unsubscription::Open,
            }),
            cv: Condvar::new(),
            worker: Arc::default(),
        });
        // The worker comes first, so a failure to start it leaves nothing to undo at the Runtime.
        let sub_for_loop = Arc::clone(&placeholder_sub);
        let handle = threads::start(format!("lcn-sub-{}", self.inner.id), move || {
            subscription_delivery_loop(sub_for_loop);
        })?;
        placeholder_sub.worker.set(handle);
        // An event that arrives inside `subscribe` already reaches the queue. The worker begins with
        // it once the id is known.
        let cb_ptr =
            Box::into_raw(Box::new(SubEventCbState { sub: Arc::downgrade(&placeholder_sub) }));
        let mut sub_id: LogosSubscriptionId = 0;
        let subs = || self.inner.subs.lock().unwrap_or_else(|p| p.into_inner());
        // The binding may end the subscription before it is recorded below (IF l.1478).
        subs().early_ends = Some(BTreeMap::new());
        // SAFETY: `self.inner.raw` passed `check_route_handle`; `event_id` is NUL-terminated.
        let r = unsafe {
            let vt = &*(*self.inner.raw).vtable;
            let sub_fn = vt.subscribe.expect("checked");
            sub_fn(
                self.inner.raw,
                event_id.as_ptr(),
                Some(sub_event_trampoline),
                cb_ptr.cast::<c_void>(),
                &mut sub_id,
            )
        };
        if r.code != ErrorCode::Ok.raw() {
            subs().early_ends = None;
            // It was not admitted, so this stops the worker and calls no one.
            placeholder_sub.stop();
            // SAFETY: a failed `subscribe` does not invoke the handler (INTERFACE §2.5).
            unsafe { drop(Box::from_raw(cb_ptr)) };
            // SAFETY: reading returned status.
            return match unsafe { read_status(r) } {
                Ok(()) => Err(Failure::module("subscribe failed")),
                Err(f) => Err(f),
            };
        }
        // `sub_cbs` keeps the handler's state until the route's release has returned [SPEC INTERFACE
        // §2.5]. No path from here on frees it earlier.
        self.sub_cbs.lock().unwrap_or_else(|p| p.into_inner()).push(cb_ptr as usize);
        placeholder_sub.sub_id.store(sub_id, Ordering::SeqCst);
        placeholder_sub.queue.lock().unwrap_or_else(|p| p.into_inner()).admitted = true;
        placeholder_sub.cv.notify_all();
        let mut subs = subs();
        subs.all.push(Arc::clone(&placeholder_sub));
        if let Some(reason) = subs.early_ends.take().and_then(|mut ends| ends.remove(&sub_id)) {
            placeholder_sub.signal_runtime_end(reason);
        }
        drop(subs);
        Ok(Subscription { inner: placeholder_sub })
    }

    /// Subscribes to a typed [`Event`] on this route. An event that does not decode ends the
    /// subscription with `MODULE_ERROR`: neither it nor the events behind it are delivered [G339].
    pub fn subscribe<E: Event + 'static>(
        &self,
        on_event: impl Fn(E) + Send + Sync + 'static,
        on_end: Option<SubscriptionEndCallback>,
    ) -> Result<Subscription, Failure> {
        let deliver: Deliver = Box::new(move |bytes| {
            let event = decode_checked_response::<E>(&bytes, false).map_err(|_| E::EVENT_ID)?;
            on_event(event);
            Ok(())
        });
        self.subscribe_deliver(E::EVENT_ID, MAX_SUBSCRIPTION_DELIVERIES, deliver, on_end)
    }

    /// Releases this route handle explicitly, after the operation in progress on another thread
    /// (defers if called from inside its own handler, or inside its own operation).
    pub fn release(&self) {
        if is_in_route_handler(self.inner.id) || self.inner.in_operation() {
            let inner = Arc::clone(&self.inner);
            let _ = (self.inner.handoff)(Box::new(move || {
                inner.release_once();
            }));
        } else {
            self.inner.release_once();
        }
    }
}

// RouteSet -------------------------------------------------------------------------------------

/// One opened route returned by [`RouteSet::open_route`].
#[derive(Debug)]
pub struct OpenedRoute {
    /// Route record returned by Runtime Control `establish_route`.
    pub record: RouteRecord,
    /// Materialized route handle (or the materialization failure for this route).
    pub handle: Result<Route, Failure>,
}

fn closed_set() -> Failure {
    Failure::new(ErrorCode::InvalidParams, "route set already closed")
}

/// Result of [`RouteSet::open_route`].
#[derive(Debug)]
pub struct OpenedRoutes {
    /// Whether Runtime Control reported partial route establishment.
    pub partial: bool,
    /// Materialized routes in the order returned by `establish_route`.
    pub routes: Vec<OpenedRoute>,
}

/// Per-instance consumer set managing routes, prepared calls, and Runtime Control calls
/// (stepSDK-plan §3.5; G339, G464).
///
/// Closing the set (or dropping it) releases every adopted prepared call, unsubscribes every
/// subscription, and releases every materialized route handle before `_MODULE_destroy` returns
/// (IF l.2005).
pub struct RouteSet {
    rc_addr: usize,
    handoff: HandoffFn,
    core: Arc<SetCore>,
}

/// What a set's close needs. The instance has it too, until that close is all done: the set may be gone by
/// then, or be held by a detached lane's job.
pub(crate) struct SetCore {
    releases: Arc<ReleaseSet>,
    service: Arc<ServiceThread>,
    fail: Arc<FailState>,
    routes: Mutex<Vec<Route>>,
    sub_cbs_all: Mutex<Vec<Arc<Mutex<Vec<usize>>>>>,
    closing: Mutex<Closing>,
    closing_done: Condvar,
}

/// How far a route set's close is.
#[derive(Default)]
struct Closing {
    /// The thread of the first close, once that has begun.
    closer: Option<ThreadId>,
    /// The first close is over.
    done: bool,
    #[cfg(test)]
    waiting: usize,
}

/// The first close, over when dropped: whoever waits for it goes on whatever became of it.
struct FirstClose<'a>(&'a SetCore);

impl Drop for FirstClose<'_> {
    fn drop(&mut self) {
        self.0.lock_closing().done = true;
        self.0.closing_done.notify_all();
    }
}

impl std::fmt::Debug for RouteSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RouteSet").finish()
    }
}

impl RouteSet {
    /// Creates a `RouteSet` over a shared-mode module's [`Services`].
    pub fn new(services: Services) -> Result<Self, Failure> {
        let fail = services.fail_state();
        let binding = fail.bindings.begin_use()?;
        let rc = services.runtime_control_in(&binding);
        // SAFETY: validating Runtime Control binding.
        unsafe { check_runtime_control(rc)? };
        let service = Arc::new(ServiceThread::new("routeset"));
        let svc_ho = Arc::clone(&service);
        let handoff: HandoffFn = Arc::new(move |t| svc_ho.post(t).is_ok());
        Ok(Self::with(rc, service, handoff, Arc::clone(fail)))
    }

    /// Creates a `RouteSet` over a confined-mode module's [`ConfinedServices`].
    pub fn new_confined(services: &ConfinedServices) -> Result<Self, Failure> {
        let fail = services.fail_state();
        let binding = fail.bindings.begin_use()?;
        let rc = services.runtime_control_in(&binding);
        // SAFETY: validating Runtime Control binding.
        unsafe { check_runtime_control(rc)? };
        let poster: Poster = services.poster();
        let service = Arc::new(ServiceThread::new("routeset-confined"));
        let svc_ho = Arc::clone(&service);
        let handoff: HandoffFn = Arc::new(move |t| {
            if poster.post_internal(t) {
                true
            } else {
                let _ = svc_ho;
                false
            }
        });
        Ok(Self::with(rc, service, handoff, Arc::clone(fail)))
    }

    fn with(
        rc: *const LogosRuntimeControlBinding,
        service: Arc<ServiceThread>,
        handoff: HandoffFn,
        fail: Arc<FailState>,
    ) -> Self {
        let core = Arc::new(SetCore {
            releases: Arc::new(ReleaseSet::new()),
            service,
            fail,
            routes: Mutex::default(),
            sub_cbs_all: Mutex::default(),
            closing: Mutex::default(),
            closing_done: Condvar::new(),
        });
        core.fail.bindings.add_set(Arc::clone(&core));
        RouteSet { rc_addr: rc as usize, handoff, core }
    }

    fn rc(&self) -> *const LogosRuntimeControlBinding {
        self.rc_addr as *const LogosRuntimeControlBinding
    }

    /// Begins a use of the Runtime Control binding.
    fn begin_use(&self) -> Result<BindingUse<'_>, Failure> {
        let binding = self.core.fail.bindings.begin_use()?;
        if self.core.is_closed() {
            return Err(closed_set());
        }
        if is_in_rc_end_callback() {
            return Err(Failure::new(
                ErrorCode::NotReady,
                "Runtime Control operation refused inside its own end callback (INTERFACE l.1480)",
            ));
        }
        Ok(binding)
    }

    /// Synchronous raw Runtime Control call (refused on a confined module thread per §3.3).
    pub fn call_rc_raw(&self, method: &str, params: &[u8]) -> Result<Vec<u8>, Failure> {
        let _binding = self.begin_use()?;
        if is_on_any_module_thread() {
            return Err(Failure::new(
                ErrorCode::NotReady,
                "synchronous Runtime Control call refused on confined module thread",
            ));
        }
        let c_method = CString::new(method)
            .map_err(|_| Failure::new(ErrorCode::InvalidParams, "method contains NUL"))?;
        let mut out_ptr: *mut u8 = std::ptr::null_mut();
        let mut out_len: usize = 0;
        // SAFETY: `self.rc()` passed `check_runtime_control`.
        let r = unsafe {
            let vt = &*(*self.rc()).vtable;
            let call = vt.call.expect("checked");
            call(
                self.rc(),
                c_method.as_ptr(),
                params.as_ptr(),
                params.len(),
                &mut out_ptr,
                &mut out_len,
            )
        };
        if r.code != ErrorCode::Ok.raw() {
            // SAFETY: reading returned status.
            return match unsafe { read_status(r) } {
                Ok(()) => Err(Failure::module("Runtime Control call failed")),
                Err(f) => Err(f),
            };
        }
        let bytes = if out_len == 0 {
            Vec::new()
        } else if out_ptr.is_null() {
            return Err(Failure::module("Runtime Control call returned null buffer"));
        } else {
            // SAFETY: `out_ptr` has `out_len` readable bytes until `release_response`.
            unsafe { std::slice::from_raw_parts(out_ptr, out_len) }.to_vec()
        };
        if !out_ptr.is_null() {
            // SAFETY: releasing Runtime Control response buffer.
            unsafe {
                let vt = &*(*self.rc()).vtable;
                let rel = vt.release_response.expect("checked");
                rel(self.rc(), out_ptr, out_len);
            }
        }
        Ok(bytes)
    }

    /// Synchronous typed Runtime Control call.
    pub fn call_rc_typed<Req: Typed, Resp: Typed>(
        &self,
        method: &str,
        req: &Req,
    ) -> Result<Resp, Failure> {
        let req_bytes = encode_checked_request(req, false)?;
        let resp_bytes = self.call_rc_raw(method, &req_bytes)?;
        decode_checked_response::<Resp>(&resp_bytes, false)
    }

    /// Prepares an asynchronous raw Runtime Control call, tracked by this `RouteSet`.
    pub fn prepare_rc_raw(
        &self,
        method: &str,
        params: &[u8],
        timeout_ms: Option<u64>,
        on_done: impl FnOnce(RawCallResult) + Send + 'static,
    ) -> Result<PreparedCall, Failure> {
        // Dropped after the use, as in `Route::prepare`.
        let mut callback = None;
        let _binding = self.begin_use()?;
        let c_method = CString::new(method)
            .map_err(|_| Failure::new(ErrorCode::InvalidParams, "method contains NUL"))?;
        let preparing = self.core.releases.prepare()?;
        let call_id = preparing.id;
        let state = CompletionBox {
            call_id,
            fail: Arc::clone(&self.core.fail),
            on_done: Some(OnDone::Handler(Box::new(on_done))),
        };
        let user_data = callback.insert(CallbackState::new(state)).user_data();
        let opts = LogosAsyncOptions {
            abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
            struct_size: size_of::<LogosAsyncOptions>(),
            has_timeout: timeout_ms.is_some(),
            timeout_ms: timeout_ms.unwrap_or(0),
        };
        let callbacks = LogosAsyncCallbacks {
            abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
            struct_size: size_of::<LogosAsyncCallbacks>(),
            complete: Some(consumer_complete_trampoline),
            user_data,
        };
        let mut raw_call = LogosAsyncCall { vtable: std::ptr::null(), state: std::ptr::null_mut() };
        // SAFETY: `self.rc()` passed `check_runtime_control`.
        let r = unsafe {
            let vt = &*(*self.rc()).vtable;
            let prep = vt.prepare_call.expect("checked");
            prep(
                self.rc(),
                c_method.as_ptr(),
                params.as_ptr(),
                params.len(),
                &opts,
                &callbacks,
                &mut raw_call,
            )
        };
        if r.code != ErrorCode::Ok.raw() {
            // SAFETY: reading returned status.
            return match unsafe { read_status(r) } {
                Ok(()) => Err(Failure::module("Runtime Control prepare_call failed")),
                Err(f) => Err(f),
            };
        }
        // SAFETY: validating returned `raw_call`.
        unsafe { check_async_call_vtable(&raw_call)? };
        preparing.register(raw_call, &mut callback)?;
        Ok(PreparedCall {
            inner: Arc::new(PreparedCallInner {
                call_id,
                releases: Arc::clone(&self.core.releases),
                handoff: Arc::clone(&self.handoff),
                released: AtomicBool::new(false),
            }),
        })
    }

    /// Prepares an asynchronous typed Runtime Control call.
    pub fn prepare_rc_typed<Req: Typed, Resp: Typed + 'static>(
        &self,
        method: &str,
        req: &Req,
        timeout_ms: Option<u64>,
        on_done: impl FnOnce(Result<Resp, Failure>) + Send + 'static,
    ) -> Result<PreparedCall, Failure> {
        let req_bytes = encode_checked_request(req, false)?;
        self.prepare_rc_raw(method, &req_bytes, timeout_ms, move |raw| {
            let decoded = match raw {
                Ok(b) => decode_checked_response::<Resp>(&b, false),
                Err(f) => Err(f),
            };
            on_done(decoded);
        })
    }

    /// Materializes a ready route by its Runtime Control `route_id` and installs `observe_end` and
    /// `observe_subscription_end`.
    pub fn materialize(
        &self,
        route_id: &str,
        contract_root: [u8; 32],
        schema_cbor: &[u8],
        on_route_end: Option<RouteEndCallback>,
    ) -> Result<Route, Failure> {
        let _binding = self.begin_use()?;
        if schema_cbor.is_empty() {
            return Err(Failure::new(ErrorCode::InvalidParams, "an empty schema"));
        }
        let c_route = CString::new(route_id)
            .map_err(|_| Failure::new(ErrorCode::InvalidParams, "route_id contains NUL"))?;
        let mut raw = LogosRouteHandle { vtable: std::ptr::null(), state: std::ptr::null_mut() };
        // SAFETY: `self.rc()` passed `check_runtime_control`.
        let r = unsafe {
            let vt = &*(*self.rc()).vtable;
            let mat = vt.materialize_route.expect("checked");
            mat(
                self.rc(),
                c_route.as_ptr(),
                &contract_root,
                schema_cbor.as_ptr(),
                schema_cbor.len(),
                &mut raw,
            )
        };
        if r.code != ErrorCode::Ok.raw() {
            // SAFETY: reading returned status.
            return match unsafe { read_status(r) } {
                Ok(()) => Err(Failure::module("materialize_route failed")),
                Err(f) => Err(f),
            };
        }
        // SAFETY: validating returned route handle.
        unsafe { check_route_handle(&raw)? };

        let inner = Arc::new(RouteInner::new(
            raw,
            Arc::clone(&self.core.releases),
            Arc::clone(&self.handoff),
            Arc::clone(&self.core.fail),
            on_route_end,
        ));
        let (id, raw_ptr) = (inner.id, inner.raw);
        let cb_state_ptr =
            Box::into_raw(Box::new(RouteCbState { route_id: id, inner: Arc::downgrade(&inner) }));
        *inner.cb_state.lock().unwrap_or_else(|p| p.into_inner()) = Some(cb_state_ptr as usize);

        // Register `observe_end` and `observe_subscription_end` right away (IF §2.5, §2.8).
        // SAFETY: `raw_ptr` passed `check_route_handle`; `cb_state_ptr` lives until `release`.
        let r_end = unsafe {
            let vt = &*(*raw_ptr).vtable;
            let obs = vt.observe_end.expect("checked");
            obs(raw_ptr, Some(route_end_trampoline), cb_state_ptr.cast::<c_void>())
        };
        if r_end.code != ErrorCode::Ok.raw() {
            inner.release_once();
            // SAFETY: reading returned status.
            return match unsafe { read_status(r_end) } {
                Ok(()) => Err(Failure::module("observe_end failed")),
                Err(f) => Err(f),
            };
        }
        // SAFETY: `raw_ptr` passed `check_route_handle`.
        let r_sub = unsafe {
            let vt = &*(*raw_ptr).vtable;
            let obs = vt.observe_subscription_end.expect("checked");
            obs(raw_ptr, Some(route_sub_end_trampoline), cb_state_ptr.cast::<c_void>())
        };
        if r_sub.code != ErrorCode::Ok.raw() {
            inner.release_once();
            // SAFETY: reading returned status.
            return match unsafe { read_status(r_sub) } {
                Ok(()) => Err(Failure::module("observe_subscription_end failed")),
                Err(f) => Err(f),
            };
        }

        let sub_cbs = Arc::new(Mutex::new(Vec::new()));
        let route = Route { inner, sub_cbs: Arc::clone(&sub_cbs) };
        {
            let mut g = self.core.routes.lock().unwrap_or_else(|p| p.into_inner());
            // `close` marks the set before it takes this lock, so it takes every route added here.
            if !self.core.is_closed() {
                g.push(route.clone());
                self.core.sub_cbs_all.lock().unwrap_or_else(|p| p.into_inner()).push(sub_cbs);
                return Ok(route);
            }
        }
        route.inner.release_once();
        Err(closed_set())
    }

    /// Establishes and materializes routes to `contract_root` via Runtime Control
    /// `establish_route` + `materialize_route` (RUNTIME §9.3).
    pub fn open_route(
        &self,
        contract_root: [u8; 32],
        schema_cbor: &[u8],
        cardinality: ProviderRequirementCardinality,
        on_route_end: Option<RouteEndCallback>,
    ) -> Result<OpenedRoutes, Failure> {
        self.begin_use()?;
        let req = EstablishRouteRequest {
            access: RouteAccess { methods: None, publish_events: None, subscribe_events: None },
            cardinality,
            contract: SchemaCommitment { schema_root: contract_root },
            provider: None,
            request_key: fresh_request_key(),
        };
        let resp: EstablishRouteResponse = self.call_rc_typed("establish_route", &req)?;
        if !resp.continuations.is_empty() {
            return Err(Failure::module(
                "establish_route returned continuations to a module's own binding (RUNTIME l.3020)",
            ));
        }
        for rec in &resp.routes {
            if rec.state != RouteState::Ready {
                return Err(Failure::module(format!(
                    "establish_route returned route {} in non-ready state",
                    rec.route.0.as_str()
                )));
            }
        }
        let shared_end: Option<Arc<RouteEndCallback>> = on_route_end.map(Arc::new);
        let mut opened = OpenedRoutes { partial: resp.partial, routes: Vec::new() };
        for mut rec in resp.routes {
            let cb: Option<RouteEndCallback> = shared_end.as_ref().map(|arc| {
                let a = Arc::clone(arc);
                Box::new(move |code| a(code)) as RouteEndCallback
            });
            let handle = self.materialize(rec.route.0.as_str(), contract_root, schema_cbor, cb);
            rec.invocation = None;
            opened.routes.push(OpenedRoute { record: rec, handle });
        }
        Ok(opened)
    }

    /// Renews a route by its `route_id` via Runtime Control `renew_route`.
    pub fn renew_route(&self, route_id: &str) -> Result<RouteRecord, Failure> {
        self.begin_use()?;
        let rid = RouteId(
            BoundedText::<1, 128>::new(route_id)
                .map_err(|_| Failure::new(ErrorCode::InvalidParams, "invalid route_id"))?,
        );
        let req = RenewRouteRequest { request_key: fresh_request_key(), route: rid };
        let resp: RenewRouteResponse = self.call_rc_typed("renew_route", &req)?;
        Ok(resp.route)
    }

    /// Closes a route by its `route_id` via Runtime Control `close_route`.
    pub fn close_route(
        &self,
        route_id: &str,
        reason: Option<&str>,
    ) -> Result<CloseRouteResponse, Failure> {
        self.begin_use()?;
        let rid = RouteId(
            BoundedText::<1, 128>::new(route_id)
                .map_err(|_| Failure::new(ErrorCode::InvalidParams, "invalid route_id"))?,
        );
        let reason_opt = match reason {
            Some(s) => Some(Reason(
                BoundedText::<0, 512>::new(s)
                    .map_err(|_| Failure::new(ErrorCode::InvalidParams, "invalid reason"))?,
            )),
            None => None,
        };
        let req = CloseRouteRequest { reason: reason_opt, route: rid };
        self.call_rc_typed("close_route", &req)
    }

    /// Releases every prepared call, ends every subscription, releases every route handle, and joins
    /// the service thread before returning (IF l.1956-1961, l.2005). Idempotent: a later close waits for
    /// the first one's end. It does not where the first may wait for it, which is on the first one's own
    /// thread, in an event, end or completion handler, and on the set's service thread.
    ///
    /// Inside an event handler or a subscription's end handler it does not wait for the handler it runs
    /// in. A later close from outside does.
    ///
    /// **Inside a completion handler of one of the set's own calls the first close is refused**, with a
    /// line on standard error, and changes nothing: that call cannot be released there (IF l.2043). Nor can a
    /// route inside an operation on it, a call that re-entered the module for one (IF l.1935). Close the set
    /// from outside. A drop there leaves the close to the instance's `destroy`.
    pub fn close(&self) {
        self.core.close();
    }
}

impl SetCore {
    /// Whether a close has begun.
    fn is_closed(&self) -> bool {
        self.lock_closing().closer.is_some()
    }

    fn lock_closing(&self) -> MutexGuard<'_, Closing> {
        self.closing.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Whether the set's close may be waiting for this thread: for a handler of one of its routes, for a
    /// completion of one of its calls, for an operation that re-entered the module, or for its service
    /// thread. Which set the handler, completion or operation belongs to is not asked: the first close has
    /// taken the routes by then, and `destroy` never runs inside one.
    ///
    /// It asks this instance's uses and this set's service thread, so it is narrower than the thread-wide rule of a
    /// call's release ([`may_be_waited_for`]): a completion can wait for a thread through any set or route.
    fn may_be_waited_for(&self) -> bool {
        ACTIVE_ROUTES.with(Marks::any)
            || is_in_any_completion()
            || self.fail.bindings.in_use()
            || self.service.is_current()
    }

    #[cfg(test)]
    fn waiting_closers(&self) -> usize {
        self.lock_closing().waiting
    }

    /// What this thread is inside that the first close cannot run in, and the rule: it could neither make a
    /// release there nor wait for one. A call is not released in its own completion callback, and a route's
    /// release waits for the operation on it.
    ///
    /// An operation on the Runtime Control binding is not asked. A close releases nothing of that, so the first
    /// one goes on inside it.
    fn inside(&self) -> Option<[&'static str; 2]> {
        if self.releases.completes_here() {
            return Some(["a completion handler of one of its own calls", "INTERFACE l.2043"]);
        }
        let routes = self.routes.lock().unwrap_or_else(|p| p.into_inner());
        let operates = routes.iter().any(|r| r.inner.in_operation());
        operates.then_some(["an operation on one of its own routes", "INTERFACE l.1935"])
    }

    /// [`RouteSet::close`].
    pub(crate) fn close(&self) {
        let me = std::thread::current().id();
        // Asked before the lock: `materialize` takes the two in the other order. It does not change meanwhile.
        let inside = self.inside();
        let first = {
            let mut g = self.lock_closing();
            match (g.closer, inside) {
                (None, Some([place, rule])) => {
                    drop(g);
                    panic::log_line(&format!(
                        "a route set's close inside {place} is refused, and the set stays open ({rule}): close \
                         it from outside"
                    ));
                    return;
                }
                (None, None) => {
                    g.closer = Some(me);
                    true
                }
                (Some(closer), _) => {
                    if !g.done && (closer == me || self.may_be_waited_for()) {
                        return;
                    }
                    #[cfg(test)]
                    {
                        g.waiting += 1;
                    }
                    while !g.done {
                        g = self.closing_done.wait(g).unwrap_or_else(|p| p.into_inner());
                    }
                    false
                }
            }
        };
        if first {
            self.close_first();
        }
        if !self.may_be_waited_for() && self.releases.join_workers() {
            self.fail.bindings.remove_set(self);
        }
    }

    fn close_first(&self) {
        let _first = FirstClose(self);
        // 1. Drain handed-off releases on service thread, then sweep remaining prepared calls.
        self.service.shutdown_and_join();
        self.releases.sweep();
        // 2. Release every materialized route handle (each unsubscribes its subscriptions first
        //    and waits for running handlers & end callbacks).
        let routes: Vec<Route> = {
            let mut g = self.routes.lock().unwrap_or_else(|p| p.into_inner());
            std::mem::take(&mut *g)
        };
        for r in routes {
            r.inner.release_once();
        }
        // 3. Now that all routes have finished `vtable.release`, free every `SubEventCbState`.
        let cb_lists: Vec<Arc<Mutex<Vec<usize>>>> = {
            let mut g = self.sub_cbs_all.lock().unwrap_or_else(|p| p.into_inner());
            std::mem::take(&mut *g)
        };
        for list in cb_lists {
            let addrs: Vec<usize> = {
                let mut g = list.lock().unwrap_or_else(|p| p.into_inner());
                std::mem::take(&mut *g)
            };
            for addr in addrs {
                // SAFETY: allocated by `Box::into_raw(Box::new(SubEventCbState))` and unreachable
                // now that `vtable.release` has returned for every route.
                unsafe { drop(Box::from_raw(addr as *mut SubEventCbState)) };
            }
        }
    }
}

impl Drop for RouteSet {
    fn drop(&mut self) {
        match self.core.inside() {
            // A close would wait for what this is inside.
            Some([place, rule]) if !self.core.is_closed() => panic::log_line(&format!(
                "a route set was dropped inside {place} ({rule}): it stays open until `destroy` closes it"
            )),
            _ => self.core.close(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime_control::logos::runtime_control::{
        InventoryChangedEvent, InventoryCollection,
    };
    use crate::tests::leak;
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicPtr, AtomicUsize};

    #[test]
    fn release_cases_1_to_4_work_without_deadlock_or_leak() {
        static IN_COMPLETION_RELEASED: AtomicBool = AtomicBool::new(false);
        static CASE_1: AtomicU64 = AtomicU64::new(0);
        static RELEASE_COUNT: AtomicUsize = AtomicUsize::new(0);
        static CANCEL_COUNT: AtomicUsize = AtomicUsize::new(0);
        static SUBMIT_COUNT: AtomicUsize = AtomicUsize::new(0);

        struct MockCall {
            cb: LogosAsyncCallbacks,
            complete_inline_on_submit: bool,
        }

        unsafe extern "C" fn m_submit(call: *mut LogosAsyncCall) {
            SUBMIT_COUNT.fetch_add(1, Ordering::SeqCst);
            // SAFETY: mock state allocated in `prepare_mock`.
            let mc = unsafe { &*(*call).state.cast::<MockCall>() };
            if mc.complete_inline_on_submit {
                if let Some(f) = mc.cb.complete {
                    let payload = [0xA0u8];
                    // SAFETY: invoking completion callback with empty owner.
                    unsafe {
                        f(
                            mc.cb.user_data,
                            LogosResult::OK,
                            payload.as_ptr(),
                            payload.len(),
                            LogosResponseOwner::EMPTY,
                        );
                    }
                }
            }
        }

        unsafe extern "C" fn m_cancel(_: *mut LogosAsyncCall) {
            CANCEL_COUNT.fetch_add(1, Ordering::SeqCst);
        }

        unsafe extern "C" fn m_release(call: *mut LogosAsyncCall) {
            // Case 1 witness: release MUST NEVER run while inside its own completion callback!
            if is_in_completion(CASE_1.load(Ordering::SeqCst)) {
                IN_COMPLETION_RELEASED.store(true, Ordering::SeqCst);
            }
            RELEASE_COUNT.fetch_add(1, Ordering::SeqCst);
            // SAFETY: freeing mock state once.
            unsafe { drop(Box::from_raw((*call).state.cast::<MockCall>())) };
        }

        static M_VT: LogosAsyncCallVtable = LogosAsyncCallVtable {
            abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
            struct_size: size_of::<LogosAsyncCallVtable>(),
            submit: Some(m_submit),
            cancel: Some(m_cancel),
            release: Some(m_release),
        };

        IN_COMPLETION_RELEASED.store(false, Ordering::SeqCst);
        RELEASE_COUNT.store(0, Ordering::SeqCst);
        CANCEL_COUNT.store(0, Ordering::SeqCst);
        SUBMIT_COUNT.store(0, Ordering::SeqCst);

        let svc = Arc::new(ServiceThread::new("cases"));
        let rels = Arc::new(ReleaseSet::new());
        let svc_ho = Arc::clone(&svc);
        let ho: HandoffFn = Arc::new(move |t| svc_ho.post(t).is_ok());

        // Case 1: drop/release inside completion callback (simulating in-place-polling executor!).
        let holder: Arc<Mutex<Option<PreparedCall>>> = Arc::new(Mutex::new(None));
        let holder_cb = Arc::clone(&holder);
        let preparing = rels.prepare().unwrap();
        let id1 = preparing.id;
        CASE_1.store(id1, Ordering::SeqCst);
        let callback = CallbackState::new(CompletionBox {
            fail: Arc::new(FailState::new()),
            call_id: id1,
            on_done: Some(OnDone::Handler(Box::new(move |_res| {
                // Dropping the PreparedCall INSIDE its own completion must hand off release!
                let _ = holder_cb.lock().unwrap().take();
            }))),
        });
        let raw1 = LogosAsyncCall {
            vtable: &M_VT,
            state: Box::into_raw(Box::new(MockCall {
                cb: LogosAsyncCallbacks {
                    abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
                    struct_size: size_of::<LogosAsyncCallbacks>(),
                    complete: Some(consumer_complete_trampoline),
                    user_data: callback.user_data(),
                },
                complete_inline_on_submit: true,
            }))
            .cast::<c_void>(),
        };
        preparing.register(raw1, &mut Some(callback)).unwrap();
        let pc1 = PreparedCall {
            inner: Arc::new(PreparedCallInner {
                call_id: id1,
                releases: Arc::clone(&rels),
                handoff: Arc::clone(&ho),
                released: AtomicBool::new(false),
            }),
        };
        *holder.lock().unwrap() = Some(pc1);
        // Submit (triggers inline completion -> drops PreparedCall inside completion -> hands off!).
        rels.submit_id(id1);

        // Case 3 & 4: forgotten call + cancel -> swept cleanly by `ReleaseSet::sweep()`.
        let preparing = rels.prepare().unwrap();
        let id2 = preparing.id;
        let raw2 = LogosAsyncCall {
            vtable: &M_VT,
            state: Box::into_raw(Box::new(MockCall {
                cb: LogosAsyncCallbacks {
                    abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
                    struct_size: size_of::<LogosAsyncCallbacks>(),
                    complete: None,
                    user_data: std::ptr::null_mut(),
                },
                complete_inline_on_submit: false,
            }))
            .cast::<c_void>(),
        };
        preparing.register(raw2, &mut Some(CallbackState::new(()))).unwrap();
        let pc2 = PreparedCall {
            inner: Arc::new(PreparedCallInner {
                call_id: id2,
                releases: Arc::clone(&rels),
                handoff: Arc::clone(&ho),
                released: AtomicBool::new(false),
            }),
        };
        pc2.cancel();
        leak(pc2);

        svc.shutdown_and_join();
        rels.sweep();

        assert!(
            !IN_COMPLETION_RELEASED.load(Ordering::SeqCst),
            "Case 1 violated: released inside completion"
        );
        assert_eq!(
            RELEASE_COUNT.load(Ordering::SeqCst),
            2,
            "both Case 1 and Case 3 calls must be released"
        );
        assert_eq!(CANCEL_COUNT.load(Ordering::SeqCst), 1);
    }

    type InSubscribe = Box<dyn Fn(LogosSubscriptionId) + Send>;

    // One route handle's Runtime side, which counts operations that overlap.
    struct MockRoute {
        in_use: AtomicUsize,
        overlaps: AtomicUsize,
        operations: AtomicUsize,
        released: AtomicUsize,
        /// The events that `subscribe` delivers before it returns.
        early_events: AtomicUsize,
        /// `subscribe` answers the identifier 0.
        zero_ids: AtomicBool,
        /// What `subscribe` runs with the identifier before it returns.
        in_subscribe: Mutex<Option<InSubscribe>>,
        /// What `unsubscribe` runs before it answers, and the failures it answers first.
        in_unsubscribe: Mutex<Option<Box<dyn Fn() + Send>>>,
        unsubscribe_failures: AtomicUsize,
        /// What `unsubscribe` was called with.
        unsubscribed: Mutex<Vec<LogosSubscriptionId>>,
        /// `subscribe` is refused.
        refuses_subscribe: AtomicBool,
        /// What a call runs while it is in progress, and what the release runs.
        in_call: Box<dyn Fn() + Send + Sync>,
        in_release: Mutex<Option<Box<dyn FnOnce() + Send>>>,
        prepares: MockPrepares,
        /// The route's state, which the Runtime has until the release.
        observer: AtomicPtr<c_void>,
    }

    impl MockRoute {
        fn during(&self, f: impl FnOnce()) {
            if self.in_use.fetch_add(1, Ordering::SeqCst) > 0 {
                self.overlaps.fetch_add(1, Ordering::SeqCst);
            }
            self.operations.fetch_add(1, Ordering::SeqCst);
            f();
            self.in_use.fetch_sub(1, Ordering::SeqCst);
        }
    }

    unsafe fn mock(route: *mut LogosRouteHandle) -> &'static MockRoute {
        // SAFETY: the handle's state is the test's leaked `MockRoute`.
        unsafe { &*(*route).state.cast::<MockRoute>() }
    }

    fn refused() -> LogosResult {
        LogosResult { code: ErrorCode::NotReady.raw(), ..LogosResult::OK }
    }

    fn pause() {
        std::thread::sleep(std::time::Duration::from_micros(50));
    }

    unsafe extern "C" fn mock_call(
        route: *mut LogosRouteHandle,
        _: *const c_char,
        _: *const u8,
        _: usize,
        out: *mut *mut u8,
        out_len: *mut usize,
    ) -> LogosResult {
        // SAFETY: a test's handle, and the SDK's output pointers.
        unsafe {
            let m = mock(route);
            m.during(&m.in_call);
            *out = Box::into_raw(Box::new([0xA0u8])).cast();
            *out_len = 1;
        }
        LogosResult::OK
    }

    unsafe extern "C" fn mock_release_response(route: *mut LogosRouteHandle, p: *mut u8, _: usize) {
        // SAFETY: a test's handle, and the response `mock_call` made.
        unsafe {
            mock(route).during(pause);
            drop(Box::from_raw(p.cast::<[u8; 1]>()));
        }
    }

    unsafe extern "C" fn mock_subscribe(
        route: *mut LogosRouteHandle,
        _: *const c_char,
        handler: Option<crate::abi::LogosEventHandler>,
        user_data: *mut c_void,
        out: *mut LogosSubscriptionId,
    ) -> LogosResult {
        // SAFETY: a test's handle, and the SDK's output pointer.
        unsafe {
            let m = mock(route);
            m.during(pause);
            let early = m.early_events.load(Ordering::SeqCst);
            for _ in 0..early {
                handler.unwrap()(c"a.b_event".as_ptr(), [0xA0u8].as_ptr(), 1, user_data);
            }
            if early > 0 {
                // Time for a worker that would not wait for the id.
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            *out = match m.zero_ids.load(Ordering::SeqCst) {
                true => 0,
                false => NEXT_HANDLE_ID.fetch_add(1, Ordering::Relaxed),
            };
            if let Some(f) = &*m.in_subscribe.lock().unwrap() {
                f(*out);
            }
            if m.refuses_subscribe.load(Ordering::SeqCst) {
                return refused();
            }
        }
        LogosResult::OK
    }

    unsafe extern "C" fn mock_unsubscribe(
        route: *mut LogosRouteHandle,
        id: LogosSubscriptionId,
    ) -> LogosResult {
        // SAFETY: a test's handle.
        let m = unsafe { mock(route) };
        m.during(pause);
        m.unsubscribed.lock().unwrap().push(id);
        if let Some(f) = &*m.in_unsubscribe.lock().unwrap() {
            f();
        }
        let left = m.unsubscribe_failures.load(Ordering::SeqCst);
        m.unsubscribe_failures.store(left.saturating_sub(1), Ordering::SeqCst);
        if left > 0 { refused() } else { LogosResult::OK }
    }

    unsafe extern "C" fn mock_release(route: *mut LogosRouteHandle) {
        // SAFETY: a test's handle.
        let m = unsafe { mock(route) };
        m.during(pause);
        if let Some(f) = m.in_release.lock().unwrap().take() {
            f();
        }
        m.observer.store(std::ptr::null_mut(), Ordering::SeqCst);
        m.released.fetch_add(1, Ordering::SeqCst);
    }

    unsafe extern "C" fn mock_prepare(
        route: *mut LogosRouteHandle,
        _: *const c_char,
        _: *const u8,
        _: usize,
        _: *const LogosAsyncOptions,
        callbacks: *const LogosAsyncCallbacks,
        out: *mut LogosAsyncCall,
    ) -> LogosResult {
        // SAFETY: a test's handle.
        let m = unsafe { mock(route) };
        m.during(pause);
        // SAFETY: the SDK's pointers.
        unsafe { m.prepares.prepare(callbacks, out) }
    }

    unsafe extern "C" fn mock_observe_end(
        route: *mut LogosRouteHandle,
        _: Option<crate::abi::LogosRouteEndHandler>,
        user_data: *mut c_void,
    ) -> LogosResult {
        // SAFETY: a test's handle.
        unsafe { mock(route) }.observer.store(user_data, Ordering::SeqCst);
        LogosResult::OK
    }

    unsafe extern "C" fn mock_observe_subscription_end(
        _: *mut LogosRouteHandle,
        _: Option<crate::abi::LogosSubscriptionEndHandler>,
        _: *mut c_void,
    ) -> LogosResult {
        LogosResult::OK
    }

    static MOCK_ROUTE: LogosRouteVtable = LogosRouteVtable {
        abi_version: LOGOS_ROUTE_VTABLE_ABI_VERSION,
        struct_size: size_of::<LogosRouteVtable>(),
        call: Some(mock_call),
        release_response: Some(mock_release_response),
        subscribe: Some(mock_subscribe),
        unsubscribe: Some(mock_unsubscribe),
        release: Some(mock_release),
        prepare_call: Some(mock_prepare),
        observe_end: Some(mock_observe_end),
        observe_subscription_end: Some(mock_observe_subscription_end),
    };

    /// A route without a set. Its handlers' states are freed after its release, as a set's close does.
    fn new_route(handle: LogosRouteHandle, on_end: Option<RouteEndCallback>) -> Route {
        struct States(Arc<Mutex<Vec<usize>>>);
        impl Drop for States {
            fn drop(&mut self) {
                for addr in self.0.lock().unwrap().drain(..) {
                    // SAFETY: made by `Box::into_raw`, and the route is released.
                    unsafe { drop(Box::from_raw(addr as *mut SubEventCbState)) };
                }
            }
        }
        let sub_cbs = Arc::<Mutex<Vec<usize>>>::default();
        let states = States(Arc::clone(&sub_cbs));
        // `RouteInner`'s drop releases the route before this is dropped.
        let handoff: HandoffFn = Arc::new(move |_| {
            let _states = &states;
            false
        });
        let (releases, fail) = (Arc::new(ReleaseSet::new()), Arc::new(FailState::new()));
        let inner = RouteInner::new(handle, releases, handoff, fail, on_end);
        Route { inner: Arc::new(inner), sub_cbs }
    }

    fn mock_route(in_call: impl Fn() + Send + Sync + 'static) -> (Route, &'static MockRoute) {
        let (handle, m) = mock_handle(in_call);
        (new_route(handle, None), m)
    }

    fn mock_handle(
        in_call: impl Fn() + Send + Sync + 'static,
    ) -> (LogosRouteHandle, &'static MockRoute) {
        let m: &'static MockRoute = leak(MockRoute {
            in_use: AtomicUsize::new(0),
            overlaps: AtomicUsize::new(0),
            operations: AtomicUsize::new(0),
            released: AtomicUsize::new(0),
            early_events: AtomicUsize::new(0),
            zero_ids: AtomicBool::new(false),
            in_subscribe: Mutex::default(),
            in_unsubscribe: Mutex::default(),
            unsubscribe_failures: AtomicUsize::new(0),
            unsubscribed: Mutex::default(),
            refuses_subscribe: AtomicBool::new(false),
            in_call: Box::new(in_call),
            in_release: Mutex::default(),
            prepares: MockPrepares::default(),
            observer: AtomicPtr::default(),
        });
        let handle = LogosRouteHandle {
            vtable: &MOCK_ROUTE,
            state: (&raw const *m).cast_mut().cast::<c_void>(),
        };
        (handle, m)
    }

    const HUNG: std::time::Duration = std::time::Duration::from_secs(10);

    /// [SPEC INTERFACE §2.8] "A caller MUST externally serialize operations on one route handle."
    #[test]
    fn operations_on_one_route_are_serialized() {
        let (route, m) = mock_route(pause);
        let threads: Vec<_> = (0..4)
            .map(|_| {
                let route = route.clone();
                std::thread::spawn(move || {
                    for _ in 0..50 {
                        assert_eq!(route.call_raw("ping", &[0xA0]), Ok(vec![0xA0]));
                        let r = route.prepare_raw("ping", &[0xA0], None, false, |_| {});
                        assert_eq!(r.unwrap_err().code(), ErrorCode::NotReady);
                        let s = route.subscribe_raw(c"a.b_event", Box::new(|_| {}), None);
                        s.unwrap().unsubscribe().unwrap();
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        route.release();
        // A call is two operations: the call, and its response's release.
        assert_eq!(m.operations.load(Ordering::SeqCst), 4 * 50 * 5 + 1);
        assert_eq!(m.overlaps.load(Ordering::SeqCst), 0);
        assert_eq!(m.released.load(Ordering::SeqCst), 1);
    }

    /// [SPEC INTERFACE §2.8] "Operations through distinct route handles MAY execute concurrently."
    #[test]
    fn distinct_routes_are_concurrent() {
        let both = Arc::new(std::sync::Barrier::new(2));
        let (tx, rx) = std::sync::mpsc::channel();
        for _ in 0..2 {
            let (both, tx) = (Arc::clone(&both), tx.clone());
            std::thread::spawn(move || {
                let (route, _) = mock_route(move || {
                    both.wait();
                });
                tx.send(route.call_raw("ping", &[0xA0])).unwrap();
            });
        }
        for _ in 0..2 {
            assert_eq!(
                rx.recv_timeout(HUNG),
                Ok(Ok(vec![0xA0])),
                "the calls waited for each other"
            );
        }
    }

    /// A release waits for the call in progress, and an operation that waits for it is refused.
    /// Every releaser returns after the handle is gone.
    #[test]
    fn release_does_not_race_a_call() {
        let (entered_tx, entered) = std::sync::mpsc::channel();
        let gate = Arc::new((Mutex::new(false), Condvar::new()));
        let g = Arc::clone(&gate);
        let (route, m) = mock_route(move || {
            entered_tx.send(()).unwrap();
            let mut open = g.0.lock().unwrap();
            while !*open {
                open = g.1.wait(open).unwrap();
            }
        });
        let spawn = |f: fn(&Route) -> Option<ErrorCode>| {
            let (tx, rx) = std::sync::mpsc::channel();
            let route = route.clone();
            std::thread::spawn(move || tx.send((f(&route), m.released.load(Ordering::SeqCst))));
            rx
        };
        let call: fn(&Route) -> Option<ErrorCode> =
            |r| r.call_raw("ping", &[0xA0]).err().map(|f| f.code());
        let release: fn(&Route) -> Option<ErrorCode> = |r| {
            r.release();
            None
        };
        let first = spawn(call);
        entered.recv_timeout(HUNG).unwrap();
        let waiting = spawn(call);
        std::thread::sleep(std::time::Duration::from_millis(50));
        let releases = [spawn(release), spawn(release)];
        assert_eq!(waiting.recv_timeout(HUNG), Ok((Some(ErrorCode::NotReady), 0)));
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(releases.iter().all(|r| r.try_recv().is_err()), "released during a call");
        *gate.0.lock().unwrap() = true;
        gate.1.notify_all();
        assert_eq!(first.recv_timeout(HUNG).unwrap().0, None);
        for r in releases {
            assert_eq!(r.recv_timeout(HUNG), Ok((None, 1)));
        }
        assert_eq!(m.overlaps.load(Ordering::SeqCst), 0);
    }

    /// A call that re-enters the module on its own thread cannot wait for itself: an operation on
    /// the same handle is refused there, and a release is handed off.
    #[test]
    fn a_route_re_entered_by_its_call_refuses() {
        let cell: Arc<Mutex<Option<Route>>> = Arc::default();
        let c = Arc::clone(&cell);
        let (route, m) = mock_route(move || {
            let route = c.lock().unwrap().take().unwrap();
            assert_eq!(route.call_raw("ping", &[]).unwrap_err().code(), ErrorCode::NotReady);
            route.release();
        });
        *cell.lock().unwrap() = Some(route.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || tx.send(route.call_raw("ping", &[0xA0])));
        assert_eq!(rx.recv_timeout(HUNG), Ok(Ok(vec![0xA0])), "the call waited for itself");
        assert_eq!(m.overlaps.load(Ordering::SeqCst), 0);
    }

    /// The worker starts before `subscribe`: its failure leaves no subscription behind. Nor does a
    /// worker deliver an event before the subscription has its id.
    #[test]
    fn a_subscriptions_worker_starts_first() {
        let (route, m) = mock_route(|| {});
        crate::threads::fail_start(1);
        let f = route.subscribe_raw(c"a.b_event", Box::new(|_| {}), None).unwrap_err();
        assert_eq!(f.code(), ErrorCode::Module);
        assert_eq!(m.operations.load(Ordering::SeqCst), 0, "subscribed without a worker");

        m.early_events.store(1, Ordering::SeqCst);
        let (tx, rx) = std::sync::mpsc::channel();
        // SAFETY: the subscription outlives its handler.
        let on_event: EventCallback =
            Box::new(move |_| tx.send(unsafe { &*ACTIVE_SUB.with(Cell::get) }.id()).unwrap());
        let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        assert_eq!(rx.recv_timeout(HUNG), Ok(sub.id()));
    }

    /// [SPEC INTERFACE §2.8] A handler may unsubscribe its own subscription, and nothing else on its
    /// route. Two handlers that ended each other's would wait for each other.
    #[test]
    fn a_handler_unsubscribes_only_its_own_subscription() {
        type Subs = Arc<Mutex<Vec<Subscription>>>;
        let subs: Subs = Arc::default();
        let (tx, rx) = std::sync::mpsc::channel();
        let code = |r: Result<(), Failure>| r.map_err(|f| f.code());
        let (s, t) = (Arc::clone(&subs), tx.clone());
        let on_end: RouteEndCallback = Box::new(move |_| {
            t.send(s.lock().unwrap().iter().map(|s| code(s.unsubscribe())).collect()).unwrap();
        });
        let (handle, m) = mock_handle(|| {});
        let route = new_route(handle, Some(on_end));
        let s = Arc::clone(&subs);
        let on_event: EventCallback = Box::new(move |_| {
            let subs = s.lock().unwrap().clone();
            // The other one first.
            let answers: Vec<_> = subs.iter().rev().map(|s| code(s.unsubscribe())).collect();
            tx.send(answers).unwrap();
        });
        let own = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        let other = route.subscribe_raw(c"a.b_event", Box::new(|_| {}), None).unwrap();
        subs.lock().unwrap().extend([own.clone(), other.clone()]);

        let refused = Err(ErrorCode::NotReady);
        let st = RouteCbState { route_id: route.inner.id, inner: Arc::downgrade(&route.inner) };
        // SAFETY: the call's user data is `st`.
        unsafe {
            route_end_trampoline(ErrorCode::NotReady.raw(), (&raw const st).cast_mut().cast())
        };
        assert_eq!(rx.recv_timeout(HUNG), Ok(vec![refused, refused]), "the route's end handler");
        own.inner.push_event(vec![0xA0]);
        assert_eq!(rx.recv_timeout(HUNG), Ok(vec![refused, Ok(())]), "an event handler");
        assert_eq!(m.operations.load(Ordering::SeqCst), 3, "subscribed twice, unsubscribed once");
        assert_eq!(other.unsubscribe(), Ok(()));
        assert_eq!(m.operations.load(Ordering::SeqCst), 4);
        subs.lock().unwrap().clear();
    }

    /// [SPEC INTERFACE l.1934-1940] A handler is still running while another route's end handler runs inside
    /// it: its own route is refused there too, and after it.
    #[test]
    fn a_nested_handler_hides_no_route() {
        let (tx, rx) = std::sync::mpsc::channel();
        let outer: Arc<Mutex<Option<Route>>> = Arc::default();
        let o = Arc::clone(&outer);
        let calls = move || {
            let route = o.lock().unwrap().clone().unwrap();
            let answer = route.call_raw("ping", &[0xA0]);
            tx.send(answer.map_err(|f| f.code())).unwrap();
        };
        let in_end = calls.clone();
        let nested = new_route(mock_handle(|| {}).0, Some(Box::new(move |_| in_end())));
        let st = RouteCbState { route_id: nested.inner.id, inner: Arc::downgrade(&nested.inner) };
        let on_event: EventCallback = Box::new(move |_| {
            // SAFETY: the call's user data is `st`.
            unsafe {
                route_end_trampoline(ErrorCode::NotReady.raw(), (&raw const st).cast_mut().cast());
            }
            calls();
        });
        let (route, _) = mock_route(|| {});
        *outer.lock().unwrap() = Some(route.clone());
        let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        sub.inner.push_event(vec![0xA0]);
        assert_eq!(rx.recv_timeout(HUNG), Ok(Err(ErrorCode::NotReady)), "in the nested handler");
        assert_eq!(rx.recv_timeout(HUNG), Ok(Err(ErrorCode::NotReady)), "after it");
        sub.unsubscribe().unwrap();
        assert_eq!(route.call_raw("ping", &[0xA0]), Ok(vec![0xA0]));
        // The route has the handler, and the handler has the route.
        *outer.lock().unwrap() = None;
    }

    /// [SPEC INTERFACE §2.5] `subscribe` writes "an identifier scoped to that route": 0 is one, and
    /// another subscription may have an equal one.
    #[test]
    fn a_subscription_identifier_may_be_zero() {
        let (tx, rx) = std::sync::mpsc::channel();
        let zero_route = || {
            let t = tx.clone();
            let on_end: RouteEndCallback = Box::new(move |_| t.send(None).unwrap());
            let (handle, m) = mock_handle(|| {});
            m.zero_ids.store(true, Ordering::SeqCst);
            (new_route(handle, Some(on_end)), m)
        };
        let (route, m) = zero_route();
        let unsubscribed = || m.unsubscribed.lock().unwrap().len();
        let ends = || {
            let (tx, rx) = std::sync::mpsc::channel();
            let on_end: SubscriptionEndCallback = Box::new(move |code| tx.send(code).unwrap());
            (Some(on_end), rx)
        };

        // It delivers, and is unsubscribed.
        let t = tx.clone();
        let on_event: EventCallback = Box::new(move |bytes| t.send(Some(bytes)).unwrap());
        let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        assert_eq!(sub.id(), 0);
        sub.inner.push_event(vec![0xA0]);
        assert_eq!(rx.recv_timeout(HUNG), Ok(Some(vec![0xA0])));
        assert_eq!(sub.unsubscribe(), Ok(()));
        assert_eq!(unsubscribed(), 1, "unsubscribed at the Runtime");

        // It reports its end.
        let (on_end, ended) = ends();
        let sub = route.subscribe_raw(c"a.b_event", Box::new(|_| {}), on_end).unwrap();
        let st = RouteCbState { route_id: route.inner.id, inner: Arc::downgrade(&route.inner) };
        let user_data = (&raw const st).cast_mut().cast::<c_void>();
        // SAFETY: the call's user data is `st`.
        unsafe { route_sub_end_trampoline(0, ErrorCode::Transport.raw(), user_data) };
        assert_eq!(ended.recv_timeout(HUNG), Ok(ErrorCode::Transport));
        assert_eq!(sub.unsubscribe(), Ok(()));
        assert_eq!(unsubscribed(), 2);

        // Its own handler ends it, and no other subscription with that identifier on the route.
        let cell: Arc<Mutex<Vec<Subscription>>> = Arc::default();
        let (answers_tx, answers) = std::sync::mpsc::channel();
        let c = Arc::clone(&cell);
        let on_event: EventCallback = Box::new(move |_| {
            let subs = c.lock().unwrap().clone();
            let codes = subs.iter().map(|s| s.unsubscribe().map_err(|f| f.code()));
            answers_tx.send(codes.collect::<Vec<_>>()).unwrap();
        });
        let own = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        let same = route.subscribe_raw(c"a.b_event", Box::new(|_| {}), None).unwrap();
        cell.lock().unwrap().extend([same.clone(), own.clone()]);
        own.inner.push_event(vec![0xA0]);
        let refused = Err(ErrorCode::NotReady);
        assert_eq!(answers.recv_timeout(HUNG), Ok(vec![refused, Ok(())]));
        assert_eq!(unsubscribed(), 3);
        cell.lock().unwrap().clear();
        assert_eq!(same.unsubscribe(), Ok(()));
        assert_eq!(unsubscribed(), 4);

        // For a handler of another route's it is no handler of its own either: it waits for the
        // handler that runs.
        let (other_route, o) = zero_route();
        let (entered_tx, entered) = std::sync::mpsc::channel();
        let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
        let gate = Mutex::new(gate);
        let on_event: EventCallback = Box::new(move |_| {
            entered_tx.send(()).unwrap();
            gate.lock().unwrap().recv_timeout(HUNG).unwrap();
        });
        let other = other_route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        other.inner.push_event(vec![0xA0]);
        entered.recv_timeout(HUNG).unwrap();
        let (codes_tx, codes) = std::sync::mpsc::channel();
        let s = other.clone();
        let on_event: EventCallback =
            Box::new(move |_| codes_tx.send(s.unsubscribe().map_err(|f| f.code())).unwrap());
        let from = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        from.inner.push_event(vec![0xA0]);
        assert!(codes.recv_timeout(std::time::Duration::from_millis(100)).is_err(), "did not wait");
        gate_tx.send(()).unwrap();
        assert_eq!(codes.recv_timeout(HUNG), Ok(Ok(())));
        assert_eq!(*o.unsubscribed.lock().unwrap(), [0]);
        assert_eq!(from.unsubscribe(), Ok(()));
        assert_eq!(unsubscribed(), 5);

        // It is unsubscribed past its bound.
        let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
        let gate = Mutex::new(gate);
        let on_event: EventCallback =
            Box::new(move |_| gate.lock().unwrap().recv_timeout(HUNG).unwrap());
        let (on_end, ended) = ends();
        let sub = route.subscribe_raw_bounded(c"a.b_event", 1, on_event, on_end).unwrap();
        for _ in 0..3 {
            sub.inner.push_event(vec![0xA0]);
        }
        for _ in 0..2 {
            let _ = gate_tx.send(());
        }
        assert_eq!(ended.recv_timeout(HUNG), Ok(ErrorCode::Module));
        assert_eq!(unsubscribed(), 6, "unsubscribed past its bound");
        assert_eq!(*m.unsubscribed.lock().unwrap(), [0; 6]);
    }

    /// [G339] A subscription that passes its bound before `subscribe` has returned is ended, and
    /// unsubscribed at the Runtime, as one that passes it later.
    #[test]
    fn a_bound_passed_inside_subscribe_unsubscribes() {
        for zero_ids in [false, true] {
            let (route, m) = mock_route(|| {});
            m.zero_ids.store(zero_ids, Ordering::SeqCst);
            m.early_events.store(3, Ordering::SeqCst);
            let seen = Arc::new(AtomicUsize::new(0));
            let s = Arc::clone(&seen);
            let on_event: EventCallback = Box::new(move |_| {
                s.fetch_add(1, Ordering::SeqCst);
            });
            let (tx, ended) = std::sync::mpsc::channel();
            let on_end: SubscriptionEndCallback = Box::new(move |code| tx.send(code).unwrap());
            let sub = route.subscribe_raw_bounded(c"a.b_event", 1, on_event, Some(on_end)).unwrap();
            assert_eq!(ended.recv_timeout(HUNG), Ok(ErrorCode::Module));
            assert_eq!(seen.load(Ordering::SeqCst), 1, "what the bound admitted");
            assert_eq!(*m.unsubscribed.lock().unwrap(), [sub.id()]);
        }
    }

    /// [G339, SPEC INTERFACE §2.5] "A binding MUST NOT discard an individual event admitted to an
    /// active subscription; it delivers every such event in order or ends the subscription." A typed
    /// event that does not decode cannot be delivered, so it ends it.
    #[test]
    #[cfg_attr(miri, ignore = "Miri has no processes")]
    fn an_event_that_does_not_decode_ends_its_subscription() {
        const SECRET: &[u8] = b"\x6Ca-planted-ev";
        const CHILD: &str = "LCN_UNDECODABLE_EVENT_CHILD";
        const NAME: &str = "an_event_that_does_not_decode_ends_its_subscription";
        if std::env::var_os(CHILD).is_none() {
            // What it leaves on standard error is read from a child process.
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", &format!("consumer::tests::{NAME}"), "--nocapture"])
                .env(CHILD, "1")
                .output()
                .unwrap();
            let err = String::from_utf8_lossy(&out.stderr);
            assert!(out.status.success(), "{err}");
            let line = "logos-sdk: the event logos.runtime_control.inventory_changed_event does not \
                        decode: its subscription ends";
            assert!(!err.contains("a-planted"), "the payload is on standard error: {err}");
            let lines: Vec<_> = err.lines().filter(|l| l.starts_with("logos-sdk")).collect();
            assert_eq!(lines, [line; 5], "one line for each subscription that ended");
            return;
        }

        let good =
            || typed::to_cbor(&InventoryChangedEvent { collection: InventoryCollection::Modules });
        type Runs = std::sync::mpsc::Receiver<()>;
        type Ends = std::sync::mpsc::Receiver<ErrorCode>;
        // `queue` is in the queue before the worker looks at it.
        let subscribe =
            |route: &Route, queue: &[Vec<u8>], own: bool| -> (Subscription, Runs, Ends) {
                let (tx, runs) = std::sync::mpsc::channel();
                let (end_tx, ends) = std::sync::mpsc::channel();
                let cell: Arc<Mutex<Option<Subscription>>> = Arc::default();
                let c = Arc::clone(&cell);
                let on_event = move |_: InventoryChangedEvent| {
                    tx.send(()).unwrap();
                    if own {
                        c.lock().unwrap().take().unwrap().unsubscribe().unwrap();
                    }
                };
                let on_end: SubscriptionEndCallback =
                    Box::new(move |code| end_tx.send(code).unwrap());
                let sub = route.subscribe(on_event, Some(on_end)).unwrap();
                *cell.lock().unwrap() = Some(sub.clone());
                sub.inner.queue.lock().unwrap().events.extend(queue.iter().cloned());
                sub.inner.cv.notify_all();
                (sub, runs, ends)
            };
        let quiet = std::time::Duration::from_millis(100);
        let unsubscribed = |m: &MockRoute| m.unsubscribed.lock().unwrap().clone();

        // Not CBOR, no event's map, and no bytes. One that decodes is behind it, and one is before
        // the last.
        for (bad, before) in [(&[0xFFu8][..], 0), (SECRET, 0), (&[], 0), (SECRET, 1)] {
            let (route, m) = mock_route(|| {});
            let mut queue = vec![good(); before];
            queue.extend([bad.to_vec(), good()]);
            let (sub, runs, ends) = subscribe(&route, &queue, false);
            assert_eq!(ends.recv_timeout(HUNG), Ok(ErrorCode::Module));
            assert_eq!(unsubscribed(m), [sub.id()], "unsubscribed at the Runtime");
            sub.inner.push_event(good());
            assert!(sub.inner.queue.lock().unwrap().events.is_empty(), "still accepts events");
            assert_eq!(sub.unsubscribe(), Ok(()));
            route.release();
            assert_eq!(runs.try_iter().count(), before, "only what came before it is delivered");
            assert_eq!(ends.try_iter().count(), 0, "ended once");
            assert_eq!(unsubscribed(m), [sub.id()], "unsubscribed once");
        }

        // After the author's own unsubscription there is nothing to end.
        let (route, m) = mock_route(|| {});
        let (sub, runs, ends) = subscribe(&route, &[good(), SECRET.to_vec()], true);
        assert_eq!(runs.recv_timeout(HUNG), Ok(()));
        assert!(ends.recv_timeout(quiet).is_err(), "ended after the author's unsubscription");
        route.release();
        assert_eq!(unsubscribed(m), [sub.id()]);
        assert_eq!(ends.try_iter().count(), 0);

        // Nor once it has begun, when the worker got to the event first. If the Runtime refuses it, the
        // subscription is still the author's and has lost an event, so it ends.
        for fails in [0, 1] {
            let (route, m) = mock_route(|| {});
            m.unsubscribe_failures.store(fails, Ordering::SeqCst);
            let (sub, _runs, ends) = subscribe(&route, &[], false);
            let s = sub.clone();
            *m.in_unsubscribe.lock().unwrap() = Some(Box::new(move || {
                let queue = || s.inner.queue.lock().unwrap();
                if s.inner.queue.lock().unwrap().closed {
                    return;
                }
                queue().events.push_back(SECRET.to_vec());
                s.inner.cv.notify_all();
                while !queue().events.is_empty() {
                    std::thread::yield_now();
                }
                // Time for a worker that would not wait for the answer.
                let until = std::time::Instant::now() + quiet;
                while !queue().closed && std::time::Instant::now() < until {
                    std::thread::yield_now();
                }
            }));
            let answer = sub.unsubscribe().map_err(|f| f.code());
            *m.in_unsubscribe.lock().unwrap() = None;
            if fails > 0 {
                assert_eq!(answer, Err(ErrorCode::NotReady));
                assert_eq!(
                    ends.recv_timeout(HUNG),
                    Ok(ErrorCode::Module),
                    "lost an event silently"
                );
                assert_eq!(unsubscribed(m), [sub.id(); 2], "unsubscribed at the Runtime");
            } else {
                assert_eq!(answer, Ok(()));
                assert!(ends.recv_timeout(quiet).is_err(), "ended by the author's unsubscription");
                assert_eq!(unsubscribed(m), [sub.id()]);
            }
            route.release();
            assert_eq!(ends.try_iter().count(), 0);
        }

        // A failed instance starts no handler, so it decodes nothing.
        let (route, _) = mock_route(|| {});
        route.inner.fail.fail("failed".to_owned());
        let (_sub, runs, ends) = subscribe(&route, &[SECRET.to_vec()], false);
        assert!(ends.recv_timeout(quiet).is_err(), "ended on a failed instance");
        route.release();
        assert_eq!((runs.try_iter().count(), ends.try_iter().count()), (0, 0));

        // A raw subscription gets the bytes as they are.
        let (route, m) = mock_route(|| {});
        let (tx, raw) = std::sync::mpsc::channel();
        let on_event: EventCallback = Box::new(move |bytes| tx.send(bytes).unwrap());
        let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        for bytes in [SECRET, &[], &[0xA0]] {
            sub.inner.push_event(bytes.to_vec());
            assert_eq!(raw.recv_timeout(HUNG), Ok(bytes.to_vec()));
        }
        assert_eq!(unsubscribed(m), []);
    }

    /// [SPEC INTERFACE §2.5] "Deactivation of the subscription discards its queued deliveries" (l.1408):
    /// those in the SDK's queue too.
    #[test]
    fn an_unsubscription_discards_the_queue() {
        for own in [true, false] {
            let (route, m) = mock_route(|| {});
            let cell: Arc<Mutex<Option<Subscription>>> = Arc::default();
            let (entered_tx, entered) = std::sync::mpsc::channel();
            let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
            let (c, gate) = (Arc::clone(&cell), Mutex::new(gate));
            let on_event: EventCallback = Box::new(move |_| {
                entered_tx.send(()).unwrap();
                if own {
                    c.lock().unwrap().as_ref().unwrap().unsubscribe().unwrap();
                } else {
                    let _ = gate.lock().unwrap().recv_timeout(HUNG);
                }
            });
            let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
            *cell.lock().unwrap() = Some(sub.clone());
            sub.inner.queue.lock().unwrap().events.extend(vec![vec![0xA0]; 3]);
            sub.inner.cv.notify_all();
            entered.recv_timeout(HUNG).unwrap();
            if own {
                // No release before the worker has ended by itself: one would empty the queue.
                sub.inner.worker.join();
            } else {
                let s = sub.clone();
                let unsubscribes = std::thread::spawn(move || s.unsubscribe());
                while !sub.inner.queue.lock().unwrap().closed {
                    std::thread::yield_now();
                }
                drop(gate_tx);
                assert_eq!(unsubscribes.join().unwrap(), Ok(()));
            }
            assert_eq!(entered.try_iter().count(), 0, "a handler began after the unsubscription");
            assert_eq!(*m.unsubscribed.lock().unwrap(), [sub.id()]);
            cell.lock().unwrap().take();
            route.release();
        }
    }

    /// [IMPL] The SDK's promise to the author: a subscription that is still theirs loses no event without
    /// an end. After a failed unsubscription nothing has changed, and the next one asks the Runtime again.
    #[test]
    fn a_failed_unsubscription_changes_nothing() {
        let code = |r: Result<(), Failure>| r.map_err(|f| f.code());
        // Another thread's, while the handler runs and an event waits.
        let (route, m) = mock_route(|| {});
        m.unsubscribe_failures.store(1, Ordering::SeqCst);
        let (tx, events) = std::sync::mpsc::channel();
        let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
        let gate = Mutex::new(gate);
        let on_event: EventCallback = Box::new(move |bytes| {
            tx.send(bytes).unwrap();
            let _ = gate.lock().unwrap().recv_timeout(HUNG);
        });
        let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        sub.inner.push_event(vec![1]);
        assert_eq!(events.recv_timeout(HUNG), Ok(vec![1]));
        sub.inner.push_event(vec![2]);
        drop(gate_tx);
        assert_eq!(code(sub.unsubscribe()), Err(ErrorCode::NotReady));
        assert_eq!(events.recv_timeout(HUNG), Ok(vec![2]), "a waiting event was lost");
        sub.inner.push_event(vec![3]);
        assert_eq!(events.recv_timeout(HUNG), Ok(vec![3]), "a later event was lost");
        assert_eq!(sub.unsubscribe(), Ok(()));
        assert_eq!(
            *m.unsubscribed.lock().unwrap(),
            [sub.id(); 2],
            "the Runtime was not asked again"
        );
        sub.inner.push_event(vec![4]);
        assert_eq!(sub.unsubscribe(), Ok(()), "after a success it stays OK, unasked");
        assert_eq!(m.unsubscribed.lock().unwrap().len(), 2);
        route.release();
        assert_eq!(events.try_iter().count(), 0, "delivered after the unsubscription");

        // The handler's own.
        let (route, m) = mock_route(|| {});
        m.unsubscribe_failures.store(1, Ordering::SeqCst);
        let (tx, answers) = std::sync::mpsc::channel();
        let cell: Arc<Mutex<Option<Subscription>>> = Arc::default();
        let c = Arc::clone(&cell);
        let on_event: EventCallback = Box::new(move |bytes| {
            let sub = c.lock().unwrap().clone().unwrap();
            tx.send((bytes[0], code(sub.unsubscribe()))).unwrap();
        });
        let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        *cell.lock().unwrap() = Some(sub.clone());
        sub.inner.queue.lock().unwrap().events.extend([vec![1], vec![2], vec![3]]);
        sub.inner.cv.notify_all();
        assert_eq!(answers.recv_timeout(HUNG), Ok((1, Err(ErrorCode::NotReady))));
        assert_eq!(answers.recv_timeout(HUNG), Ok((2, Ok(()))), "a waiting event was lost");
        cell.lock().unwrap().take();
        assert_eq!(sub.unsubscribe(), Ok(()), "its worker has ended");
        assert_eq!(answers.try_iter().count(), 0, "delivered after the unsubscription");
        assert_eq!(*m.unsubscribed.lock().unwrap(), [sub.id(); 2]);
        route.release();
    }

    /// [IMPL] One unsubscription of a subscription at a time: another cannot know its answer yet.
    #[test]
    fn a_second_unsubscription_meanwhile_is_refused() {
        for fails in [0, 1] {
            let (route, m) = mock_route(|| {});
            m.unsubscribe_failures.store(fails, Ordering::SeqCst);
            let sub = route.subscribe_raw(c"a.b_event", Box::new(|_| {}), None).unwrap();
            let (tx, second) = std::sync::mpsc::channel();
            let s = sub.clone();
            *m.in_unsubscribe.lock().unwrap() = Some(Box::new(move || {
                // While the first is inside the Runtime.
                let (s, tx) = (s.clone(), tx.clone());
                let answer = std::thread::spawn(move || s.unsubscribe().map_err(|f| f.code()));
                tx.send(answer.join().unwrap()).unwrap();
            }));
            let first = sub.unsubscribe().map_err(|f| f.code());
            *m.in_unsubscribe.lock().unwrap() = None;
            assert_eq!(second.try_recv(), Ok(Err(ErrorCode::NotReady)));
            assert_eq!(first, if fails > 0 { Err(ErrorCode::NotReady) } else { Ok(()) });
            assert_eq!(sub.unsubscribe(), Ok(()));
            assert_eq!(m.unsubscribed.lock().unwrap().len(), 1 + fails);
            route.release();
        }
    }

    /// [G339] A subscription that the SDK ended stays ended whatever the Runtime answered. If that was a
    /// failure, the author's unsubscription asks again.
    #[test]
    fn an_ended_subscription_is_unsubscribed_later() {
        let (route, m) = mock_route(|| {});
        m.unsubscribe_failures.store(1, Ordering::SeqCst);
        m.early_events.store(2, Ordering::SeqCst);
        let (tx, ends) = std::sync::mpsc::channel();
        let on_end: SubscriptionEndCallback = Box::new(move |code| tx.send(code).unwrap());
        let sub = route.subscribe_raw_bounded(c"a.b_event", 1, Box::new(|_| {}), Some(on_end));
        let sub = sub.unwrap();
        assert_eq!(ends.recv_timeout(HUNG), Ok(ErrorCode::Module));
        assert_eq!(m.unsubscribed.lock().unwrap().len(), 1);
        for _ in 0..2 {
            assert_eq!(sub.unsubscribe(), Ok(()));
            assert_eq!(*m.unsubscribed.lock().unwrap(), [sub.id(); 2], "the Runtime still has it");
        }
        route.release();
        assert_eq!(ends.try_iter().count(), 0);
    }

    /// [SPEC INTERFACE §2.5] The binding reports an end "exactly once" (l.1478), so one that comes before
    /// the SDK has recorded the subscription is kept for it. It is that subscription's only: not an
    /// earlier one's that had the identifier, and not from before its `subscribe` began.
    #[test]
    fn an_end_inside_subscribe_is_reported_once() {
        let quiet = std::time::Duration::from_millis(100);
        for zero_ids in [false, true] {
            let (route, m) = mock_route(|| {});
            m.zero_ids.store(zero_ids, Ordering::SeqCst);
            let st = RouteCbState { route_id: route.inner.id, inner: Arc::downgrade(&route.inner) };
            let st = Box::into_raw(Box::new(st)) as usize;
            // SAFETY: the call's user data is `st`, which is freed below.
            let end = move |id| unsafe {
                route_sub_end_trampoline(id, ErrorCode::Transport.raw(), st as *mut c_void)
            };
            let subscribe = || {
                let (tx, ends) = std::sync::mpsc::channel();
                let on_end: SubscriptionEndCallback = Box::new(move |code| tx.send(code).unwrap());
                (route.subscribe_raw(c"a.b_event", Box::new(|_| {}), Some(on_end)).unwrap(), ends)
            };

            // The identifier had a subscription that ended, one that was unsubscribed, and an end that
            // came late.
            let (ended, ended_ends) = subscribe();
            end(ended.id());
            assert_eq!(ended_ends.recv_timeout(HUNG), Ok(ErrorCode::Transport));
            let (gone, gone_ends) = subscribe();
            gone.unsubscribe().unwrap();
            end(gone.id());

            *m.in_subscribe.lock().unwrap() = Some(Box::new(end));
            let (sub, ends) = subscribe();
            assert_eq!(ends.recv_timeout(HUNG), Ok(ErrorCode::Transport), "the end was lost");
            assert_eq!(sub.unsubscribe(), Ok(()));
            assert!(gone_ends.try_recv().is_err() && ended_ends.try_recv().is_err());

            *m.in_subscribe.lock().unwrap() = None;
            end(0);
            let (later, later_ends) = subscribe();
            assert!(later_ends.recv_timeout(quiet).is_err(), "another one's end was reported");
            end(later.id());
            assert_eq!(later_ends.recv_timeout(HUNG), Ok(ErrorCode::Transport));
            route.release();
            for ends in [ends, ended_ends, gone_ends, later_ends] {
                assert_eq!(ends.try_iter().count(), 0, "reported again");
            }
            // SAFETY: made above, and no end comes any more.
            unsafe { drop(Box::from_raw(st as *mut RouteCbState)) };
        }
    }

    /// [SPEC INTERFACE §2.5] The release waits for every handler, that of a subscription whose identifier
    /// another one has got since included.
    #[test]
    fn a_release_waits_for_a_handler_whose_identifier_was_reused() {
        let (route, m) = mock_route(|| {});
        m.zero_ids.store(true, Ordering::SeqCst);
        let cell: Arc<Mutex<Option<Subscription>>> = Arc::default();
        let (entered_tx, entered) = std::sync::mpsc::channel();
        let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
        let returned = Arc::new(AtomicBool::new(false));
        let (c, gate, done) = (Arc::clone(&cell), Mutex::new(gate), Arc::clone(&returned));
        let on_event: EventCallback = Box::new(move |_| {
            c.lock().unwrap().take().unwrap().unsubscribe().unwrap();
            entered_tx.send(()).unwrap();
            let _ = gate.lock().unwrap().recv_timeout(HUNG);
            std::thread::sleep(std::time::Duration::from_millis(50));
            done.store(true, Ordering::SeqCst);
        });
        let first = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        *cell.lock().unwrap() = Some(first.clone());
        first.inner.push_event(vec![0xA0]);
        entered.recv_timeout(HUNG).unwrap();
        let second = route.subscribe_raw(c"a.b_event", Box::new(|_| {}), None).unwrap();
        assert_eq!(first.id(), second.id());
        drop(gate_tx);
        route.release();
        assert!(returned.load(Ordering::SeqCst), "released while a handler ran");
    }

    // A Runtime Control binding that materializes one route, after it ran its state, and prepares calls.
    struct MockControl(LogosRouteHandle, Box<dyn Fn()>, MockPrepares);

    unsafe extern "C" fn mock_rc_prepare(
        rc: *const LogosRuntimeControlBinding,
        _: *const c_char,
        _: *const u8,
        _: usize,
        _: *const LogosAsyncOptions,
        callbacks: *const LogosAsyncCallbacks,
        out: *mut LogosAsyncCall,
    ) -> LogosResult {
        // SAFETY: the binding's state is the test's `MockControl`, and the rest is the SDK's.
        unsafe { (*(*rc).state.cast::<MockControl>()).2.prepare(callbacks, out) }
    }

    unsafe extern "C" fn mock_materialize(
        rc: *const LogosRuntimeControlBinding,
        _: *const c_char,
        _: *const [u8; 32],
        _: *const u8,
        _: usize,
        out: *mut LogosRouteHandle,
    ) -> LogosResult {
        // SAFETY: the binding's state is the test's `MockControl`, and `out` is the SDK's.
        unsafe {
            let control = &*(*rc).state.cast::<MockControl>();
            (control.1)();
            *out = LogosRouteHandle { vtable: control.0.vtable, state: control.0.state };
        }
        LogosResult::OK
    }

    static MOCK_CONTROL: crate::abi::LogosRuntimeControlVtable =
        crate::abi::LogosRuntimeControlVtable {
            abi_version: crate::abi::LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION,
            struct_size: size_of::<crate::abi::LogosRuntimeControlVtable>(),
            call: None,
            release_response: None,
            subscribe: None,
            unsubscribe: None,
            materialize_route: Some(mock_materialize),
            connect_remote: None,
            release: None,
            prepare_call: Some(mock_rc_prepare),
            observe_subscription_end: None,
        };

    fn mock_set(rc: &LogosRuntimeControlBinding) -> RouteSet {
        let service = Arc::new(ServiceThread::new("mock"));
        let svc = Arc::clone(&service);
        let handoff: HandoffFn = Arc::new(move |t| svc.post(t).is_ok());
        RouteSet::with(rc, service, handoff, Arc::default())
    }

    /// [SPEC INTERFACE §2.5] "It MUST NOT be invoked from an event or terminal callback for that
    /// handle": a route's set holds it until the set has released it, so a callback's reference to
    /// it is never the last one. A set that is closed meanwhile takes no route.
    #[test]
    fn a_set_releases_its_routes() {
        let (handle, m) = mock_handle(|| {});
        let held: Arc<Mutex<Option<Route>>> = Arc::default();
        let set: Arc<std::sync::OnceLock<RouteSet>> = Arc::default();
        let (h, s) = (Arc::clone(&held), Arc::clone(&set));
        let closes = AtomicBool::new(false);
        let mut control = MockControl(
            handle,
            Box::new(move || {
                if closes.swap(true, Ordering::SeqCst) {
                    s.get().unwrap().close();
                }
            }),
            MockPrepares::default(),
        );
        let rc = LogosRuntimeControlBinding {
            vtable: &MOCK_CONTROL,
            state: (&raw mut control).cast::<c_void>(),
        };
        let set = set.get_or_init(|| mock_set(&rc));
        let on_end: RouteEndCallback = Box::new(move |_| drop(h.lock().unwrap().take()));
        let route = set.materialize("r", [0; 32], &[0xA0], Some(on_end)).unwrap();
        let st = RouteCbState { route_id: route.inner.id, inner: Arc::downgrade(&route.inner) };
        *held.lock().unwrap() = Some(route);
        // SAFETY: the call's user data is `st`.
        unsafe {
            route_end_trampoline(ErrorCode::NotReady.raw(), (&raw const st).cast_mut().cast())
        };
        assert!(held.lock().unwrap().is_none(), "the module's last route is dropped");
        assert_eq!(m.released.load(Ordering::SeqCst), 0, "released in its own callback");

        let f = set.materialize("r", [0; 32], &[0xA0], None).unwrap_err();
        assert_eq!(f.code(), ErrorCode::InvalidParams, "{f:?}");
        assert_eq!(m.released.load(Ordering::SeqCst), 2, "both routes");
        assert!(set.core.routes.lock().unwrap().is_empty());
    }

    /// A set over a binding that materializes one route, which lives as long as the test.
    fn owned_set() -> (RouteSet, Route, &'static MockRoute) {
        owned_set_with(|| {})
    }

    fn owned_set_with(
        in_call: impl Fn() + Send + Sync + 'static,
    ) -> (RouteSet, Route, &'static MockRoute) {
        let (handle, m) = mock_handle(in_call);
        let control = MockControl(handle, Box::new(|| {}), MockPrepares::default());
        let state = (&raw const *leak(control)).cast_mut().cast::<c_void>();
        let rc = leak(LogosRuntimeControlBinding { vtable: &MOCK_CONTROL, state });
        let set = mock_set(rc);
        let route = set.materialize("r", [0; 32], &[0xA0], None).unwrap();
        (set, route, m)
    }

    fn leaked_set() -> (&'static RouteSet, Route, &'static MockRoute) {
        let (set, route, m) = owned_set();
        (leak(set), route, m)
    }

    /// A prepared call whose Runtime side releases it as INTERFACE §2.9.1 says: the release waits for the
    /// completion callback.
    #[derive(Default)]
    struct MockCall {
        callbacks: Mutex<Option<LogosAsyncCallbacks>>,
        completing: Mutex<bool>,
        completed: Condvar,
        /// The completion runs inside `submit`.
        inline: AtomicBool,
        /// The release of a submitted call that has no outcome makes its completion (IF l.2041).
        completes_in_release: AtomicBool,
        submissions: AtomicUsize,
        in_submit: AtomicBool,
        /// The release began inside a submission.
        overlapped: AtomicBool,
        releases_begun: AtomicUsize,
        released: AtomicUsize,
        /// What a release runs before it returns.
        in_release: Mutex<Option<Box<dyn FnOnce() + Send>>>,
        /// What a submission or a cancellation does, outside the completion.
        in_operation: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    }

    // SAFETY: the callbacks' user data is a `CompletionBox`, which may go to any thread.
    unsafe impl Send for MockCall {}
    // SAFETY: As above.
    unsafe impl Sync for MockCall {}

    impl MockCall {
        /// The Runtime completes the call, on this thread.
        fn complete(&self) {
            let callbacks = {
                let mut completing = self.completing.lock().unwrap();
                let Some(callbacks) = self.callbacks.lock().unwrap().take() else {
                    return;
                };
                *completing = true;
                callbacks
            };
            // SAFETY: the call's one completion.
            unsafe {
                callbacks.complete.unwrap()(
                    callbacks.user_data,
                    LogosResult::OK,
                    [0xA0u8].as_ptr(),
                    1,
                    LogosResponseOwner::EMPTY,
                );
            }
            *self.completing.lock().unwrap() = false;
            self.completed.notify_all();
        }

        fn operate(&self) {
            let operation = self.in_operation.lock().unwrap().take();
            if let Some(f) = operation {
                f();
            }
        }
    }

    unsafe fn mock_call_state(call: *mut LogosAsyncCall) -> &'static MockCall {
        // SAFETY: the call's state is the test's leaked `MockCall`.
        unsafe { &*(*call).state.cast::<MockCall>() }
    }

    unsafe extern "C" fn mock_submit(call: *mut LogosAsyncCall) {
        // SAFETY: a test's call.
        let c = unsafe { mock_call_state(call) };
        c.submissions.fetch_add(1, Ordering::SeqCst);
        c.in_submit.store(true, Ordering::SeqCst);
        if c.inline.load(Ordering::SeqCst) {
            c.complete();
        }
        c.operate();
        (0..20).for_each(|_| std::thread::yield_now());
        c.in_submit.store(false, Ordering::SeqCst);
    }

    unsafe extern "C" fn mock_cancel(call: *mut LogosAsyncCall) {
        // SAFETY: a test's call.
        unsafe { mock_call_state(call) }.operate();
    }

    unsafe extern "C" fn mock_release_call(call: *mut LogosAsyncCall) {
        // SAFETY: a test's call.
        let c = unsafe { mock_call_state(call) };
        c.releases_begun.fetch_add(1, Ordering::SeqCst);
        c.overlapped.fetch_or(c.in_submit.load(Ordering::SeqCst), Ordering::SeqCst);
        if let Some(f) = c.in_release.lock().unwrap().take() {
            f();
        }
        let submitted = c.submissions.load(Ordering::SeqCst) > 0;
        if submitted && c.completes_in_release.load(Ordering::SeqCst) {
            c.complete();
        }
        let mut g = c.completing.lock().unwrap();
        while *g {
            g = c.completed.wait(g).unwrap();
        }
        c.released.fetch_add(1, Ordering::SeqCst);
    }

    static MOCK_CALL: LogosAsyncCallVtable = LogosAsyncCallVtable {
        abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
        struct_size: size_of::<LogosAsyncCallVtable>(),
        submit: Some(mock_submit),
        cancel: Some(mock_cancel),
        release: Some(mock_release_call),
    };

    /// A binding's or route's `prepare_call`: refused until a test sets what it runs.
    #[derive(Default)]
    struct MockPrepares {
        during: Mutex<Option<Box<dyn FnOnce() + Send>>>,
        /// It answers OK with no call.
        malformed: AtomicBool,
        made: Mutex<Vec<&'static MockCall>>,
    }

    impl MockPrepares {
        unsafe fn prepare(
            &self,
            callbacks: *const LogosAsyncCallbacks,
            out: *mut LogosAsyncCall,
        ) -> LogosResult {
            let Some(during) = self.during.lock().unwrap().take() else {
                return refused();
            };
            during();
            if self.malformed.load(Ordering::SeqCst) {
                return LogosResult::OK;
            }
            let c: &'static MockCall = leak(MockCall::default());
            self.made.lock().unwrap().push(c);
            let state = (&raw const *c).cast_mut().cast::<c_void>();
            // SAFETY: the SDK's pointers, per caller contract.
            unsafe {
                *c.callbacks.lock().unwrap() = Some(callbacks.read());
                out.write(LogosAsyncCall { vtable: &MOCK_CALL, state });
            }
            LogosResult::OK
        }
    }

    /// The `prepare_call`s of the set's binding.
    fn rc_prepares(set: &RouteSet) -> &'static MockPrepares {
        // SAFETY: the set is of `owned_set`, whose binding and state are leaked.
        unsafe { &(*(*set.rc()).state.cast::<MockControl>()).2 }
    }

    fn mock_prepare_on(
        set: &RouteSet,
        on_done: impl FnOnce(RawCallResult) + Send + 'static,
    ) -> (PreparedCall, &'static MockCall) {
        let c: &'static MockCall = leak(MockCall::default());
        let preparing = set.core.releases.prepare().unwrap();
        let call_id = preparing.id;
        let callback = CallbackState::new(CompletionBox {
            call_id,
            fail: Arc::clone(&set.core.fail),
            on_done: Some(OnDone::Handler(Box::new(on_done))),
        });
        *c.callbacks.lock().unwrap() = Some(LogosAsyncCallbacks {
            abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
            struct_size: size_of::<LogosAsyncCallbacks>(),
            complete: Some(consumer_complete_trampoline),
            user_data: callback.user_data(),
        });
        let state = (&raw const *c).cast_mut().cast::<c_void>();
        let call = LogosAsyncCall { vtable: &MOCK_CALL, state };
        preparing.register(call, &mut Some(callback)).unwrap();
        let inner = PreparedCallInner {
            call_id,
            releases: Arc::clone(&set.core.releases),
            handoff: Arc::clone(&set.handoff),
            released: AtomicBool::new(false),
        };
        (PreparedCall { inner: Arc::new(inner) }, c)
    }

    /// Runs `f` on a thread of its own and gives what it answered.
    fn on_a_thread<T: Send + 'static>(
        f: impl FnOnce() -> T + Send + 'static,
    ) -> std::sync::mpsc::Receiver<T> {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || tx.send(f()));
        rx
    }

    fn until(what: &str, done: impl Fn() -> bool) {
        let until = std::time::Instant::now() + HUNG;
        while !done() {
            assert!(std::time::Instant::now() < until, "{what}");
            std::thread::yield_now();
        }
    }

    /// [SPEC INTERFACE §2.8, l.1956-1961] A close that returned before the first one's end would let
    /// `_MODULE_destroy` return while the module still uses its routes.
    #[test]
    fn a_second_close_waits_for_the_first() {
        let (set, route, m) = leaked_set();
        let (entered_tx, entered) = std::sync::mpsc::channel();
        let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
        let gate = Mutex::new(gate);
        let on_event: EventCallback = Box::new(move |_| {
            entered_tx.send(()).unwrap();
            let _ = gate.lock().unwrap().recv_timeout(HUNG);
        });
        let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        sub.inner.push_event(vec![0xA0]);
        entered.recv_timeout(HUNG).unwrap();
        // The first one waits for the handler.
        let first = on_a_thread(|| set.close());
        until("the first close did not begin", || set.core.is_closed());
        let second = on_a_thread(move || {
            set.close();
            m.released.load(Ordering::SeqCst)
        });
        let released = loop {
            match second.try_recv() {
                Ok(n) => break Ok(n),
                Err(_) if set.core.waiting_closers() > 0 => break Err(()),
                Err(_) => std::thread::yield_now(),
            }
        };
        assert_eq!(released, Err(()), "it returned before the route was released");
        drop(gate_tx);
        assert_eq!(second.recv_timeout(HUNG), Ok(1));
        assert_eq!(first.recv_timeout(HUNG), Ok(()));
        set.close();
        assert_eq!(m.released.load(Ordering::SeqCst), 1);
    }

    /// Where the first close waits for this thread, a second one does not wait for the first: in a handler,
    /// in a completion, on the set's service thread and on the closer's own thread.
    #[test]
    fn a_second_close_does_not_wait_where_the_first_waits_for_it() {
        let closes_again = |set: &'static RouteSet| {
            until("the first close did not begin", || set.core.is_closed());
            set.close();
        };

        // An event handler, and the handler of the subscription's end.
        for in_end in [false, true] {
            let (set, route, m) = leaked_set();
            let (tx, entered) = std::sync::mpsc::channel();
            let again = move || {
                tx.send(()).unwrap();
                closes_again(set);
            };
            let sub = if in_end {
                let on_end: SubscriptionEndCallback = Box::new(move |_| again());
                let sub = route.subscribe_raw(c"a.b_event", Box::new(|_| {}), Some(on_end));
                let sub = sub.unwrap();
                sub.inner.signal_runtime_end(ErrorCode::NotReady);
                sub
            } else {
                let on_event: EventCallback = Box::new(move |_| again());
                let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
                sub.inner.push_event(vec![0xA0]);
                sub
            };
            entered.recv_timeout(HUNG).unwrap();
            let first = on_a_thread(|| set.close());
            assert_eq!(first.recv_timeout(HUNG), Ok(()), "stopped in a handler");
            assert_eq!(m.released.load(Ordering::SeqCst), 1);
            drop(sub);
        }

        // A completion handler.
        let (set, _route, _) = leaked_set();
        let (tx, entered) = std::sync::mpsc::channel();
        let (call, c) = mock_prepare_on(set, move |_| {
            tx.send(()).unwrap();
            closes_again(set);
        });
        call.submit();
        std::thread::spawn(|| c.complete());
        entered.recv_timeout(HUNG).unwrap();
        let first = on_a_thread(|| set.close());
        assert_eq!(first.recv_timeout(HUNG), Ok(()), "stopped in a completion handler");
        assert_eq!(c.released.load(Ordering::SeqCst), 1);

        // The set's service thread, and the closer's own thread in the Runtime's release.
        let (set, _route, _) = leaked_set();
        let (call, c) = mock_prepare_on(set, |_| ());
        *c.in_release.lock().unwrap() = Some(Box::new(|| set.close()));
        assert!((set.handoff)(Box::new(move || closes_again(set))));
        let first = on_a_thread(|| set.close());
        assert_eq!(
            first.recv_timeout(HUNG),
            Ok(()),
            "stopped on the service or the closer's thread"
        );
        assert_eq!(c.released.load(Ordering::SeqCst), 1);
        drop(call);
    }

    /// [SPEC INTERFACE l.2005, l.1956-1961] A release that runs on another thread, a detached lane's job for
    /// one, has taken the call out of the set. The close waits for it all the same, and not for one on its
    /// own thread.
    #[test]
    fn a_close_waits_for_a_release_on_another_thread() {
        let (set, _route, _) = leaked_set();
        let (call, c) = mock_prepare_on(set, |_| ());
        let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
        *c.in_release.lock().unwrap() = Some(Box::new(move || {
            let _ = gate.recv_timeout(HUNG);
        }));
        let release = on_a_thread(|| drop(call));
        until("no release", || c.releases_begun.load(Ordering::SeqCst) > 0);
        let close = on_a_thread(move || {
            set.close();
            c.released.load(Ordering::SeqCst)
        });
        let released = loop {
            match close.try_recv() {
                Ok(n) => break Ok(n),
                Err(_) if set.core.releases.waiting_sweeps() > 0 => break Err(()),
                Err(_) => std::thread::yield_now(),
            }
        };
        assert_eq!(released, Err(()), "it returned before the call was released");
        drop(gate_tx);
        assert_eq!(close.recv_timeout(HUNG), Ok(1));
        assert_eq!(release.recv_timeout(HUNG), Ok(()));

        let (set, _route, m) = leaked_set();
        let (call, c) = mock_prepare_on(set, |_| ());
        *c.in_release.lock().unwrap() = Some(Box::new(|| set.close()));
        let release = on_a_thread(|| drop(call));
        assert_eq!(release.recv_timeout(HUNG), Ok(()), "it waited for its own thread");
        assert_eq!(m.released.load(Ordering::SeqCst), 1);
    }

    /// [SPEC INTERFACE l.2041, l.2045] When a release returns, the call's completion has, whoever was first: the
    /// set's close, another thread's release of the same handle, or one that the completion handed off.
    #[test]
    fn a_release_waits_for_the_one_on_another_thread() {
        for (first, drops) in [
            ("a close", false),
            ("a close", true),
            ("a release", false),
            ("a handed-off release", false),
            ("a handed-off release", true),
        ] {
            let (set, _route, _) = leaked_set();
            let own = Arc::new(std::sync::OnceLock::<Weak<PreparedCall>>::new());
            let completed = Arc::<AtomicBool>::default();
            let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
            let (o, done) = (Arc::clone(&own), Arc::clone(&completed));
            let (call, c) = mock_prepare_on(set, move |_| {
                if first == "a handed-off release" {
                    o.get().unwrap().upgrade().unwrap().release();
                }
                let _ = gate.recv_timeout(HUNG);
                done.store(true, Ordering::SeqCst);
            });
            let call = Arc::new(call);
            own.set(Arc::downgrade(&call)).unwrap();
            call.submit();
            let completion = on_a_thread(|| c.complete());
            until("no completion", || *c.completing.lock().unwrap());
            let released = match first {
                "a close" => on_a_thread(|| set.close()),
                "a release" => {
                    let call = Arc::clone(&call);
                    on_a_thread(move || call.release())
                }
                _ => on_a_thread(|| ()),
            };
            until("no first release", || c.releases_begun.load(Ordering::SeqCst) == 1);
            let second = on_a_thread(move || {
                match drops {
                    true => drop(Arc::into_inner(call).unwrap()),
                    false => call.release(),
                }
                completed.load(Ordering::SeqCst)
            });
            let returned = loop {
                match second.try_recv() {
                    Ok(completed) => break Some(completed),
                    Err(_) if set.core.releases.waiting_releases() > 0 => break None,
                    Err(_) => std::thread::yield_now(),
                }
            };
            assert_eq!(returned, None, "{first}, drops {drops}: it returned in the completion");
            drop(gate_tx);
            assert_eq!(second.recv_timeout(HUNG), Ok(true), "{first}");
            assert_eq!(completion.recv_timeout(HUNG), Ok(()));
            assert_eq!(released.recv_timeout(HUNG), Ok(()));
            assert_eq!(c.releases_begun.load(Ordering::SeqCst), 1, "{first}");
            // It ends the service thread.
            set.close();
        }
    }

    /// It does not inside a completion, a `submit`, a `cancel` or a release of a call that the first one is about
    /// to release too. A sweep takes every call before it releases one, and begins with any: so each of the two
    /// calls releases both inside its own.
    #[test]
    fn a_release_does_not_wait_for_a_sweep_that_waits_for_it() {
        for place in ["completion", "submit", "cancel", "release"] {
            let (set, _route, _) = leaked_set();
            let calls = Arc::new(std::sync::OnceLock::<[PreparedCall; 2]>::new());
            let entered = Arc::<AtomicUsize>::default();
            let releases_both = || {
                let (calls, entered) = (Arc::clone(&calls), Arc::clone(&entered));
                move || {
                    entered.fetch_add(1, Ordering::SeqCst);
                    until("no sweep", || set.core.releases.is_empty());
                    calls.get().unwrap().iter().for_each(PreparedCall::release);
                }
            };
            let [a, b] = [0, 1].map(|_| {
                let f = releases_both();
                if place == "completion" {
                    return mock_prepare_on(set, move |_| f());
                }
                let (call, c) = mock_prepare_on(set, |_| {});
                let hook = if place == "release" { &c.in_release } else { &c.in_operation };
                *hook.lock().unwrap() = Some(Box::new(f));
                (call, c)
            });
            calls.set([a.0, b.0]).unwrap();
            let threads = [a.1, b.1].into_iter().enumerate().map(|(i, c)| {
                let calls = Arc::clone(&calls);
                on_a_thread(move || {
                    let call = &calls.get().unwrap()[i];
                    match place {
                        "completion" => {
                            call.submit();
                            c.complete();
                        }
                        "submit" => call.submit(),
                        "cancel" => call.cancel(),
                        _ => {}
                    }
                })
            });
            let threads: Vec<_> = threads.collect();
            until("not inside", || place == "release" || entered.load(Ordering::SeqCst) == 2);
            let closed = on_a_thread(|| set.close());
            assert_eq!(
                closed.recv_timeout(HUNG),
                Ok(()),
                "a release in a {place} waited for the close"
            );
            threads.iter().for_each(|t| t.recv_timeout(HUNG).unwrap());
            assert_eq!(entered.load(Ordering::SeqCst), 2, "{place}");
            assert_eq!([a.1, b.1].map(|c| c.released.load(Ordering::SeqCst)), [1, 1], "{place}");
        }
    }

    /// Nor inside a handler of a route, an operation on one, or a service thread's work, that a close of their set
    /// waits for: the call's completion may be what closes it.
    #[test]
    fn a_release_does_not_wait_where_a_close_waits_for_it() {
        for place in ["handler", "operation", "route's release", "service thread"] {
            let inside = Arc::new(std::sync::OnceLock::<Box<dyn Fn() + Send + Sync>>::new());
            let i = Arc::clone(&inside);
            let (set, route, m) = owned_set_with(move || i.get().unwrap()());
            let set: &'static RouteSet = leak(set);
            let (other, _other_route, _) = leaked_set();
            let (entered_tx, entered) = std::sync::mpsc::channel();
            let (closes_tx, closes) = std::sync::mpsc::channel::<()>();
            let (call, c) = mock_prepare_on(other, move |_| {
                closes_tx.send(()).unwrap();
                set.close();
            });
            let call = Arc::new(call);
            let (own, closes) = (Arc::clone(&call), Mutex::new(closes));
            let releases = move || {
                entered_tx.send(()).unwrap();
                closes.lock().unwrap().recv_timeout(HUNG).unwrap();
                until("no close", || set.core.is_closed());
                own.release();
            };
            inside.set(Box::new(releases)).ok().unwrap();
            let i = Arc::clone(&inside);
            match place {
                "handler" => {
                    let on_event: EventCallback = Box::new(move |_| i.get().unwrap()());
                    let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
                    sub.inner.push_event(vec![0xA0]);
                    leak(sub);
                }
                "operation" => {
                    std::thread::spawn(move || route.call_raw("ping", &[0xA0]).map(drop));
                }
                "route's release" => {
                    *m.in_release.lock().unwrap() = Some(Box::new(move || i.get().unwrap()()));
                    std::thread::spawn(move || route.release());
                }
                _ => assert!(set.core.service.post(Box::new(move || i.get().unwrap()())).is_ok()),
            }
            entered.recv_timeout(HUNG).unwrap();
            call.submit();
            *c.completing.lock().unwrap() = true;
            let first = on_a_thread(move || call.release());
            until("no first release", || c.releases_begun.load(Ordering::SeqCst) == 1);
            let completed = on_a_thread(|| c.complete());
            assert_eq!(completed.recv_timeout(HUNG), Ok(()), "a release in a {place} waited");
            assert_eq!(first.recv_timeout(HUNG), Ok(()), "{place}");
        }
    }

    /// [SPEC INTERFACE l.2005, l.1956-1961] A prepare that the close meets in progress, a detached lane's job's
    /// for one: the close waits for it before it releases the routes, and its call is released and refused.
    #[test]
    fn a_close_releases_a_call_prepared_meanwhile() {
        for by_route in [true, false] {
            let (set, route, m) = leaked_set();
            let prepares = if by_route { &m.prepares } else { rc_prepares(set) };
            let (entered_tx, entered) = std::sync::mpsc::channel();
            let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
            let (released_tx, released) = std::sync::mpsc::channel();
            *prepares.during.lock().unwrap() = Some(Box::new(move || {
                entered_tx.send(()).unwrap();
                let _ = gate.recv_timeout(HUNG);
                released_tx.send(m.released.load(Ordering::SeqCst)).unwrap();
            }));
            let r = route.clone();
            let prepared = on_a_thread(move || match by_route {
                true => r.prepare_raw("ping", &[0xA0], None, false, |_| {}),
                false => set.prepare_rc_raw("ping", &[0xA0], None, |_| {}),
            });
            entered.recv_timeout(HUNG).unwrap();
            let close = on_a_thread(|| set.close());
            // It waits in the sweep, or went on to the route.
            until("the close did not begin", || {
                set.core.releases.waiting_sweeps() > 0
                    || m.released.load(Ordering::SeqCst) > 0
                    || (by_route && route.inner.released.load(Ordering::SeqCst))
            });
            drop(gate_tx);
            let prepared = prepared.recv_timeout(HUNG).unwrap();
            assert_eq!(close.recv_timeout(HUNG), Ok(()));
            let c = prepares.made.lock().unwrap()[0];
            assert_eq!(c.released.load(Ordering::SeqCst), 1, "the call was left behind");
            assert_eq!(released.recv_timeout(HUNG), Ok(0), "the route went first");
            assert_eq!(m.released.load(Ordering::SeqCst), 1);
            assert_eq!(prepared.map(drop).map_err(|f| f.code()), Err(ErrorCode::NotReady));
            assert_eq!(c.releases_begun.load(Ordering::SeqCst), 1);
        }
    }

    /// [SPEC INTERFACE l.2005] Nor is a call prepared between the sweep and the release of the routes.
    #[test]
    fn a_close_that_swept_lets_nobody_prepare() {
        let (set, first, _) = leaked_set();
        let route = set.materialize("r", [0; 32], &[0xA0], None).unwrap();
        let (entered_tx, entered) = std::sync::mpsc::channel();
        let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
        let gate = Mutex::new(gate);
        // The release of the first route waits for this.
        let on_event: EventCallback = Box::new(move |_| {
            entered_tx.send(()).unwrap();
            let _ = gate.lock().unwrap().recv_timeout(HUNG);
        });
        let sub = first.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        sub.inner.push_event(vec![0xA0]);
        entered.recv_timeout(HUNG).unwrap();
        let close = on_a_thread(|| set.close());
        until("no release", || first.inner.released.load(Ordering::SeqCst));
        // SAFETY: a test's handle.
        let m = unsafe { mock(route.inner.raw) };
        *m.prepares.during.lock().unwrap() = Some(Box::new(|| {}));
        let late = route.prepare_raw("ping", &[0xA0], None, false, |_| {});
        assert_eq!(late.map(drop).map_err(|f| f.code()), Err(ErrorCode::NotReady));
        assert!(m.prepares.made.lock().unwrap().is_empty(), "the Runtime was asked");
        drop(gate_tx);
        assert_eq!(close.recv_timeout(HUNG), Ok(()));
    }

    /// A close inside a prepare cannot wait for it: its call is released as soon as it is there, and nobody
    /// gets it.
    #[test]
    fn a_close_inside_a_prepare_discards_its_call() {
        let (set, _route, m) = leaked_set();
        let prepares = rc_prepares(set);
        *prepares.during.lock().unwrap() = Some(Box::new(|| set.close()));
        let state = Arc::new(());
        let held = Arc::clone(&state);
        let prepared = on_a_thread(move || {
            let r = set.prepare_rc_raw("ping", &[0xA0], None, move |_| drop(held));
            r.map(drop).map_err(|f| f.code())
        });
        assert_eq!(prepared.recv_timeout(HUNG), Ok(Err(ErrorCode::NotReady)));
        let c = prepares.made.lock().unwrap()[0];
        assert_eq!(c.released.load(Ordering::SeqCst), 1);
        assert_eq!(m.released.load(Ordering::SeqCst), 1);
        assert_eq!(Arc::strong_count(&state), 1, "the callback's state is still there");
    }

    /// A marked value that a completion handler captures. It counts how often it was erased, which the drop
    /// of the handler does.
    struct Captured(Arc<AtomicUsize>);

    impl Wipe for Captured {
        fn wipe(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// A call on the Runtime Control binding of a leaked set, whose handler holds a [`Captured`] and counts
    /// that it ran: the set, the call, the Runtime's side of it, the erased and the runs.
    type Counted =
        (&'static RouteSet, PreparedCall, &'static MockCall, Arc<AtomicUsize>, Arc<AtomicUsize>);

    fn counted_call() -> Counted {
        let (set, _route, _) = leaked_set();
        let prepares = rc_prepares(set);
        *prepares.during.lock().unwrap() = Some(Box::new(|| {}));
        let (erased, runs) = (Arc::<AtomicUsize>::default(), Arc::<AtomicUsize>::default());
        let (captured, ran) = (Sensitive::new(Captured(Arc::clone(&erased))), Arc::clone(&runs));
        let on_done = move |_| {
            let _captured = captured;
            ran.fetch_add(1, Ordering::SeqCst);
        };
        let call = set.prepare_rc_raw("ping", &[0xA0], None, on_done).unwrap();
        let c = prepares.made.lock().unwrap()[0];
        (set, call, c, erased, runs)
    }

    /// [SPEC INTERFACE l.2040, l.2045] The completion of a call that was never submitted does not run. The
    /// call's release frees the handler, and not before it returned.
    #[test]
    fn the_release_of_an_unsubmitted_call_frees_its_handler() {
        type Release = fn(&'static RouteSet, PreparedCall);
        let releases: [(&str, Release); 6] = [
            ("a drop", |_, call| drop(call)),
            ("release", |_, call| {
                call.release();
                call.release();
            }),
            ("a cancelled call's drop", |_, call| {
                call.cancel();
                drop(call);
            }),
            ("the release that a completion hands off", |set, call| {
                {
                    let _mark = CompletionGuard::enter(call.inner.call_id);
                    drop(call);
                }
                set.core.service.shutdown_and_join();
            }),
            ("a close's sweep", |set, call| {
                set.close();
                drop(call);
            }),
            ("destroy", |set, call| {
                end_the_instance(&set.core.fail);
                drop(call);
            }),
        ];
        for (path, release) in releases {
            let (set, call, c, erased, runs) = counted_call();
            let (at_release, e) = (Arc::<AtomicUsize>::default(), Arc::clone(&erased));
            let at = Arc::clone(&at_release);
            *c.in_release.lock().unwrap() =
                Some(Box::new(move || at.store(1 + e.load(Ordering::SeqCst), Ordering::SeqCst)));
            assert_eq!(erased.load(Ordering::SeqCst), 0, "{path}");
            release(set, call);
            assert_eq!(c.released.load(Ordering::SeqCst), 1, "{path}");
            assert_eq!(
                at_release.load(Ordering::SeqCst),
                1,
                "{path}: freed before the release returned"
            );
            assert_eq!(erased.load(Ordering::SeqCst), 1, "{path}: the handler was not freed once");
            assert_eq!(runs.load(Ordering::SeqCst), 0, "{path}");
        }
    }

    /// [SPEC INTERFACE l.2010] A submitted call's completion owns the handler, and no release frees it: not
    /// when the Runtime refused the call inside `submit`, and not when the release comes first.
    #[test]
    fn the_completion_of_a_submitted_call_frees_its_handler() {
        for inline in [true, false] {
            let (_set, call, c, erased, runs) = counted_call();
            c.inline.store(inline, Ordering::SeqCst);
            call.submit();
            call.submit();
            assert_eq!(c.submissions.load(Ordering::SeqCst), 1);
            assert_eq!(erased.load(Ordering::SeqCst), usize::from(inline));
            drop(call);
            assert_eq!(c.released.load(Ordering::SeqCst), 1);
            assert_eq!(erased.load(Ordering::SeqCst), usize::from(inline), "the release freed it");
            c.complete();
            assert_eq!(erased.load(Ordering::SeqCst), 1);
            assert_eq!(runs.load(Ordering::SeqCst), 1);
        }
    }

    /// [SPEC INTERFACE l.2010, l.2040] Whichever of a submission and a release comes first, the handler is freed
    /// once: by its completion when the Runtime got the call, else by the release.
    #[test]
    fn a_submission_and_a_release_at_once_free_the_handler_once() {
        for round in 0..if cfg!(miri) { 40 } else { 400 } {
            let (set, call, c, erased, runs) = counted_call();
            c.inline.store(round % 2 == 0, Ordering::SeqCst);
            c.completes_in_release.store(true, Ordering::SeqCst);
            let ready = AtomicUsize::new(0);
            let start = || {
                ready.fetch_add(1, Ordering::SeqCst);
                while ready.load(Ordering::SeqCst) < 2 {
                    std::hint::spin_loop();
                }
            };
            std::thread::scope(|s| {
                let submits = s.spawn(|| {
                    start();
                    call.submit();
                });
                let releases = s.spawn(|| {
                    start();
                    match round % 4 {
                        0 | 1 => call.release(),
                        _ => set.close(),
                    }
                });
                // ThreadSanitizer does not see the scope's own wait, which is inside the standard library.
                submits.join().unwrap();
                releases.join().unwrap();
            });
            assert_eq!(c.released.load(Ordering::SeqCst), 1);
            assert_eq!(erased.load(Ordering::SeqCst), 1);
            assert_eq!(runs.load(Ordering::SeqCst), c.submissions.load(Ordering::SeqCst));
            assert!(!c.overlapped.load(Ordering::SeqCst), "released inside the submission");
        }
    }

    /// How a preparation fails: the Runtime refuses it, it answers no call, or a close sweeps meanwhile.
    const REFUSALS: [&str; 3] = ["refused", "malformed", "swept"];

    /// Has the next preparation fail. What it answers ends with the sweeping close.
    fn refuse(
        refusal: &str,
        prepares: &MockPrepares,
        core: &Arc<SetCore>,
    ) -> std::sync::mpsc::Receiver<()> {
        let (tx, swept) = std::sync::mpsc::channel();
        let core = Arc::clone(core);
        prepares.malformed.store(refusal == "malformed", Ordering::SeqCst);
        *prepares.during.lock().unwrap() = match refusal {
            "refused" => None,
            "malformed" => Some(Box::new(|| {})),
            _ => Some(Box::new(move || {
                let closer = Arc::clone(&core);
                std::thread::spawn(move || {
                    closer.close();
                    let _ = tx.send(());
                });
                until("the close did not sweep", || core.releases.waiting_sweeps() > 0);
            })),
        };
        swept
    }

    /// The handler of a call whose preparation fails may hold the last reference to the route set, or close it:
    /// it is dropped after the operation on the route or on Runtime Control. In a child process, which an abort
    /// would end.
    #[test]
    #[cfg_attr(miri, ignore = "Miri has no processes")]
    fn a_refused_preparations_handler_may_close_the_set() {
        if let Some(lines) = lines_of_a_child("a_refused_preparations_handler_may_close_the_set") {
            assert!(lines.is_empty(), "{lines:?}");
            return;
        }
        struct Closes(Arc<SetCore>);
        impl Drop for Closes {
            fn drop(&mut self) {
                self.0.close();
            }
        }
        for refusal in REFUSALS {
            for how in ["a drop", "a close", "a close, on Runtime Control"] {
                eprintln!("{refusal}, {how}");
                let (set, route, m) = owned_set();
                let core = Arc::clone(&set.core);
                let on_control = how == "a close, on Runtime Control";
                let prepares = if on_control { rc_prepares(&set) } else { &m.prepares };
                let _swept = refuse(refusal, prepares, &core);
                let closes = Closes(core);
                let prepared = on_a_thread(move || {
                    let refused = match how {
                        "a drop" => {
                            std::mem::forget(closes);
                            route.prepare_raw("ping", &[0xA0], None, false, move |_| drop(set))
                        }
                        "a close" => {
                            let r = route
                                .prepare_raw("ping", &[0xA0], None, false, move |_| drop(closes));
                            drop(set);
                            r
                        }
                        _ => set.prepare_rc_raw("ping", &[0xA0], None, move |_| drop(closes)),
                    };
                    let closed = m.released.load(Ordering::SeqCst);
                    (refused.map(drop).map_err(|f| f.code()), closed)
                });
                let code = match refusal {
                    "malformed" => ErrorCode::Module,
                    _ => ErrorCode::NotReady,
                };
                assert_eq!(prepared.recv_timeout(HUNG), Ok((Err(code), 1)), "{refusal}, {how}");
            }
        }
    }

    /// No close and no destroy waits for what a refused handler captured, whose drop is on another thread.
    #[test]
    fn no_close_waits_for_what_a_refused_handler_captured() {
        struct Blocks(std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>);
        impl Drop for Blocks {
            fn drop(&mut self) {
                self.0.send(()).unwrap();
                let _ = self.1.recv_timeout(4 * HUNG);
            }
        }
        let mut waited = Vec::new();
        for case in 0..12 {
            let (refusal, on_route, destroys) = (REFUSALS[case % 3], case % 2 == 0, case >= 6);
            if refusal == "swept" && destroys {
                // Destroy waits for the preparation's use before it sweeps.
                continue;
            }
            let (set, route, m) = leaked_set();
            let prepares = if on_route { &m.prepares } else { rc_prepares(set) };
            let swept = refuse(refusal, prepares, &set.core);
            let (dropping_tx, dropping) = std::sync::mpsc::channel();
            let (gate_tx, gate) = std::sync::mpsc::channel();
            let blocks = Blocks(dropping_tx, gate);
            let prepared = on_a_thread(move || {
                let r = match on_route {
                    true => route.prepare_raw("ping", &[0xA0], None, false, move |_| drop(blocks)),
                    false => set.prepare_rc_raw("ping", &[0xA0], None, move |_| drop(blocks)),
                };
                r.map(drop).is_err()
            });
            dropping.recv_timeout(HUNG).expect("the handler was not dropped");
            let over = match (refusal, destroys) {
                ("swept", _) => swept,
                (_, false) => on_a_thread(|| set.close()),
                _ => on_a_thread(|| {
                    set.core.fail.bindings.end(&ServiceThread::new("mock"), &ReleaseSet::new());
                }),
            };
            if over.recv_timeout(HUNG).is_err() {
                waited.push((
                    refusal,
                    ["Runtime Control", "a route"][usize::from(on_route)],
                    destroys,
                ));
            }
            drop(gate_tx);
            assert_eq!(prepared.recv_timeout(HUNG), Ok(true));
        }
        assert!(waited.is_empty(), "{waited:#?}");
    }

    thread_local! {
        /// What this thread's next [`PreparedCall::submit`] does first.
        static BEFORE_SUBMIT: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
    }

    pub(super) fn before_submit() {
        if let Some(f) = BEFORE_SUBMIT.take() {
            f();
        }
    }

    /// `{}`, a request and a response.
    struct Empty;

    impl typed::Encode for Empty {
        fn encode(&self, s: &mut dyn cbor::Sink) {
            cbor::write_map_head(s, 0);
        }
    }

    impl typed::FromValid for Empty {
        fn from_valid(_: &cbor::Value) -> Option<Self> {
            Some(Empty)
        }
    }

    impl Typed for Empty {
        fn schema() -> &'static schema::Node {
            &schema::Node::Map(&[])
        }
    }

    impl Wipe for Empty {
        fn wipe(&mut self) {}
    }

    type Task = Pin<Box<dyn Future<Output = Result<(), ErrorCode>> + Send>>;

    /// A task that awaits one call on a route, which it starts at its first poll.
    fn task(route: Route, sensitive: bool) -> Task {
        Box::pin(async move {
            if sensitive {
                let call = route.call_async_sensitive::<Empty, Empty>("ping", &Empty, None, true);
                call.await.map(drop).map_err(|f| f.code())
            } else {
                let call =
                    route.call_async_typed::<Empty, Empty>("ping", &Empty, None, false, false);
                call.await.map(drop).map_err(|f| f.code())
            }
        })
    }

    /// An executor that polls its task inside the wake, as one may, and closes the set there.
    struct Inline {
        set: &'static RouteSet,
        task: Mutex<Option<Task>>,
        wakes: AtomicUsize,
        outcome: Mutex<Option<Result<(), ErrorCode>>>,
    }

    impl std::task::Wake for Inline {
        fn wake(self: Arc<Self>) {
            self.wakes.fetch_add(1, Ordering::SeqCst);
            let mut task = self.task.lock().unwrap().take().expect("woken before it was pending");
            if let Poll::Ready(r) = task.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
                *self.outcome.lock().unwrap() = Some(r);
            }
            drop(task);
            self.set.close();
        }
    }

    /// [SPEC INTERFACE l.2040] A close or destroy may come between a call's preparation and its submission. The
    /// call gets no completion then, and the task that awaits it still ends: at its next poll, or by one wake
    /// outside every lock when the release outlasts the submission.
    #[test]
    fn a_task_ends_whose_call_is_swept_before_its_submission() {
        let mut hung = Vec::new();
        for case in 0..16 {
            let [sensitive, destroys, outlasts, fails] = [1, 2, 4, 8].map(|bit| case & bit != 0);
            let (set, route, m) = leaked_set();
            *m.prepares.during.lock().unwrap() = Some(Box::new(|| {}));
            let (polled_tx, polled) = std::sync::mpsc::channel::<()>();
            let (ended_tx, ended) = std::sync::mpsc::channel();
            BEFORE_SUBMIT.set(Some(Box::new(move || {
                let c = m.prepares.made.lock().unwrap()[0];
                let (begun_tx, begun) = std::sync::mpsc::channel();
                *c.in_release.lock().unwrap() = Some(Box::new(move || {
                    begun_tx.send(()).unwrap();
                    if outlasts {
                        let _ = polled.recv_timeout(HUNG);
                    }
                }));
                if fails {
                    set.core.fail.fail("a probe's failure".to_owned());
                }
                std::thread::spawn(move || {
                    if destroys {
                        set.core.fail.bindings.end(&ServiceThread::new("mock"), &ReleaseSet::new());
                    } else {
                        set.close();
                    }
                    let _ = ended_tx.send(());
                });
                begun.recv_timeout(HUNG).expect("the sweep did not release the call");
                if !outlasts {
                    until("the sweep did not end", || m.released.load(Ordering::SeqCst) == 1);
                }
            })));
            let mut task = task(route, sensitive);
            let inline = Arc::new(Inline {
                set,
                task: Mutex::default(),
                wakes: AtomicUsize::new(0),
                outcome: Mutex::default(),
            });
            match task.as_mut().poll(&mut Context::from_waker(&Waker::from(Arc::clone(&inline)))) {
                Poll::Ready(r) => *inline.outcome.lock().unwrap() = Some(r),
                Poll::Pending => *inline.task.lock().unwrap() = Some(task),
            }
            drop(polled_tx);
            let ended = ended.recv_timeout(HUNG);
            let c = m.prepares.made.lock().unwrap()[0];
            assert_eq!(c.submissions.load(Ordering::SeqCst), 0);
            assert_eq!(c.released.load(Ordering::SeqCst), 1);
            let code = if fails { ErrorCode::Module } else { ErrorCode::NotReady };
            let expected = (Ok(()), usize::from(outlasts), Some(Err(code)));
            // Not waited for: a wake under a lock leaves it locked.
            let outcome = inline.outcome.try_lock().map_or(None, |r| *r);
            let seen = (ended, inline.wakes.load(Ordering::SeqCst), outcome);
            if seen != expected {
                let case = [("sensitive", sensitive), ("destroy", destroys), ("failed", fails)];
                let case: Vec<_> = case.iter().filter(|c| c.1).map(|c| c.0).collect();
                hung.push(format!("{case:?}, wake {outlasts}: {seen:?}"));
            }
        }
        assert!(hung.is_empty(), "{hung:#?}");
    }

    /// Whichever of a task's submission and the sweep comes first, the task ends: with the call's completion
    /// when the Runtime got the call, else with NOT_READY.
    #[test]
    fn a_task_that_submits_at_a_close_ends() {
        for round in 0..if cfg!(miri) { 40 } else { 400 } {
            let (set, route, m) = leaked_set();
            *m.prepares.during.lock().unwrap() = Some(Box::new(|| {}));
            let ready = Arc::new(AtomicUsize::new(0));
            let start = |ready: &AtomicUsize| {
                ready.fetch_add(1, Ordering::SeqCst);
                while ready.load(Ordering::SeqCst) < 2 {
                    std::hint::spin_loop();
                }
            };
            let r = Arc::clone(&ready);
            let submits = std::thread::spawn(move || {
                BEFORE_SUBMIT.set(Some(Box::new(move || {
                    let c = m.prepares.made.lock().unwrap()[0];
                    c.inline.store(round % 2 == 0, Ordering::SeqCst);
                    c.completes_in_release.store(true, Ordering::SeqCst);
                    start(&r);
                    // Some rounds submit a little later into the close than others.
                    (0..round % 64 * 2).for_each(|_| std::hint::spin_loop());
                })));
                let mut task = task(route, round % 8 > 3);
                let polled = task.as_mut().poll(&mut Context::from_waker(Waker::noop()));
                (task, polled)
            });
            start(&ready);
            if round % 4 < 2 {
                set.close();
            } else {
                set.core.fail.bindings.end(&ServiceThread::new("mock"), &ReleaseSet::new());
            }
            let (mut task, mut polled) = submits.join().unwrap();
            if polled.is_pending() {
                polled = task.as_mut().poll(&mut Context::from_waker(Waker::noop()));
            }
            let c = m.prepares.made.lock().unwrap()[0];
            let submitted = c.submissions.load(Ordering::SeqCst);
            let expected = if submitted == 1 { Ok(()) } else { Err(ErrorCode::NotReady) };
            assert_eq!(polled, Poll::Ready(expected), "round {round}, {submitted} submissions");
            assert_eq!(c.released.load(Ordering::SeqCst), 1);
        }
    }

    /// The waker that a poll replaces may be the last of an abandoned task, which holds the last reference to the
    /// set. The close waits for the call's completion, and that hands over its outcome under the waiter's lock.
    #[test]
    fn a_poll_drops_the_old_waker_outside_the_lock() {
        struct Abandoned {
            _set: RouteSet,
        }

        impl std::task::Wake for Abandoned {
            fn wake(self: Arc<Self>) {
                panic!("the second poll replaced this");
            }
        }

        #[derive(Default)]
        struct Counts(AtomicUsize);

        impl std::task::Wake for Counts {
            fn wake(self: Arc<Self>) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }

        for sensitive in [false, true] {
            let (set, route, m) = owned_set();
            *m.prepares.during.lock().unwrap() = Some(Box::new(|| {}));
            let mut task = task(route, sensitive);
            let abandoned = Waker::from(Arc::new(Abandoned { _set: set }));
            assert!(task.as_mut().poll(&mut Context::from_waker(&abandoned)).is_pending());
            drop(abandoned);
            let c = m.prepares.made.lock().unwrap()[0];
            // The release finds the completion begun, on a thread of the Runtime.
            *c.in_release.lock().unwrap() = Some(Box::new(move || {
                std::thread::spawn(|| c.complete());
                until("no completion", || c.callbacks.lock().unwrap().is_none());
            }));
            let counts = Arc::new(Counts::default());
            let waker = Waker::from(Arc::clone(&counts));
            let polled = on_a_thread(move || {
                let polled = task.as_mut().poll(&mut Context::from_waker(&waker));
                (task, polled)
            });
            let (mut task, polled) =
                polled.recv_timeout(HUNG).expect("the completion and the poll wait for each other");
            assert_eq!(polled, Poll::Pending);
            assert_eq!(m.released.load(Ordering::SeqCst), 1, "the set was not closed");
            assert_eq!(counts.0.load(Ordering::SeqCst), 1);
            let polled = task.as_mut().poll(&mut Context::from_waker(Waker::noop()));
            assert_eq!(polled, Poll::Ready(Ok(())));
        }
    }

    /// What the handler captures may hold the last reference to the route set, or close it. No close waits
    /// for that: it may be the one that this one waits for.
    #[test]
    fn a_freed_handler_may_close_the_set() {
        let (set, _route, m) = owned_set();
        let last = Arc::new(Mutex::new(None::<RouteSet>));
        let held = Arc::clone(&last);
        let (call, c) = mock_prepare_on(&set, move |_| drop(held));
        *last.lock().unwrap() = Some(set);
        drop(last);
        assert_eq!(on_a_thread(|| drop(call)).recv_timeout(HUNG), Ok(()), "it hangs");
        assert_eq!(c.released.load(Ordering::SeqCst), 1);
        assert_eq!(m.released.load(Ordering::SeqCst), 1, "the set is still open");

        struct Closes(&'static RouteSet, std::sync::mpsc::Sender<()>);
        impl Drop for Closes {
            fn drop(&mut self) {
                self.1.send(()).unwrap();
                until("the first close did not begin", || self.0.core.is_closed());
                self.0.close();
            }
        }
        let (set, _route, m) = leaked_set();
        let (freeing_tx, freeing) = std::sync::mpsc::channel();
        let closes = Closes(set, freeing_tx);
        let (call, _) = mock_prepare_on(set, move |_| drop(closes));
        let release = on_a_thread(|| drop(call));
        freeing.recv_timeout(HUNG).expect("the handler was not freed");
        let first = on_a_thread(|| set.close());
        assert_eq!(release.recv_timeout(HUNG), Ok(()), "the two wait for each other");
        assert_eq!(first.recv_timeout(HUNG), Ok(()));
        assert_eq!(m.released.load(Ordering::SeqCst), 1);
    }

    /// [SPEC INTERFACE l.1956-1961] A close inside a handler cannot wait for that handler. A later one from
    /// outside does, and so does one that comes while somebody else waits for it.
    #[test]
    fn a_later_close_waits_for_the_handler_that_closed() {
        for in_end in [false, true] {
            let (set, route, m) = leaked_set();
            let (closed_tx, closed) = std::sync::mpsc::channel();
            let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
            let returned = Arc::new(AtomicBool::new(false));
            let (gate, done) = (Mutex::new(gate), Arc::clone(&returned));
            let body = move || {
                set.close();
                closed_tx.send(m.released.load(Ordering::SeqCst)).unwrap();
                // One under a completion's mark waits for nobody: this handler may wait for it.
                let marked = on_a_thread(move || {
                    let _mark = CompletionGuard::enter(u64::MAX);
                    set.close();
                });
                marked.recv_timeout(HUNG).expect("it waited for the handler that waits for it");
                let _ = gate.lock().unwrap().recv_timeout(HUNG);
                done.store(true, Ordering::SeqCst);
            };
            let sub = if in_end {
                let on_end: SubscriptionEndCallback = Box::new(move |_| body());
                let sub = route.subscribe_raw(c"a.b_event", Box::new(|_| {}), Some(on_end));
                let sub = sub.unwrap();
                sub.inner.signal_runtime_end(ErrorCode::NotReady);
                sub
            } else {
                let on_event: EventCallback = Box::new(move |_| body());
                let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
                sub.inner.push_event(vec![0xA0]);
                sub
            };
            assert_eq!(closed.recv_timeout(HUNG), Ok(1), "its close released the route");
            let closers = [(); 2].map(|()| {
                let returned = Arc::clone(&returned);
                on_a_thread(move || {
                    set.close();
                    returned.load(Ordering::SeqCst)
                })
            });
            let early = loop {
                match closers.iter().find_map(|c| c.try_recv().ok()) {
                    Some(returned) => break Some(returned),
                    None if sub.inner.worker.is_being_joined() => break None,
                    None => std::thread::yield_now(),
                }
            };
            assert_eq!(early, None, "it returned before the handler did");
            drop(gate_tx);
            for closer in closers {
                assert_eq!(closer.recv_timeout(HUNG), Ok(true));
            }
        }
    }

    /// The SDK's lines on standard error from this test, run in a child process. `None` is the child.
    fn lines_of_a_child(test: &str) -> Option<Vec<String>> {
        const CHILD: &str = "LCN_LINES_OF_A_CHILD";
        if std::env::var_os(CHILD).is_some() {
            return None;
        }
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("consumer::tests::{test}"), "--nocapture"])
            .env(CHILD, "1")
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{err}");
        Some(err.lines().filter(|l| l.starts_with("logos-sdk")).map(str::to_owned).collect())
    }

    /// [SPEC INTERFACE l.2041-2043] A close cannot release a call inside that call's own completion
    /// callback, and cannot wait there for somebody else's release of it. So it is refused, and a close from
    /// outside does it all. A close of another set goes on.
    #[test]
    #[cfg_attr(miri, ignore = "Miri has no processes")]
    fn a_close_in_an_own_completion_is_refused() {
        if let Some(lines) = lines_of_a_child("a_close_in_an_own_completion_is_refused") {
            let line = "logos-sdk: a route set's close inside a completion handler of one of its own calls \
                        is refused, and the set stays open (INTERFACE l.2043): close it from outside";
            assert_eq!(lines, [line; 4], "one line for each refusal");
            return;
        }
        for case in ["plain", "inside submit", "under another completion", "a release waits for it"]
        {
            let (set, _route, m) = leaked_set();
            let (other, _other_route, other_m) = leaked_set();
            let (_other_call, other_c) = mock_prepare_on(other, |_| {});
            let released_elsewhere = case == "a release waits for it";
            let own = Arc::new(std::sync::OnceLock::<(u64, &'static MockCall)>::new());
            let o = Arc::clone(&own);
            let (call, c) = mock_prepare_on(set, move |_| {
                let _inner =
                    (case == "under another completion").then(|| CompletionGuard::enter(u64::MAX));
                if released_elsewhere {
                    let (id, c) = *o.get().unwrap();
                    on_a_thread(move || set.core.releases.release_id(id));
                    until("no release", || c.releases_begun.load(Ordering::SeqCst) == 1);
                }
                other.close();
                set.close();
            });
            own.set((call.inner.call_id, c)).ok().unwrap();
            c.inline.store(case == "inside submit", Ordering::SeqCst);
            let completed = on_a_thread(move || {
                call.submit();
                c.complete();
                call
            });
            let call = completed.recv_timeout(HUNG).expect(case);
            let released = |c: &MockCall, m: &MockRoute| {
                (c.released.load(Ordering::SeqCst), m.released.load(Ordering::SeqCst))
            };
            assert_eq!(released(other_c, other_m), (1, 1), "the other set's close");
            assert!(!set.core.is_closed());
            assert_eq!(m.released.load(Ordering::SeqCst), 0, "the refused close changed something");
            assert_eq!(
                c.releases_begun.load(Ordering::SeqCst),
                usize::from(released_elsewhere),
                "{case}"
            );

            let closed = on_a_thread(move || set.close());
            closed.recv_timeout(HUNG).expect("the later close");
            drop(call);
            assert_eq!(released(c, m), (1, 1));
        }
    }

    /// [SPEC INTERFACE l.2043, l.2005] A drop cannot be refused: the set is left for destroy. It is not where
    /// another thread closes it already.
    #[test]
    #[cfg_attr(miri, ignore = "Miri has no processes")]
    fn a_set_dropped_in_an_own_completion_is_left_for_destroy() {
        if let Some(lines) =
            lines_of_a_child("a_set_dropped_in_an_own_completion_is_left_for_destroy")
        {
            let line = "logos-sdk: a route set was dropped inside a completion handler of one of its own \
                        calls (INTERFACE l.2043): it stays open until `destroy` closes it";
            assert_eq!(lines, [line]);
            return;
        }
        for closes in [false, true] {
            let (set, _route, m) = owned_set();
            let core = Arc::clone(&set.core);
            let last = Arc::new(Mutex::new(Some(set)));
            let (l, c) = (Arc::clone(&last), Arc::clone(&core));
            let drops = move |_| {
                let set = l.lock().unwrap().take();
                if closes {
                    let closer = Arc::clone(&c);
                    std::thread::spawn(move || closer.close());
                    until("the close did not begin", || c.is_closed());
                }
                drop(set);
            };
            let (call, mock) = mock_prepare_on(last.lock().unwrap().as_ref().unwrap(), drops);
            let completed = on_a_thread(move || {
                call.submit();
                mock.complete();
                call
            });
            let call = completed.recv_timeout(HUNG).expect("the drop waited for itself");
            let released =
                || [&mock.released, &m.released].map(|count| count.load(Ordering::SeqCst));
            if !closes {
                assert_eq!(released(), [0, 0]);
            }
            end_the_instance(&core.fail);
            assert_eq!(released(), [1, 1]);
            drop(call);
        }
    }

    /// [SPEC INTERFACE l.1935] Nor can a close release a route inside an operation on it, a call that re-entered
    /// the module for one. It is refused, and a close from outside does it all. A close of another set goes on.
    #[test]
    #[cfg_attr(miri, ignore = "Miri has no processes")]
    fn a_close_in_an_own_operation_is_refused() {
        if let Some(lines) = lines_of_a_child("a_close_in_an_own_operation_is_refused") {
            let line = "logos-sdk: a route set's close inside an operation on one of its own routes is \
                        refused, and the set stays open (INTERFACE l.1935): close it from outside";
            assert_eq!(lines, [line; 5], "one line for each refusal");
            return;
        }
        for operation in ["call", "prepare", "subscribe", "unsubscribe", "release"] {
            eprintln!("{operation}");
            let (other, _other_route, other_m) = leaked_set();
            let cell: Arc<std::sync::OnceLock<&'static RouteSet>> = Arc::default();
            let c = Arc::clone(&cell);
            let closes = Arc::new(move || {
                other.close();
                c.get().unwrap().close();
            });
            let in_call = Arc::clone(&closes);
            let (set, route, m) = owned_set_with(move || in_call());
            let set: &'static RouteSet = leak(set);
            cell.set(set).unwrap();
            let operated = on_a_thread(move || match operation {
                "call" => route.call_raw("ping", &[0xA0]).map(drop),
                "prepare" => {
                    *m.prepares.during.lock().unwrap() = Some(Box::new(move || closes()));
                    route.prepare_raw("ping", &[0xA0], None, false, |_| {}).map(drop)
                }
                "subscribe" => {
                    *m.in_subscribe.lock().unwrap() = Some(Box::new(move |_| closes()));
                    route.subscribe_raw(c"a.b_event", Box::new(|_| {}), None).map(drop)
                }
                "unsubscribe" => {
                    *m.in_unsubscribe.lock().unwrap() = Some(Box::new(move || closes()));
                    route.subscribe_raw(c"a.b_event", Box::new(|_| {}), None)?.unsubscribe()
                }
                _ => {
                    *m.in_release.lock().unwrap() = Some(Box::new(move || closes()));
                    route.release();
                    Ok(())
                }
            });
            assert_eq!(operated.recv_timeout(HUNG), Ok(Ok(())), "{operation}");
            assert_eq!(other_m.released.load(Ordering::SeqCst), 1, "the other set's close");
            assert!(!set.core.is_closed(), "{operation}: the refused close began");
            assert_eq!(m.released.load(Ordering::SeqCst), usize::from(operation == "release"));
            on_a_thread(|| set.close()).recv_timeout(HUNG).expect("the later close");
            assert_eq!(m.released.load(Ordering::SeqCst), 1, "{operation}");
        }
    }

    /// [SPEC INTERFACE l.1935, l.2005] A set whose last reference is dropped there is left for destroy. It is not
    /// where another thread closes it already.
    #[test]
    #[cfg_attr(miri, ignore = "Miri has no processes")]
    fn a_set_dropped_in_an_own_operation_is_left_for_destroy() {
        if let Some(lines) =
            lines_of_a_child("a_set_dropped_in_an_own_operation_is_left_for_destroy")
        {
            let line = "logos-sdk: a route set was dropped inside an operation on one of its own routes \
                        (INTERFACE l.1935): it stays open until `destroy` closes it";
            assert_eq!(lines, [line; 3]);
            return;
        }
        let cases = [
            "a call",
            "a call, closed elsewhere",
            "a refused subscription's handler",
            "a release that a handler hands off",
        ];
        for case in cases {
            eprintln!("{case}");
            let last = Arc::new(Mutex::new(None::<RouteSet>));
            let l = Arc::clone(&last);
            let (set, route, m) = owned_set_with(move || {
                let set = l.lock().unwrap().take().unwrap();
                if case == "a call, closed elsewhere" {
                    let core = Arc::clone(&set.core);
                    let closer = Arc::clone(&core);
                    std::thread::spawn(move || closer.close());
                    until("the close did not begin", || core.is_closed());
                }
                drop(set);
            });
            let core = Arc::clone(&set.core);
            let operated = on_a_thread(move || {
                if case == "a refused subscription's handler" {
                    m.refuses_subscribe.store(true, Ordering::SeqCst);
                    let on_event: EventCallback = Box::new(move |_| set.close());
                    route.subscribe_raw(c"a.b_event", on_event, None).is_err()
                } else if case == "a release that a handler hands off" {
                    // The set's service thread runs it, and frees the handler.
                    let own = route.clone();
                    let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
                    let gate = Mutex::new(gate);
                    let on_event: EventCallback = Box::new(move |_| {
                        let _last = &set;
                        let _ = gate.lock().unwrap().recv_timeout(HUNG);
                        own.release();
                    });
                    let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
                    sub.inner.push_event(vec![0xA0]);
                    let freed = Arc::downgrade(&sub.inner);
                    drop((sub, gate_tx));
                    until("the handler was not freed", || freed.strong_count() == 0);
                    until("no release", || m.released.load(Ordering::SeqCst) == 1);
                    true
                } else {
                    *last.lock().unwrap() = Some(set);
                    route.call_raw("ping", &[0xA0]).is_ok()
                }
            });
            assert_eq!(operated.recv_timeout(HUNG), Ok(true), "{case}");
            if case != "a call, closed elsewhere" {
                assert!(!core.is_closed());
                let handed_off = case == "a release that a handler hands off";
                assert_eq!(m.released.load(Ordering::SeqCst), usize::from(handed_off));
            }
            end_the_instance(&core.fail);
            assert_eq!(m.released.load(Ordering::SeqCst), 1, "{case}");
            until("the instance still has the set", || Arc::strong_count(&core) == 1);
        }
    }

    /// The end of `_MODULE_destroy`.
    fn end_the_instance(fail: &Arc<FailState>) {
        let fail = Arc::clone(fail);
        let ended = on_a_thread(move || {
            fail.bindings.end(&ServiceThread::new("mock"), &ReleaseSet::new());
        });
        ended.recv_timeout(HUNG).expect("destroy hung");
    }

    /// The instance keeps no set whose close is all done.
    #[test]
    fn the_instance_forgets_a_closed_set() {
        let (set, route, _) = owned_set();
        let core = Arc::downgrade(&set.core);
        drop((set, route));
        assert!(core.upgrade().is_none());
    }

    /// [SPEC INTERFACE l.1957] A handler that closed its set may hold the last reference to it. Its thread drops
    /// that after the handler, and destroy still waits for the thread.
    #[test]
    fn the_instance_keeps_a_set_that_its_worker_dropped() {
        let (set, route, _) = owned_set();
        let core = Arc::clone(&set.core);
        let (gate_tx, gate) = std::sync::mpsc::channel::<()>();
        let gate = Mutex::new(gate);
        let on_event: EventCallback = Box::new(move |_| {
            let _ = gate.lock().unwrap().recv_timeout(HUNG);
            set.close();
        });
        let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        let worker = Arc::clone(&sub.inner.worker);
        sub.inner.push_event(vec![0xA0]);
        drop((sub, route));
        drop(gate_tx);
        worker.join();
        assert!(core.is_closed());
        assert_eq!(Arc::strong_count(&core), 2, "this test's and the instance's");
        end_the_instance(&core.fail);
        assert_eq!(Arc::strong_count(&core), 1);
    }

    /// A call that re-entered the module does not wait for the close that waits for the call.
    #[test]
    fn a_second_close_does_not_wait_inside_an_operation() {
        let cell: Arc<std::sync::OnceLock<&'static RouteSet>> = Arc::default();
        let c = Arc::clone(&cell);
        let (entered_tx, entered) = std::sync::mpsc::channel();
        let (set, route, m) = owned_set_with(move || {
            let set = c.get().unwrap();
            entered_tx.send(()).unwrap();
            until("the first close did not begin", || set.core.is_closed());
            set.close();
        });
        let set: &'static RouteSet = leak(set);
        cell.set(set).unwrap();
        let call = on_a_thread(move || route.call_raw("ping", &[0xA0]));
        entered.recv_timeout(HUNG).unwrap();
        let first = on_a_thread(|| set.close());
        assert_eq!(call.recv_timeout(HUNG), Ok(Ok(vec![0xA0])), "the two wait for each other");
        assert_eq!(first.recv_timeout(HUNG), Ok(()));
        assert_eq!(m.released.load(Ordering::SeqCst), 1);

        // Nor inside a Runtime Control call's prepare.
        let (set, _route, _) = leaked_set();
        let prepares = rc_prepares(set);
        let (entered_tx, entered) = std::sync::mpsc::channel();
        *prepares.during.lock().unwrap() = Some(Box::new(move || {
            entered_tx.send(()).unwrap();
            until("the first close did not begin", || set.core.is_closed());
            set.close();
        }));
        let prepared = on_a_thread(move || {
            set.prepare_rc_raw("ping", &[0xA0], None, |_| {}).map(drop).map_err(|f| f.code())
        });
        entered.recv_timeout(HUNG).unwrap();
        let first = on_a_thread(|| set.close());
        let refused = prepared.recv_timeout(HUNG);
        assert_eq!(refused, Ok(Err(ErrorCode::NotReady)), "the two wait for each other");
        assert_eq!(first.recv_timeout(HUNG), Ok(()));
    }

    /// [G611, G612] A panic in any of a consumer's handlers fails the instance.
    #[test]
    fn a_handler_panic_fails_the_instance() {
        let handle = || mock_handle(|| {}).0;
        let reason = |route: &Route| {
            let until = std::time::Instant::now() + HUNG;
            while !route.inner.fail.is_failed() && std::time::Instant::now() < until {
                pause();
            }
            route.inner.fail.reason().map(str::to_owned)
        };

        let route = new_route(handle(), None);
        let on_event: EventCallback = Box::new(|_| panic!("a probe's panic"));
        let sub = route.subscribe_raw(c"a.b_event", on_event, None).unwrap();
        sub.inner.push_event(vec![0xA0]);
        assert_eq!(reason(&route).as_deref(), Some("panic in `event handler`"));

        let route = new_route(handle(), None);
        let on_end: SubscriptionEndCallback = Box::new(|_| panic!("a probe's panic"));
        let sub = route.subscribe_raw(c"a.b_event", Box::new(|_| {}), Some(on_end)).unwrap();
        sub.inner.signal_runtime_end(ErrorCode::NotReady);
        assert_eq!(reason(&route).as_deref(), Some("panic in `subscription end handler`"));

        let route = new_route(handle(), Some(Box::new(|_| panic!("a probe's panic"))));
        let st = RouteCbState { route_id: route.inner.id, inner: Arc::downgrade(&route.inner) };
        // SAFETY: the call's user data is `st`.
        unsafe {
            route_end_trampoline(ErrorCode::NotReady.raw(), (&raw const st).cast_mut().cast())
        };
        assert_eq!(reason(&route).as_deref(), Some("panic in `route end handler`"));

        let route = new_route(handle(), None);
        let cb = CompletionBox {
            call_id: route.inner.releases.alloc_id(),
            fail: Arc::clone(&route.inner.fail),
            on_done: Some(OnDone::Handler(Box::new(|_| panic!("a probe's panic")))),
        };
        // SAFETY: the call's one completion.
        unsafe { complete_ok(cb, &[]) };
        assert_eq!(reason(&route).as_deref(), Some("panic in `completion handler`"));
    }

    unsafe fn complete_ok(cb: CompletionBox, response: &[u8]) {
        let cb = Box::into_raw(Box::new(cb));
        // SAFETY: the call's one completion, whose user data is `cb`.
        unsafe {
            consumer_complete_trampoline(
                cb.cast(),
                LogosResult::OK,
                response.as_ptr(),
                response.len(),
                LogosResponseOwner::EMPTY,
            );
        }
    }

    /// [G612] (Fable P12) A failed instance starts no handler of the consumer's, but the SDK's own
    /// part of each goes on: a task that awaits a call wakes, with MODULE_ERROR for the result.
    #[test]
    fn a_failed_instance_starts_no_handler() {
        let ran = Arc::new(AtomicUsize::new(0));
        let count = || {
            let ran = Arc::clone(&ran);
            move || {
                ran.fetch_add(1, Ordering::SeqCst);
            }
        };
        let (event, sub_end, route_end, done) = (count(), count(), count(), count());
        let route = new_route(mock_handle(|| {}).0, Some(Box::new(move |_| route_end())));
        let on_end: SubscriptionEndCallback = Box::new(move |_| sub_end());
        let sub = route.subscribe_raw(c"a.b_event", Box::new(move |_| event()), Some(on_end));
        let sub = sub.unwrap();
        let fail = Arc::clone(&route.inner.fail);
        assert!(fail.fail("a probe's failure".to_owned()));

        sub.inner.push_event(vec![0xA0]);
        sub.inner.signal_runtime_end(ErrorCode::NotReady);
        sub.inner.worker.join();
        assert!(sub.inner.end_fired.load(Ordering::SeqCst), "the subscription ended");

        let st = RouteCbState { route_id: route.inner.id, inner: Arc::downgrade(&route.inner) };
        // SAFETY: the call's user data is `st`.
        unsafe {
            route_end_trampoline(ErrorCode::NotReady.raw(), (&raw const st).cast_mut().cast())
        };

        let call_id = route.inner.releases.alloc_id();
        let waiter = AsyncWaiter::new(false);
        for on_done in [OnDone::Handler(Box::new(move |_| done())), OnDone::Task(waiter.clone())] {
            let cb = CompletionBox { call_id, fail: Arc::clone(&fail), on_done: Some(on_done) };
            // SAFETY: each call's one completion.
            unsafe { complete_ok(cb, &[0xA0]) };
        }
        let result = waiter.state.lock().unwrap().result.take();
        assert_eq!(result, Some(Err(Failure::module(FAILED_MESSAGE))));
        assert_eq!(ran.load(Ordering::SeqCst), 0);
    }
}
