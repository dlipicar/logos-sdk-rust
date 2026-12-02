//! [SPEC INTERFACE §2.4] The generated `_CALL_` functions of a confined module: a nonzero result leaves
//! the response owner and the outputs as the caller initialized them.

#[path = "../../../crates/logos-sdk/tests/runtime/mod.rs"]
mod runtime;

use goldens::ledger_module_module::BINDING;
use goldens::ledger_module_provider::{ConfinedProvider, ConfinedRuntime};
use goldens::ledger_module_types::ledger::{
    PostRequest, PostResponse, ProbeRequest, ProbeResponse, SealRequest, SealResponse, WaitRequest,
    WaitResponse,
};
use logos_sdk::arena::live_blocks;
use logos_sdk::async_provider::{ConfinedHooks, ConfinedModuleInit, ConfinedServices, Invocation};
use logos_sdk::failure::{ErrorCode, Failure};
use logos_sdk::panic::FAILED_MESSAGE;
use logos_sdk::wipe::Sensitive;
use runtime::Instance;
use std::ffi::c_void;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

type Answer<T> = Pin<Box<dyn Future<Output = Result<T, Failure>> + 'static>>;

struct Ledger(ConfinedServices);

impl ConfinedProvider for Ledger {
    fn init(init: ConfinedModuleInit) -> Result<Self, Failure> {
        Ok(Ledger(init.services))
    }

    fn post(self: Rc<Self>, _: Invocation, _: PostRequest) -> Answer<PostResponse> {
        unreachable!()
    }

    fn probe(self: Rc<Self>, _: Invocation, _: ProbeRequest) -> Answer<ProbeResponse> {
        unreachable!()
    }

    /// Answers OK. A secret of one byte fails the instance first, as a lane worker's panic does.
    fn seal(
        self: Rc<Self>,
        _: Invocation,
        request: Sensitive<SealRequest>,
    ) -> Answer<Sensitive<SealResponse>> {
        Box::pin(async move {
            if request.expose().secret.len() == 1 {
                self.0.record_panic("a lane job");
            }
            Ok(Sensitive::new(SealResponse { sealed: request.expose().secret.clone() }))
        })
    }

    fn wait(self: Rc<Self>, _: Invocation, _: WaitRequest) -> Answer<WaitResponse> {
        unreachable!()
    }
}

/// `seal`'s result, and whether the owner and the outputs hold a response.
fn seal(
    inst: &Instance<ConfinedHooks<ConfinedRuntime<Ledger>>>,
    secret: &[u8],
) -> ((ErrorCode, String), bool) {
    let (data, len) = (secret.as_ptr(), secret.len());
    let (mut out, mut out_len) = (std::ptr::null::<u8>(), 0usize);
    let (out_at, out_len_at) = (&raw mut out, &raw mut out_len);
    let params: [*const c_void; 4] = [
        (&raw const data).cast(),
        (&raw const len).cast(),
        (&raw const out_at).cast(),
        (&raw const out_len_at).cast(),
    ];
    // SAFETY: `seal`'s four arguments, all alive until it returns.
    let (r, owner) = unsafe { inst.call_with(2, &params) };
    let written = [!out.is_null(), out_len != 0, !owner.state.is_null(), owner.release.is_some()];
    assert!(written.iter().all(|w| *w == written[0]), "{r:?}: {written:?}");
    if let Some(release) = owner.release {
        // SAFETY: the owner's own release, once.
        unsafe { release(owner.state) };
    }
    (r, written[0])
}

#[test]
fn a_failed_instances_answer_writes_nothing() {
    let inst = Instance::new(&BINDING);
    let before = live_blocks();
    assert_eq!(seal(&inst, b"two"), ((ErrorCode::Ok, String::new()), true));
    let failed = (ErrorCode::Module, FAILED_MESSAGE.to_owned());
    assert_eq!(seal(&inst, b"1"), (failed.clone(), false), "failed before the answer was written");
    assert_eq!(seal(&inst, b"two"), (failed, false), "a later call");
    assert_eq!(live_blocks(), before);
}
