//! Blocking handler lanes (stepSDK-plan §3.3, Fable R4/R5/P9/P12).
//!
//! A blocking handler runs on a named worker pool with a fixed worker count, a queue bound, a
//! full-queue policy (`Wait` vs `Refuse`), and a destroy policy (`Join` by default; `Detach` as a
//! declared exception for libraries that cannot stop, e.g. RLN).
//!
//! - When a queued job is cancelled before a worker picks it up, it is removed from the queue and
//!   answered `CANCELLED` without running.
//! - On instance failure (first caught panic), queued jobs are drained and answered `MODULE_ERROR`,
//!   and any already-running job has its result replaced by `MODULE_ERROR` (Fable P12).
//! - A job that panics is answered through its `abort_with`, with `MODULE_ERROR` (G611).
//! - At destroy step 3 (after the author's `destroy`), lanes close: queued jobs are answered
//!   `NOT_READY` (G338) and running jobs are joined (or detached if declared).

use crate::failure::{ErrorCode, Failure};
use crate::panic::{self, FailState};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// What a lane does when its queue reaches `queue_bound` (Fable R5, P9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FullQueuePolicy {
    /// Wait on the submitting thread until room opens, cancellation arrives, the lane closes, the
    /// instance fails, or the optional deadline expires.
    Wait,
    /// Refuse immediately with `ErrorCode::NotReady`.
    Refuse,
}

/// What a lane does with still-running jobs during destroy step 3 (Fable R4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DestroyPolicy {
    /// Default: join every worker thread before `_MODULE_destroy` returns (IF l.1956-1958).
    Join,
    /// Declared exception (e.g. RLN): detach workers and cut them off from context/binding/publish.
    Detach,
}

/// Configuration of one named blocking lane.
#[derive(Clone, Debug)]
pub struct LaneConfig {
    /// Human-readable lane name (also used in OS thread names).
    pub name: String,
    /// Number of worker threads (`>= 1`).
    pub workers: usize,
    /// Maximum number of queued (waiting) jobs (`>= 1`).
    pub queue_bound: usize,
    /// Behaviour when `queue.len() >= queue_bound`.
    pub on_full: FullQueuePolicy,
    /// Behaviour for running jobs during destroy step 3.
    pub on_destroy: DestroyPolicy,
}

impl Default for LaneConfig {
    fn default() -> Self {
        LaneConfig {
            name: "general".into(),
            workers: 2,
            queue_bound: 64,
            on_full: FullQueuePolicy::Wait,
            on_destroy: DestroyPolicy::Join,
        }
    }
}

/// Reason a lane refused to accept a job at submission time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneSubmitError {
    /// Queue was full and `on_full == FullQueuePolicy::Refuse`.
    QueueFull,
    /// The lane is closed for module teardown.
    Closed,
    /// The invocation was cancelled while waiting for room.
    Cancelled,
    /// The module instance has already failed.
    Failed,
    /// The submission deadline passed while waiting for queue room.
    DeadlineExceeded,
}

impl LaneSubmitError {
    /// Converts a submission error to its ABI [`Failure`].
    pub fn into_failure(self) -> Failure {
        match self {
            LaneSubmitError::QueueFull => Failure::new(ErrorCode::NotReady, "lane queue is full"),
            LaneSubmitError::Closed => {
                Failure::new(ErrorCode::NotReady, "module instance is being destroyed")
            }
            LaneSubmitError::Cancelled => {
                Failure::new(ErrorCode::Cancelled, "invocation cancelled")
            }
            LaneSubmitError::Failed => Failure::module(panic::FAILED_MESSAGE),
            LaneSubmitError::DeadlineExceeded => {
                Failure::new(ErrorCode::Timeout, "lane wait deadline exceeded")
            }
        }
    }
}

/// Callback invoked when a lane worker catches the instance's first panic.
pub type FirstPanicHook = Arc<dyn Fn(&str) + Send + Sync>;

struct QueuedJob {
    id: u64,
    method: String,
    run: Box<dyn FnOnce() + Send + 'static>,
    abort_with: Box<dyn FnOnce(Failure) + Send + 'static>,
}

struct PoolInner {
    queue: VecDeque<QueuedJob>,
    closed: bool,
    started_workers: usize,
    handles: Vec<JoinHandle<()>>,
}

/// One named worker pool for blocking handlers.
pub struct LanePool {
    config: LaneConfig,
    fail_state: Arc<FailState>,
    on_first_panic: Option<FirstPanicHook>,
    next_id: AtomicU64,
    running: AtomicU64,
    inner: Arc<(Mutex<PoolInner>, Condvar)>,
}

impl std::fmt::Debug for LanePool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LanePool")
            .field("name", &self.config.name)
            .field("workers", &self.config.workers)
            .field("queue_bound", &self.config.queue_bound)
            .finish()
    }
}

impl LanePool {
    /// Creates a new lane pool. Worker threads are spawned lazily on first submission.
    pub fn new(
        mut config: LaneConfig,
        fail_state: Arc<FailState>,
        on_first_panic: Option<FirstPanicHook>,
    ) -> Arc<Self> {
        if config.workers == 0 {
            config.workers = 1;
        }
        if config.queue_bound == 0 {
            config.queue_bound = 1;
        }
        Arc::new(LanePool {
            config,
            fail_state,
            on_first_panic,
            next_id: AtomicU64::new(1),
            running: AtomicU64::new(0),
            inner: Arc::new((
                Mutex::new(PoolInner {
                    queue: VecDeque::new(),
                    closed: false,
                    started_workers: 0,
                    handles: Vec::new(),
                }),
                Condvar::new(),
            )),
        })
    }

    /// Lane name.
    pub fn name(&self) -> &str {
        &self.config.name
    }

    /// Number of jobs currently executing on worker threads.
    pub fn running_jobs(&self) -> u64 {
        self.running.load(Ordering::SeqCst)
    }

    /// Allocates a unique job identifier before submission (so cancellation hooks can bind it).
    pub fn alloc_job_id(&self) -> u64 {
        self.next_id.fetch_add(1, Ordering::Relaxed)
    }

    fn ensure_workers(self: &Arc<Self>, guard: &mut PoolInner) {
        while guard.started_workers < self.config.workers {
            let idx = guard.started_workers;
            let pool = Arc::clone(self);
            let tname = format!("lcn-lane-{}-{idx}", self.config.name);
            match std::thread::Builder::new().name(tname).spawn(move || pool.worker_loop()) {
                Ok(h) => {
                    guard.handles.push(h);
                    guard.started_workers += 1;
                }
                Err(e) => {
                    panic::log_line(&format!(
                        "lane {}: failed to spawn worker {idx}: {e}",
                        self.config.name
                    ));
                    break;
                }
            }
        }
    }

    /// Submits a job to this lane with pre-allocated `job_id`.
    ///
    /// On `FullQueuePolicy::Wait`, blocks the calling thread until queue room is available,
    /// `is_cancelled()` becomes true, `deadline` passes, the lane closes, or the instance fails.
    pub fn submit(
        self: &Arc<Self>,
        job_id: u64,
        method: impl Into<String>,
        is_cancelled: &(dyn Fn() -> bool + Sync),
        deadline: Option<Instant>,
        run: Box<dyn FnOnce() + Send + 'static>,
        abort_with: Box<dyn FnOnce(Failure) + Send + 'static>,
    ) -> Result<(), LaneSubmitError> {
        let method = method.into();
        let (lock, cv) = &*self.inner;
        let mut guard = match lock.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        loop {
            if guard.closed {
                return Err(LaneSubmitError::Closed);
            }
            if self.fail_state.is_failed() {
                return Err(LaneSubmitError::Failed);
            }
            if is_cancelled() {
                return Err(LaneSubmitError::Cancelled);
            }
            if guard.queue.len() < self.config.queue_bound {
                self.ensure_workers(&mut guard);
                guard.queue.push_back(QueuedJob { id: job_id, method, run, abort_with });
                cv.notify_one();
                return Ok(());
            }
            if self.config.on_full == FullQueuePolicy::Refuse {
                return Err(LaneSubmitError::QueueFull);
            }
            let wait_for = match deadline {
                Some(dl) => {
                    let now = Instant::now();
                    if now >= dl {
                        return Err(LaneSubmitError::DeadlineExceeded);
                    }
                    dl.saturating_duration_since(now).min(Duration::from_millis(5))
                }
                None => Duration::from_millis(5),
            };
            guard = match cv.wait_timeout(guard, wait_for) {
                Ok((g, _)) => g,
                Err(p) => p.into_inner().0,
            };
        }
    }

    /// If job `job_id` is still waiting in the queue, removes it without running it and invokes
    /// its `abort_with` callback with `ErrorCode::Cancelled` (stepSDK-plan §3.3).
    pub fn cancel_queued(&self, job_id: u64) -> bool {
        let removed = {
            let (lock, cv) = &*self.inner;
            let mut guard = match lock.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            let pos = guard.queue.iter().position(|j| j.id == job_id);
            let item = pos.and_then(|idx| guard.queue.remove(idx));
            if item.is_some() {
                cv.notify_all();
            }
            item
        };
        if let Some(job) = removed {
            let _ = panic::catch(|| {
                (job.abort_with)(Failure::new(ErrorCode::Cancelled, "invocation cancelled"));
            });
            return true;
        }
        false
    }

    /// Drains all queued jobs and completes them `MODULE_ERROR` when the instance fails (Fable P12).
    pub fn drain_on_failure(&self) {
        let drained: Vec<QueuedJob> = {
            let (lock, cv) = &*self.inner;
            let mut guard = match lock.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            cv.notify_all();
            guard.queue.drain(..).collect()
        };
        for job in drained {
            let _ = panic::catch(|| {
                (job.abort_with)(Failure::module(panic::FAILED_MESSAGE));
            });
        }
    }

    /// Closes the lane, completes all queued jobs with `NOT_READY`, and joins (or detaches) worker
    /// threads per `config.on_destroy` (destroy step 3, Fable R4/S6).
    pub fn close_and_join(&self) {
        let (drained, handles): (Vec<QueuedJob>, Vec<JoinHandle<()>>) = {
            let (lock, cv) = &*self.inner;
            let mut guard = match lock.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            guard.closed = true;
            cv.notify_all();
            let jobs = guard.queue.drain(..).collect();
            let hs = std::mem::take(&mut guard.handles);
            (jobs, hs)
        };
        for job in drained {
            let _ = panic::catch(|| {
                (job.abort_with)(Failure::new(
                    ErrorCode::NotReady,
                    "module instance is being destroyed",
                ));
            });
        }
        if self.config.on_destroy == DestroyPolicy::Join {
            let me = std::thread::current().id();
            for h in handles {
                if h.thread().id() != me {
                    let _ = h.join();
                }
            }
        }
    }

    fn worker_loop(self: Arc<Self>) {
        panic::guard_thread();
        let (lock, cv) = &*self.inner;
        loop {
            let next = {
                let mut guard = match lock.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                while guard.queue.is_empty() && !guard.closed {
                    guard = match cv.wait(guard) {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                }
                let item = guard.queue.pop_front();
                if item.is_some() {
                    cv.notify_all();
                }
                item
            };
            let Some(job) = next else {
                break;
            };
            if self.fail_state.is_failed() {
                let _ = panic::catch(|| {
                    (job.abort_with)(Failure::module(panic::FAILED_MESSAGE));
                });
                continue;
            }
            self.running.fetch_add(1, Ordering::SeqCst);
            let QueuedJob { method, run, abort_with, .. } = job;
            let res = panic::catch(run);
            self.running.fetch_sub(1, Ordering::SeqCst);
            if res.is_err() {
                let reason = panic::panic_message(&method);
                let first = self.fail_state.fail(reason.clone());
                self.drain_on_failure();
                if first {
                    if let Some(hook) = &self.on_first_panic {
                        let _ = panic::catch(|| hook(&reason));
                    }
                }
                // The job's own call waits for an answer the job did not give [G611].
                let _ = panic::catch(|| abort_with(Failure::module(reason)));
            } else {
                panic::drop_quietly(abort_with);
            }
        }
    }
}

/// Collection of named lanes owned by one module instance.
pub struct LaneRegistry {
    fail_state: Arc<FailState>,
    on_first_panic: Option<FirstPanicHook>,
    lanes: Mutex<Vec<Arc<LanePool>>>,
}

impl std::fmt::Debug for LaneRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LaneRegistry").finish()
    }
}

impl LaneRegistry {
    /// Creates an empty lane registry bound to `fail_state`.
    pub fn new(fail_state: Arc<FailState>, on_first_panic: Option<FirstPanicHook>) -> Self {
        LaneRegistry { fail_state, on_first_panic, lanes: Mutex::new(Vec::new()) }
    }

    /// Registers a new named lane and returns its pool handle.
    pub fn add_lane(&self, config: LaneConfig) -> Arc<LanePool> {
        let pool = LanePool::new(config, Arc::clone(&self.fail_state), self.on_first_panic.clone());
        let mut g = match self.lanes.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.push(Arc::clone(&pool));
        pool
    }

    /// Total running lane jobs across all registered lanes.
    pub fn running_jobs(&self) -> u64 {
        let g = match self.lanes.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.iter().map(|l| l.running_jobs()).sum()
    }

    /// Drains all queued jobs across all lanes as `MODULE_ERROR` (Fable P12).
    pub fn drain_all_on_failure(&self) {
        let snapshot: Vec<Arc<LanePool>> = {
            let g = match self.lanes.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            g.clone()
        };
        for lane in snapshot {
            lane.drain_on_failure();
        }
    }

    /// Closes and joins (or detaches) all lanes (destroy step 3).
    pub fn close_and_join_all(&self) {
        let snapshot: Vec<Arc<LanePool>> = {
            let g = match self.lanes.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            g.clone()
        };
        for lane in snapshot {
            lane.close_and_join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;

    #[test]
    fn refuse_lane_rejects_when_full_and_cancels_queued() {
        let fs = Arc::new(FailState::new());
        let pool = LanePool::new(
            LaneConfig {
                name: "ref".into(),
                workers: 1,
                queue_bound: 1,
                on_full: FullQueuePolicy::Refuse,
                on_destroy: DestroyPolicy::Join,
            },
            fs,
            None,
        );
        let entered = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let e1 = Arc::clone(&entered);
        let r1 = Arc::clone(&release);
        let id1 = pool.alloc_job_id();
        pool.submit(
            id1,
            "m",
            &|| false,
            None,
            Box::new(move || {
                e1.wait();
                r1.wait();
            }),
            Box::new(|_| {}),
        )
        .unwrap();
        entered.wait();

        // Queue slot 1 of 1:
        let cancelled = Arc::new(Mutex::new(None::<ErrorCode>));
        let c2 = Arc::clone(&cancelled);
        let id2 = pool.alloc_job_id();
        pool.submit(
            id2,
            "m",
            &|| false,
            None,
            Box::new(|| panic!("should never run")),
            Box::new(move |f| {
                *c2.lock().unwrap() = Some(f.code());
            }),
        )
        .unwrap();

        // Queue full -> Refuse!
        let id3 = pool.alloc_job_id();
        let err =
            pool.submit(id3, "m", &|| false, None, Box::new(|| {}), Box::new(|_| {})).unwrap_err();
        assert_eq!(err, LaneSubmitError::QueueFull);

        // Cancel queued job #2 -> removed without running and answered CANCELLED.
        assert!(pool.cancel_queued(id2));
        assert_eq!(*cancelled.lock().unwrap(), Some(ErrorCode::Cancelled));

        release.wait();
        pool.close_and_join();
    }

    /// [G611] A job that panics never answers, so its `abort_with` does.
    #[test]
    fn panicking_job_is_answered() {
        let fs = Arc::new(FailState::new());
        let pool = LanePool::new(LaneConfig::default(), Arc::clone(&fs), None);
        let (tx, rx) = std::sync::mpsc::channel();
        let id = pool.alloc_job_id();
        pool.submit(
            id,
            "seal",
            &|| false,
            None,
            Box::new(|| panic!("a probe's panic")),
            Box::new(move |f| tx.send((f.code(), f.message().map(str::to_owned))).unwrap()),
        )
        .unwrap();
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(10)),
            Ok((ErrorCode::Module, Some("panic in `seal`".into())))
        );
        assert!(fs.is_failed());
        pool.close_and_join();
    }

    #[test]
    fn wait_lane_blocks_until_room_and_drains_on_failure() {
        let fs = Arc::new(FailState::new());
        let pool = LanePool::new(
            LaneConfig {
                name: "wait-p9".into(),
                workers: 1,
                queue_bound: 1,
                on_full: FullQueuePolicy::Wait,
                on_destroy: DestroyPolicy::Join,
            },
            Arc::clone(&fs),
            None,
        );
        let entered = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let e1 = Arc::clone(&entered);
        let r1 = Arc::clone(&release);
        let id1 = pool.alloc_job_id();
        pool.submit(
            id1,
            "m",
            &|| false,
            None,
            Box::new(move || {
                e1.wait();
                r1.wait();
            }),
            Box::new(|_| {}),
        )
        .unwrap();
        entered.wait();

        // Fill queue bound (1 of 1).
        let drained_code = Arc::new(Mutex::new(None::<ErrorCode>));
        let dc = Arc::clone(&drained_code);
        let id2 = pool.alloc_job_id();
        pool.submit(
            id2,
            "m",
            &|| false,
            None,
            Box::new(|| panic!("must be drained on failure")),
            Box::new(move |f| {
                *dc.lock().unwrap() = Some(f.code());
            }),
        )
        .unwrap();

        // A waiting submitter cancels cleanly when its cancellation flag flips (Fable P9).
        let cancel_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cf2 = Arc::clone(&cancel_flag);
        let pool2 = Arc::clone(&pool);
        let waiter = std::thread::spawn(move || {
            let id3 = pool2.alloc_job_id();
            pool2.submit(
                id3,
                "m",
                &move || cf2.load(Ordering::SeqCst),
                None,
                Box::new(|| {}),
                Box::new(|_| {}),
            )
        });
        std::thread::sleep(Duration::from_millis(20));
        cancel_flag.store(true, Ordering::SeqCst);
        assert_eq!(waiter.join().unwrap(), Err(LaneSubmitError::Cancelled));

        // Instance failure drains queued job #2 as MODULE_ERROR (Fable P12).
        assert!(fs.fail("panic in `probe`".into()));
        pool.drain_on_failure();
        assert_eq!(*drained_code.lock().unwrap(), Some(ErrorCode::Module));

        release.wait();
        pool.close_and_join();
    }
}
