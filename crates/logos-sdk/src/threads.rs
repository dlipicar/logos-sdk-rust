//! The start of the SDK's threads that an author asks for: a lane's workers, a subscription's.

use crate::failure::Failure;
use std::thread::JoinHandle;

#[cfg(test)]
thread_local! {
    static FAIL_COUNTDOWN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Test hook: the `n`th start from now on this thread fails; 0 disables it.
#[cfg(test)]
pub(crate) fn fail_start(n: usize) {
    FAIL_COUNTDOWN.with(|c| c.set(n));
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
