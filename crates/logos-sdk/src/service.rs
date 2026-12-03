//! Per-instance lazy service thread and callback markers (stepSDK-plan §3.3, §3.4; Fable P6, S8, S10).
//!
//! Shared mode has at most one SDK thread per instance: the service thread. It starts lazily on
//! first need — a module that never hands off a release or defers a failure report never spawns
//! it — and runs handed-off releases and deferred failure reports serially under `panic::catch`.

use crate::panic;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{JoinHandle, ThreadId};

/// The callbacks a thread is inside, by the id of what each is for, the innermost last. No destructor, which
/// a Runtime's thread would have to run in this library at its end: the last [`leave`](Marks::leave) frees it.
pub(crate) struct Marks(RefCell<ManuallyDrop<Vec<u64>>>);

impl Marks {
    pub(crate) const fn new() -> Self {
        Marks(RefCell::new(ManuallyDrop::new(Vec::new())))
    }

    pub(crate) fn enter(&self, id: u64) {
        self.0.borrow_mut().push(id);
    }

    pub(crate) fn leave(&self, id: u64) {
        let mut ids = self.0.borrow_mut();
        if let Some(i) = ids.iter().rposition(|i| *i == id) {
            ids.remove(i);
        }
        if ids.is_empty() {
            ids.shrink_to_fit();
        }
    }

    pub(crate) fn has(&self, id: u64) -> bool {
        self.0.borrow().contains(&id)
    }

    pub(crate) fn any(&self) -> bool {
        !self.0.borrow().is_empty()
    }
}

thread_local! {
    /// The prepared calls whose completion callbacks this thread is inside: none of them may be released
    /// here (IF l.2043).
    static ACTIVE_COMPLETIONS: Marks = const { Marks::new() };

    /// How many operations this thread is inside that a release, a close or destroy may be waiting for, apart
    /// from the callbacks: uses of a binding, releases of a route, the `submit`, `cancel` and release of a
    /// prepared call, and a service thread's work.
    static OPERATION_DEPTH: Cell<usize> = const { Cell::new(0) };

    /// Nesting depth of Runtime Control subscription-end callbacks on this thread. While > 0,
    /// `report_failure` must be deferred to the service thread (IF l.1480; Fable S10).
    static RC_END_CALLBACK_DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// RAII guard marking the current thread as inside a prepared-call completion callback for `id`.
#[derive(Debug)]
pub struct CompletionGuard {
    id: u64,
}

impl CompletionGuard {
    /// Marks `id` as the active completion callback on this thread. The ones it runs inside stay marked.
    pub fn enter(id: u64) -> Self {
        ACTIVE_COMPLETIONS.with(|c| c.enter(id));
        CompletionGuard { id }
    }
}

impl Drop for CompletionGuard {
    fn drop(&mut self) {
        ACTIVE_COMPLETIONS.with(|c| c.leave(self.id));
    }
}

/// Returns `true` if the current thread is inside the completion callback for `id`.
pub fn is_in_completion(id: u64) -> bool {
    ACTIVE_COMPLETIONS.with(|c| c.has(id))
}

/// Whether the current thread is inside any prepared call's completion callback.
pub(crate) fn is_in_any_completion() -> bool {
    ACTIVE_COMPLETIONS.with(Marks::any)
}

/// Marks the current thread as inside one of the operations that a release, a close or destroy may be waiting
/// for, until dropped, which is on this thread.
pub(crate) struct InOperation(PhantomData<*const ()>);

impl InOperation {
    pub(crate) fn enter() -> Self {
        OPERATION_DEPTH.with(|c| c.set(c.get() + 1));
        InOperation(PhantomData)
    }
}

impl Drop for InOperation {
    fn drop(&mut self) {
        OPERATION_DEPTH.with(|c| c.set(c.get() - 1));
    }
}

/// Whether the current thread is inside any such operation.
pub(crate) fn is_in_any_operation() -> bool {
    OPERATION_DEPTH.with(|c| c.get() > 0)
}

/// Marks the current thread as inside a Runtime Control end callback, until dropped (Fable S10).
///
/// **The SDK registers no such callback, so it enters no such guard.** It is for a module that registers
/// one itself, with the raw binding's `observe_subscription_end` (`services.runtime_control()`): enter the
/// guard first in that callback and keep it to the callback's end. The callback must not operate on the
/// binding (IF l.1480), and without the guard the SDK does not know that it runs inside one. With it,
/// [`submit_report_failure`](crate::report::submit_report_failure) leaves the report to the service
/// thread, and a `RouteSet`'s operations on the binding are refused with `NOT_READY`.
#[derive(Debug)]
pub struct RcEndCallbackGuard {
    _private: (),
}

impl RcEndCallbackGuard {
    /// Increments the Runtime Control end-callback nesting depth on this thread.
    pub fn enter() -> Self {
        RC_END_CALLBACK_DEPTH.with(|c| c.set(c.get().saturating_add(1)));
        RcEndCallbackGuard { _private: () }
    }
}

impl Drop for RcEndCallbackGuard {
    fn drop(&mut self) {
        RC_END_CALLBACK_DEPTH.with(|c| c.set(c.get().saturating_sub(1)));
    }
}

/// Returns `true` if the current thread is inside a Runtime Control end callback.
pub fn is_in_rc_end_callback() -> bool {
    RC_END_CALLBACK_DEPTH.with(|c| c.get() > 0)
}

type Task = Box<dyn FnOnce() + Send + 'static>;

struct QueueState {
    tasks: VecDeque<Task>,
    closed: bool,
    /// The thread, once it was started.
    thread: Option<ThreadId>,
    handle: Option<JoinHandle<()>>,
}

/// Per-instance lazy serial executor thread (stepSDK-plan §3.3, Fable S8).
pub struct ServiceThread {
    name: String,
    state: Arc<(Mutex<QueueState>, Condvar)>,
}

impl std::fmt::Debug for ServiceThread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServiceThread").field("name", &self.name).finish()
    }
}

impl ServiceThread {
    /// Creates an unstarted service thread handle. No OS thread is spawned until the first `post`.
    pub fn new(module_name: impl Into<String>) -> Self {
        ServiceThread {
            name: module_name.into(),
            state: Arc::new((
                Mutex::new(QueueState {
                    tasks: VecDeque::new(),
                    closed: false,
                    thread: None,
                    handle: None,
                }),
                Condvar::new(),
            )),
        }
    }

    /// Posts `task` to the service thread, starting the thread lazily on first need.
    ///
    /// Returns `Err(task)` if the service thread is already closed or if the OS refused to spawn
    /// it; the caller then applies S8's fallback (leaving releases in the destroy sweep, or
    /// logging a deferred failure report).
    pub fn post(&self, task: Task) -> Result<(), Task> {
        let (lock, cv) = &*self.state;
        let mut guard = match lock.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        if guard.closed {
            return Err(task);
        }
        if guard.thread.is_none() {
            let shared = Arc::clone(&self.state);
            let thread_name = format!("lcn-svc-{}", self.name);
            let builder = std::thread::Builder::new().name(thread_name);
            match builder.spawn(move || service_loop(shared)) {
                Ok(handle) => {
                    guard.thread = Some(handle.thread().id());
                    guard.handle = Some(handle);
                }
                Err(e) => {
                    panic::log_line(&format!("{}: failed to start service thread: {e}", self.name));
                    return Err(task);
                }
            }
        }
        guard.tasks.push_back(task);
        cv.notify_one();
        Ok(())
    }

    fn thread(&self) -> Option<ThreadId> {
        self.state.0.lock().unwrap_or_else(|p| p.into_inner()).thread
    }

    /// Returns `true` if the OS thread was ever started (for unit tests).
    pub fn is_started(&self) -> bool {
        self.thread().is_some()
    }

    /// Whether this is the service thread.
    pub(crate) fn is_current(&self) -> bool {
        self.thread() == Some(std::thread::current().id())
    }

    /// Closes the queue, waits for already-queued tasks to drain, and joins the service thread if
    /// it was started. Safe to call multiple times.
    pub fn shutdown_and_join(&self) {
        let handle = {
            let (lock, cv) = &*self.state;
            let mut guard = match lock.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            guard.closed = true;
            cv.notify_all();
            guard.handle.take()
        };
        if let Some(h) = handle {
            if h.thread().id() == std::thread::current().id() {
                panic::fatal("service thread shutdown called from the service thread itself");
            }
            let _ = h.join();
        }
    }
}

fn service_loop(shared: Arc<(Mutex<QueueState>, Condvar)>) {
    panic::guard_thread();
    let _inside = InOperation::enter();
    let (lock, cv) = &*shared;
    loop {
        let next = {
            let mut guard = match lock.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            while guard.tasks.is_empty() && !guard.closed {
                guard = match cv.wait(guard) {
                    Ok(g) => g,
                    Err(poisoned) => poisoned.into_inner(),
                };
            }
            guard.tasks.pop_front()
        };
        let Some(task) = next else {
            break;
        };
        let _ = panic::catch(task);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn lazy_start_and_serial_drain() {
        let svc = ServiceThread::new("test");
        assert!(!svc.is_started(), "must not spawn until first post");
        let counter = Arc::new(AtomicUsize::new(0));
        let c1 = Arc::clone(&counter);
        let c2 = Arc::clone(&counter);
        assert!(
            svc.post(Box::new(move || {
                c1.fetch_add(1, Ordering::SeqCst);
            }))
            .is_ok()
        );
        assert!(svc.is_started());
        assert!(
            svc.post(Box::new(move || {
                panic!("contained in service thread");
            }))
            .is_ok()
        );
        assert!(
            svc.post(Box::new(move || {
                c2.fetch_add(10, Ordering::SeqCst);
            }))
            .is_ok()
        );
        svc.shutdown_and_join();
        assert_eq!(counter.load(Ordering::SeqCst), 11);
        assert!(svc.post(Box::new(|| {})).is_err(), "post after shutdown is refused");
    }

    #[test]
    fn guards_nest_cleanly() {
        assert!(!is_in_completion(42));
        assert!(!is_in_rc_end_callback());
        {
            let _g1 = CompletionGuard::enter(42);
            assert!(is_in_completion(42));
            assert!(!is_in_completion(7));
            let _g2 = RcEndCallbackGuard::enter();
            assert!(is_in_rc_end_callback());
            let inner = CompletionGuard::enter(7);
            assert!(is_in_completion(7) && is_in_completion(42), "the outer one is still running");
            drop(inner);
            assert!(!is_in_completion(7) && is_in_completion(42));
        }
        assert!(!is_in_completion(42));
        assert!(!is_in_rc_end_callback());
    }
}
