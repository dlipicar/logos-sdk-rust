//! What a panic leaves on standard error [SPEC INTERFACE §1.4.1, G612]: each probe runs in a child
//! process, whose standard error is read.

use logos_sdk::executor::ConfinedExecutor;
use logos_sdk::panic::{FailState, catch, drop_quietly, guard_thread, wrap_panic_hook};
use std::cell::RefCell;
use std::panic::{panic_any, resume_unwind, set_hook, take_hook};
use std::process::Command;
use std::sync::Arc;

/// What each probe's panic says, and what must not reach standard error.
const TOKEN: &str = "a-planted-token-5f1c";
const FIXED: &str = "logos-sdk: panic in module code at crates/logos-sdk/tests/panic_hook.rs:";
const PROBE: &str = "LCN_PANIC_HOOK_PROBE";

struct Bomb;
impl Drop for Bomb {
    fn drop(&mut self) {
        panic!("{TOKEN}");
    }
}

/// As `rln_module` installs one over the SDK's: it prints the payload, then goes on to ours.
fn foreign_hook() {
    let previous = take_hook();
    set_hook(Box::new(move |info| {
        eprintln!("foreign: {:?}", info.payload().downcast_ref::<String>());
        previous(info);
    }));
}

/// Runs in the child.
fn probe(name: &str) {
    let panics = || panic!("{TOKEN}");
    let unguarded = || drop(std::panic::catch_unwind(panics));
    match name {
        "guarded" => assert!(catch(panics).is_err()),
        "nested" => assert!(catch(|| catch(panics)).unwrap().is_err()),
        "payload's drop" => assert!(catch(|| resume_unwind(Box::new(Bomb))).is_err()),
        "quiet drop" => drop_quietly(Bomb),
        "marked thread" => {
            let t = std::thread::spawn(move || {
                guard_thread();
                panics();
            });
            assert!(t.join().is_err());
        }
        // A destructor of the thread's own, after everything the SDK catches. The process ends.
        "module thread's end" => {
            thread_local!(static LAST: RefCell<Option<Bomb>> = const { RefCell::new(None) });
            let executor = ConfinedExecutor::start("probe", Arc::new(FailState::new())).unwrap();
            executor.run_sync(|| LAST.with(|b| *b.borrow_mut() = Some(Bomb)));
            executor.shutdown_and_join();
        }
        "foreign, wrapped" => {
            catch(|| ()).unwrap();
            foreign_hook();
            wrap_panic_hook();
            assert!(catch(panics).is_err());
        }
        "wrapped in a panic's drop" => {
            struct Wraps;
            impl Drop for Wraps {
                fn drop(&mut self) {
                    wrap_panic_hook();
                }
            }
            assert!(
                catch(|| {
                    let _wraps = Wraps;
                    panics();
                })
                .is_err()
            );
        }
        // The controls: what the hook leaves alone.
        "before any guard" => unguarded(),
        "after a guard" => {
            assert!(catch(|| panic_any(0u8)).is_err());
            unguarded();
        }
        "unmarked thread" => {
            catch(|| ()).unwrap();
            assert!(std::thread::spawn(panics).join().is_err());
        }
        "foreign" => {
            catch(|| ()).unwrap();
            foreign_hook();
            assert!(catch(panics).is_err());
        }
        "foreign, wrapped, outside" => {
            catch(|| ()).unwrap();
            foreign_hook();
            for _ in 0..3 {
                wrap_panic_hook();
            }
            unguarded();
        }
        other => panic!("no probe named {other}"),
    }
}

#[test]
fn child() {
    if let Ok(name) = std::env::var(PROBE) {
        probe(&name);
    }
}

/// The child's standard error.
fn stderr_of(name: &str) -> String {
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child", "--nocapture"])
        .env(PROBE, name)
        .env("RUST_BACKTRACE", "0")
        .output()
        .unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.success(), name != "module thread's end", "{name}: {stderr}");
    stderr
}

#[test]
fn a_guarded_panic_prints_no_message() {
    for name in [
        "guarded",
        "nested",
        "payload's drop",
        "quiet drop",
        "module thread's end",
        "marked thread",
        "foreign, wrapped",
        "wrapped in a panic's drop",
    ] {
        let stderr = stderr_of(name);
        assert!(!stderr.contains(TOKEN), "{name}: {stderr}");
        assert_eq!(stderr.matches(FIXED).count(), 1, "{name}: {stderr}");
    }
}

#[test]
fn an_unguarded_panic_is_the_previous_hooks() {
    for (name, lines) in [
        ("before any guard", 1),
        ("after a guard", 1),
        ("unmarked thread", 1),
        // The window that `wrap_panic_hook` closes.
        ("foreign", 1),
        // The foreign hook's line and the default hook's: wrapping again changes nothing.
        ("foreign, wrapped, outside", 2),
    ] {
        let stderr = stderr_of(name);
        assert_eq!(stderr.matches(TOKEN).count(), lines, "{name}: {stderr}");
    }
}
