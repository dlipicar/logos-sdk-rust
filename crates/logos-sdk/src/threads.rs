//! The start of the SDK's threads that an author asks for: a lane's workers, a subscription's, and the one
//! that closes a route set whose last reference was dropped inside a completion handler.

use crate::failure::Failure;
use std::sync::{Mutex, OnceLock};
use std::thread::{JoinHandle, ThreadId};

#[cfg(test)]
thread_local! {
    static FAIL_COUNTDOWN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Test hook: the `n`th start from now on this thread fails; 0 disables it.
#[cfg(test)]
pub(crate) fn fail_start(n: usize) {
    FAIL_COUNTDOWN.with(|c| c.set(n));
}

/// A subscription's worker thread, for those who wait for its end.
#[derive(Default)]
pub(crate) struct Worker {
    thread: OnceLock<ThreadId>,
    handle: Mutex<Option<JoinHandle<()>>>,
}

impl Worker {
    /// Once, before the thread runs any of the author's code.
    pub(crate) fn set(&self, handle: JoinHandle<()>) {
        let _ = self.thread.set(handle.thread().id());
        *self.handle.lock().unwrap_or_else(|p| p.into_inner()) = Some(handle);
    }

    /// Whether this is the worker thread.
    pub(crate) fn is_current(&self) -> bool {
        self.thread.get() == Some(&std::thread::current().id())
    }

    /// Waits for the thread's end. On the thread itself it returns at once.
    pub(crate) fn join(&self) {
        if self.is_current() {
            return;
        }
        // Held while it waits, so that whoever comes second waits too.
        let mut handle = self.handle.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(h) = handle.take() {
            let _ = h.join();
        }
    }

    #[cfg(test)]
    pub(crate) fn is_being_joined(&self) -> bool {
        self.handle.try_lock().is_err()
    }
}

/// Starts the thread `name`.
pub(crate) fn start(
    name: String,
    body: impl FnOnce() + Send + 'static,
) -> Result<JoinHandle<()>, Failure> {
    #[cfg(test)]
    if FAIL_COUNTDOWN.with(|c| c.replace(c.get().saturating_sub(1))) == 1 {
        return Err(Failure::module(format!("the thread {name} did not start (test hook)")));
    }
    std::thread::Builder::new()
        .name(name.clone())
        .spawn(body)
        .map_err(|e| Failure::module(format!("the thread {name} did not start: {e}")))
}
