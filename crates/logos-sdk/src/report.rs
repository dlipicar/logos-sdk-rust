//! Minimal prepared `report_failure` call and per-instance release set (stepSDK-plan §3.3 S7,
//! §3.4 Q4(a), Fable P6/P7/S4/S10).
//!
//! When a ready module instance catches its first panic, the SDK submits a prepared
//! `report_failure` call on the instance's Runtime Control binding carrying fixed text
//! (`"panic in `<method>`"`), never the panic payload. Release follows INTERFACE §2.9.1:
//!
//! - a call is never released from inside its own completion callback (IF l.2043): the completion
//!   clears the response owner and hands the release off to the module thread (confined) or the
//!   instance's service thread (shared);
//! - release waits for any active `submit` to return before calling `vtable.release` (IF l.2039);
//! - every entry has at most one releaser (Fable S7: take out of the set under lock);
//! - at destroy step 4, [`ReleaseSet::sweep`] releases whatever remains before `_MODULE_destroy`
//!   returns (IF l.2005);
//! - if a panic is caught inside a Runtime Control end callback, the `report_failure` submission
//!   is deferred to the service thread (Fable S10).

use crate::abi::{
    LOGOS_ASYNC_CALL_ABI_VERSION, LogosAsyncCall, LogosAsyncCallVtable, LogosAsyncCallbacks,
    LogosAsyncOptions, LogosResponseOwner, LogosResult, LogosRuntimeControlBinding,
};
use crate::cbor;
use crate::failure::{ErrorCode, Failure};
use crate::panic;
use crate::runtime_control::logos::runtime_control::{Reason, ReportFailureRequest};
use crate::service::{
    CompletionGuard, InOperation, ServiceThread, is_in_completion, is_in_rc_end_callback,
};
use crate::threads::Worker;
use crate::typed::{BoundedText, Encode};
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Weak};
use std::thread::ThreadId;

/// Callback used to hand off a release task off the completion callback thread.
pub type HandoffFn = Arc<dyn Fn(Box<dyn FnOnce() + Send + 'static>) -> bool + Send + Sync>;

/// What a prepared call's completion callback gets as its `user_data`, a `Box`'s pointer. The completion of a
/// submitted call takes it back. Dropped, this frees it: for a call whose completion never runs, which is one
/// that was not prepared, or that was released unsubmitted [SPEC INTERFACE l.2040, l.2045].
pub(crate) struct CallbackState {
    user_data: *mut c_void,
    free: unsafe fn(*mut c_void),
}

// SAFETY: it owns a `Send` value, as `new` asks.
unsafe impl Send for CallbackState {}

impl CallbackState {
    pub(crate) fn new<T: Send + 'static>(state: T) -> Self {
        unsafe fn free<T>(user_data: *mut c_void) {
            // SAFETY: `new`'s pointer, which nobody else takes back.
            let state = unsafe { Box::from_raw(user_data.cast::<T>()) };
            // It may hold a handler of the author's, whose drop may panic.
            panic::drop_quietly(state);
        }
        CallbackState { user_data: Box::into_raw(Box::new(state)).cast(), free: free::<T> }
    }

    pub(crate) fn user_data(&self) -> *mut c_void {
        self.user_data
    }
}

impl Drop for CallbackState {
    fn drop(&mut self) {
        // SAFETY: `new` made the two for each other, and this is dropped only where no completion runs.
        unsafe { (self.free)(self.user_data) };
    }
}

/// Heap-pinned `LogosAsyncCall` slot so its address never moves while `submit`/`cancel` run
/// outside the lock and `release` waits for `in_op == 0` (IF l.2039).
struct PinnedCallSlot {
    raw: *mut LogosAsyncCall,
    state: Mutex<PinnedState>,
    cv: Condvar,
}

struct PinnedState {
    in_op: usize,
    phase: Phase,
}

/// How far a call is, and with it who frees its callback's state.
enum Phase {
    /// Not submitted: whoever releases the call.
    Prepared(CallbackState),
    /// Submitted: the completion.
    Submitted,
    /// The release has begun.
    Released,
}

// SAFETY: Access to `raw` is strictly serialized between `submit`/`cancel` (holding `in_op > 0`)
// and `release` (which waits for `in_op == 0`, runs `vtable.release` once, and frees `raw`).
unsafe impl Send for PinnedCallSlot {}
// SAFETY: As above.
unsafe impl Sync for PinnedCallSlot {}

impl PinnedCallSlot {
    fn new(call: LogosAsyncCall, callback: CallbackState) -> Arc<Self> {
        let raw = Box::into_raw(Box::new(call));
        Arc::new(PinnedCallSlot {
            raw,
            state: Mutex::new(PinnedState { in_op: 0, phase: Phase::Prepared(callback) }),
            cv: Condvar::new(),
        })
    }

    /// Submits the call, once. From here on its completion runs, whatever becomes of the submission
    /// [SPEC INTERFACE l.2010].
    fn submit(&self) {
        let submit_fn = {
            let mut g = match self.state.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            if !matches!(g.phase, Phase::Prepared(_)) {
                return;
            }
            // SAFETY: `self.raw` stays allocated until the phase is `Released` after `in_op == 0`.
            let vt = unsafe { (*self.raw).vtable };
            if vt.is_null() {
                return;
            }
            // SAFETY: `vt` is valid per `check_async_call`.
            let Some(f) = (unsafe { (*vt).submit }) else {
                return;
            };
            if let Phase::Prepared(callback) = std::mem::replace(&mut g.phase, Phase::Submitted) {
                std::mem::forget(callback);
            }
            g.in_op += 1;
            f
        };
        let _ = panic::catch(|| {
            // SAFETY: `self.raw` is pinned and `in_op > 0` blocks `release` until we decrement.
            unsafe { submit_fn(self.raw) };
        });
        let mut g = match self.state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.in_op -= 1;
        if g.in_op == 0 {
            self.cv.notify_all();
        }
    }

    fn cancel(&self) {
        let cancel_fn = {
            let mut g = match self.state.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            if matches!(g.phase, Phase::Released) {
                return;
            }
            // SAFETY: `self.raw` stays allocated until the phase is `Released` after `in_op == 0`.
            let vt = unsafe { (*self.raw).vtable };
            if vt.is_null() {
                return;
            }
            // SAFETY: `vt` is valid per `check_async_call`.
            let f = unsafe { (*vt).cancel };
            g.in_op += 1;
            f
        };
        if let Some(f) = cancel_fn {
            let _ = panic::catch(|| {
                // SAFETY: `self.raw` is pinned and `in_op > 0` blocks `release` until we decrement.
                unsafe { f(self.raw) };
            });
        }
        let mut g = match self.state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.in_op -= 1;
        if g.in_op == 0 {
            self.cv.notify_all();
        }
    }

    /// Releases the call, once. Answers the callback's state of one that was not submitted, for the caller to
    /// drop.
    #[must_use]
    fn release_once(&self) -> Option<CallbackState> {
        let (release_fn, callback) = {
            let mut g = match self.state.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            while g.in_op > 0 {
                g = match self.cv.wait(g) {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
            }
            let callback = match std::mem::replace(&mut g.phase, Phase::Released) {
                Phase::Prepared(callback) => Some(callback),
                Phase::Submitted => None,
                Phase::Released => return None,
            };
            // SAFETY: `self.raw` is still alive and no other thread holds `in_op`.
            let vt = unsafe { (*self.raw).vtable };
            let release_fn = if vt.is_null() {
                None
            } else {
                // SAFETY: `vt` is valid per `check_async_call`.
                unsafe { (*vt).release }
            };
            (release_fn, callback)
        };
        if let Some(f) = release_fn {
            let _ = panic::catch(|| {
                // SAFETY: `release` runs at most once, with no concurrent `submit`/`cancel`.
                unsafe { f(self.raw) };
            });
        }
        // SAFETY: `self.raw` was allocated by `Box::into_raw` and is never touched again.
        unsafe {
            drop(Box::from_raw(self.raw));
        }
        callback
    }
}

impl Drop for PinnedCallSlot {
    fn drop(&mut self) {
        // Ensure no memory leak if a slot is somehow dropped without `release_once`.
        drop(self.release_once());
    }
}

/// The next prepared call's id. One sequence for every set, so that a completion's mark names its call.
static NEXT_CALL_ID: AtomicU64 = AtomicU64::new(1);

/// One call's preparation, from before the binding's `prepare_call`. Dropped, it is over.
pub(crate) struct Preparing<'a> {
    set: &'a ReleaseSet,
    pub(crate) id: u64,
}

impl Preparing<'_> {
    /// Adds the call that was prepared with `callback`, which it takes. After a sweep that began meanwhile the
    /// call is released instead, unsubmitted, and refused: the sweep waits for that, unless it ran on this
    /// thread. `callback` is given back then, for the caller to drop once the preparation is over.
    pub(crate) fn register(
        self,
        call: LogosAsyncCall,
        callback: &mut Option<CallbackState>,
    ) -> Result<(), Failure> {
        let slot = PinnedCallSlot::new(call, callback.take().expect("the call's"));
        {
            let mut g = self.set.lock();
            if !g.swept {
                g.live.insert(self.id, slot);
                return Ok(());
            }
        }
        *callback = slot.release_once();
        Err(swept())
    }
}

impl Drop for Preparing<'_> {
    fn drop(&mut self) {
        self.set.lock().preparing.retain(|(id, _)| *id != self.id);
        self.set.changed.notify_all();
    }
}

pub(crate) fn swept() -> Failure {
    Failure::new(ErrorCode::NotReady, "the route set is being closed")
}

/// Per-instance set of live prepared calls (Fable S7: one releaser per entry, swept at destroy).
pub struct ReleaseSet {
    calls: Mutex<Calls>,
    /// A release or a prepare returned.
    changed: Condvar,
    /// The workers whose own handler closed the route set, which could not wait for them.
    workers: Mutex<Vec<Arc<Worker>>>,
}

#[derive(Default)]
struct Calls {
    live: HashMap<u64, Arc<PinnedCallSlot>>,
    /// The calls whose release has begun and has not returned, and the thread it runs on.
    releasing: Vec<(u64, ThreadId)>,
    /// The same of those being prepared.
    preparing: Vec<(u64, ThreadId)>,
    /// A sweep has begun: no call is added.
    swept: bool,
    #[cfg(test)]
    waiting: usize,
    #[cfg(test)]
    waiting_releases: usize,
}

impl std::fmt::Debug for ReleaseSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReleaseSet").finish()
    }
}

impl Default for ReleaseSet {
    fn default() -> Self {
        Self::new()
    }
}

impl ReleaseSet {
    /// Creates an empty release set.
    pub fn new() -> Self {
        ReleaseSet { calls: Mutex::default(), changed: Condvar::new(), workers: Mutex::default() }
    }

    fn lock(&self) -> MutexGuard<'_, Calls> {
        self.calls.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub(crate) fn alloc_id(&self) -> u64 {
        NEXT_CALL_ID.fetch_add(1, Ordering::Relaxed)
    }

    /// Begins a call's preparation. Refused once a sweep has begun.
    pub(crate) fn prepare(&self) -> Result<Preparing<'_>, Failure> {
        let mut g = self.lock();
        if g.swept {
            return Err(swept());
        }
        let id = self.alloc_id();
        g.preparing.push((id, std::thread::current().id()));
        Ok(Preparing { set: self, id })
    }

    pub(crate) fn submit_id(&self, id: u64) {
        let slot = self.lock().live.get(&id).cloned();
        if let Some(s) = slot {
            let _inside = InOperation::enter();
            s.submit();
        }
    }

    pub(crate) fn cancel_id(&self, id: u64) {
        let slot = self.lock().live.get(&id).cloned();
        if let Some(s) = slot {
            let _inside = InOperation::enter();
            s.cancel();
        }
    }

    /// Takes entry `id` out of the set under lock and releases it outside the lock (Fable S7). Answers false
    /// where that has begun already: see [`wait_for_release`](Self::wait_for_release).
    pub fn release_id(&self, id: u64) -> bool {
        let slot = {
            let mut g = self.lock();
            let slot = g.live.remove(&id);
            if slot.is_some() {
                g.releasing.push((id, std::thread::current().id()));
            }
            slot
        };
        if let Some(s) = &slot {
            self.release_taken(id, s);
        }
        slot.is_some()
    }

    /// Waits for the end of the release of `id` that began before this thread's, and so for the call's completion
    /// [SPEC INTERFACE l.2041, l.2045]. Not for a thread that a release or a close may be waiting for.
    pub(crate) fn wait_for_release(&self, id: u64) {
        let mut g = self.lock();
        #[cfg(test)]
        {
            g.waiting_releases += 1;
        }
        while g.releasing.iter().any(|(i, _)| *i == id) {
            g = self.changed.wait(g).unwrap_or_else(|p| p.into_inner());
        }
        #[cfg(test)]
        {
            g.waiting_releases -= 1;
        }
    }

    /// Releases a call that is in `releasing` for this thread.
    fn release_taken(&self, id: u64, slot: &PinnedCallSlot) {
        let _inside = InOperation::enter();
        let callback = slot.release_once();
        self.lock().releasing.retain(|(i, _)| *i != id);
        self.changed.notify_all();
        // Only now: what the handler captured may close the route set, and wait for a close that waits for
        // the releases of other threads.
        drop(callback);
    }

    /// Releases every prepared call still in the set (destroy step 4, IF l.2005), and waits for the
    /// releases and prepares that run on other threads: a detached lane's job may be in one. Never for this
    /// thread's own, which go on when this returns. No call is prepared any more.
    pub fn sweep(&self) {
        let me = std::thread::current().id();
        let remaining: Vec<(u64, Arc<PinnedCallSlot>)> = {
            let mut g = self.lock();
            g.swept = true;
            let remaining: Vec<_> = g.live.drain().collect();
            g.releasing.extend(remaining.iter().map(|(id, _)| (*id, me)));
            remaining
        };
        for (id, slot) in remaining {
            self.release_taken(id, &slot);
        }
        let mut g = self.lock();
        #[cfg(test)]
        {
            g.waiting += 1;
        }
        while g.releasing.iter().chain(&g.preparing).any(|(_, thread)| *thread != me) {
            g = self.changed.wait(g).unwrap_or_else(|p| p.into_inner());
        }
        #[cfg(test)]
        {
            g.waiting -= 1;
        }
    }

    /// Whether this thread is inside the completion callback of a call that is not released yet. Its
    /// release waits for that callback (IF l.2041-2043), so this thread can neither make it nor wait for it.
    pub(crate) fn completes_here(&self) -> bool {
        let g = self.lock();
        let mut ids = g.live.keys().chain(g.releasing.iter().map(|(id, _)| id));
        ids.any(|id| is_in_completion(*id))
    }

    /// Keeps the worker thread this is for a later [`join_workers`](Self::join_workers).
    pub(crate) fn keep_worker(&self, worker: Arc<Worker>) {
        self.workers.lock().unwrap_or_else(|p| p.into_inner()).push(worker);
    }

    /// Waits for the workers that were kept. Everybody who calls it does. False on one of them, which cannot
    /// wait for itself.
    pub(crate) fn join_workers(&self) -> bool {
        let workers = self.workers.lock().unwrap_or_else(|p| p.into_inner()).clone();
        workers.iter().for_each(|worker| worker.join());
        !workers.iter().any(|worker| worker.is_current())
    }

    /// The sweeps that wait for another thread.
    #[cfg(test)]
    pub(crate) fn waiting_sweeps(&self) -> usize {
        self.lock().waiting
    }

    /// The releases that wait for another thread's.
    #[cfg(test)]
    pub(crate) fn waiting_releases(&self) -> usize {
        self.lock().waiting_releases
    }

    /// Number of currently tracked prepared calls (for tests).
    pub fn len(&self) -> usize {
        self.lock().live.len()
    }

    /// Whether no prepared calls are tracked.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Validates a prepared `LogosAsyncCall` returned by `prepare_call`.
unsafe fn check_async_call(call: &LogosAsyncCall) -> bool {
    if call.vtable.is_null() || call.state.is_null() {
        return false;
    }
    // SAFETY: `call.vtable` is non-null.
    let (ver, size) = unsafe { ((*call.vtable).abi_version, (*call.vtable).struct_size) };
    if ver != LOGOS_ASYNC_CALL_ABI_VERSION || size < size_of::<LogosAsyncCallVtable>() {
        return false;
    }
    // SAFETY: extent covers `LogosAsyncCallVtable`.
    let vt = unsafe { &*call.vtable };
    vt.submit.is_some() && vt.cancel.is_some() && vt.release.is_some()
}

struct ReportCompletionCtx {
    module_name: String,
    call_id: u64,
    releases: Weak<ReleaseSet>,
    handoff: HandoffFn,
}

unsafe extern "C" fn report_complete_trampoline(
    user_data: *mut c_void,
    result: LogosResult,
    _response_cbor: *const u8,
    _response_cbor_len: usize,
    mut owner: LogosResponseOwner,
) {
    let _ = panic::catch(|| {
        // Clear the response owner first after reading status (IF §2.7.1, §2.9.1).
        let code = result.code;
        // SAFETY: `owner` is passed by value from the Runtime completion callback.
        unsafe { owner.clear() };
        if user_data.is_null() {
            return;
        }
        // SAFETY: `user_data` was created by `Box::into_raw(Box::new(ReportCompletionCtx))` and
        // `complete` is called at most once per submitted call.
        let ctx = unsafe { Box::from_raw(user_data.cast::<ReportCompletionCtx>()) };
        let _guard = CompletionGuard::enter(ctx.call_id);
        if code != ErrorCode::Ok.raw() {
            panic::log_line(&format!(
                "{}: report_failure completed with error code {}",
                ctx.module_name, code.0
            ));
        }
        // Hand off release so we NEVER call `vtable.release` from inside this completion callback
        // (IF l.2043). The entry stays in `ReleaseSet` until the handed-off task runs, so if the
        // hand-off is refused at teardown, destroy's sweep still releases it (Fable S7/S8).
        let releases = ctx.releases;
        let call_id = ctx.call_id;
        let _posted = (ctx.handoff)(Box::new(move || {
            if let Some(set) = releases.upgrade() {
                set.release_id(call_id);
            }
        }));
    });
}

fn clip_utf8(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Encodes `logos.runtime_control.report_failure_request` with fixed text `reason` (Fable P7).
pub fn encode_report_failure_request(reason: &str) -> Vec<u8> {
    let clipped = clip_utf8(reason, 512);
    let bounded = BoundedText::<0, 512>::new(clipped)
        .unwrap_or_else(|_| BoundedText::<0, 512>::new("panic in module").expect("valid ASCII"));
    let req = ReportFailureRequest { reason: Some(Reason(bounded)) };
    let mut out = Vec::new();
    req.encode(&mut out);
    debug_assert!(cbor::decode(&out, &cbor::DecodeOptions::PAYLOAD).is_ok());
    out
}

/// Submits a minimal prepared `report_failure` call on `rt_binding` (stepSDK-plan §3.4; S4, S10).
///
/// If called from inside a Runtime Control end callback, defers submission to `service` (Fable
/// S10). Errors are logged and never retried.
///
/// # Safety
///
/// `rt_binding` must be null or a valid Runtime Control binding that outlives this call (and if
/// deferred via `service`, outlives `service.shutdown_and_join()`).
pub unsafe fn submit_report_failure(
    module_name: &str,
    rt_binding: *const LogosRuntimeControlBinding,
    reason: &str,
    releases: &Arc<ReleaseSet>,
    handoff: &HandoffFn,
    service: &Arc<ServiceThread>,
) {
    if rt_binding.is_null() {
        return;
    }
    if is_in_rc_end_callback() {
        // Fable S10: cannot invoke `prepare_call` on the binding from inside its own end callback.
        let mod_name = module_name.to_owned();
        let binding_addr = rt_binding as usize;
        let reason_owned = reason.to_owned();
        let rel = Arc::clone(releases);
        let ho = Arc::clone(handoff);
        let res = service.post(Box::new(move || {
            // SAFETY: service thread is joined during destroy step 4 before `_MODULE_destroy`
            // returns, so `rt_binding` remains valid until this task finishes.
            unsafe {
                submit_report_failure_now(
                    &mod_name,
                    binding_addr as *const LogosRuntimeControlBinding,
                    &reason_owned,
                    &rel,
                    &ho,
                );
            }
        }));
        if res.is_err() {
            panic::log_line(&format!(
                "{module_name}: could not defer report_failure to service thread"
            ));
        }
        return;
    }
    // SAFETY: caller guarantees `rt_binding` is valid.
    unsafe {
        submit_report_failure_now(module_name, rt_binding, reason, releases, handoff);
    }
}

unsafe fn submit_report_failure_now(
    module_name: &str,
    rt_binding: *const LogosRuntimeControlBinding,
    reason: &str,
    releases: &Arc<ReleaseSet>,
    handoff: &HandoffFn,
) {
    if rt_binding.is_null() {
        return;
    }
    // SAFETY: `rt_binding` was validated at init and stays valid until destroy returns.
    let vtable = unsafe { (*rt_binding).vtable };
    if vtable.is_null() {
        return;
    }
    // SAFETY: `vtable` was validated at init.
    let Some(prepare_call) = (unsafe { (*vtable).prepare_call }) else {
        return;
    };
    // Refused once the set is swept. Nobody gets here then: a direct report runs inside a use, which destroy
    // waits for before it sweeps, and a deferred one on the service thread, which it joins first.
    let Ok(preparing) = releases.prepare() else {
        return;
    };
    let payload = encode_report_failure_request(reason);
    let call_id = preparing.id;
    let callback = CallbackState::new(ReportCompletionCtx {
        module_name: module_name.to_owned(),
        call_id,
        releases: Arc::downgrade(releases),
        handoff: Arc::clone(handoff),
    });
    let user_data = callback.user_data();
    let mut callback = Some(callback);
    let opts = LogosAsyncOptions {
        abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
        struct_size: size_of::<LogosAsyncOptions>(),
        has_timeout: false,
        timeout_ms: 0,
    };
    let callbacks = LogosAsyncCallbacks {
        abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
        struct_size: size_of::<LogosAsyncCallbacks>(),
        complete: Some(report_complete_trampoline),
        user_data,
    };
    let mut raw_call = LogosAsyncCall { vtable: std::ptr::null(), state: std::ptr::null_mut() };
    let method = c"report_failure";
    // SAFETY: all pointers are valid for the duration of `prepare_call`.
    let r = unsafe {
        prepare_call(
            rt_binding,
            method.as_ptr(),
            payload.as_ptr(),
            payload.len(),
            &opts,
            &callbacks,
            &mut raw_call,
        )
    };
    if r.code != ErrorCode::Ok.raw() {
        panic::log_line(&format!(
            "{module_name}: report_failure prepare_call failed with code {}",
            r.code.0
        ));
        return;
    }
    // SAFETY: `raw_call` was populated by a successful `prepare_call`.
    if !unsafe { check_async_call(&raw_call) } {
        panic::log_line(&format!("{module_name}: report_failure returned malformed async call"));
        return;
    }
    if preparing.register(raw_call, &mut callback).is_ok() {
        releases.submit_id(call_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::leak;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn encode_report_failure_round_trips() {
        let bytes = encode_report_failure_request("panic in `trigger_panic`");
        let val = cbor::decode(&bytes, &cbor::DecodeOptions::PAYLOAD).unwrap();
        assert_eq!(val.get("reason").and_then(|v| v.as_str()), Some("panic in `trigger_panic`"));
    }

    /// A call's Runtime side, which completes it inside `submit`. The binding's state as well.
    #[derive(Default)]
    struct Mock {
        /// What a prepare sweeps before it answers.
        sweeps: Option<Arc<ReleaseSet>>,
        callbacks: Mutex<Option<LogosAsyncCallbacks>>,
        submitted: AtomicUsize,
        released: AtomicUsize,
    }
    unsafe fn mock(call: *mut LogosAsyncCall) -> &'static Mock {
        // SAFETY: the test's leaked mock.
        unsafe { &*(*call).state.cast::<Mock>() }
    }
    unsafe extern "C" fn submit(call: *mut LogosAsyncCall) {
        // SAFETY: as above.
        let m = unsafe { mock(call) };
        m.submitted.fetch_add(1, Ordering::SeqCst);
        let callbacks = m.callbacks.lock().unwrap().take().unwrap();
        let (none, owner) = (std::ptr::null(), LogosResponseOwner::EMPTY);
        // SAFETY: the call's one completion.
        unsafe {
            callbacks.complete.unwrap()(callbacks.user_data, LogosResult::OK, none, 0, owner)
        };
    }
    unsafe extern "C" fn cancel(_: *mut LogosAsyncCall) {}
    unsafe extern "C" fn release(call: *mut LogosAsyncCall) {
        // SAFETY: as above.
        unsafe { mock(call) }.released.fetch_add(1, Ordering::SeqCst);
    }
    static CALL: LogosAsyncCallVtable = LogosAsyncCallVtable {
        abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
        struct_size: size_of::<LogosAsyncCallVtable>(),
        submit: Some(submit),
        cancel: Some(cancel),
        release: Some(release),
    };

    fn mock_call(m: &'static Mock) -> LogosAsyncCall {
        LogosAsyncCall { vtable: &CALL, state: (&raw const *m).cast_mut().cast() }
    }

    /// A call whose release began gets no submission, whoever still had hold of it. Who drops it releases it.
    #[test]
    fn a_released_call_is_not_submitted() {
        let state = Arc::new(());
        let m: &'static Mock = leak(Mock::default());
        let slot = PinnedCallSlot::new(mock_call(m), CallbackState::new(Arc::clone(&state)));
        let callback = slot.release_once();
        slot.submit();
        slot.cancel();
        assert!(slot.release_once().is_none());
        assert_eq!(Arc::strong_count(&state), 2);
        drop(callback);
        assert_eq!(Arc::strong_count(&state), 1);
        drop(slot);
        drop(PinnedCallSlot::new(mock_call(m), CallbackState::new(Arc::clone(&state))));
        assert_eq!(Arc::strong_count(&state), 1, "the dropped call's state is still there");
        assert_eq!(m.submitted.load(Ordering::SeqCst), 0);
        assert_eq!(m.released.load(Ordering::SeqCst), 2);
    }

    /// [SPEC INTERFACE l.2005, l.2010, l.2040] The state of a report's completion is freed once: by the completion
    /// of a report that was submitted, else by the release. One prepared while its set is swept is released.
    #[test]
    fn a_report_frees_its_completions_state() {
        use crate::abi::{LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION, LogosRuntimeControlVtable};
        use std::ffi::c_char;

        unsafe extern "C" fn prepare(
            rc: *const LogosRuntimeControlBinding,
            _: *const c_char,
            _: *const u8,
            _: usize,
            _: *const LogosAsyncOptions,
            callbacks: *const LogosAsyncCallbacks,
            out: *mut LogosAsyncCall,
        ) -> LogosResult {
            // SAFETY: the SDK's pointers, and the test's mock.
            unsafe {
                let m = &*(*rc).state.cast::<Mock>();
                *m.callbacks.lock().unwrap() = Some(callbacks.read());
                if let Some(set) = &m.sweeps {
                    set.sweep();
                }
                out.write(LogosAsyncCall { vtable: &CALL, state: (*rc).state });
            }
            LogosResult::OK
        }
        static CONTROL: LogosRuntimeControlVtable = LogosRuntimeControlVtable {
            abi_version: LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION,
            struct_size: size_of::<LogosRuntimeControlVtable>(),
            call: None,
            release_response: None,
            subscribe: None,
            unsubscribe: None,
            materialize_route: None,
            connect_remote: None,
            release: None,
            prepare_call: Some(prepare),
            observe_subscription_end: None,
        };

        for swept in [false, true] {
            let releases = Arc::new(ReleaseSet::new());
            let sweeps = swept.then(|| Arc::clone(&releases));
            let m: &'static Mock = leak(Mock { sweeps, ..Mock::default() });
            let state = (&raw const *m).cast_mut().cast::<c_void>();
            let rc = LogosRuntimeControlBinding { vtable: &CONTROL, state };
            // The completion's state holds this.
            let handoff: HandoffFn = Arc::new(|_| false);
            let service = Arc::new(ServiceThread::new("report"));
            // SAFETY: `rc` outlives the call.
            unsafe { submit_report_failure("m", &rc, "a reason", &releases, &handoff, &service) };
            releases.sweep();
            assert_eq!(m.submitted.load(Ordering::SeqCst), usize::from(!swept));
            assert_eq!(m.released.load(Ordering::SeqCst), 1);
            assert_eq!(Arc::strong_count(&handoff), 1, "the completion's state is still there");
        }
    }

    #[test]
    fn deferred_report_failure_runs_on_service_thread_outside_rc_end_callback() {
        use crate::abi::{LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION, LogosRuntimeControlVtable};
        use crate::service::RcEndCallbackGuard;
        use std::ffi::c_char;

        static PREP_COUNT: AtomicUsize = AtomicUsize::new(0);
        static SUB_COUNT: AtomicUsize = AtomicUsize::new(0);
        static REL_COUNT: AtomicUsize = AtomicUsize::new(0);

        struct MockCall {
            cb: LogosAsyncCallbacks,
        }
        unsafe extern "C" fn m_sub(c: *mut LogosAsyncCall) {
            SUB_COUNT.fetch_add(1, Ordering::SeqCst);
            // SAFETY: test mock state.
            let mc = unsafe { &*(*c).state.cast::<MockCall>() };
            if let Some(f) = mc.cb.complete {
                let ud = mc.cb.user_data as usize;
                std::thread::spawn(move || {
                    // SAFETY: invoking completion with empty owner.
                    unsafe {
                        f(
                            ud as *mut c_void,
                            LogosResult::OK,
                            std::ptr::null(),
                            0,
                            LogosResponseOwner::EMPTY,
                        );
                    }
                });
            }
        }
        unsafe extern "C" fn m_can(_: *mut LogosAsyncCall) {}
        unsafe extern "C" fn m_rel(c: *mut LogosAsyncCall) {
            REL_COUNT.fetch_add(1, Ordering::SeqCst);
            // SAFETY: freeing mock state once.
            unsafe { drop(Box::from_raw((*c).state.cast::<MockCall>())) };
        }
        static M_CALL_VT: LogosAsyncCallVtable = LogosAsyncCallVtable {
            abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
            struct_size: size_of::<LogosAsyncCallVtable>(),
            submit: Some(m_sub),
            cancel: Some(m_can),
            release: Some(m_rel),
        };
        unsafe extern "C" fn m_prep(
            _: *const LogosRuntimeControlBinding,
            _: *const c_char,
            _: *const u8,
            _: usize,
            _: *const LogosAsyncOptions,
            cbs: *const LogosAsyncCallbacks,
            out: *mut LogosAsyncCall,
        ) -> LogosResult {
            assert!(!is_in_rc_end_callback(), "must not call prepare_call inside RC end callback");
            PREP_COUNT.fetch_add(1, Ordering::SeqCst);
            // SAFETY: reading callback struct and writing out call.
            let cb = unsafe {
                LogosAsyncCallbacks {
                    abi_version: (*cbs).abi_version,
                    struct_size: (*cbs).struct_size,
                    complete: (*cbs).complete,
                    user_data: (*cbs).user_data,
                }
            };
            let st = Box::into_raw(Box::new(MockCall { cb })).cast::<c_void>();
            // SAFETY: caller's output pointer.
            unsafe {
                *out = LogosAsyncCall { vtable: &M_CALL_VT, state: st };
            }
            LogosResult::OK
        }
        static M_RC_VT: LogosRuntimeControlVtable = LogosRuntimeControlVtable {
            abi_version: LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION,
            struct_size: size_of::<LogosRuntimeControlVtable>(),
            call: None,
            release_response: None,
            subscribe: None,
            unsubscribe: None,
            materialize_route: None,
            connect_remote: None,
            release: None,
            prepare_call: Some(m_prep),
            observe_subscription_end: None,
        };

        PREP_COUNT.store(0, Ordering::SeqCst);
        SUB_COUNT.store(0, Ordering::SeqCst);
        REL_COUNT.store(0, Ordering::SeqCst);
        let mut dummy = 1u8;
        let rc = LogosRuntimeControlBinding { vtable: &M_RC_VT, state: (&raw mut dummy).cast() };
        let svc = Arc::new(ServiceThread::new("s10"));
        let rels = Arc::new(ReleaseSet::new());
        let svc_ho = Arc::clone(&svc);
        let ho: HandoffFn = Arc::new(move |t| svc_ho.post(t).is_ok());

        {
            let _end_cb = RcEndCallbackGuard::enter();
            // SAFETY: `rc` outlives `svc.shutdown_and_join()` below.
            unsafe {
                submit_report_failure("s10", &rc, "panic in `end_cb`", &rels, &ho, &svc);
            }
        }
        // Wait for async submit & completion handoff, then shut down and sweep.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while SUB_COUNT.load(Ordering::SeqCst) == 0 && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        svc.shutdown_and_join();
        rels.sweep();
        assert_eq!(PREP_COUNT.load(Ordering::SeqCst), 1);
        assert_eq!(SUB_COUNT.load(Ordering::SeqCst), 1);
        assert_eq!(REL_COUNT.load(Ordering::SeqCst), 1);
    }
}
