//! The diagnostics a returned `logos_result_t` points to [SPEC INTERFACE §2.7].
//!
//! Message and detail live in this library's thread-local buffers: isolated from calls on other
//! threads, and valid until the next call into this library begins on the same thread. Each
//! `cdylib` has its own `std`, so these thread-locals are its own (stepSDK-plan §3.2). The kit's
//! `failureResult` and `clearLastFailure` are the model:
//!
//! - every exported entry calls [`enter`] first, which zeroes the thread's last message and
//!   detail [G276]; a callback a binding runs nested inside one of this library's entries does
//!   not, since the outer entry's result must survive it;
//! - [`failure_result`] normalizes a [`Failure`] (I71) and copies its message and encoded detail
//!   into the buffers, which are fixed arrays, so nothing is reallocated;
//! - the buffers are zeroed when the thread ends, before the system releases them.

use crate::abi::{LogosErrorCode, LogosResult};
use crate::failure::{Failure, MAX_DETAIL_BYTES, MAX_MESSAGE_BYTES};
use crate::wipe::zero_bytes;
use std::cell::RefCell;
use std::ffi::c_char;

struct Buffers {
    message: [u8; MAX_MESSAGE_BYTES + 1],
    detail: [u8; MAX_DETAIL_BYTES],
    message_used: usize,
    detail_used: usize,
}

impl Buffers {
    const fn new() -> Self {
        Buffers {
            message: [0; MAX_MESSAGE_BYTES + 1],
            detail: [0; MAX_DETAIL_BYTES],
            message_used: 0,
            detail_used: 0,
        }
    }

    fn clear(&mut self) {
        if self.message_used > 0 {
            zero_bytes(&mut self.message[..self.message_used]);
            self.message_used = 0;
        }
        if self.detail_used > 0 {
            zero_bytes(&mut self.detail[..self.detail_used]);
            self.detail_used = 0;
        }
    }
}

impl Drop for Buffers {
    fn drop(&mut self) {
        self.clear();
    }
}

thread_local! {
    static LAST: RefCell<Buffers> = const { RefCell::new(Buffers::new()) };
}

/// The first call of every exported entry: zeroes this thread's last message and detail (IF
/// §2.7: they stay valid only until the next call into this library on the thread).
pub fn enter() {
    // During thread teardown the buffers may already be gone, and then there is nothing to clear.
    let _ = LAST.try_with(|b| b.borrow_mut().clear());
}

/// `LOGOS_OK`, with no diagnostics.
pub fn ok_result() -> LogosResult {
    LogosResult::OK
}

/// The status of a failed call [SPEC INTERFACE §2.7, §5.1, §5.2]. The failure is normalized
/// first; its message and detail are copied into this thread's buffers, which the result points
/// to until the next call into this library on this thread.
pub fn failure_result(f: &Failure) -> LogosResult {
    let f = f.normalized();
    let mut r = LogosResult { code: f.code().raw(), ..LogosResult::OK };
    let stored = LAST.try_with(|cell| {
        let mut b = cell.borrow_mut();
        b.clear();
        if let Some(m) = f.message() {
            let n = m.len();
            b.message[..n].copy_from_slice(m.as_bytes());
            b.message[n] = 0;
            b.message_used = n + 1;
            r.message = b.message.as_ptr().cast::<c_char>();
        }
        if let Some(d) = f.detail() {
            let mut bytes = d.encode();
            let n = bytes.len();
            b.detail[..n].copy_from_slice(&bytes);
            crate::wipe::Wipe::wipe(&mut bytes);
            b.detail_used = n;
            r.detail = b.detail.as_ptr();
            r.detail_len = n;
        }
    });
    if stored.is_err() {
        // The thread is ending: answer the code with no diagnostics rather than none at all.
        return LogosResult { code: f.code().raw(), ..LogosResult::OK };
    }
    r
}

/// A failure with `code` and `message` as a status.
pub fn fail(code: crate::failure::ErrorCode, message: &str) -> LogosResult {
    failure_result(&Failure::new(code, message))
}

/// Whether `r` is `LOGOS_OK` with no diagnostics.
pub fn is_ok(r: &LogosResult) -> bool {
    r.code == LogosErrorCode(0) && r.message.is_null() && r.detail.is_null()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::failure::{ErrorCode, InvalidParamsDetail, InvalidParamsReason};
    use std::ffi::CStr;

    fn message(r: &LogosResult) -> Option<String> {
        // SAFETY: a non-null message is a NUL-terminated string in this thread's buffer.
        (!r.message.is_null())
            .then(|| unsafe { CStr::from_ptr(r.message) }.to_str().unwrap().to_owned())
    }

    #[test]
    fn message_and_detail() {
        enter();
        let r = fail(ErrorCode::NotReady, "later");
        assert_eq!(r.code, ErrorCode::NotReady.raw());
        assert_eq!(message(&r).as_deref(), Some("later"));
        assert!(r.detail.is_null());
        let d = InvalidParamsDetail::new(InvalidParamsReason::MalformedCbor);
        let r = failure_result(&Failure::invalid_params(d.clone()));
        assert_eq!(message(&r), None);
        // SAFETY: the detail points to `detail_len` bytes in this thread's buffer.
        let got = unsafe { std::slice::from_raw_parts(r.detail, r.detail_len) };
        assert_eq!(got, &d.encode()[..]);
    }

    #[test]
    fn invalid_status_has_no_diagnostics() {
        let r = fail(ErrorCode::Ok, "no");
        assert_eq!(r.code, ErrorCode::Module.raw());
        assert!(r.message.is_null() && r.detail.is_null());
    }

    #[test]
    fn enter_zeroes_the_last_message() {
        let r = fail(ErrorCode::Module, "secret");
        assert_eq!(message(&r).as_deref(), Some("secret"));
        enter();
        // `enter` ended the message's pointer, so what is left is read in the buffer it was to.
        LAST.with(|b| {
            let b = b.borrow();
            assert_eq!(r.message, b.message.as_ptr().cast::<c_char>());
            assert_eq!(b.message[..7], [0u8; 7]);
        });
    }

    #[test]
    fn per_thread() {
        let r = fail(ErrorCode::Module, "main");
        std::thread::spawn(|| {
            let other = fail(ErrorCode::Timeout, "other thread");
            assert_eq!(message(&other).as_deref(), Some("other thread"));
        })
        .join()
        .unwrap();
        assert_eq!(
            message(&r).as_deref(),
            Some("main"),
            "another thread's failure does not touch it"
        );
    }
}
