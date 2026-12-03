//! What an instance has of its Runtime until `_MODULE_destroy` returns [SPEC INTERFACE l.1956-1962, l.2005]:
//! the uses in progress of its bindings, and its route sets.
//!
//! A detached lane's job outlives the instance, and it may hold a route set. Destroy waits for the uses in
//! progress, lets no other begin, and closes the sets that are still open.

use crate::consumer::SetCore;
use crate::failure::{ErrorCode, Failure};
use crate::report::ReleaseSet;
use crate::service::{InOperation, ServiceThread};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::ThreadId;

/// One instance's, part of its [`FailState`](crate::panic::FailState), which every part of it has.
///
/// A use is one call into the Runtime: on the Runtime Control binding or a route, with its answer's release,
/// of the publish callback or the invocation access, or on an invocation. The wait for a prepared call's
/// outcome is none. It ends when destroy releases the call.
#[derive(Default)]
pub(crate) struct Bindings {
    state: Mutex<State>,
    /// A use is over.
    over: Condvar,
}

#[derive(Default)]
struct State {
    /// No use begins any more.
    ended: bool,
    /// The threads of the uses in progress, one entry for each.
    uses: Vec<ThreadId>,
    /// The route sets whose close is not all done.
    sets: Vec<Arc<SetCore>>,
    #[cfg(test)]
    waits: bool,
}

/// One use, over when dropped. It is not `Send`, for it must be dropped on the thread that began it, whose entry
/// it takes out.
pub(crate) struct BindingUse<'a>(&'a Bindings, InOperation);

impl Drop for BindingUse<'_> {
    fn drop(&mut self) {
        let me = std::thread::current().id();
        let mut g = self.0.lock();
        if let Some(i) = g.uses.iter().position(|thread| *thread == me) {
            g.uses.swap_remove(i);
        }
        self.0.over.notify_all();
    }
}

impl Bindings {
    pub(crate) const fn new() -> Self {
        Bindings {
            state: Mutex::new(State {
                ended: false,
                uses: Vec::new(),
                sets: Vec::new(),
                #[cfg(test)]
                waits: false,
            }),
            over: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Begins a use. Refused once destroy has ended them.
    pub(crate) fn begin_use(&self) -> Result<BindingUse<'_>, Failure> {
        let mut g = self.lock();
        if g.ended {
            return Err(Failure::new(ErrorCode::NotReady, "module instance is being destroyed"));
        }
        g.uses.push(std::thread::current().id());
        Ok(BindingUse(self, InOperation::enter()))
    }

    /// Whether this thread is inside a use, whose end destroy or a close may be waiting for.
    pub(crate) fn in_use(&self) -> bool {
        self.lock().uses.contains(&std::thread::current().id())
    }

    /// Adds a new route set, for destroy to close.
    pub(crate) fn add_set(&self, set: Arc<SetCore>) {
        self.lock().sets.push(set);
    }

    /// Takes out a set whose close is all done.
    pub(crate) fn remove_set(&self, set: &SetCore) {
        let removed = {
            let mut g = self.lock();
            let i = g.sets.iter().position(|s| std::ptr::eq(&raw const **s, set));
            i.map(|i| g.sets.swap_remove(i))
        };
        drop(removed);
    }

    /// Destroy's last step, after the author's `destroy`: runs what is left for the service thread, ends the
    /// uses, closes every route set and releases the instance's own prepared calls. It waits for the uses on
    /// other threads, never for this thread's own.
    pub(crate) fn end(&self, service: &ServiceThread, releases: &ReleaseSet) {
        service.shutdown_and_join();
        let me = std::thread::current().id();
        let sets = {
            let mut g = self.lock();
            g.ended = true;
            while g.uses.iter().any(|thread| *thread != me) {
                #[cfg(test)]
                {
                    g.waits = true;
                }
                g = self.over.wait(g).unwrap_or_else(|p| p.into_inner());
            }
            std::mem::take(&mut g.sets)
        };
        for set in sets {
            set.close();
        }
        releases.sweep();
    }

    /// Whether `end` had to wait for a use.
    #[cfg(test)]
    pub(crate) fn waits(&self) -> bool {
        self.lock().waits
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::leak;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    /// A use stays on its thread. This does not compile when a use is `Send`: then both impls fit.
    #[test]
    fn a_use_is_not_send() {
        trait OneFits<T> {
            fn fits() {}
        }
        struct IfSend;
        impl<T: ?Sized> OneFits<()> for T {}
        impl<T: ?Sized + Send> OneFits<IfSend> for T {}
        <BindingUse<'static> as OneFits<_>>::fits();
    }

    /// [SPEC INTERFACE l.1956-1961] Destroy waits for the uses in progress, its own thread's excepted, and no
    /// other begins.
    #[test]
    fn the_end_waits_for_the_uses_on_other_threads() {
        const HUNG: Duration = Duration::from_secs(10);
        let bindings: &'static Bindings = leak(Bindings::default());
        let other = bindings.begin_use().unwrap();
        let (tx, ended) = mpsc::channel();
        std::thread::spawn(move || {
            let _own = bindings.begin_use().unwrap();
            assert!(bindings.in_use());
            bindings.end(&ServiceThread::new("probe"), &ReleaseSet::new());
            tx.send(()).unwrap();
        });
        let until = Instant::now() + HUNG;
        while !bindings.waits() {
            assert!(ended.try_recv().is_err() && Instant::now() < until, "it does not wait");
            std::thread::yield_now();
        }
        let refused = bindings.begin_use().map(drop).unwrap_err();
        assert_eq!(refused.code(), ErrorCode::NotReady);
        assert!(bindings.in_use() && ended.try_recv().is_err());
        drop(other);
        assert!(!bindings.in_use());
        assert_eq!(ended.recv_timeout(HUNG), Ok(()), "it waits for its own thread's");
    }
}
