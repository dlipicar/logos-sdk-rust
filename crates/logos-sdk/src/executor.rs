//! Single-thread confined executor, post gate, and confined publisher thread
//! (stepSDK-plan §3.3; G335, G337, G437, G438, G440).
//!
//! - [`ConfinedExecutor`] owns one OS thread per instance. The `!Send` module value is created,
//!   invoked, destroyed, and dropped on this thread. Futures spawned on it are driven via
//!   `std::task::Wake` with zero dependencies beyond `std`.
//! - [`Poster`] is a `Send + Clone` handle to post closures onto the module thread. Once the gate
//!   closes at destroy, posts are refused and the closure is dropped on the posting thread (G440).
//! - [`ConfinedPublisher`] runs a dedicated thread per instance with G337's queue bounds (64
//!   events or 1 MiB, returning `NOT_READY` when full), tracks callback refusals (Appendix A.4
//!   departure), supports `publish_async`, and drains all queued events before joining at destroy.

use crate::abi::LogosPublishFn;
use crate::failure::{ErrorCode, Failure};
use crate::panic::{self, FailState};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::ffi::{CString, c_void};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::JoinHandle;

/// [DECISIONS G337] Maximum queued events in the confined publisher queue.
pub const MAX_PUBLISH_EVENTS: usize = 64;

/// [DECISIONS G337] Maximum queued encoded payload bytes in the confined publisher queue (1 MiB).
pub const MAX_PUBLISH_BYTES: usize = 1_048_576;

static NEXT_EXECUTOR_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    /// Non-zero when this thread is a confined module thread, equal to that executor's unique ID.
    static CURRENT_EXECUTOR_ID: Cell<u64> = const { Cell::new(0) };

    /// Active `!Send` futures owned by the current module thread.
    static LOCAL_TASKS: RefCell<Option<LocalTaskTable>> = const { RefCell::new(None) };
}

type FinalDrop = Option<Box<dyn FnOnce() + Send + 'static>>;
type LocalFuture = Pin<Box<dyn Future<Output = ()> + 'static>>;

struct LocalTaskTable {
    next_task_id: u64,
    tasks: HashMap<u64, LocalFuture>,
    /// The tasks being polled, out of `tasks` meanwhile: one, or more when a task re-entered its
    /// module thread. Each with whether a wake came since its poll began.
    polled: HashMap<u64, bool>,
    live_tasks: Arc<AtomicU64>,
    state: Arc<ExecutorState>,
}

enum ExecMsg {
    Author(Box<dyn FnOnce() + Send + 'static>),
    Internal(Box<dyn FnOnce() + Send + 'static>),
    WakeTask(u64),
    /// The instance failed: its suspended tasks are dropped, since none is polled again.
    Failed,
    Shutdown(FinalDrop),
}

struct ExecQueue {
    msgs: VecDeque<ExecMsg>,
    closed: bool,
}

struct ExecutorState {
    id: u64,
    fail_state: Arc<FailState>,
    posts_refused: AtomicU64,
    live_tasks: Arc<AtomicU64>,
    queue: Mutex<ExecQueue>,
    cv: Condvar,
}

struct TaskWaker {
    task_id: u64,
    state: Arc<ExecutorState>,
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        let mut g = match self.state.queue.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if !g.closed {
            g.msgs.push_back(ExecMsg::WakeTask(self.task_id));
            self.state.cv.notify_one();
        }
    }
}

/// Spawns a `!Send` future onto the current confined module thread.
///
/// Must be called from inside a confined module thread. Panics if called from any other thread.
pub fn spawn_local(fut: impl Future<Output = ()> + 'static) {
    let boxed: LocalFuture = Box::pin(fut);
    let task_id = LOCAL_TASKS.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let table = borrow.as_mut().expect("spawn_local called outside a confined module thread");
        let id = table.next_task_id;
        table.next_task_id += 1;
        table.tasks.insert(id, boxed);
        table.live_tasks.fetch_add(1, Ordering::SeqCst);
        let state = Arc::clone(&table.state);
        (id, state)
    });
    // Schedule an immediate first poll so the future runs on the module thread.
    let (id, state) = task_id;
    let mut g = match state.queue.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if !g.closed {
        g.msgs.push_back(ExecMsg::WakeTask(id));
        state.cv.notify_one();
    }
}

fn poll_local_task(task_id: u64) {
    let maybe_task = LOCAL_TASKS.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let table = borrow.as_mut()?;
        if let Some(woken) = table.polled.get_mut(&task_id) {
            *woken = true;
            return None;
        }
        let fut = table.tasks.remove(&task_id)?;
        table.polled.insert(task_id, false);
        Some((fut, Arc::clone(&table.state), Arc::clone(&table.live_tasks)))
    });
    let Some((mut fut, state, live_tasks)) = maybe_task else {
        return;
    };
    let waker = Waker::from(Arc::new(TaskWaker { task_id, state: Arc::clone(&state) }));
    let mut cx = Context::from_waker(&waker);
    let polled = panic::catch(|| fut.as_mut().poll(&mut cx));
    let woken = LOCAL_TASKS
        .with(|cell| cell.borrow_mut().as_mut().and_then(|t| t.polled.remove(&task_id)))
        .unwrap_or(false);
    match polled {
        Ok(Poll::Ready(())) => {
            panic::drop_quietly(fut);
            live_tasks.fetch_sub(1, Ordering::SeqCst);
        }
        // It re-entered the module thread, which dropped the other tasks meanwhile.
        Ok(Poll::Pending) if state.fail_state.is_failed() => {
            panic::drop_quietly(fut);
            live_tasks.fetch_sub(1, Ordering::SeqCst);
        }
        Ok(Poll::Pending) => {
            let leftover = LOCAL_TASKS.with(|cell| {
                let mut borrow = cell.borrow_mut();
                if let Some(table) = borrow.as_mut() {
                    table.tasks.insert(task_id, fut);
                    None
                } else {
                    Some(fut)
                }
            });
            if let Some(fut) = leftover {
                panic::drop_quietly(fut);
                live_tasks.fetch_sub(1, Ordering::SeqCst);
            } else if woken {
                waker.wake();
            }
        }
        Err(panic::Panicked) => {
            panic::drop_quietly(fut);
            live_tasks.fetch_sub(1, Ordering::SeqCst);
            let reason = panic::panic_message("async_task");
            let _ = state.fail_state.fail(reason);
        }
    }
}

fn drop_all_local_tasks() {
    let tasks: Vec<(LocalFuture, Arc<AtomicU64>)> = LOCAL_TASKS.with(|cell| {
        let mut borrow = cell.borrow_mut();
        if let Some(table) = borrow.as_mut() {
            let live = Arc::clone(&table.live_tasks);
            table.tasks.drain().map(|(_, f)| (f, Arc::clone(&live))).collect()
        } else {
            Vec::new()
        }
    });
    for (fut, live) in tasks {
        panic::drop_quietly(fut);
        live.fetch_sub(1, Ordering::SeqCst);
    }
}

/// A `Send + Clone` handle that posts closures onto a confined instance's module thread.
///
/// Posts after destroy are refused and the closure is dropped on the posting thread (G440).
#[derive(Clone)]
pub struct Poster {
    state: Arc<ExecutorState>,
}

impl std::fmt::Debug for Poster {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Poster").field("executor_id", &self.state.id).finish()
    }
}

impl Poster {
    /// Posts an author closure onto the module thread.
    ///
    /// Returns `false` (and drops `f` on the caller's thread) if the post gate is closed (G440).
    pub fn post(&self, f: impl FnOnce() + Send + 'static) -> bool {
        let mut g = match self.state.queue.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if g.closed {
            drop(g);
            self.state.posts_refused.fetch_add(1, Ordering::SeqCst);
            drop(f);
            return false;
        }
        g.msgs.push_back(ExecMsg::Author(Box::new(f)));
        self.state.cv.notify_one();
        true
    }

    /// Posts an internal SDK task (runs even after instance failure, until executor shutdown).
    pub fn post_internal(&self, f: impl FnOnce() + Send + 'static) -> bool {
        let mut g = match self.state.queue.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if g.closed {
            drop(g);
            drop(f);
            return false;
        }
        g.msgs.push_back(ExecMsg::Internal(Box::new(f)));
        self.state.cv.notify_one();
        true
    }

    /// Has the module thread drop its tasks: the instance has failed, and what each of them owes
    /// is answered by its drop [G612].
    pub(crate) fn instance_failed(&self) {
        let mut g = match self.state.queue.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if !g.closed {
            g.msgs.push_back(ExecMsg::Failed);
            self.state.cv.notify_one();
        }
    }

    /// Number of author posts refused after the post gate closed (G440).
    pub fn posts_refused(&self) -> u64 {
        self.state.posts_refused.load(Ordering::SeqCst)
    }

    /// Number of live `!Send` tasks currently tracked on the module thread.
    pub fn live_tasks(&self) -> u64 {
        self.state.live_tasks.load(Ordering::SeqCst)
    }

    /// Returns `true` if the current thread is this poster's module thread.
    pub fn is_on_module_thread(&self) -> bool {
        CURRENT_EXECUTOR_ID.with(|c| c.get() == self.state.id)
    }
}

/// Returns `true` if the current thread is ANY confined module thread (used to refuse blocking
/// synchronous Runtime Control or Route calls from a module thread, stepSDK-plan §3.3).
pub fn is_on_any_module_thread() -> bool {
    CURRENT_EXECUTOR_ID.with(|c| c.get() != 0)
}

/// Single-thread executor owning one confined module instance's thread.
pub struct ConfinedExecutor {
    state: Arc<ExecutorState>,
    handle: Mutex<Option<JoinHandle<()>>>,
}

impl std::fmt::Debug for ConfinedExecutor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfinedExecutor").field("id", &self.state.id).finish()
    }
}

impl ConfinedExecutor {
    /// Spawns the module thread for `module_name`.
    pub fn start(module_name: &str, fail_state: Arc<FailState>) -> Result<Self, Failure> {
        let id = NEXT_EXECUTOR_ID.fetch_add(1, Ordering::Relaxed);
        let state = Arc::new(ExecutorState {
            id,
            fail_state,
            posts_refused: AtomicU64::new(0),
            live_tasks: Arc::new(AtomicU64::new(0)),
            queue: Mutex::new(ExecQueue { msgs: VecDeque::new(), closed: false }),
            cv: Condvar::new(),
        });
        let thread_state = Arc::clone(&state);
        let handle = std::thread::Builder::new()
            .name(format!("lcn-mod-{module_name}"))
            .spawn(move || executor_thread(thread_state))
            .map_err(|e| Failure::module(format!("failed to start module thread: {e}")))?;
        Ok(ConfinedExecutor { state, handle: Mutex::new(Some(handle)) })
    }

    /// Returns a cloneable [`Poster`] handle for this executor.
    pub fn poster(&self) -> Poster {
        Poster { state: Arc::clone(&self.state) }
    }

    /// Whether the current thread is this executor's module thread.
    pub fn is_current_thread(&self) -> bool {
        CURRENT_EXECUTOR_ID.with(|c| c.get() == self.state.id)
    }

    /// Number of currently live local tasks on the module thread.
    pub fn live_tasks(&self) -> u64 {
        self.state.live_tasks.load(Ordering::SeqCst)
    }

    /// Number of posts refused after gate close.
    pub fn posts_refused(&self) -> u64 {
        self.state.posts_refused.load(Ordering::SeqCst)
    }

    /// Runs `f` synchronously on the module thread and returns its result, or `None` when the
    /// thread has shut down or `f` panicked. If the caller is already on the module thread, runs
    /// inline (stepSDK-plan §3.3).
    pub fn run_sync<R: Send + 'static>(&self, f: impl FnOnce() -> R + Send + 'static) -> Option<R> {
        if self.is_current_thread() {
            return panic::catch(f).ok();
        }
        let slot = Arc::new((Mutex::new(None::<Option<R>>), Condvar::new()));
        let slot_tx = Arc::clone(&slot);
        let posted = self.poster().post_internal(move || {
            let val = panic::catch(f).ok();
            let (lock, cv) = &*slot_tx;
            let mut g = match lock.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            *g = Some(val);
            cv.notify_one();
        });
        if !posted {
            return None;
        }
        let (lock, cv) = &*slot;
        let mut g = match lock.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        while g.is_none() {
            g = match cv.wait(g) {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
        }
        g.take().flatten()
    }

    /// On the module thread: runs `f` here, then the thread's queue until `done` [G337]. An
    /// instance being destroyed drops its tasks, which answers what they owe, and its thread stops
    /// where it was entered from.
    pub(crate) fn run_until(&self, f: impl FnOnce(), done: impl Fn() -> bool) {
        debug_assert!(self.is_current_thread());
        let _ = panic::catch(f);
        while !done() {
            if let Err(on_final) = run_next(&self.state) {
                lock_queue(&self.state).msgs.push_front(ExecMsg::Shutdown(on_final));
                drop_all_local_tasks();
                return;
            }
        }
    }

    /// Closes the post gate, drops remaining tasks and pending closures, and joins the module
    /// thread. Aborts the process via [`panic::fatal`] if called from the module thread itself
    /// [G338/G613].
    pub fn shutdown_and_join(&self) {
        self.shutdown_and_join_inner(None);
    }

    /// Closes the post gate, drops all suspended tasks on the module thread (Step 4), then runs
    /// `on_final` on the module thread (Step 5: dropping the `!Send` module value as the very last
    /// code seeing it), and joins the module thread.
    pub fn shutdown_and_join_with_final(&self, on_final: impl FnOnce() + Send + 'static) {
        self.shutdown_and_join_inner(Some(Box::new(on_final)));
    }

    fn shutdown_and_join_inner(&self, on_final: FinalDrop) {
        if self.is_current_thread() {
            panic::fatal("destroy called on its own confined module thread");
        }
        {
            let mut g = match self.state.queue.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            g.closed = true;
            g.msgs.push_back(ExecMsg::Shutdown(on_final));
            self.state.cv.notify_all();
        }
        let handle = {
            let mut hg = match self.handle.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            hg.take()
        };
        if let Some(h) = handle {
            let _ = h.join();
        }
    }
}

fn lock_queue(state: &ExecutorState) -> std::sync::MutexGuard<'_, ExecQueue> {
    state.queue.lock().unwrap_or_else(|p| p.into_inner())
}

/// Waits for the module thread's next message and runs it. `Err` at the shutdown.
fn run_next(state: &ExecutorState) -> Result<(), FinalDrop> {
    let msg = {
        let mut g = lock_queue(state);
        while g.msgs.is_empty() && !g.closed {
            g = match state.cv.wait(g) {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
        }
        match g.msgs.pop_front() {
            Some(m) => m,
            None => ExecMsg::Shutdown(None),
        }
    };
    match msg {
        ExecMsg::Author(f) => {
            // Fable P12: a failed instance does not run author posted closures.
            if state.fail_state.is_failed() {
                panic::drop_quietly(f);
            } else {
                state.fail_state.guard_callback("posted closure", f);
            }
        }
        ExecMsg::Internal(f) => {
            let _ = panic::catch(f);
        }
        ExecMsg::WakeTask(id) => {
            if state.fail_state.is_failed() {
                drop_all_local_tasks();
            } else {
                poll_local_task(id);
            }
        }
        ExecMsg::Failed => drop_all_local_tasks(),
        ExecMsg::Shutdown(on_final) => return Err(on_final),
    }
    Ok(())
}

fn executor_thread(state: Arc<ExecutorState>) {
    panic::guard_thread();
    CURRENT_EXECUTOR_ID.with(|c| c.set(state.id));
    LOCAL_TASKS.with(|cell| {
        *cell.borrow_mut() = Some(LocalTaskTable {
            next_task_id: 1,
            tasks: HashMap::new(),
            polled: HashMap::new(),
            live_tasks: Arc::clone(&state.live_tasks),
            state: Arc::clone(&state),
        });
    });

    let mut final_drop = loop {
        if let Err(on_final) = run_next(&state) {
            break on_final;
        }
    };
    let leftover: Vec<ExecMsg> = lock_queue(&state).msgs.drain(..).collect();
    for m in leftover {
        match m {
            ExecMsg::Internal(f) => {
                let _ = panic::catch(f);
            }
            ExecMsg::Author(f) => {
                panic::drop_quietly(f);
            }
            ExecMsg::Shutdown(Some(f)) if final_drop.is_none() => {
                final_drop = Some(f);
            }
            ExecMsg::WakeTask(_) | ExecMsg::Failed | ExecMsg::Shutdown(_) => {}
        }
    }

    // Step 4: drop every suspended `!Send` future on the module thread so its `Drop` runs (G437/G438).
    drop_all_local_tasks();
    LOCAL_TASKS.with(|cell| {
        let _ = cell.borrow_mut().take();
    });
    // Step 5: drop the `!Send` module value last, after all tasks and SDK threads are done.
    if let Some(f) = final_drop {
        let _ = panic::catch(f);
    }
    CURRENT_EXECUTOR_ID.with(|c| c.set(0));
}

// Confined Publisher Thread (G337) -------------------------------------------------------------

struct PublishWaiterState {
    result: Option<Result<(), Failure>>,
    waker: Option<Waker>,
}

struct PublishWaiter {
    state: Mutex<PublishWaiterState>,
}

impl PublishWaiter {
    fn new() -> Arc<Self> {
        Arc::new(PublishWaiter {
            state: Mutex::new(PublishWaiterState { result: None, waker: None }),
        })
    }

    fn complete(&self, res: Result<(), Failure>, fail: &FailState) {
        let waker = {
            let mut g = match self.state.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            g.result = Some(res);
            g.waker.take()
        };
        if let Some(w) = waker {
            fail.wake(w);
        }
    }
}

/// Future returned by confined `publish_async`: resolves with the Runtime callback's answer.
pub struct PublishFuture {
    immediate: Option<Result<(), Failure>>,
    waiter: Option<Arc<PublishWaiter>>,
}

impl PublishFuture {
    /// Returns a future that resolves immediately with `Err(f)`.
    pub fn immediate_err(f: Failure) -> Self {
        PublishFuture { immediate: Some(Err(f)), waiter: None }
    }
}

impl std::fmt::Debug for PublishFuture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PublishFuture").finish()
    }
}

impl Future for PublishFuture {
    type Output = Result<(), Failure>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if let Some(res) = self.immediate.take() {
            return Poll::Ready(res);
        }
        let Some(waiter) = &self.waiter else {
            return Poll::Ready(Err(Failure::module("PublishFuture polled after completion")));
        };
        let mut g = match waiter.state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if let Some(res) = g.result.take() {
            return Poll::Ready(res);
        }
        g.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

struct QueuedEvent {
    event_id: CString,
    data: Vec<u8>,
    waiter: Option<Arc<PublishWaiter>>,
}

struct PubQueue {
    events: VecDeque<QueuedEvent>,
    queued_bytes: usize,
    closed: bool,
}

struct PubShared {
    /// The instance's: a panic in the waker of a publication's future fails it.
    fail: Arc<FailState>,
    publish_fn: Option<LogosPublishFn>,
    publish_user_data: usize,
    refusals: AtomicU64,
    last_refusal_code: AtomicU32,
    closed_flag: AtomicBool,
    queue: Mutex<PubQueue>,
    cv: Condvar,
}

/// Dedicated publisher thread enforcing G337's 64-event and 1 MiB queue bounds.
pub struct ConfinedPublisher {
    shared: Arc<PubShared>,
    handle: Mutex<Option<JoinHandle<()>>>,
}

impl std::fmt::Debug for ConfinedPublisher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfinedPublisher").finish()
    }
}

impl ConfinedPublisher {
    /// Starts the confined publisher thread for an instance.
    pub fn start(
        module_name: &str,
        fail: Arc<FailState>,
        publish_fn: Option<LogosPublishFn>,
        publish_user_data: *mut c_void,
    ) -> Result<Self, Failure> {
        let shared = Arc::new(PubShared {
            fail,
            publish_fn,
            publish_user_data: publish_user_data as usize,
            refusals: AtomicU64::new(0),
            last_refusal_code: AtomicU32::new(0),
            closed_flag: AtomicBool::new(false),
            queue: Mutex::new(PubQueue { events: VecDeque::new(), queued_bytes: 0, closed: false }),
            cv: Condvar::new(),
        });
        let handle = if publish_fn.is_some() {
            let s = Arc::clone(&shared);
            let h = std::thread::Builder::new()
                .name(format!("lcn-pub-{module_name}"))
                .spawn(move || publisher_loop(s))
                .map_err(|e| Failure::module(format!("failed to start publisher thread: {e}")))?;
            Some(h)
        } else {
            None
        };
        Ok(ConfinedPublisher { shared, handle: Mutex::new(handle) })
    }

    /// Whether the instance has a publish callback.
    pub fn has_publish(&self) -> bool {
        self.shared.publish_fn.is_some()
    }

    /// Number of events refused by the Runtime's publish callback.
    pub fn publish_refusals(&self) -> u64 {
        self.shared.refusals.load(Ordering::SeqCst)
    }

    /// Last non-OK error code returned by the Runtime's publish callback (0 if none).
    pub fn last_publish_refusal_code(&self) -> u32 {
        self.shared.last_refusal_code.load(Ordering::SeqCst)
    }

    /// Enqueues an encoded event into the G337-bounded queue.
    ///
    /// Returns `Ok(())` immediately on enqueue (G337's Appendix A.4 departure), or
    /// `Err(NOT_READY)` if the queue holds 64 events, would exceed 1 MiB, or is closed.
    pub fn enqueue(&self, event_id: CString, data: Vec<u8>) -> Result<(), Failure> {
        self.enqueue_inner(event_id, data, None)
    }

    /// Enqueues an encoded event and returns a future resolving to the Runtime callback's answer.
    pub fn publish_async(&self, event_id: CString, data: Vec<u8>) -> PublishFuture {
        let waiter = PublishWaiter::new();
        match self.enqueue_inner(event_id, data, Some(Arc::clone(&waiter))) {
            Ok(()) => PublishFuture { immediate: None, waiter: Some(waiter) },
            Err(f) => PublishFuture { immediate: Some(Err(f)), waiter: None },
        }
    }

    fn enqueue_inner(
        &self,
        event_id: CString,
        data: Vec<u8>,
        waiter: Option<Arc<PublishWaiter>>,
    ) -> Result<(), Failure> {
        if self.shared.publish_fn.is_none() {
            return Err(Failure::new(ErrorCode::NotReady, "this instance has no publish callback"));
        }
        if data.is_empty() {
            return Err(Failure::module("an event payload is one CBOR map"));
        }
        let mut g = match self.shared.queue.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if g.closed {
            return Err(Failure::new(ErrorCode::NotReady, "module instance is being destroyed"));
        }
        if g.events.len() >= MAX_PUBLISH_EVENTS
            || g.queued_bytes.saturating_add(data.len()) > MAX_PUBLISH_BYTES
        {
            return Err(Failure::new(ErrorCode::NotReady, "confined publish queue is full"));
        }
        g.queued_bytes += data.len();
        g.events.push_back(QueuedEvent { event_id, data, waiter });
        self.shared.cv.notify_one();
        Ok(())
    }

    /// Marks the queue closed, drains every already-queued event to the Runtime publish callback,
    /// and joins the publisher thread before returning (G437/G438).
    pub fn drain_and_join(&self) {
        self.shared.closed_flag.store(true, Ordering::SeqCst);
        {
            let mut g = match self.shared.queue.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            g.closed = true;
            self.shared.cv.notify_all();
        }
        let handle = {
            let mut hg = match self.handle.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            hg.take()
        };
        if let Some(h) = handle {
            let _ = h.join();
        }
    }
}

fn publisher_loop(shared: Arc<PubShared>) {
    panic::guard_thread();
    let Some(publish_fn) = shared.publish_fn else {
        return;
    };
    let user_data = shared.publish_user_data as *mut c_void;
    loop {
        let next = {
            let mut g = match shared.queue.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            while g.events.is_empty() && !g.closed {
                g = match shared.cv.wait(g) {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
            }
            if let Some(ev) = g.events.pop_front() {
                g.queued_bytes = g.queued_bytes.saturating_sub(ev.data.len());
                Some(ev)
            } else {
                None
            }
        };
        let Some(ev) = next else {
            break;
        };
        let outcome = panic::catch(|| {
            // SAFETY: `publish_fn` and `user_data` stay valid until `_MODULE_destroy` joins this
            // publisher thread; `ev.event_id` is NUL-terminated and `ev.data` has `ev.data.len()` bytes.
            unsafe { publish_fn(user_data, ev.event_id.as_ptr(), ev.data.as_ptr(), ev.data.len()) }
        });
        let res = match outcome {
            Ok(rc) => match ErrorCode::from_raw(rc) {
                Some(ErrorCode::Ok) => Ok(()),
                Some(code) => {
                    shared.refusals.fetch_add(1, Ordering::SeqCst);
                    shared.last_refusal_code.store(code.raw().0 as u32, Ordering::SeqCst);
                    Err(Failure::new(
                        code,
                        format!("the publish callback refused {}", ev.event_id.to_string_lossy()),
                    ))
                }
                None => {
                    shared.refusals.fetch_add(1, Ordering::SeqCst);
                    shared.last_refusal_code.store(rc.0 as u32, Ordering::SeqCst);
                    Err(Failure::module(format!("the publish callback returned code {}", rc.0)))
                }
            },
            Err(panic::Panicked) => {
                shared.refusals.fetch_add(1, Ordering::SeqCst);
                shared.last_refusal_code.store(ErrorCode::Module.raw().0 as u32, Ordering::SeqCst);
                Err(Failure::module("panic in publish callback"))
            }
        };
        if let Some(waiter) = ev.waiter {
            waiter.complete(res, &shared.fail);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn confined_executor_runs_not_send_future_and_gates_posts() {
        let fs = Arc::new(FailState::new());
        let exec = ConfinedExecutor::start("unit", fs).unwrap();
        let poster = exec.poster();
        let done = Arc::new((Mutex::new(false), Condvar::new()));
        let done2 = Arc::clone(&done);
        exec.run_sync(move || {
            let local = Rc::new(Cell::new(7usize));
            spawn_local(async move {
                local.set(local.get() + 35);
                assert_eq!(local.get(), 42);
                let (l, cv) = &*done2;
                *l.lock().unwrap() = true;
                cv.notify_one();
            });
        });
        let (l, cv) = &*done;
        let mut g = l.lock().unwrap();
        while !*g {
            g = cv.wait(g).unwrap();
        }
        exec.shutdown_and_join();
        assert!(!poster.post(|| {}));
        assert_eq!(poster.posts_refused(), 1);
    }

    /// A waiter of a closure that panics is answered, on the module thread and off it.
    #[test]
    fn run_sync_survives_a_panic() {
        let exec = Arc::new(ConfinedExecutor::start("sync", Arc::new(FailState::new())).unwrap());
        let (tx, rx) = std::sync::mpsc::channel();
        let e = Arc::clone(&exec);
        std::thread::spawn(move || {
            let inner = Arc::clone(&e);
            let outside = e.run_sync(|| -> u8 { panic!("a probe's panic") });
            let inside = e.run_sync(move || inner.run_sync(|| -> u8 { panic!("a probe's panic") }));
            tx.send((outside, inside)).unwrap();
        });
        let got = rx.recv_timeout(std::time::Duration::from_secs(10));
        assert_eq!(got, Ok((None, Some(None))), "a run_sync hung");
        exec.shutdown_and_join();
    }

    /// [G437, G438, G611] The waker of a publication's future is the author's. A panic in it fails the
    /// instance, and the publisher goes on with the events behind.
    #[test]
    fn a_waker_panic_does_not_end_the_publisher() {
        use crate::abi::{LOGOS_OK, LogosErrorCode};
        use std::ffi::c_char;

        struct Panics;
        impl std::task::Wake for Panics {
            fn wake(self: Arc<Self>) {
                panic!("a probe's panic");
            }
        }
        /// The publish callback waits while the future has no waker.
        static GATE: Mutex<()> = Mutex::new(());
        static PUBLISHED: AtomicU32 = AtomicU32::new(0);
        unsafe extern "C" fn publish(
            _: *mut c_void,
            _: *const c_char,
            _: *const u8,
            _: usize,
        ) -> LogosErrorCode {
            let _open = GATE.lock().unwrap();
            PUBLISHED.fetch_add(1, Ordering::SeqCst);
            LOGOS_OK
        }

        let fail = Arc::new(FailState::new());
        let publisher = ConfinedPublisher::start(
            "wake",
            Arc::clone(&fail),
            Some(publish),
            std::ptr::null_mut(),
        );
        let publisher = publisher.unwrap();
        let closed = GATE.lock().unwrap();
        let mut published = publisher.publish_async(c"a.b_event".into(), vec![0xA0]);
        let waker = Waker::from(Arc::new(Panics));
        let polled = Pin::new(&mut published).poll(&mut Context::from_waker(&waker));
        assert!(polled.is_pending());
        publisher.enqueue(c"a.b_event".into(), vec![0xA0]).unwrap();
        drop(closed);
        publisher.drain_and_join();
        assert_eq!(PUBLISHED.load(Ordering::SeqCst), 2, "the event behind was lost");
        assert_eq!(fail.reason(), Some("panic in `waker`"));
    }

    #[test]
    fn failed_instance_skips_author_posts_and_publish_async_reports_callback_code() {
        use crate::abi::{LOGOS_OK, LogosErrorCode};
        use std::ffi::c_char;

        static PUB_CODE: AtomicU32 = AtomicU32::new(0);
        unsafe extern "C" fn test_pub(
            _: *mut c_void,
            _: *const c_char,
            _: *const u8,
            _: usize,
        ) -> LogosErrorCode {
            LogosErrorCode(PUB_CODE.load(Ordering::SeqCst) as i32)
        }

        let fs = Arc::new(FailState::new());
        let exec = ConfinedExecutor::start("p12", Arc::clone(&fs)).unwrap();
        let poster = exec.poster();
        let ran = Arc::new(AtomicBool::new(false));
        let ran2 = Arc::clone(&ran);
        let _ = fs.fail("panic in `x`".into());
        assert!(poster.post(move || {
            ran2.store(true, Ordering::SeqCst);
        }));
        exec.run_sync(|| {});
        assert!(!ran.load(Ordering::SeqCst), "failed instance must not run author posts");
        exec.shutdown_and_join();

        PUB_CODE.store(LOGOS_OK.0 as u32, Ordering::SeqCst);
        let publisher = ConfinedPublisher::start(
            "pubtest",
            Arc::default(),
            Some(test_pub),
            std::ptr::null_mut(),
        )
        .unwrap();
        let f_ok = publisher.publish_async(CString::new("ev.ok").unwrap(), vec![0xA0]);
        let w = Waker::noop();
        let mut cx = Context::from_waker(w);
        let mut f_ok = Box::pin(f_ok);
        let ok_res = loop {
            match f_ok.as_mut().poll(&mut cx) {
                Poll::Ready(r) => break r,
                Poll::Pending => std::thread::sleep(std::time::Duration::from_millis(1)),
            }
        };
        assert!(ok_res.is_ok());

        PUB_CODE.store(ErrorCode::NotAuthorised.raw().0 as u32, Ordering::SeqCst);
        let mut f_ref =
            Box::pin(publisher.publish_async(CString::new("ev.ref").unwrap(), vec![0xA0]));
        let ref_res = loop {
            match f_ref.as_mut().poll(&mut cx) {
                Poll::Ready(r) => break r,
                Poll::Pending => std::thread::sleep(std::time::Duration::from_millis(1)),
            }
        };
        assert_eq!(ref_res.unwrap_err().code(), ErrorCode::NotAuthorised);
        assert_eq!(publisher.publish_refusals(), 1);
        assert_eq!(publisher.last_publish_refusal_code(), ErrorCode::NotAuthorised.raw().0 as u32);
        publisher.drain_and_join();
    }
}
