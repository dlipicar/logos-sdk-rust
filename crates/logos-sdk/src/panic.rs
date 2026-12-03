//! Panics across the ABI: the catch, and the failed state it keeps [G611] (stepSDK-plan §3.4,
//! the owner's Q4 (a)).
//!
//! Since Rust 1.81 a panic that unwinds out of an `extern "C"` function aborts the process. The
//! SDK does not rely on that: every exported entry, trampoline and SDK thread runs its body under
//! [`catch`]. A caught panic:
//!
//! - answers the call MODULE_ERROR, with the fixed message "panic in `<method>`";
//! - marks the instance failed ([`FailState`]), so every later call answers MODULE_ERROR;
//! - is reported once through Runtime Control `report_failure`, with a prepared call (S4) that the
//!   instance's [`FailState::on_first_failure`] hook submits ([`crate::report`]).
//!
//! A panic during `init` fails `init` and makes no report (R l.3654 speaks of a ready module);
//! one during `destroy` is logged and destroy completes [G611, G612].
//!
//! What a report or a message carries [IMPL] (Fable P7): fixed text and the method's name, never
//! the panic's message, which can hold anything the code formatted into it. The payload is never
//! read; it is dropped under a second catch, and leaked if its own drop panics too (P13).
//!
//! Nor does the message reach standard error [IMPL] (the choice G612 left; SPEC INTERFACE §1.4.1:
//! a marked payload enters no log). Rust's default hook would write it there before the catch. The
//! first [`catch`] installs a hook of the SDK's, one for this `cdylib`, whose standard library is
//! its own: for a panic inside [`catch`] or on one of the SDK's threads it writes the location and a
//! fixed text, and it leaves every other panic to the hook before it. What it does not cover:
//!
//! - threads the author's code started, unless each calls [`guard_thread`], or the module asks for
//!   the whole library ([`HookScope::WholeLibrary`]);
//! - a hook the module installs later, until it calls [`reinstall_panic_hook`].
//!
//! What cannot be caught, and ends the process: a crate built with `panic = "abort"`, a panic
//! while another unwinds, a stack overflow, an allocation failure. A module built to abort is
//! placed in a process of its own. Its panics run the hook, then abort: [`catch`] does not return.
//!
//! Broken preconditions are not module failures [G613]: a caller that breaks the ABI gets
//! [`fatal`], one line on standard error and an abort, as the kit's fatal paths (G338).

use crate::abi::LogosResult;
use crate::bindings::Bindings;
use crate::diag;
use crate::failure::{ErrorCode, Failure};
use std::backtrace::{Backtrace, BacktraceStatus};
use std::cell::Cell;
use std::io::Write;
use std::panic::{AssertUnwindSafe, PanicHookInfo, catch_unwind, set_hook, take_hook};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};
use std::task::Waker;

// The hook --------------------------------------------------------------------------------------

thread_local! {
    /// How many [`catch`]es this thread is in.
    static DEPTH: Cell<usize> = const { Cell::new(0) };
    /// Whether the thread is guarded for its life.
    static GUARDED_THREAD: Cell<bool> = const { Cell::new(false) };
}

/// Whether a module asked for [`HookScope::WholeLibrary`]. Never cleared.
static WHOLE_LIBRARY: AtomicBool = AtomicBool::new(false);

/// Whether a panic on this thread is one whose message is not printed. It is when that cannot be
/// told, as late in a thread's end.
fn is_guarded() -> bool {
    WHOLE_LIBRARY.load(Ordering::SeqCst)
        || DEPTH.try_with(|d| d.get() > 0).unwrap_or(true)
        || GUARDED_THREAD.try_with(Cell::get).unwrap_or(true)
}

/// One [`catch`], counted on its thread until dropped.
struct Depth(bool);

impl Depth {
    fn enter() -> Self {
        Depth(DEPTH.try_with(|d| d.set(d.get() + 1)).is_ok())
    }
}

impl Drop for Depth {
    fn drop(&mut self) {
        if self.0 {
            let _ = DEPTH.try_with(|d| d.set(d.get() - 1));
        }
    }
}

type Hook = Box<dyn Fn(&PanicHookInfo<'_>) + Send + Sync + 'static>;

/// The address of the SDK's hook that was installed last, 0 once that hook is dropped. The box at
/// that address is alive, so no other hook can have it.
static LAST_HOOK: AtomicUsize = AtomicUsize::new(0);

/// Held by each of the SDK's hooks: its address, and the end of it.
struct Installed(Arc<AtomicUsize>);

impl Drop for Installed {
    fn drop(&mut self) {
        let mine = self.0.load(Ordering::SeqCst);
        let _ = LAST_HOOK.compare_exchange(mine, 0, Ordering::SeqCst, Ordering::SeqCst);
    }
}

fn address(hook: &Hook) -> usize {
    (&raw const **hook).cast::<()>() as usize
}

/// The SDK's hook over `previous`. It reads the panic's location, never its payload.
fn hook_over(previous: Hook) -> Hook {
    let own_address = Arc::new(AtomicUsize::new(0));
    let installed = Installed(Arc::clone(&own_address));
    let hook: Hook = Box::new(move |info| {
        let _ = &installed;
        if !is_guarded() {
            return previous(info);
        }
        match info.location() {
            Some(at) => log_line(&format!("panic in module code at {at} (message not printed)")),
            None => log_line("panic in module code (message not printed)"),
        }
        let trace = Backtrace::capture();
        if trace.status() == BacktraceStatus::Captured {
            log_line(&format!("backtrace:\n{trace}"));
        }
    });
    own_address.store(address(&hook), Ordering::SeqCst);
    hook
}

/// The panics whose messages the SDK's hook keeps from standard error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HookScope {
    /// Those inside [`catch`], on the SDK's threads and on threads that called [`guard_thread`]. Any
    /// other panic goes to the hook that was the current one.
    Guarded,
    /// Every panic of this `cdylib`, on any thread. For a module whose library starts threads that
    /// it cannot mark, and for one built with `panic = "abort"`. The hook that was the current one
    /// is dropped, for nothing would call it. It holds for the rest of the process's life: a later
    /// [`Guarded`](HookScope::Guarded) does not end it.
    WholeLibrary,
}

/// Makes the SDK's panic hook the current one again, for the panics `scope` names.
///
/// The SDK installs its hook by itself, as [`HookScope::Guarded`]. This is for a module whose library
/// or own code installs another hook afterwards, which would print the payloads of the SDK's guarded
/// panics too. Call it right after that hook is installed: until then that hook sees every panic.
/// Calling it again neither stacks hooks nor recurses.
///
/// With [`HookScope::Guarded`] Rust's default hook is the current one for the moment in which this
/// function exchanges the two, since the standard library cannot wrap a hook at once. With
/// [`HookScope::WholeLibrary`] there is no such moment. On a panicking thread the standard library
/// allows no change of hook, so the call only notes a whole library's scope.
pub fn reinstall_panic_hook(scope: HookScope) {
    static EXCHANGE: Mutex<()> = Mutex::new(());
    if scope == HookScope::WholeLibrary {
        WHOLE_LIBRARY.store(true, Ordering::SeqCst);
    }
    if std::thread::panicking() {
        return;
    }
    let _one = EXCHANGE.lock().unwrap_or_else(|p| p.into_inner());
    if scope == HookScope::WholeLibrary {
        let hook = hook_over(Box::new(|_| ()));
        LAST_HOOK.store(address(&hook), Ordering::SeqCst);
        return set_hook(hook);
    }
    let current = take_hook();
    let hook = if address(&current) == LAST_HOOK.load(Ordering::SeqCst) {
        current
    } else {
        hook_over(current)
    };
    LAST_HOOK.store(address(&hook), Ordering::SeqCst);
    set_hook(hook);
}

/// Installs the SDK's hook once. The first guarded entry is `_MODULE_init`'s, before any code of
/// the author's.
fn install_hook() {
    static INSTALL: Once = Once::new();
    if !INSTALL.is_completed() && !std::thread::panicking() {
        INSTALL.call_once(|| reinstall_panic_hook(HookScope::Guarded));
    }
}

/// Marks this thread guarded for its life: a panic on it prints its location and no message.
///
/// For the threads that a module or its library starts, which the SDK does not see: call it first
/// on each. Where a library's threads are out of reach, use [`HookScope::WholeLibrary`]. It fits a thread pool's start callback, as tokio's `on_thread_start(guard_thread)`.
/// It catches nothing.
pub fn guard_thread() {
    install_hook();
    let _ = GUARDED_THREAD.try_with(|g| g.set(true));
}

// The catch -------------------------------------------------------------------------------------

/// A panic was caught. It carries nothing of the panic: not its payload, not its message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Panicked;

/// Drops `value`, catching a panic in its drop; if dropping the panic's own payload panics too,
/// that payload is leaked.
pub fn drop_quietly<T>(value: T) {
    let _ = catch(move || drop(value));
}

fn drop_payload(payload: Box<dyn std::any::Any + Send>) {
    if let Err(again) = catch_unwind(AssertUnwindSafe(move || drop(payload))) {
        // A payload whose drop panicked, and whose own payload's drop may panic as well: leaked.
        std::mem::forget(again);
    }
}

/// Runs `body`, catching a panic. The payload is dropped here, never read, and the panic's message
/// is not printed: the thread is guarded until that drop is over.
pub fn catch<R>(body: impl FnOnce() -> R) -> Result<R, Panicked> {
    install_hook();
    let _depth = Depth::enter();
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(r) => Ok(r),
        Err(payload) => {
            drop_payload(payload);
            Err(Panicked)
        }
    }
}

/// The message of a call answered for a panic: fixed text and the method's name.
pub fn panic_message(method: &str) -> String {
    format!("panic in `{method}`")
}

/// The message a failed instance answers every later call with.
pub const FAILED_MESSAGE: &str = "the module instance has failed";

/// What an instance does at its first failure, given the reason.
pub type FirstFailureHook = Box<dyn Fn(&str) + Send + Sync>;

/// Whether an instance has failed, and why: set once by the first caught panic and never cleared
/// (the owner's Q4 (a)). Shared by every thread that enters the instance, and by every part of it, so it
/// holds the instance's [`Bindings`] too.
#[derive(Default)]
pub struct FailState {
    failed: AtomicBool,
    reason: OnceLock<String>,
    on_first: OnceLock<FirstFailureHook>,
    pub(crate) bindings: Bindings,
}

impl std::fmt::Debug for FailState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FailState").field("reason", &self.reason).finish()
    }
}

impl FailState {
    /// A state that has not failed.
    pub const fn new() -> Self {
        FailState {
            failed: AtomicBool::new(false),
            reason: OnceLock::new(),
            on_first: OnceLock::new(),
            bindings: Bindings::new(),
        }
    }

    /// Sets what runs at the first failure, on the thread that failed the instance and before
    /// [`fail`](FailState::fail) returns there. Set at most once; a later hook is dropped.
    pub fn on_first_failure(&self, hook: FirstFailureHook) {
        let _ = self.on_first.set(hook);
    }

    /// Whether the instance has failed.
    pub fn is_failed(&self) -> bool {
        self.failed.load(Ordering::SeqCst)
    }

    /// Marks the instance failed with `reason`. True for the first failure only, which is the
    /// one reported; a later one keeps the first reason.
    pub fn fail(&self, reason: String) -> bool {
        let first = self.reason.set(reason).is_ok();
        self.failed.store(true, Ordering::SeqCst);
        if first {
            if let (Some(hook), Some(reason)) = (self.on_first.get(), self.reason()) {
                let _ = catch(|| hook(reason));
            }
        }
        first
    }

    /// Runs an author's callback that answers no call: a posted closure, a consumer's handler. A
    /// panic fails the instance, with `what` in place of a method's name [G611, G612]. On a failed
    /// instance it is dropped unrun (Fable P12): what it owns is cleaned up by its drop.
    pub(crate) fn guard_callback(&self, what: &str, f: impl FnOnce()) {
        if self.is_failed() {
            drop_quietly(f);
        } else if catch(f).is_err() {
            let _ = self.fail(panic_message(what));
        }
    }

    /// Wakes a task of the author's, whose executor the waker belongs to. It is woken on a failed
    /// instance too, and a panic in the waker fails the instance as one in a callback does.
    pub(crate) fn wake(&self, waker: Waker) {
        if catch(|| waker.wake()).is_err() {
            let _ = self.fail(panic_message("waker"));
        }
    }

    /// The first failure's reason, the report's fixed text. Set once [`is_failed`] is true.
    ///
    /// [`is_failed`]: FailState::is_failed
    pub fn reason(&self) -> Option<&str> {
        self.reason.get().map(String::as_str)
    }
}

/// What a guarded call did, beyond its result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guarded {
    /// The body ran and returned.
    Ran,
    /// The instance had already failed; the body did not run.
    AlreadyFailed,
    /// The body panicked and this was the instance's first failure: the one reported.
    FirstPanic,
    /// The body panicked after an earlier failure.
    LaterPanic,
}

/// Runs an entry's `body` for `method` on an instance [G611]. A failed instance answers
/// MODULE_ERROR without running it. A panic answers MODULE_ERROR with
/// [`panic_message`], marks the instance failed and says whether it was the first.
pub fn guard_call(
    state: &FailState,
    method: &str,
    body: impl FnOnce() -> LogosResult,
) -> (LogosResult, Guarded) {
    if state.is_failed() {
        return (diag::fail(ErrorCode::Module, FAILED_MESSAGE), Guarded::AlreadyFailed);
    }
    match catch(body) {
        Ok(r) => (r, Guarded::Ran),
        Err(Panicked) => {
            let message = panic_message(method);
            let first = state.fail(message.clone());
            let r = diag::failure_result(&Failure::module(message));
            (r, if first { Guarded::FirstPanic } else { Guarded::LaterPanic })
        }
    }
}

/// Runs the author's `init`. A panic fails `init` with MODULE_ERROR and makes no report: there
/// is no ready instance to fail yet.
pub fn guard_init<M>(body: impl FnOnce() -> Result<M, Failure>) -> Result<M, Failure> {
    match catch(body) {
        Ok(r) => r,
        Err(Panicked) => Err(Failure::module(panic_message("init"))),
    }
}

/// Runs the author's `destroy` or the module's drop. A panic is logged and destroy completes.
pub fn guard_destroy(module_name: &str, body: impl FnOnce()) {
    if catch(body).is_err() {
        log_line(&format!("{module_name}: panic in `destroy`; destroy completes"));
    }
}

/// One line on standard error, ignoring a failure to write it.
pub fn log_line(line: &str) {
    let _ = writeln!(std::io::stderr().lock(), "logos-sdk: {line}");
}

/// [G613] A broken precondition: the caller broke the ABI, so this is not a module failure.
/// Writes one line to standard error and aborts the process, as the kit's fatal paths (G338).
pub fn fatal(what: &str) -> ! {
    log_line(&format!("fatal: {what}"));
    std::process::abort()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;
    use std::sync::Arc;

    fn message(r: &LogosResult) -> String {
        // SAFETY: a failed result's message is a NUL-terminated string in this thread's buffer.
        unsafe { CStr::from_ptr(r.message) }.to_str().unwrap().to_owned()
    }

    #[test]
    fn panic_fails_call_and_instance() {
        let state = FailState::new();
        let (r, g) = guard_call(&state, "snapshot", diag::ok_result);
        assert!(diag::is_ok(&r) && g == Guarded::Ran);
        let (r, g) = guard_call(&state, "snapshot", || panic!("key {}", 42));
        assert_eq!(g, Guarded::FirstPanic);
        assert_eq!(r.code, ErrorCode::Module.raw());
        assert_eq!(message(&r), "panic in `snapshot`", "fixed text, never the panic's message");
        assert!(state.is_failed());
        assert_eq!(state.reason(), Some("panic in `snapshot`"));
        let ran = std::cell::Cell::new(false);
        let (r, g) = guard_call(&state, "snapshot", || {
            ran.set(true);
            diag::ok_result()
        });
        assert_eq!((g, ran.get()), (Guarded::AlreadyFailed, false));
        assert_eq!(message(&r), FAILED_MESSAGE);
    }

    /// [G612] (Fable P12) No handler starts on a failed instance.
    #[test]
    fn a_failed_instance_runs_no_callback() {
        let state = FailState::new();
        let ran = Cell::new(0);
        state.guard_callback("event handler", || ran.set(1));
        assert_eq!(ran.get(), 1);
        state.guard_callback("event handler", || panic!("a probe's panic"));
        state.guard_callback("event handler", || ran.set(2));
        assert_eq!(ran.get(), 1);
        // Nor does what a skipped handler holds get out of the catch.
        struct Bomb;
        impl Drop for Bomb {
            fn drop(&mut self) {
                panic!("a probe's panic");
            }
        }
        let held = Bomb;
        state.guard_callback("event handler", move || drop(held));
        assert_eq!(state.reason(), Some("panic in `event handler`"));
    }

    #[test]
    fn exactly_one_first_failure() {
        let state = Arc::new(FailState::new());
        let barrier = Arc::new(std::sync::Barrier::new(8));
        let firsts: usize = (0..8)
            .map(|i| {
                let (state, barrier) = (state.clone(), barrier.clone());
                std::thread::spawn(move || {
                    barrier.wait();
                    let (_, g) = guard_call(&state, &format!("m{i}"), || panic!("probe"));
                    g
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.join().unwrap())
            .filter(|g| *g == Guarded::FirstPanic)
            .count();
        // Every thread may already see the instance failed, or panic itself; one is first.
        assert_eq!(firsts, 1);
        assert!(state.reason().unwrap().starts_with("panic in `m"));
    }

    #[test]
    fn payload_whose_drop_panics_is_contained() {
        struct Bomb;
        impl Drop for Bomb {
            fn drop(&mut self) {
                // Its payload is leaked, so it is one that takes no memory, for Miri's leak check.
                std::panic::panic_any(());
            }
        }
        let r = catch(|| std::panic::resume_unwind(Box::new(Bomb)));
        assert_eq!(r, Err(Panicked));
        struct Bomb2;
        impl Drop for Bomb2 {
            fn drop(&mut self) {
                std::panic::resume_unwind(Box::new(Bomb));
            }
        }
        let r = catch(|| std::panic::resume_unwind(Box::new(Bomb2)));
        assert_eq!(r, Err(Panicked), "a payload whose payload's drop panics is leaked");
        drop_quietly(Bomb);
    }

    #[test]
    fn init_and_destroy() {
        let r: Result<u8, Failure> = guard_init(|| panic!("in init"));
        let f = r.unwrap_err();
        assert_eq!((f.code(), f.message()), (ErrorCode::Module, Some("panic in `init`")));
        let ok: Result<u8, Failure> = guard_init(|| Ok(1));
        assert_eq!(ok.unwrap(), 1);
        guard_destroy("probe_module", || panic!("in destroy"));
    }
}
