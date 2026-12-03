//! Asynchronous provider surface (`_MODULE_async_api`), invocation context, outstanding
//! invocation tracking, and confined-mode provider runtime
//! [SPEC INTERFACE §2.9.2, §2.9.3; DECISIONS G335–G338, G437–G440, G611, G613]
//! (stepSDK-plan §3.3, §3.4, §3.5, §7.1 R4).

use crate::abi::{
    LOGOS_ASYNC_PROVIDER_ABI_VERSION, LogosAsyncProviderApi, LogosCallerView,
    LogosInvocationContext, LogosModuleContext, LogosModuleInitInput, LogosProviderInvocation,
    LogosResponseOwner, LogosResult, LogosRuntimeControlBinding, LogosUtf8View,
};
use crate::alloc;
use crate::arena::CallArena;
use crate::bindings::BindingUse;
use crate::diag;
use crate::executor::{ConfinedExecutor, ConfinedPublisher, Poster, PublishFuture, spawn_local};
use crate::failure::{ErrorCode, Failure, MAX_DETAIL_BYTES};
use crate::lanes::{LaneConfig, LanePool, LaneRegistry};
use crate::module::{Binding, Hooks};
use crate::panic::{self, FailState};
use crate::provider::{
    Caller, CallerKind, ConfigurationRoots, Event, check_configuration_bytes, check_init_input,
    check_invocation_context, encode_checked_event, read_status,
};
use crate::report::{self, HandoffFn, ReleaseSet};
use crate::service::ServiceThread;
use crate::wipe::{Sensitive, Wipe};
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_void};
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

/// [DECISIONS G338] Maximum time destroy waits for cancelled outstanding invocations before
/// completing the rest `NOT_READY`.
pub const DESTROY_INVOCATION_WAIT: Duration = Duration::from_secs(2);

/// [G338/G613] Validates a `LogosProviderInvocation` handed to `_MODULE_async_api.submit` or
/// `request_cancel`. A broken precondition writes one line to stderr and aborts the process.
///
/// # Safety
///
/// `inv` is the raw pointer passed by the Runtime.
pub unsafe fn check_provider_invocation(inv: *mut LogosProviderInvocation) {
    if inv.is_null() {
        panic::fatal("provider invocation is null");
    }
    // SAFETY: `inv` is non-null.
    let (ver, size) = unsafe { ((*inv).abi_version, (*inv).struct_size) };
    if ver != LOGOS_ASYNC_PROVIDER_ABI_VERSION {
        panic::fatal(&format!(
            "provider invocation has unsupported abi_version {ver} (supported: {LOGOS_ASYNC_PROVIDER_ABI_VERSION})"
        ));
    }
    if size < size_of::<LogosProviderInvocation>() {
        panic::fatal(&format!(
            "provider invocation struct_size {size} is below {}",
            size_of::<LogosProviderInvocation>()
        ));
    }
    // SAFETY: extent covers `LogosProviderInvocation`.
    let r = unsafe { &*inv };
    if r.method.is_null() {
        panic::fatal("provider invocation has null method");
    }
    if r.params_cbor_len > 0 && r.params_cbor.is_null() {
        panic::fatal("provider invocation has non-zero params_cbor_len with null params_cbor");
    }
    if r.complete.is_none() {
        panic::fatal("provider invocation has null complete callback");
    }
    if r.execution_release.is_none() {
        panic::fatal("provider invocation has null execution_release callback");
    }
}

/// Optional cancel hook attached when an invocation is queued on a blocking lane.
type CancelHook = Box<dyn FnOnce() + Send + 'static>;

struct InvocationInner {
    /// Non-zero for an async provider invocation (`*mut LogosProviderInvocation` as `usize`).
    raw_inv: usize,
    /// Optional `*const LogosInvocationContext` as `usize`.
    context: usize,
    cancelled: AtomicBool,
    teardown_cancelled: AtomicBool,
    completed: AtomicBool,
    uses: Mutex<ContextUses>,
    uses_ended: Condvar,
    cancel_state: Mutex<CancelState>,
    outstanding: Option<Arc<OutstandingInvocations>>,
    /// The instance's, for the invocations that its entries make.
    fail: Option<Arc<FailState>>,
}

/// The uses of an invocation's context in progress, on any of the module's threads. The context
/// is the Runtime's: no use may begin once the entry returned or execution ownership was released
/// [SPEC INTERFACE §2.9.2, §2.9.3].
#[derive(Debug, Default)]
struct ContextUses {
    active: usize,
    /// No further use begins.
    ended: bool,
    /// `execution_release` is due once the last use ends.
    release_owed: bool,
}

/// One use of the context, ended when dropped, and then the use of the Runtime that it is, which covers the
/// release that may be due.
struct ContextUse<'a> {
    invocation: &'a Invocation,
    _binding: Option<BindingUse<'a>>,
}

impl Drop for ContextUse<'_> {
    fn drop(&mut self) {
        let inner = &self.invocation.inner;
        let release = {
            let mut g = inner.uses.lock().unwrap_or_else(|p| p.into_inner());
            g.active -= 1;
            if g.active == 0 {
                inner.uses_ended.notify_all();
            }
            g.active == 0 && std::mem::take(&mut g.release_owed)
        };
        if release {
            self.invocation.release_execution();
        }
    }
}

struct CancelState {
    wakers: Vec<Waker>,
    cancel_hook: Option<CancelHook>,
}

/// Handle to one live provider invocation (sync or async) [SPEC INTERFACE §2.9.2, §2.9.3].
#[derive(Clone)]
pub struct Invocation {
    inner: Arc<InvocationInner>,
}

impl std::fmt::Debug for Invocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Invocation")
            .field("async", &(self.inner.raw_inv != 0))
            .field("cancelled", &self.is_cancelled())
            .finish()
    }
}

impl Invocation {
    /// Builds an invocation handle for a synchronous `_MODULE_dispatch` or `_CALL_*` entry.
    ///
    /// # Safety
    ///
    /// `context` must be null or a live `LogosInvocationContext` for the duration of the sync call.
    pub unsafe fn for_sync(context: *const LogosInvocationContext) -> Self {
        let initial_cancelled = if context.is_null() {
            false
        } else {
            // SAFETY: `context` comes from the Runtime's active invocation_access.
            unsafe { query_context_cancelled(context) }
        };
        Invocation {
            inner: Arc::new(InvocationInner {
                raw_inv: 0,
                context: context as usize,
                cancelled: AtomicBool::new(initial_cancelled),
                teardown_cancelled: AtomicBool::new(false),
                completed: AtomicBool::new(false),
                uses: Mutex::default(),
                uses_ended: Condvar::new(),
                cancel_state: Mutex::new(CancelState { wakers: Vec::new(), cancel_hook: None }),
                outstanding: None,
                fail: None,
            }),
        }
    }

    /// Builds an invocation handle for an asynchronous `_MODULE_async_api.submit` entry.
    ///
    /// # Safety
    ///
    /// `raw` must have passed [`check_provider_invocation`] and stay alive until
    /// `execution_release` runs.
    pub unsafe fn for_async(
        raw: *mut LogosProviderInvocation,
        outstanding: Arc<OutstandingInvocations>,
    ) -> Self {
        // SAFETY: `raw` is valid per caller contract.
        let ctx = unsafe { (*raw).context };
        let initial_cancelled = if ctx.is_null() {
            false
        } else {
            // SAFETY: `ctx` is valid while the invocation is alive.
            unsafe { query_context_cancelled(ctx) }
        };
        Invocation {
            inner: Arc::new(InvocationInner {
                raw_inv: raw as usize,
                context: ctx as usize,
                cancelled: AtomicBool::new(initial_cancelled),
                teardown_cancelled: AtomicBool::new(false),
                completed: AtomicBool::new(false),
                uses: Mutex::default(),
                uses_ended: Condvar::new(),
                cancel_state: Mutex::new(CancelState { wakers: Vec::new(), cancel_hook: None }),
                outstanding: Some(outstanding),
                fail: None,
            }),
        }
    }

    /// The same invocation, new and not shared yet, of the instance that `fail` is for.
    fn of_instance(mut self, fail: &Arc<FailState>) -> Self {
        Arc::get_mut(&mut self.inner).expect("a new invocation").fail = Some(Arc::clone(fail));
        self
    }

    /// MODULE_ERROR once the instance has failed. A typed call's generated future asks this after the
    /// handler returned and right before it writes the owner and the outputs, for a nonzero result
    /// must leave both as they were [SPEC INTERFACE §2.4]. That decides the call: a failure after it
    /// is later than the answer.
    pub fn check_instance(&self) -> Result<(), Failure> {
        match &self.inner.fail {
            Some(fail) if fail.is_failed() => Err(Failure::module(panic::FAILED_MESSAGE)),
            _ => Ok(()),
        }
    }

    /// Ends the use of a synchronous entry's context before the entry returns: waits for the uses
    /// in progress on the module's other threads, and refuses new ones.
    pub fn mark_sync_done(&self) {
        self.inner.completed.store(true, Ordering::SeqCst);
        let mut g = self.inner.uses.lock().unwrap_or_else(|p| p.into_inner());
        g.ended = true;
        while g.active > 0 {
            g = self.inner.uses_ended.wait(g).unwrap_or_else(|p| p.into_inner());
        }
        drop(g);
        self.clear_cancel_hook();
    }

    /// Begins a use of the Runtime, which destroy waits for; `None` once destroy has ended them.
    fn use_runtime(&self) -> Option<Option<BindingUse<'_>>> {
        match &self.inner.fail {
            Some(fail) => fail.bindings.begin_use().ok().map(Some),
            None => Some(None),
        }
    }

    /// Begins the invocation's one completion; `None` when it has one, which destroy gives to all that have
    /// none.
    fn begin_completion(&self) -> Option<Option<BindingUse<'_>>> {
        let binding = self.use_runtime()?;
        (!self.inner.completed.swap(true, Ordering::SeqCst)).then_some(binding)
    }

    /// Begins a use of the context; `None` without one, or once its use has ended.
    fn use_context(&self) -> Option<(*const LogosInvocationContext, ContextUse<'_>)> {
        if self.inner.completed.load(Ordering::SeqCst) || self.inner.context == 0 {
            return None;
        }
        let binding = self.use_runtime()?;
        let mut g = self.inner.uses.lock().unwrap_or_else(|p| p.into_inner());
        if g.ended {
            return None;
        }
        g.active += 1;
        Some((
            self.inner.context as *const LogosInvocationContext,
            ContextUse { invocation: self, _binding: binding },
        ))
    }

    /// Whether this invocation has been cancelled by the Runtime or by module teardown.
    pub fn is_cancelled(&self) -> bool {
        if self.inner.cancelled.load(Ordering::SeqCst) {
            return true;
        }
        let Some((ctx, _use)) = self.use_context() else {
            return false;
        };
        // SAFETY: `ctx` stays valid while the use lasts.
        if unsafe { query_context_cancelled(ctx) } {
            self.inner.cancelled.store(true, Ordering::SeqCst);
            return true;
        }
        false
    }

    /// Whether cancellation was initiated by module teardown (G338 -> `NOT_READY`).
    pub fn is_teardown_cancelled(&self) -> bool {
        self.inner.teardown_cancelled.load(Ordering::SeqCst)
    }

    /// Returns a runtime-neutral future that resolves once this invocation is cancelled.
    pub fn cancelled(&self) -> CancelledFuture {
        CancelledFuture { inner: Arc::clone(&self.inner) }
    }

    /// Registers a one-shot hook to run immediately if `request_cancel` arrives (used by lanes to
    /// remove queued jobs and answer `CANCELLED`). A panic in it fails the instance.
    ///
    /// On an invocation that is cancelled or answered already it is dropped: the caller checks
    /// [`is_cancelled`](Self::is_cancelled). Once the invocation is answered, an unused one is.
    pub fn set_cancel_hook(&self, hook: CancelHook) {
        let mut g = match self.inner.cancel_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        let over = self.inner.cancelled.load(Ordering::SeqCst)
            || self.inner.completed.load(Ordering::SeqCst);
        let unused = if over { Some(hook) } else { g.cancel_hook.replace(hook) };
        drop(g);
        drop(unused);
    }

    /// Clears a previously installed cancel hook (e.g. once a lane worker starts running the job).
    pub fn clear_cancel_hook(&self) {
        let hook = {
            let mut g = match self.inner.cancel_state.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            g.cancel_hook.take()
        };
        panic::drop_quietly(hook);
    }

    fn wake_all(&self, wakers: Vec<Waker>) {
        for w in wakers {
            match &self.inner.fail {
                Some(fail) => fail.wake(w),
                None => drop(panic::catch(|| w.wake())),
            }
        }
    }

    /// Triggers Runtime cancellation on this invocation (`request_cancel`).
    pub(crate) fn trigger_cancel(&self) {
        self.inner.cancelled.store(true, Ordering::SeqCst);
        let (wakers, hook) = {
            let mut g = match self.inner.cancel_state.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            (std::mem::take(&mut g.wakers), g.cancel_hook.take())
        };
        self.wake_all(wakers);
        // A callback that answers no call, like the others [G611, G612]. A failed instance has drained
        // the job that a lane's hook is there to remove.
        match (hook, &self.inner.fail) {
            (Some(h), Some(fail)) => fail.guard_callback("cancel hook", h),
            (Some(h), None) => drop(panic::catch(h)),
            (None, _) => {}
        }
    }

    /// Triggers teardown cancellation on this invocation (G338 destroy step 1).
    pub(crate) fn trigger_teardown_cancel(&self) {
        self.inner.teardown_cancelled.store(true, Ordering::SeqCst);
        self.inner.cancelled.store(true, Ordering::SeqCst);
        let wakers = {
            let mut g = match self.inner.cancel_state.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            std::mem::take(&mut g.wakers)
        };
        self.wake_all(wakers);
    }

    /// [SPEC INTERFACE §2.9.3] Returns the authenticated caller of this invocation.
    pub fn caller(&self) -> Result<Caller, Failure> {
        let Some((ctx, _use)) = self.use_context() else {
            return Err(Failure::new(ErrorCode::NotReady, "no active invocation context"));
        };
        // SAFETY: `ctx` stays valid while the use lasts, and so does what `caller` returns.
        unsafe { check_invocation_context(ctx)? };
        let mut view = LogosCallerView {
            kind: 0,
            runtime_instance_id: LogosUtf8View { data: std::ptr::null(), len: 0 },
            module_instance_id: LogosUtf8View { data: std::ptr::null(), len: 0 },
        };
        // SAFETY: `ctx` and `vtable.caller` were validated above.
        let r = unsafe {
            let vt = &*(*ctx).vtable;
            let f = vt.caller.expect("checked by check_invocation_context");
            f(ctx, &mut view)
        };
        // SAFETY: `r` is the status returned by `vtable.caller`.
        unsafe { read_status(r)? };
        // SAFETY: `view` was populated by a successful `vtable.caller`.
        unsafe { parse_caller_view(&view) }
    }

    /// [SPEC INTERFACE §2.9.3] Publishes a pre-encoded CBOR event in this invocation's scope.
    pub fn publish_scoped_encoded(&self, event_id: &CStr, data: &[u8]) -> Result<(), Failure> {
        let Some((ctx, _use)) = self.use_context() else {
            return Err(Failure::new(ErrorCode::NotReady, "no active invocation context"));
        };
        if data.is_empty() {
            return Err(Failure::module("an event payload is one CBOR map"));
        }
        // SAFETY: `ctx` stays valid while the use lasts.
        unsafe { check_invocation_context(ctx)? };
        // SAFETY: `ctx` and `vtable.publish` were validated above.
        let r = unsafe {
            let vt = &*(*ctx).vtable;
            let f = vt.publish.expect("checked by check_invocation_context");
            f(ctx, event_id.as_ptr(), data.as_ptr(), data.len())
        };
        // SAFETY: `r` is the status returned by `vtable.publish`.
        unsafe { read_status(r) }
    }

    /// Encodes, validates, and publishes a typed event in this invocation's scope.
    pub fn publish_scoped<E: Event>(&self, event: &E) -> Result<(), Failure> {
        let bytes = encode_checked_event::<E>(event)?;
        self.publish_scoped_encoded(E::EVENT_ID, &bytes)
    }

    /// Completes an async invocation with an OK response payload (wiped on owner release).
    pub fn complete_ok(&self, mut bytes: Vec<u8>, sensitive: bool) {
        if self.inner.raw_inv == 0 {
            if sensitive {
                bytes.wipe();
            }
            return;
        }
        if self.inner.teardown_cancelled.load(Ordering::SeqCst) {
            if sensitive {
                bytes.wipe();
            }
            self.complete_teardown_not_ready();
            return;
        }
        let Some(_binding) = self.begin_completion() else {
            if sensitive {
                bytes.wipe();
            }
            return;
        };
        let mut arena = CallArena::new();
        let (resp_ptr, resp_len) = if bytes.is_empty() {
            (std::ptr::null(), 0usize)
        } else {
            match arena.alloc(bytes.len()) {
                Ok(p) => {
                    // SAFETY: `p` has `bytes.len()` writable bytes.
                    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len()) };
                    (p as *const u8, bytes.len())
                }
                Err(msg) => {
                    if sensitive {
                        bytes.wipe();
                    }
                    self.finish_raw_err(Failure::module(msg));
                    return;
                }
            }
        };
        if sensitive {
            bytes.wipe();
        }
        let owner = arena.into_owner();
        let res = LogosResult::OK;
        self.deliver_and_release(res, resp_ptr, resp_len, owner);
    }

    /// Completes an async invocation with `failure`. If teardown cancelled this invocation and
    /// `failure` is `Cancelled`, maps it to `NOT_READY` (G338).
    pub fn complete_err(&self, mut failure: Failure) {
        if self.inner.raw_inv == 0 {
            return;
        }
        if self.inner.teardown_cancelled.load(Ordering::SeqCst)
            && failure.code() == ErrorCode::Cancelled
        {
            failure = Failure::new(ErrorCode::NotReady, "module instance is being destroyed");
        }
        let Some(_binding) = self.begin_completion() else {
            return;
        };
        self.finish_raw_err(failure);
    }

    /// Completes an async invocation with `NOT_READY` during teardown (G338).
    pub fn complete_teardown_not_ready(&self) {
        if self.inner.raw_inv == 0 {
            return;
        }
        let Some(_binding) = self.begin_completion() else {
            return;
        };
        self.finish_raw_err(Failure::new(
            ErrorCode::NotReady,
            "module instance is being destroyed",
        ));
    }

    /// Completes an async invocation if dropped without an explicit completion (IF §2.9.2).
    pub fn complete_on_drop(&self) {
        if self.inner.raw_inv == 0 || self.inner.completed.load(Ordering::SeqCst) {
            return;
        }
        let f = if self.inner.teardown_cancelled.load(Ordering::SeqCst) {
            Failure::new(ErrorCode::NotReady, "module instance is being destroyed")
        } else if self.inner.cancelled.load(Ordering::SeqCst) {
            Failure::new(ErrorCode::Cancelled, "invocation cancelled")
        } else {
            Failure::module("async invocation dropped without completing")
        };
        self.complete_err(f);
    }

    fn finish_raw_err(&self, failure: Failure) {
        let f = failure.normalized();
        let mut arena = CallArena::new();
        let msg_ptr = match f.message() {
            Some(m) => match arena.text(m) {
                Ok(p) => p,
                Err(_) => std::ptr::null(),
            },
            None => std::ptr::null(),
        };
        let (det_ptr, det_len) = match f.detail() {
            Some(d) => {
                let mut enc = d.encode();
                let res = if !enc.is_empty() && enc.len() <= MAX_DETAIL_BYTES {
                    match arena.alloc(enc.len()) {
                        Ok(p) => {
                            // SAFETY: `p` has `enc.len()` writable bytes.
                            unsafe { std::ptr::copy_nonoverlapping(enc.as_ptr(), p, enc.len()) };
                            (p as *const u8, enc.len())
                        }
                        Err(_) => (std::ptr::null(), 0),
                    }
                } else {
                    (std::ptr::null(), 0)
                };
                crate::wipe::Wipe::wipe(&mut enc);
                res
            }
            None => (std::ptr::null(), 0),
        };
        let res = LogosResult {
            code: f.code().raw(),
            message: msg_ptr,
            detail: det_ptr,
            detail_len: det_len,
        };
        let owner = arena.into_owner();
        self.deliver_and_release(res, std::ptr::null(), 0, owner);
    }

    fn deliver_and_release(
        &self,
        res: LogosResult,
        resp_ptr: *const u8,
        resp_len: usize,
        owner: LogosResponseOwner,
    ) {
        let raw = self.inner.raw_inv as *mut LogosProviderInvocation;
        // Remove from outstanding table BEFORE calling `execution_release` so destroy sees it done
        // and no `request_cancel` races with `execution_release`.
        if let Some(table) = &self.inner.outstanding {
            table.unregister(self.inner.raw_inv);
        }
        // SAFETY: `raw` passed `check_provider_invocation` and `completed` guarantees exact-once.
        let complete_fn = unsafe { (*raw).complete };
        if let Some(complete) = complete_fn {
            let _ = panic::catch(|| {
                // SAFETY: `raw`, `res`, `resp_ptr`, `owner` obey INTERFACE §2.9.2.
                unsafe { complete(raw, res, resp_ptr, resp_len, owner) };
            });
        } else {
            let mut o = owner;
            // SAFETY: `owner` was created by our `CallArena` and has not been cleared.
            unsafe { o.clear() };
        }
        // A thread still inside a use of the context releases when the use ends.
        let release_now = {
            let mut g = self.inner.uses.lock().unwrap_or_else(|p| p.into_inner());
            g.ended = true;
            g.release_owed = g.active > 0;
            !g.release_owed
        };
        if release_now {
            self.release_execution();
        }
        // No cancellation comes any more, and the hook may hold the invocation, which would keep both.
        self.clear_cancel_hook();
    }

    /// `execution_release`: called once, after `complete` and the last use of the context.
    fn release_execution(&self) {
        let raw = self.inner.raw_inv as *mut LogosProviderInvocation;
        // SAFETY: `raw` passed `check_provider_invocation` and is not released yet.
        if let Some(release) = unsafe { (*raw).execution_release } {
            let _ = panic::catch(|| {
                // SAFETY: `execution_release` runs once after `complete` (INTERFACE §2.9.2).
                unsafe { release(raw) };
            });
        }
    }
}

/// Future returned by [`Invocation::cancelled`]: resolves when cancellation is requested.
pub struct CancelledFuture {
    inner: Arc<InvocationInner>,
}

impl std::fmt::Debug for CancelledFuture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CancelledFuture").finish()
    }
}

impl Future for CancelledFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.inner.cancelled.load(Ordering::SeqCst) {
            return Poll::Ready(());
        }
        let mut g = match self.inner.cancel_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if self.inner.cancelled.load(Ordering::SeqCst) {
            return Poll::Ready(());
        }
        g.wakers.push(cx.waker().clone());
        Poll::Pending
    }
}

/// RAII guard ensuring an async [`Invocation`] completes exactly once even if dropped early.
#[derive(Debug)]
pub struct InvocationGuard {
    inv: Invocation,
}

impl InvocationGuard {
    /// Wraps `inv`.
    pub fn new(inv: Invocation) -> Self {
        InvocationGuard { inv }
    }

    /// Borrows the underlying invocation.
    pub fn invocation(&self) -> &Invocation {
        &self.inv
    }
}

impl Drop for InvocationGuard {
    fn drop(&mut self) {
        self.inv.complete_on_drop();
    }
}

/// Table of all live async provider invocations for one module instance (G338).
pub struct OutstandingInvocations {
    map: Mutex<HashMap<usize, Invocation>>,
    cv: Condvar,
}

impl std::fmt::Debug for OutstandingInvocations {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OutstandingInvocations").field("count", &self.count()).finish()
    }
}

impl Default for OutstandingInvocations {
    fn default() -> Self {
        Self::new()
    }
}

impl OutstandingInvocations {
    /// Creates an empty outstanding invocations table.
    pub fn new() -> Self {
        OutstandingInvocations { map: Mutex::new(HashMap::new()), cv: Condvar::new() }
    }

    /// Registers a live async invocation.
    pub fn register(&self, raw: *mut LogosProviderInvocation, inv: Invocation) {
        let mut g = match self.map.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.insert(raw as usize, inv);
    }

    /// Unregisters an invocation on completion and notifies any destroy waiter.
    pub fn unregister(&self, raw_addr: usize) {
        let mut g = match self.map.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.remove(&raw_addr);
        if g.is_empty() {
            self.cv.notify_all();
        }
    }

    /// Number of currently outstanding async invocations.
    pub fn count(&self) -> u64 {
        let g = match self.map.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.len() as u64
    }

    /// Handles `_MODULE_async_api.request_cancel`.
    pub fn request_cancel(&self, raw: *mut LogosProviderInvocation) {
        let inv = {
            let g = match self.map.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            g.get(&(raw as usize)).cloned()
        };
        if let Some(i) = inv {
            i.trigger_cancel();
        }
    }

    /// Destroy step 1: cancels every outstanding invocation for teardown (G338).
    pub fn cancel_all_for_teardown(&self) {
        let list: Vec<Invocation> = {
            let g = match self.map.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            g.values().cloned().collect()
        };
        for inv in list {
            inv.trigger_teardown_cancel();
        }
    }

    /// Destroy step 3: waits up to `timeout` (2 s per G338) for outstanding invocations to
    /// finish, then completes any remaining ones with `NOT_READY`.
    pub fn wait_and_complete_not_ready(&self, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        let leftovers: Vec<Invocation> = {
            let mut g = match self.map.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            while !g.is_empty() {
                let now = Instant::now();
                if now >= deadline {
                    break;
                }
                let rem = deadline.saturating_duration_since(now);
                g = match self.cv.wait_timeout(g, rem) {
                    Ok((guard, _)) => guard,
                    Err(p) => p.into_inner().0,
                };
            }
            g.values().cloned().collect()
        };
        for inv in leftovers {
            inv.complete_teardown_not_ready();
        }
    }
}

unsafe fn query_context_cancelled(ctx: *const LogosInvocationContext) -> bool {
    // SAFETY: caller ensures `ctx` is non-null and live.
    if unsafe { check_invocation_context(ctx) }.is_err() {
        return false;
    }
    // SAFETY: `vtable.is_cancelled` checked above.
    unsafe {
        let vt = &*(*ctx).vtable;
        vt.is_cancelled.map(|f| f(ctx)).unwrap_or(false)
    }
}

unsafe fn parse_caller_view(view: &LogosCallerView) -> Result<Caller, Failure> {
    let kind = match view.kind {
        crate::abi::LOGOS_CALLER_MODULE => CallerKind::Module,
        crate::abi::LOGOS_CALLER_SYSTEM_SERVICE => CallerKind::SystemService,
        other => {
            return Err(Failure::module(format!("unknown caller kind {other}")));
        }
    };
    // SAFETY: `view` was populated by a successful `vtable.caller`.
    let rt = unsafe { read_utf8_view(&view.runtime_instance_id, "runtime_instance_id")? };
    let module_instance = if kind == CallerKind::Module {
        // SAFETY: `view.module_instance_id` is populated when `kind == CallerKind::Module`.
        let m = unsafe { read_utf8_view(&view.module_instance_id, "module_instance_id")? };
        Some(m)
    } else {
        None
    };
    Ok(Caller { kind, runtime_instance: rt, module_instance })
}

unsafe fn read_utf8_view(view: &LogosUtf8View, field: &str) -> Result<String, Failure> {
    if view.len == 0 {
        return Ok(String::new());
    }
    if view.data.is_null() {
        return Err(Failure::module(format!("caller {field}: null data with non-zero length")));
    }
    // SAFETY: `view.data` holds `view.len` bytes per ABI.
    let bytes = unsafe { std::slice::from_raw_parts(view.data, view.len) };
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|_| Failure::module(format!("caller {field}: invalid UTF-8")))
}

// Confined-Mode Services & Runtime -------------------------------------------------------------

/// Confined-mode runtime services handle (`Send + Sync + Clone`). Once the instance is destroyed every
/// operation is refused with `NOT_READY`.
#[derive(Clone)]
pub struct ConfinedServices {
    inner: Arc<ConfinedShared>,
}

impl std::fmt::Debug for ConfinedServices {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfinedServices").finish()
    }
}

struct ConfinedShared {
    module_name: String,
    runtime_control: usize,
    invocation_access_state: usize,
    invocation_access_current:
        Option<unsafe extern "C" fn(state: *mut c_void) -> *const LogosInvocationContext>,
    fail_state: Arc<FailState>,
    executor: ConfinedExecutor,
    publisher: ConfinedPublisher,
    lanes: Arc<LaneRegistry>,
    outstanding: Arc<OutstandingInvocations>,
    releases: Arc<ReleaseSet>,
    service: Arc<ServiceThread>,
    handoff: HandoffFn,
}

impl ConfinedServices {
    /// Raw Runtime Control binding pointer (for R5 consumers), null once the instance is being destroyed.
    /// Destroy does not wait for what the module does with it.
    pub fn runtime_control(&self) -> *const LogosRuntimeControlBinding {
        match self.inner.fail_state.bindings.begin_use() {
            Ok(binding) => self.runtime_control_in(&binding),
            Err(_) => std::ptr::null(),
        }
    }

    /// The pointer for a use that has begun.
    pub(crate) fn runtime_control_in(
        &self,
        _: &BindingUse<'_>,
    ) -> *const LogosRuntimeControlBinding {
        self.inner.runtime_control as *const LogosRuntimeControlBinding
    }

    /// Returns a `Send + Clone` [`Poster`] for posting closures onto the module thread (G440).
    pub fn poster(&self) -> Poster {
        self.inner.executor.poster()
    }

    /// Registers a named blocking lane owned by this module instance and starts its workers. Fails with
    /// MODULE_ERROR when one does not start, and with NOT_READY once the instance is being destroyed.
    pub fn add_lane(&self, config: LaneConfig) -> Result<Arc<LanePool>, Failure> {
        self.inner.lanes.add_lane(config)
    }

    /// Whether this instance has an instance-wide publish callback.
    pub fn has_publish(&self) -> bool {
        self.inner.publisher.has_publish()
    }

    /// Enqueues an encoded event into the G337-bounded confined publisher queue.
    pub fn publish_encoded(&self, event_id: &CStr, data: &[u8]) -> Result<(), Failure> {
        self.inner.publisher.enqueue(event_id.to_owned(), data.to_vec())
    }

    /// Encodes, validates, and enqueues a typed event into the G337-bounded publisher queue.
    pub fn publish<E: Event>(&self, event: &E) -> Result<(), Failure> {
        let bytes = encode_checked_event::<E>(event)?;
        self.publish_encoded(E::EVENT_ID, &bytes)
    }

    /// Encodes, validates, and enqueues a typed event, returning a future resolving to the
    /// Runtime publish callback's answer.
    pub fn publish_async<E: Event>(&self, event: &E) -> PublishFuture {
        match encode_checked_event::<E>(event) {
            Ok(bytes) => self.inner.publisher.publish_async(E::EVENT_ID.to_owned(), bytes),
            Err(f) => PublishFuture::immediate_err(f),
        }
    }

    /// Returns a reference to the instance's failure state.
    pub fn fail_state(&self) -> &Arc<FailState> {
        &self.inner.fail_state
    }

    /// Live `!Send` tasks currently tracked on the module thread.
    pub fn live_tasks(&self) -> u64 {
        self.inner.executor.live_tasks()
    }

    /// Running jobs across all registered blocking lanes.
    pub fn running_lane_jobs(&self) -> u64 {
        self.inner.lanes.running_jobs()
    }

    /// Posts refused after the post gate closed (G440).
    pub fn posts_refused(&self) -> u64 {
        self.inner.executor.posts_refused()
    }

    /// Currently outstanding async provider invocations.
    pub fn invocations_outstanding(&self) -> u64 {
        self.inner.outstanding.count()
    }

    /// Number of events refused by the Runtime publish callback.
    pub fn publish_refusals(&self) -> u64 {
        self.inner.publisher.publish_refusals()
    }

    /// Last non-OK error code returned by the Runtime publish callback (0 if none).
    pub fn last_publish_refusal_code(&self) -> u32 {
        self.inner.publisher.last_publish_refusal_code()
    }

    /// Marks the instance failed on a panic. The first panic triggers `report_failure` and
    /// answers every call in flight.
    pub fn record_panic(&self, method: &str) -> Failure {
        let reason = panic::panic_message(method);
        let _ = self.inner.fail_state.fail(reason.clone());
        Failure::module(reason)
    }

    fn current_sync_invocation(&self) -> *const LogosInvocationContext {
        let (Some(f), Ok(_binding)) =
            (self.inner.invocation_access_current, self.inner.fail_state.bindings.begin_use())
        else {
            return std::ptr::null();
        };
        // SAFETY: `invocation_access` validated at init and alive until destroy returns.
        unsafe { f(self.inner.invocation_access_state as *mut c_void) }
    }
}

impl ConfinedShared {
    /// Runs a synchronous entry's `start` on the module thread and waits for its answer. An entry
    /// that comes on the module thread runs inline [G337]: a direct subscriber's, when a handler
    /// published in its scope [SPEC INTERFACE §2.8].
    fn enter<T>(
        &self,
        slot: &EntrySlot<T>,
        start: impl FnOnce() + Send + 'static,
    ) -> Result<T, Failure> {
        if self.executor.is_current_thread() {
            self.executor.run_until(start, || slot.is_answered());
        } else {
            // A refused post drops `start` and its `EntryReply`, which answers as well.
            self.executor.poster().post_internal(start);
        }
        slot.wait()
    }

    /// The end of the module's uses of its Runtime.
    fn end_bindings(&self) {
        self.fail_state.bindings.end(&self.service, &self.releases);
    }

    /// The instance's first failure, wherever it was caught [G611, G612]: queued lane jobs and
    /// suspended handlers are dropped, which answers their calls MODULE_ERROR, and the failure is
    /// reported once.
    fn instance_failed(&self, reason: &str) {
        self.lanes.drain_all_on_failure();
        self.executor.poster().instance_failed();
        let Ok(_binding) = self.fail_state.bindings.begin_use() else {
            panic::log_line(&format!("{}: {reason}, after destroy", self.module_name));
            return;
        };
        // SAFETY: `runtime_control` stays valid while the use lasts.
        unsafe {
            report::submit_report_failure(
                &self.module_name,
                self.runtime_control as *const LogosRuntimeControlBinding,
                reason,
                &self.releases,
                &self.handoff,
                &self.service,
            );
        }
    }
}

/// The failure of a call whose handler is gone without a result. On a failed instance it names the
/// panic when this is the panic's own call (a lane job's, whose handler is dropped with the rest);
/// otherwise the handler was dropped by destroy [G338, G611, G612].
fn unanswered(fail_state: &FailState, method: &str) -> Failure {
    if !fail_state.is_failed() {
        return Failure::new(ErrorCode::NotReady, "module instance is being destroyed");
    }
    let own = panic::panic_message(method);
    if fail_state.reason() == Some(own.as_str()) {
        Failure::module(own)
    } else {
        Failure::module(panic::FAILED_MESSAGE)
    }
}

/// Where the thread blocked in a synchronous entry waits for its answer.
struct EntrySlot<T>(Mutex<Option<Result<T, Failure>>>, Condvar);

impl<T> EntrySlot<T> {
    fn new() -> Arc<Self> {
        Arc::new(EntrySlot(Mutex::new(None), Condvar::new()))
    }

    fn is_answered(&self) -> bool {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).is_some()
    }

    fn wait(&self) -> Result<T, Failure> {
        let mut g = self.0.lock().unwrap_or_else(|p| p.into_inner());
        loop {
            match g.take() {
                Some(r) => return r,
                None => g = self.1.wait(g).unwrap_or_else(|p| p.into_inner()),
            }
        }
    }
}

/// The answer owed to a synchronous entry. Dropped without one, it answers [`unanswered`], so the
/// entry returns whatever became of its handler.
struct EntryReply<T> {
    slot: Arc<EntrySlot<T>>,
    fail_state: Arc<FailState>,
    method: String,
    answered: bool,
}

impl<T> EntryReply<T> {
    fn new(slot: &Arc<EntrySlot<T>>, fail_state: &Arc<FailState>, method: &str) -> Self {
        EntryReply {
            slot: Arc::clone(slot),
            fail_state: Arc::clone(fail_state),
            method: method.to_owned(),
            answered: false,
        }
    }

    fn answer(mut self, r: Result<T, Failure>) {
        self.put(r);
    }

    fn put(&mut self, r: Result<T, Failure>) {
        self.answered = true;
        *self.slot.0.lock().unwrap_or_else(|p| p.into_inner()) = Some(r);
        self.slot.1.notify_one();
    }
}

impl<T> Drop for EntryReply<T> {
    fn drop(&mut self) {
        if !self.answered {
            self.put(Err(unanswered(&self.fail_state, &self.method)));
        }
    }
}

/// The completion owed to a deferred invocation: [`InvocationGuard`], which on a failed instance
/// answers [`unanswered`].
struct DeferredReply {
    guard: InvocationGuard,
    fail_state: Arc<FailState>,
    method: String,
}

impl DeferredReply {
    fn invocation(&self) -> &Invocation {
        self.guard.invocation()
    }
}

impl Drop for DeferredReply {
    fn drop(&mut self) {
        if self.fail_state.is_failed() {
            self.invocation().complete_err(unanswered(&self.fail_state, &self.method));
        }
    }
}

/// What answers an entry with its handler's outcome, on the module thread.
type Finish<T> = Box<dyn FnOnce(Result<T, panic::Panicked>)>;

/// One entry's handler and what answers the entry with its outcome. However the task ends, the
/// handler is dropped before the entry is answered: a typed handler may hold the pointers that
/// the answer gives back to the caller.
struct EntryTask<T> {
    handler: Option<CatchUnwindFuture<dyn Future<Output = T>>>,
    finish: Option<Finish<T>>,
}

impl<T> Future for EntryTask<T> {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if let Some(handler) = &mut self.handler {
            let Poll::Ready(outcome) = Pin::new(handler).poll(cx) else {
                return Poll::Pending;
            };
            panic::drop_quietly(self.handler.take());
            if let Some(finish) = self.finish.take() {
                finish(outcome);
            }
        }
        Poll::Ready(())
    }
}

/// Initialization input handed to a confined module's `init` (on the module thread).
#[derive(Clone, Debug)]
pub struct ConfinedModuleInit {
    /// Confined runtime services handle.
    pub services: ConfinedServices,
    /// Optional state directory path.
    pub state_dir: Option<String>,
    /// Optional raw `configuration_input` CBOR bytes.
    pub configuration: Option<Vec<u8>>,
    /// Delivered configuration revision (for configured modules).
    pub configuration_revision: Option<u64>,
}

/// A dispatched call's response, and whether it is marked.
type Dispatched = Result<(Vec<u8>, bool), Failure>;

/// Boxed future returned by [`ConfinedRuntime::dispatch_async`].
pub type DispatchFuture = Pin<Box<dyn Future<Output = Dispatched> + 'static>>;

/// Boxed future returned by [`ConfinedRuntime::call_typed`].
pub type CallTypedFuture = Pin<Box<dyn Future<Output = LogosResult> + 'static>>;

/// What a generated confined provider implements so [`ConfinedHooks`] can drive every ABI entry.
pub trait ConfinedRuntime: 'static {
    /// Whether the contract declares events (requires non-null `publish` at init).
    const HAS_EVENTS: bool;
    /// Configuration roots if configured.
    const CONFIG_ROOTS: Option<ConfigurationRoots>;
    /// Whether live configuration updates are supported.
    const CONFIG_LIVE: bool;

    /// Constructs the `!Send` module on the module thread.
    fn init(init: ConfinedModuleInit) -> Result<Self, Failure>
    where
        Self: Sized;

    /// Runs author `destroy(&self)` on the module thread (destroy step 2).
    fn destroy(&self) {}

    /// Applies a raw `configuration_input` CBOR update on the module thread.
    fn apply_configuration(&self, _bytes: &[u8]) -> Result<(), Failure> {
        Err(Failure::module("this module does not support live reconfiguration"))
    }

    /// Handles a CBOR invocation on the module thread (either from `_MODULE_async_api.submit` or
    /// synchronous `_MODULE_dispatch`), returning a `'static` future resolving to `(bytes, sensitive)`.
    fn dispatch_async(
        self: Rc<Self>,
        method: String,
        params: Vec<u8>,
        inv: Invocation,
    ) -> DispatchFuture;

    /// Handles a typed `_CALL_*` request on the module thread.
    ///
    /// # Safety
    ///
    /// `response_owner` and `params` obey INTERFACE §2.6 for `method`.
    unsafe fn call_typed(
        self: Rc<Self>,
        method: usize,
        inv: Invocation,
        response_owner: *mut LogosResponseOwner,
        params: &[*const c_void],
    ) -> CallTypedFuture;
}

/// Per-instance context stored behind `*mut LogosModuleContext` for confined mode.
struct ConfinedInstance<R: ConfinedRuntime> {
    shared: Arc<ConfinedShared>,
    /// Owned ONLY by the confined module thread! Never dereferenced from any other thread.
    /// Wrapped as `usize` (`*mut Rc<R>`) to allow storage inside the `Send` context struct while
    /// enforcing thread confinement via `executor.run_sync`.
    module_ptr: std::sync::atomic::AtomicUsize,
    _marker: PhantomData<fn() -> R>,
}

impl<R: ConfinedRuntime> ConfinedInstance<R> {
    /// Borrows `Rc<R>` on the module thread only.
    unsafe fn clone_module_on_thread(&self) -> Option<Rc<R>> {
        debug_assert!(self.shared.executor.is_current_thread());
        let p = self.module_ptr.load(Ordering::SeqCst) as *const Rc<R>;
        if p.is_null() {
            return None;
        }
        // SAFETY: `p` is only accessed on the module thread and alive until destroy step 5.
        Some(Rc::clone(unsafe { &*p }))
    }
}

/// [`Hooks`] implementation for confined-mode providers (with `_MODULE_async_api`).
#[derive(Debug)]
pub struct ConfinedHooks<R: ConfinedRuntime>(PhantomData<fn() -> R>);

impl<R: ConfinedRuntime> ConfinedHooks<R> {
    /// Immutable static `_MODULE_async_api` descriptor for `R` (IF §2.9.2).
    pub const ASYNC_API: LogosAsyncProviderApi = LogosAsyncProviderApi {
        abi_version: LOGOS_ASYNC_PROVIDER_ABI_VERSION,
        struct_size: size_of::<LogosAsyncProviderApi>(),
        submit: Some(Self::async_submit),
        request_cancel: Some(Self::async_request_cancel),
    };

    unsafe extern "C" fn async_submit(
        module: *mut LogosModuleContext,
        invocation: *mut LogosProviderInvocation,
    ) {
        // [G338/G613] Broken preconditions abort the process.
        // SAFETY: validating raw pointer per ABI.
        unsafe { check_provider_invocation(invocation) };
        if module.is_null() {
            panic::fatal("async submit called with null module context");
        }
        // SAFETY: `module` is a live `ConfinedInstance<R>` allocated by `init`.
        let inst = unsafe { &*(module.cast::<ConfinedInstance<R>>()) };
        // SAFETY: `invocation` passed `check_provider_invocation` and outlives execution_release.
        let inv =
            unsafe { Invocation::for_async(invocation, Arc::clone(&inst.shared.outstanding)) }
                .of_instance(&inst.shared.fail_state);
        inst.shared.outstanding.register(invocation, inv.clone());

        // Check pre-cancelled BEFORE dispatching (lcn-conform `row_async_provider`).
        if inv.is_cancelled() {
            inv.complete_err(Failure::new(ErrorCode::Cancelled, "invocation cancelled"));
            return;
        }
        if inst.shared.fail_state.is_failed() {
            inv.complete_err(Failure::module(panic::FAILED_MESSAGE));
            return;
        }

        // Copy method name and params bytes before returning from `submit`!
        // SAFETY: `invocation` passed `check_provider_invocation`.
        let method_res =
            unsafe { CStr::from_ptr((*invocation).method) }.to_str().map(str::to_owned);
        let Ok(method) = method_res else {
            inv.complete_err(Failure::new(
                ErrorCode::InvalidParams,
                "method name is not valid UTF-8",
            ));
            return;
        };
        // The method, and so whether its request is marked, is the generated code's to know: the
        // SDK wipes its copy of any request it does not hand over [SPEC INTERFACE §1.4.1].
        // SAFETY: `invocation` passed `check_provider_invocation` (`params_cbor_len > 0` => non-null).
        let params = Sensitive::new(unsafe {
            let len = (*invocation).params_cbor_len;
            if len == 0 {
                Vec::new()
            } else {
                std::slice::from_raw_parts((*invocation).params_cbor, len).to_vec()
            }
        });

        let inst_addr = module as usize;
        let inv_for_post = inv.clone();
        let posted = inst.shared.executor.poster().post_internal(move || {
            // SAFETY: module thread is joined during destroy step 4 before `inst` is freed.
            let inst = unsafe { &*(inst_addr as *const ConfinedInstance<R>) };
            let guard = DeferredReply {
                guard: InvocationGuard::new(inv_for_post.clone()),
                fail_state: Arc::clone(&inst.shared.fail_state),
                method: method.clone(),
            };
            if inst.shared.fail_state.is_failed() {
                return;
            }
            if guard.invocation().is_cancelled() {
                let code = if guard.invocation().is_teardown_cancelled() {
                    ErrorCode::NotReady
                } else {
                    ErrorCode::Cancelled
                };
                guard.invocation().complete_err(Failure::new(code, "invocation cancelled"));
                return;
            }
            // SAFETY: running on the confined module thread.
            let Some(m) = (unsafe { inst.clone_module_on_thread() }) else {
                guard.invocation().complete_teardown_not_ready();
                return;
            };
            let method_for_panic = method.clone();
            let services = ConfinedServices { inner: Arc::clone(&inst.shared) };
            let params = params.into_inner();
            let fut = match panic::catch(|| R::dispatch_async(m, method, params, inv_for_post)) {
                Ok(f) => f,
                Err(panic::Panicked) => {
                    let f = services.record_panic(&method_for_panic);
                    guard.invocation().complete_err(f);
                    return;
                }
            };
            let finish =
                Box::new(move |outcome: Result<Dispatched, panic::Panicked>| match outcome {
                    Ok(Ok((mut bytes, sensitive))) => {
                        if guard.fail_state.is_failed() {
                            bytes.wipe();
                            guard.invocation().complete_err(Failure::module(panic::FAILED_MESSAGE));
                        } else {
                            guard.invocation().complete_ok(bytes, sensitive);
                        }
                    }
                    Ok(Err(f)) => guard.invocation().complete_err(f),
                    Err(panic::Panicked) => {
                        let f = services.record_panic(&method_for_panic);
                        guard.invocation().complete_err(f);
                    }
                });
            spawn_local(EntryTask {
                handler: Some(CatchUnwindFuture { inner: fut }),
                finish: Some(finish),
            });
        });
        if !posted {
            inv.complete_teardown_not_ready();
        }
    }

    unsafe extern "C" fn async_request_cancel(
        module: *mut LogosModuleContext,
        invocation: *mut LogosProviderInvocation,
    ) {
        if module.is_null() || invocation.is_null() {
            panic::fatal("async request_cancel called with null module or invocation");
        }
        // SAFETY: `module` is a live `ConfinedInstance<R>`.
        let inst = unsafe { &*(module.cast::<ConfinedInstance<R>>()) };
        inst.shared.outstanding.request_cancel(invocation);
    }
}

/// Polls an inner future under `panic::catch` so an async handler panic is cleanly converted into
/// `Err(Panicked)` and triggers Q4(a) `report_failure` with the exact method name!
struct CatchUnwindFuture<F: ?Sized> {
    inner: Pin<Box<F>>,
}

impl<F: Future + ?Sized> Future for CatchUnwindFuture<F> {
    type Output = Result<F::Output, panic::Panicked>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match panic::catch(|| self.inner.as_mut().poll(cx)) {
            Ok(Poll::Ready(v)) => Poll::Ready(Ok(v)),
            Ok(Poll::Pending) => Poll::Pending,
            Err(panic::Panicked) => Poll::Ready(Err(panic::Panicked)),
        }
    }
}

impl<R: ConfinedRuntime> Hooks for ConfinedHooks<R> {
    unsafe fn init(
        binding: &'static Binding,
        input: *const LogosModuleInitInput,
        out_context: *mut *mut LogosModuleContext,
    ) -> LogosResult {
        diag::enter();
        if out_context.is_null() {
            return diag::fail(ErrorCode::InvalidParams, "module init: null out_context");
        }
        // SAFETY: `out_context` is non-null.
        unsafe { *out_context = std::ptr::null_mut() };

        // SAFETY: `input` is the Runtime's init input.
        if let Err(f) = unsafe { check_init_input(input, R::HAS_EVENTS) } {
            return diag::failure_result(&f);
        }
        // SAFETY: `input` passed `check_init_input`.
        let inp = unsafe { &*input };
        let state_dir = if inp.state_dir.is_null() {
            None
        } else {
            // SAFETY: checked valid UTF-8 in `check_init_input`.
            let c = unsafe { CStr::from_ptr(inp.state_dir) };
            Some(c.to_str().expect("checked UTF-8").to_owned())
        };
        let raw_config = if inp.configuration_cbor.is_null() {
            None
        } else {
            // SAFETY: checked non-null with nonzero length in `check_init_input`.
            Some(
                unsafe {
                    std::slice::from_raw_parts(inp.configuration_cbor, inp.configuration_cbor_len)
                }
                .to_vec(),
            )
        };
        match (R::CONFIG_ROOTS.is_some(), raw_config.is_some()) {
            (true, false) => {
                return diag::fail(ErrorCode::InvalidParams, "the module declares a configuration");
            }
            (false, true) => {
                return diag::fail(
                    ErrorCode::InvalidParams,
                    "the module declares no configuration",
                );
            }
            _ => {}
        }
        let cfg_rev = None;
        let mod_name = binding.module.to_string_lossy().into_owned();
        let fail_state = Arc::new(FailState::new());
        let executor = match ConfinedExecutor::start(&mod_name, Arc::clone(&fail_state)) {
            Ok(e) => e,
            Err(f) => return diag::failure_result(&f),
        };
        let publisher = match ConfinedPublisher::start(
            &mod_name,
            Arc::clone(&fail_state),
            inp.publish,
            inp.publish_user_data,
        ) {
            Ok(p) => p,
            Err(f) => {
                executor.shutdown_and_join();
                return diag::failure_result(&f);
            }
        };
        let releases = Arc::new(ReleaseSet::new());
        let service = Arc::new(ServiceThread::new(mod_name.clone()));
        let poster_for_handoff = executor.poster();
        let svc_for_handoff = Arc::clone(&service);
        let handoff: HandoffFn = Arc::new(move |task| {
            // In confined mode, hand off releases to the module thread first; if the post gate is
            // already closed, fall back to the service thread (and finally destroy's sweep).
            if poster_for_handoff.post_internal(task) {
                true
            } else {
                let _ = svc_for_handoff;
                false
            }
        });

        // The instance's own first-failure hook, set below, covers the lanes' panics too.
        let lanes = Arc::new(LaneRegistry::new(Arc::clone(&fail_state), None));

        let shared = Arc::new(ConfinedShared {
            module_name: mod_name,
            runtime_control: inp.runtime_control as usize,
            invocation_access_state: inp.invocation_access.state as usize,
            invocation_access_current: inp.invocation_access.current,
            fail_state,
            executor,
            publisher,
            lanes,
            outstanding: Arc::new(OutstandingInvocations::new()),
            releases,
            service,
            handoff,
        });
        let weak = Arc::downgrade(&shared);
        shared.fail_state.on_first_failure(Box::new(move |reason| {
            if let Some(shared) = weak.upgrade() {
                shared.instance_failed(reason);
            }
        }));

        let init_data = ConfinedModuleInit {
            services: ConfinedServices { inner: Arc::clone(&shared) },
            state_dir,
            configuration: raw_config,
            configuration_revision: cfg_rev,
        };

        // Construct the `!Send` module on its confined module thread.
        let init_result =
            shared.executor.run_sync(move || match panic::guard_init(|| R::init(init_data)) {
                Ok(m) => Ok(Box::into_raw(Box::new(Rc::new(m))) as usize),
                Err(f) => Err(f),
            });
        let module_addr = match init_result {
            Some(Ok(addr)) => addr,
            Some(Err(f)) => {
                shared.lanes.close_and_join_all();
                shared.publisher.drain_and_join();
                shared.executor.shutdown_and_join();
                shared.end_bindings();
                return diag::failure_result(&f);
            }
            None => {
                shared.lanes.close_and_join_all();
                shared.publisher.drain_and_join();
                shared.executor.shutdown_and_join();
                shared.end_bindings();
                return diag::fail(ErrorCode::Module, "module thread exited during init");
            }
        };

        let inst = Box::new(ConfinedInstance::<R> {
            shared,
            module_ptr: std::sync::atomic::AtomicUsize::new(module_addr),
            _marker: PhantomData,
        });
        // SAFETY: `out_context` was checked non-null.
        unsafe { *out_context = Box::into_raw(inst).cast::<LogosModuleContext>() };
        diag::ok_result()
    }

    unsafe fn destroy(binding: &'static Binding, module: *mut LogosModuleContext) {
        diag::enter();
        if module.is_null() {
            return;
        }
        // SAFETY: `module` was allocated by `init` and is destroyed once.
        let inst = unsafe { Box::from_raw(module.cast::<ConfinedInstance<R>>()) };
        if inst.shared.executor.is_current_thread() {
            // [G338/G613] Destroying a confined module from its own module thread is fatal.
            std::mem::forget(inst);
            panic::fatal("destroy called on its own confined module thread");
        }
        let mod_name = binding.module.to_string_lossy().into_owned();

        // Unified 5-step destroy (stepSDK-plan §3.3, Fable S6):
        // Step 1: Request teardown cancellation on every outstanding invocation (G338).
        inst.shared.outstanding.cancel_all_for_teardown();

        // Step 2: Run author's `destroy(&self)` on the module thread while posted completions and
        // publication replies still run (G437).
        let mod_addr = inst.module_ptr.load(Ordering::SeqCst);
        let mod_name_d = mod_name.clone();
        let _ = inst.shared.executor.run_sync(move || {
            if mod_addr != 0 {
                // SAFETY: `mod_addr` is `*const Rc<R>` owned by this module thread.
                let rc = unsafe { &*(mod_addr as *const Rc<R>) };
                panic::guard_destroy(&mod_name_d, || rc.destroy());
            }
        });

        // Step 3: Close lanes (queued -> NOT_READY, running joined/detached), then wait up to 2 s
        // for any remaining outstanding invocations and complete survivors NOT_READY (G338).
        inst.shared.lanes.close_and_join_all();
        inst.shared.outstanding.wait_and_complete_not_ready(DESTROY_INVOCATION_WAIT);

        // Step 4: Deliver queued published events & join publisher thread, stop module thread
        // (dropping suspended futures first, then Step 5: dropping the `!Send` module on the
        // module thread as the very last code seeing it!). Then end the uses of the Runtime, which a
        // detached lane's job may be in, and close what is still open.
        inst.shared.publisher.drain_and_join();
        let drop_addr = inst.module_ptr.swap(0, Ordering::SeqCst);
        let mod_name_drop = mod_name;
        inst.shared.executor.shutdown_and_join_with_final(move || {
            if drop_addr != 0 {
                panic::guard_destroy(&mod_name_drop, || {
                    // SAFETY: `drop_addr` was created by `Box::into_raw(Box::new(Rc::new(m)))`.
                    unsafe { drop(Box::from_raw(drop_addr as *mut Rc<R>)) };
                });
            }
        });
        inst.shared.end_bindings();
    }

    unsafe fn apply_configuration(
        _binding: &'static Binding,
        module: *mut LogosModuleContext,
        configuration: *const u8,
        len: usize,
    ) -> LogosResult {
        diag::enter();
        if module.is_null() {
            return diag::fail(ErrorCode::Module, "apply_configuration: null module");
        }
        // SAFETY: `module` is live.
        let inst = unsafe { &*(module.cast::<ConfinedInstance<R>>()) };
        if inst.shared.fail_state.is_failed() {
            return diag::fail(ErrorCode::Module, panic::FAILED_MESSAGE);
        }
        if R::CONFIG_ROOTS.is_none() {
            return diag::fail(ErrorCode::Module, "module is not configured");
        }
        if !R::CONFIG_LIVE {
            return diag::fail(ErrorCode::Module, "module does not support live reconfiguration");
        }
        // SAFETY: checking raw buffer from Runtime.
        if let Err(f) = unsafe { check_configuration_bytes(configuration, len, true) } {
            return diag::failure_result(&f);
        }
        // SAFETY: checked non-null with nonzero length above.
        let bytes = unsafe { std::slice::from_raw_parts(configuration, len) }.to_vec();
        let inst_addr = module as usize;
        let res = inst.shared.executor.run_sync(move || {
            // SAFETY: running on the module thread while caller waits.
            let inst = unsafe { &*(inst_addr as *const ConfinedInstance<R>) };
            // SAFETY: executing on the confined module thread.
            let maybe_m = unsafe { inst.clone_module_on_thread() };
            let Some(m) = maybe_m else {
                return Err(Failure::new(
                    ErrorCode::NotReady,
                    "module instance is being destroyed",
                ));
            };
            if inst.shared.fail_state.is_failed() {
                return Err(Failure::module(panic::FAILED_MESSAGE));
            }
            match panic::catch(|| m.apply_configuration(&bytes)) {
                Ok(r) => r,
                Err(panic::Panicked) => {
                    let services = ConfinedServices { inner: Arc::clone(&inst.shared) };
                    Err(services.record_panic("apply_configuration"))
                }
            }
        });
        match res {
            Some(Ok(())) => diag::ok_result(),
            Some(Err(f)) => diag::failure_result(&f),
            None => diag::fail(ErrorCode::NotReady, "module instance is being destroyed"),
        }
    }

    unsafe fn free(_binding: &'static Binding, _module: *mut LogosModuleContext, ptr: *mut c_void) {
        diag::enter();
        // SAFETY: `ptr` is null or a C-allocated response buffer from `alloc::store_response`.
        unsafe { alloc::free_response(ptr) };
    }

    unsafe fn dispatch(
        _binding: &'static Binding,
        module: *mut LogosModuleContext,
        method: *const c_char,
        params: *const u8,
        params_len: usize,
        out_response: *mut *mut u8,
        out_response_len: *mut usize,
    ) -> LogosResult {
        diag::enter();
        if !out_response.is_null() {
            // SAFETY: caller's output pointer.
            unsafe { *out_response = std::ptr::null_mut() };
        }
        if !out_response_len.is_null() {
            // SAFETY: caller's output pointer.
            unsafe { *out_response_len = 0 };
        }
        if module.is_null()
            || method.is_null()
            || out_response.is_null()
            || out_response_len.is_null()
            || (params_len > 0 && params.is_null())
        {
            return diag::fail(ErrorCode::InvalidParams, "dispatch: null argument");
        }
        // SAFETY: `module` is live.
        let inst = unsafe { &*(module.cast::<ConfinedInstance<R>>()) };
        if inst.shared.fail_state.is_failed() {
            return diag::fail(ErrorCode::Module, panic::FAILED_MESSAGE);
        }
        // SAFETY: `method` is a C string.
        let Ok(method_str) = unsafe { CStr::from_ptr(method) }.to_str().map(str::to_owned) else {
            return diag::fail(ErrorCode::InvalidParams, "dispatch: method is not UTF-8");
        };
        // Wiped unless it is handed over, as in `async_submit`.
        let params_copy = Sensitive::new(if params_len == 0 {
            Vec::new()
        } else {
            // SAFETY: `params` has `params_len` readable bytes.
            unsafe { std::slice::from_raw_parts(params, params_len) }.to_vec()
        });

        let services = ConfinedServices { inner: Arc::clone(&inst.shared) };
        let sync_ctx = services.current_sync_invocation();
        // SAFETY: `sync_ctx` stays valid until this synchronous dispatch returns.
        let inv = unsafe { Invocation::for_sync(sync_ctx) };

        let slot = EntrySlot::<(Vec<u8>, bool)>::new();
        let reply = EntryReply::new(&slot, &inst.shared.fail_state, &method_str);
        let inst_addr = module as usize;
        let inv_for_post = inv.clone();
        let res = inst.shared.enter(&slot, move || {
            // SAFETY: running on the module thread while dispatch waits on `slot`.
            let inst = unsafe { &*(inst_addr as *const ConfinedInstance<R>) };
            // SAFETY: executing on the confined module thread.
            let maybe_m = unsafe { inst.clone_module_on_thread() };
            let (Some(m), false) = (maybe_m, inst.shared.fail_state.is_failed()) else {
                return;
            };
            let method_for_panic = method_str.clone();
            let services = ConfinedServices { inner: Arc::clone(&inst.shared) };
            let params = params_copy.into_inner();
            let fut = match panic::catch(|| R::dispatch_async(m, method_str, params, inv_for_post))
            {
                Ok(f) => f,
                Err(panic::Panicked) => {
                    reply.answer(Err(services.record_panic(&method_for_panic)));
                    return;
                }
            };
            let fail_state = Arc::clone(&inst.shared.fail_state);
            let finish = Box::new(move |outcome: Result<Dispatched, panic::Panicked>| {
                reply.answer(match outcome {
                    Ok(Ok((mut bytes, _))) if fail_state.is_failed() => {
                        bytes.wipe();
                        Err(Failure::module(panic::FAILED_MESSAGE))
                    }
                    Ok(r) => r,
                    Err(panic::Panicked) => Err(services.record_panic(&method_for_panic)),
                });
            });
            spawn_local(EntryTask {
                handler: Some(CatchUnwindFuture { inner: fut }),
                finish: Some(finish),
            });
        });
        inv.mark_sync_done();
        match res {
            Ok((mut bytes, sensitive)) => {
                let stored = alloc::store_response(&bytes);
                if sensitive {
                    bytes.wipe();
                }
                match stored {
                    Ok((ptr, out_len)) => {
                        // SAFETY: non-null outputs checked at entry.
                        unsafe {
                            *out_response = ptr;
                            *out_response_len = out_len;
                        }
                        diag::ok_result()
                    }
                    Err(f) => diag::failure_result(&f),
                }
            }
            Err(f) => diag::failure_result(&f),
        }
    }

    unsafe fn call(
        binding: &'static Binding,
        method: usize,
        module: *mut LogosModuleContext,
        response_owner: *mut LogosResponseOwner,
        params: &[*const c_void],
    ) -> LogosResult {
        diag::enter();
        if !response_owner.is_null() {
            // SAFETY: caller's response owner slot.
            unsafe { *response_owner = LogosResponseOwner::EMPTY };
        }
        if module.is_null() || response_owner.is_null() {
            return diag::fail(ErrorCode::InvalidParams, "typed call: null module or owner");
        }
        // SAFETY: `module` is live.
        let inst = unsafe { &*(module.cast::<ConfinedInstance<R>>()) };
        if inst.shared.fail_state.is_failed() {
            return diag::fail(ErrorCode::Module, panic::FAILED_MESSAGE);
        }
        let services = ConfinedServices { inner: Arc::clone(&inst.shared) };
        let sync_ctx = services.current_sync_invocation();
        // SAFETY: `sync_ctx` stays valid until this synchronous typed call returns.
        let inv = unsafe { Invocation::for_sync(sync_ctx) }.of_instance(&inst.shared.fail_state);

        // The name a panic's message gives, as shared mode's.
        let name = binding.methods.get(method).copied().unwrap_or("call");
        let slot = EntrySlot::<()>::new();
        let reply = EntryReply::new(&slot, &inst.shared.fail_state, name);
        let inst_addr = module as usize;
        let owner_addr = response_owner as usize;
        let param_addrs: Vec<usize> = params.iter().map(|p| *p as usize).collect();
        let inv_for_post = inv.clone();
        let res = inst.shared.enter(&slot, move || {
            // SAFETY: running on the module thread while the caller waits on `slot`, so
            // `response_owner` and all `params` pointers remain valid until `reply` answers.
            let inst = unsafe { &*(inst_addr as *const ConfinedInstance<R>) };
            // SAFETY: executing on the confined module thread.
            let maybe_m = unsafe { inst.clone_module_on_thread() };
            let (Some(m), false) = (maybe_m, inst.shared.fail_state.is_failed()) else {
                return;
            };
            let ptrs: Vec<*const c_void> =
                param_addrs.iter().map(|a| *a as *const c_void).collect();
            let services = ConfinedServices { inner: Arc::clone(&inst.shared) };
            let fut = match panic::catch(|| {
                // SAFETY: `owner_addr` and `ptrs` belong to the blocked caller thread.
                unsafe {
                    R::call_typed(
                        m,
                        method,
                        inv_for_post,
                        owner_addr as *mut LogosResponseOwner,
                        &ptrs,
                    )
                }
            }) {
                Ok(f) => f,
                Err(panic::Panicked) => {
                    reply.answer(Err(services.record_panic(name)));
                    return;
                }
            };
            let fail_state = Arc::clone(&inst.shared.fail_state);
            // Note: `LogosResult` from the module thread may point to the module thread's
            // thread-local `diag` buffer, so copy any error into an owned `Failure` before
            // handing it back to the calling thread!
            let finish = Box::new(move |outcome: Result<LogosResult, panic::Panicked>| {
                reply.answer(match outcome {
                    // The outputs are written, so the call is decided (`Invocation::check_instance`).
                    Ok(r) if r.code == ErrorCode::Ok.raw() => Ok(()),
                    Ok(_) if fail_state.is_failed() => Err(Failure::module(panic::FAILED_MESSAGE)),
                    // SAFETY: `r` was just produced on this thread.
                    Ok(r) => unsafe { read_status(r) },
                    Err(panic::Panicked) => Err(services.record_panic(name)),
                });
            });
            spawn_local(EntryTask {
                handler: Some(CatchUnwindFuture { inner: fut }),
                finish: Some(finish),
            });
        });
        inv.mark_sync_done();
        match res {
            Ok(()) => diag::ok_result(),
            Err(f) => diag::failure_result(&f),
        }
    }

    fn async_api(_binding: &'static Binding) -> Option<&'static LogosAsyncProviderApi> {
        Some(&Self::ASYNC_API)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    static G338_COMPLETES: AtomicUsize = AtomicUsize::new(0);
    static G338_RELEASES: AtomicUsize = AtomicUsize::new(0);
    static G338_LAST_CODE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

    unsafe extern "C" fn test_complete(
        _: *mut LogosProviderInvocation,
        res: LogosResult,
        _: *const u8,
        _: usize,
        mut owner: LogosResponseOwner,
    ) {
        G338_LAST_CODE.store(res.code.0, Ordering::SeqCst);
        G338_COMPLETES.fetch_add(1, Ordering::SeqCst);
        // SAFETY: clearing our CallArena owner.
        unsafe { owner.clear() };
    }

    unsafe extern "C" fn test_release(_: *mut LogosProviderInvocation) {
        G338_RELEASES.fetch_add(1, Ordering::SeqCst);
    }

    #[test]
    fn g338_wait_completes_uncooperative_invocation_not_ready_once() {
        G338_COMPLETES.store(0, Ordering::SeqCst);
        G338_RELEASES.store(0, Ordering::SeqCst);
        G338_LAST_CODE.store(0, Ordering::SeqCst);

        let table = Arc::new(OutstandingInvocations::new());
        let mut raw = LogosProviderInvocation {
            abi_version: LOGOS_ASYNC_PROVIDER_ABI_VERSION,
            struct_size: size_of::<LogosProviderInvocation>(),
            method: c"hold".as_ptr(),
            params_cbor: std::ptr::null(),
            params_cbor_len: 0,
            context: std::ptr::null(),
            complete: Some(test_complete),
            execution_release: Some(test_release),
        };
        // SAFETY: `raw` is live for the duration of this test.
        let inv = unsafe { Invocation::for_async(&mut raw, Arc::clone(&table)) };
        table.register(&mut raw, inv.clone());
        assert_eq!(table.count(), 1);

        table.cancel_all_for_teardown();
        assert!(inv.is_cancelled());
        assert!(inv.is_teardown_cancelled());

        table.wait_and_complete_not_ready(Duration::from_millis(20));
        assert_eq!(table.count(), 0);
        assert_eq!(G338_COMPLETES.load(Ordering::SeqCst), 1);
        assert_eq!(G338_RELEASES.load(Ordering::SeqCst), 1);
        assert_eq!(G338_LAST_CODE.load(Ordering::SeqCst), ErrorCode::NotReady.raw().0);

        // Second completion attempt (e.g. late handler finish) must be a no-op!
        inv.complete_ok(vec![0xA0], false);
        assert_eq!(G338_COMPLETES.load(Ordering::SeqCst), 1);
        assert_eq!(G338_RELEASES.load(Ordering::SeqCst), 1);
    }
}
