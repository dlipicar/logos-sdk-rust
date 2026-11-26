//! Invocation failures [SPEC INTERFACE §5.1]: the shared codes, `logos.invalid_params_detail`, and
//! the rule that turns any failure into a valid status.
//!
//! A [`Failure`] is what a handler returns and what the SDK answers with. Before it crosses the
//! ABI it is [normalized](Failure::normalized), as the kit's `normalizedFailure` does: the message
//! clipped to 512 bytes at a UTF-8 boundary; a failure that is not a valid status (code OK, a NUL
//! in the message, detail on a code other than INVALID_PARAMS, a detail that is not a
//! `logos.invalid_params_detail`) becomes MODULE_ERROR without diagnostics (I71).
//!
//! The detail is typed, so it is valid by construction and encoded only here; the 4096-byte bound
//! drops the optional path, as the kit's `invalidParamsDetail` does [IMPL].
//!
//! [G276] A marked method's failure text may hold its payload: a `Failure` wipes its message
//! and detail when it is dropped.

use crate::abi::{self, LogosErrorCode};
use crate::cbor::{self, DecodeError, DecodeErrorKind, Value};
use crate::wipe::Wipe;

/// `LOGOS_ERROR_MESSAGE_MAX_LEN`: the longest message, in bytes.
pub const MAX_MESSAGE_BYTES: usize = abi::LOGOS_ERROR_MESSAGE_MAX_LEN;
/// `LOGOS_ERROR_DETAIL_MAX_LEN`: the longest detail, in bytes.
pub const MAX_DETAIL_BYTES: usize = abi::LOGOS_ERROR_DETAIL_MAX_LEN;

/// `logos.error_code`: the codes this revision allocates, 0 through 9.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    /// `LOGOS_OK`
    Ok,
    /// `LOGOS_ERR_METHOD_NOT_FOUND`
    MethodNotFound,
    /// `LOGOS_ERR_INVALID_PARAMS`
    InvalidParams,
    /// `LOGOS_ERR_MODULE`
    Module,
    /// `LOGOS_ERR_NOT_AUTHORISED`
    NotAuthorised,
    /// `LOGOS_ERR_TRANSPORT`
    Transport,
    /// `LOGOS_ERR_TIMEOUT`
    Timeout,
    /// `LOGOS_ERR_VERSION_MISMATCH`
    VersionMismatch,
    /// `LOGOS_ERR_NOT_READY`
    NotReady,
    /// `LOGOS_ERR_CANCELLED`
    Cancelled,
}

impl ErrorCode {
    /// Every allocated code, in numeric order.
    pub const ALL: [ErrorCode; 10] = [
        ErrorCode::Ok,
        ErrorCode::MethodNotFound,
        ErrorCode::InvalidParams,
        ErrorCode::Module,
        ErrorCode::NotAuthorised,
        ErrorCode::Transport,
        ErrorCode::Timeout,
        ErrorCode::VersionMismatch,
        ErrorCode::NotReady,
        ErrorCode::Cancelled,
    ];

    /// The C value.
    pub fn raw(self) -> LogosErrorCode {
        LogosErrorCode(self as i32)
    }

    /// The allocated code `c`, or `None`.
    pub fn from_raw(c: LogosErrorCode) -> Option<ErrorCode> {
        usize::try_from(c.0).ok().and_then(|i| ErrorCode::ALL.get(i).copied())
    }

    /// [SPEC INTERFACE §5.1] A provider status outside the allocated range is a module failure;
    /// the unknown integer is never passed on as a shared code.
    pub fn provider_status(c: LogosErrorCode) -> ErrorCode {
        ErrorCode::from_raw(c).unwrap_or(ErrorCode::Module)
    }

    /// The spec's name: `OK`, `MODULE_ERROR`, `TRANSPORT_ERROR`, `NOT_READY`, ...
    pub fn name(self) -> &'static str {
        match self {
            ErrorCode::Ok => "OK",
            ErrorCode::MethodNotFound => "METHOD_NOT_FOUND",
            ErrorCode::InvalidParams => "INVALID_PARAMS",
            ErrorCode::Module => "MODULE_ERROR",
            ErrorCode::NotAuthorised => "NOT_AUTHORISED",
            ErrorCode::Transport => "TRANSPORT_ERROR",
            ErrorCode::Timeout => "TIMEOUT",
            ErrorCode::VersionMismatch => "VERSION_MISMATCH",
            ErrorCode::NotReady => "NOT_READY",
            ErrorCode::Cancelled => "CANCELLED",
        }
    }

    /// The `logos_error_code_t` enumerator's name.
    pub fn c_name(self) -> &'static str {
        match self {
            ErrorCode::Ok => "LOGOS_OK",
            ErrorCode::MethodNotFound => "LOGOS_ERR_METHOD_NOT_FOUND",
            ErrorCode::InvalidParams => "LOGOS_ERR_INVALID_PARAMS",
            ErrorCode::Module => "LOGOS_ERR_MODULE",
            ErrorCode::NotAuthorised => "LOGOS_ERR_NOT_AUTHORISED",
            ErrorCode::Transport => "LOGOS_ERR_TRANSPORT",
            ErrorCode::Timeout => "LOGOS_ERR_TIMEOUT",
            ErrorCode::VersionMismatch => "LOGOS_ERR_VERSION_MISMATCH",
            ErrorCode::NotReady => "LOGOS_ERR_NOT_READY",
            ErrorCode::Cancelled => "LOGOS_ERR_CANCELLED",
        }
    }

    /// [SPEC INTERFACE l.3306-3311] Whether provider code may return or complete with this
    /// status: OK, METHOD_NOT_FOUND, INVALID_PARAMS and MODULE_ERROR, and CANCELLED only for an
    /// invocation whose cancellation is known at the provider boundary. Any other is answered
    /// MODULE_ERROR by the ABI caller.
    pub fn provider_allowed(self, cancel_known: bool) -> bool {
        matches!(
            self,
            ErrorCode::Ok
                | ErrorCode::MethodNotFound
                | ErrorCode::InvalidParams
                | ErrorCode::Module
        ) || (self == ErrorCode::Cancelled && cancel_known)
    }
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// `logos.invalid_params_reason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InvalidParamsReason {
    /// `"malformed-cbor"`
    MalformedCbor,
    /// `"schema-mismatch"`
    SchemaMismatch,
    /// `"non-deterministic-cbor"`
    NonDeterministicCbor,
    /// `"configuration-schema-mismatch"`: a decoded configuration value fails the accepted
    /// configuration schema; its path starts at that value.
    ConfigurationSchemaMismatch,
}

impl InvalidParamsReason {
    /// Every reason, in the C header's arm order (`LOGOS_INVALID_PARAMS_REASON_ARM_<n>`).
    pub const ARMS: [InvalidParamsReason; 4] = [
        InvalidParamsReason::MalformedCbor,
        InvalidParamsReason::SchemaMismatch,
        InvalidParamsReason::NonDeterministicCbor,
        InvalidParamsReason::ConfigurationSchemaMismatch,
    ];

    /// The literal.
    pub fn as_str(self) -> &'static str {
        match self {
            InvalidParamsReason::MalformedCbor => "malformed-cbor",
            InvalidParamsReason::SchemaMismatch => "schema-mismatch",
            InvalidParamsReason::NonDeterministicCbor => "non-deterministic-cbor",
            InvalidParamsReason::ConfigurationSchemaMismatch => "configuration-schema-mismatch",
        }
    }

    /// The C arm: `LOGOS_INVALID_PARAMS_REASON_ARM_<n>`.
    pub fn c_kind(self) -> abi::LogosInvalidParamsReasonKind {
        InvalidParamsReason::ARMS.iter().position(|&r| r == self).expect("every reason is an arm")
            as u32
    }

    /// Whether a detail with this reason names a path (the kit's `toFailure`): the schema
    /// mismatches do, the encoding failures do not.
    pub fn has_path(self) -> bool {
        matches!(
            self,
            InvalidParamsReason::SchemaMismatch | InvalidParamsReason::ConfigurationSchemaMismatch
        )
    }
}

/// `logos.invalid_params_path_segment`: a map key or an array index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathSegment {
    /// A text map key.
    Key(String),
    /// An array index, or an unsigned map key.
    Index(u64),
}

impl Wipe for PathSegment {
    fn wipe(&mut self) {
        match self {
            PathSegment::Key(k) => k.wipe(),
            PathSegment::Index(i) => i.wipe(),
        }
    }
}

/// `logos.invalid_params_detail`: why the caller's input was refused, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidParamsDetail {
    /// The reason.
    pub reason: InvalidParamsReason,
    /// From the refused value's root to the offending item; empty for the value itself.
    pub path: Option<Vec<PathSegment>>,
}

impl InvalidParamsDetail {
    /// A detail with no path.
    pub fn new(reason: InvalidParamsReason) -> Self {
        InvalidParamsDetail { reason, path: None }
    }

    /// A detail with a path.
    pub fn at(reason: InvalidParamsReason, path: Vec<PathSegment>) -> Self {
        InvalidParamsDetail { reason, path: Some(path) }
    }

    /// Whether it is a valid `logos.invalid_params_detail`: a path key is a Logos `tstr`, which
    /// excludes U+0000 (IF l.476).
    pub fn is_valid(&self) -> bool {
        self.path.iter().flatten().all(|s| match s {
            PathSegment::Key(k) => !k.contains('\0'),
            PathSegment::Index(_) => true,
        })
    }

    fn value(&self, with_path: bool) -> Value {
        let mut entries = vec![(Value::text("reason"), Value::text(self.reason.as_str()))];
        if let (true, Some(path)) = (with_path, &self.path) {
            let segments = path
                .iter()
                .map(|s| match s {
                    PathSegment::Key(k) => Value::text(k),
                    PathSegment::Index(i) => Value::Uint(*i),
                })
                .collect();
            entries.push((Value::text("path"), Value::Array(segments)));
        }
        Value::Map(entries)
    }

    /// The encoded detail. A path that would take it past 4096 bytes is left out: the path is
    /// optional [IMPL, as the kit].
    pub fn encode(&self) -> Vec<u8> {
        let mut full = self.value(true);
        let bytes = cbor::encode(&full).expect("a detail's keys are distinct");
        full.wipe();
        if bytes.len() <= MAX_DETAIL_BYTES {
            return bytes;
        }
        let mut bytes = bytes;
        bytes.wipe();
        cbor::encode(&self.value(false)).expect("a detail's keys are distinct")
    }
}

impl Wipe for InvalidParamsDetail {
    fn wipe(&mut self) {
        if let Some(p) = &mut self.path {
            crate::wipe::wipe_vec(p);
        }
        self.path = None;
    }
}

/// An invocation failure: a code, and optionally a message and an INVALID_PARAMS detail.
#[derive(Clone, PartialEq, Eq)]
pub struct Failure {
    code: ErrorCode,
    message: Option<String>,
    detail: Option<InvalidParamsDetail>,
}

/// Prints the code only: the message and detail may hold a marked method's payload (Fable P7).
impl std::fmt::Debug for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Failure")
            .field("code", &self.code)
            .field("message", &self.message.as_ref().map(|_| ".."))
            .field("detail", &self.detail.as_ref().map(|d| d.reason))
            .finish()
    }
}

impl Failure {
    /// A failure with `code` and `message`.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Failure { code, message: Some(message.into()), detail: None }
    }

    /// A failure with `code` and no diagnostics.
    pub fn bare(code: ErrorCode) -> Self {
        Failure { code, message: None, detail: None }
    }

    /// MODULE_ERROR with `message`.
    pub fn module(message: impl Into<String>) -> Self {
        Failure::new(ErrorCode::Module, message)
    }

    /// INVALID_PARAMS with `detail` and no message (the kit's `toFailure`).
    pub fn invalid_params(detail: InvalidParamsDetail) -> Self {
        Failure { code: ErrorCode::InvalidParams, message: None, detail: Some(detail) }
    }

    /// The failure for a module payload the decoder refused: the kit's `decodePayload` and
    /// `toFailure` [SPEC INTERFACE §4.4, §4.5, §4.5.1]. INVALID_PARAMS (or `code`, for a
    /// response or event) with the reason as detail and no path; text that is not UTF-8 is a
    /// schema mismatch at the value itself; past the depth limit, no detail.
    pub fn invalid_payload(code: ErrorCode, e: &DecodeError) -> Self {
        let reason = match e.kind {
            DecodeErrorKind::Malformed => Some(InvalidParamsReason::MalformedCbor),
            DecodeErrorKind::NonDeterministic => Some(InvalidParamsReason::NonDeterministicCbor),
            DecodeErrorKind::InvalidUtf8 => Some(InvalidParamsReason::SchemaMismatch),
            DecodeErrorKind::TooDeep => None,
        };
        let detail = match (code, reason) {
            (ErrorCode::InvalidParams, Some(r)) if r.has_path() => {
                Some(InvalidParamsDetail::at(r, Vec::new()))
            }
            (ErrorCode::InvalidParams, Some(r)) => Some(InvalidParamsDetail::new(r)),
            _ => None,
        };
        Failure { code, message: None, detail }
    }

    /// Attaches `detail`.
    pub fn with_detail(mut self, detail: InvalidParamsDetail) -> Self {
        self.detail = Some(detail);
        self
    }

    /// The code.
    pub fn code(&self) -> ErrorCode {
        self.code
    }

    /// The message.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// The detail.
    pub fn detail(&self) -> Option<&InvalidParamsDetail> {
        self.detail.as_ref()
    }

    /// [SPEC INTERFACE §5.1] Whether this is a valid invocation failure: a nonzero code, a
    /// message of at most 512 bytes with no NUL, and detail only on INVALID_PARAMS.
    pub fn is_valid(&self) -> bool {
        self.code != ErrorCode::Ok
            && self
                .message
                .as_ref()
                .is_none_or(|m| m.len() <= MAX_MESSAGE_BYTES && !m.contains('\0'))
            && self
                .detail
                .as_ref()
                .is_none_or(|d| self.code == ErrorCode::InvalidParams && d.is_valid())
    }

    /// [SPEC INTERFACE §2.7, §5.1, §5.2] The failure as a status carries it: the message clipped
    /// to 512 bytes at a UTF-8 boundary; a failure that is still not valid becomes MODULE_ERROR
    /// without diagnostics (the kit's `normalizedFailure`, I71).
    pub fn normalized(&self) -> Failure {
        let mut f = self.clone();
        if let Some(m) = &mut f.message {
            let cut = utf8_cut(m.as_bytes(), MAX_MESSAGE_BYTES);
            // The cut tail stays in the string's capacity, where the wipe on drop reaches it.
            m.truncate(cut);
        }
        if f.is_valid() { f } else { Failure::bare(ErrorCode::Module) }
    }
}

impl Drop for Failure {
    fn drop(&mut self) {
        self.message.wipe();
        self.detail.wipe();
    }
}

/// [IMPL] The length of the longest prefix of `s` that has at most `n` bytes and does not end
/// inside a UTF-8 sequence (the kit's `utf8Cut`, I135): a valid string cut there stays valid.
pub fn utf8_cut(s: &[u8], n: usize) -> usize {
    if s.len() <= n {
        return s.len();
    }
    let mut cut = n;
    while cut > 0 && (s[cut] & 0xc0) == 0x80 {
        cut -= 1;
    }
    cut
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cbor::{DecodeOptions, decode, hex};

    #[test]
    fn codes() {
        for (i, c) in ErrorCode::ALL.iter().enumerate() {
            assert_eq!(c.raw().0, i as i32);
            assert_eq!(ErrorCode::from_raw(c.raw()), Some(*c));
        }
        assert_eq!(ErrorCode::from_raw(LogosErrorCode(10)), None);
        assert_eq!(ErrorCode::from_raw(LogosErrorCode(-1)), None);
        assert_eq!(ErrorCode::provider_status(LogosErrorCode(77)), ErrorCode::Module);
        assert!(ErrorCode::Cancelled.provider_allowed(true));
        assert!(!ErrorCode::Cancelled.provider_allowed(false));
        assert!(!ErrorCode::NotReady.provider_allowed(true));
    }

    #[test]
    fn detail_bytes() {
        let d = InvalidParamsDetail::new(InvalidParamsReason::MalformedCbor);
        // {"reason": "malformed-cbor"}
        assert_eq!(hex(&d.encode()), "a166726561736f6e6e6d616c666f726d65642d63626f72");
        let d = InvalidParamsDetail::at(
            InvalidParamsReason::SchemaMismatch,
            vec![PathSegment::Key("a".into()), PathSegment::Index(2)],
        );
        // "path" sorts before "reason": {"path": ["a", 2], "reason": "schema-mismatch"}
        assert_eq!(
            hex(&d.encode()),
            "a264706174688261610266726561736f6e6f736368656d612d6d69736d61746368"
        );
        let v = decode(&d.encode(), &DecodeOptions::STRICT).unwrap();
        assert_eq!(v.get("reason").unwrap().as_str(), Some("schema-mismatch"));
    }

    #[test]
    fn long_paths_are_dropped() {
        let path = (0..2000).map(|_| PathSegment::Key("k".repeat(8))).collect();
        let d = InvalidParamsDetail::at(InvalidParamsReason::SchemaMismatch, path);
        let e = d.encode();
        assert!(e.len() <= MAX_DETAIL_BYTES);
        assert_eq!(e, InvalidParamsDetail::new(InvalidParamsReason::SchemaMismatch).encode());
    }

    #[test]
    fn normalization() {
        let long = "é".repeat(300); // 600 bytes, two per character
        let f = Failure::module(long).normalized();
        assert_eq!(f.code(), ErrorCode::Module);
        assert_eq!(f.message().unwrap().len(), 512);
        let f = Failure::module("x".to_string() + &"é".repeat(300)).normalized();
        assert_eq!(f.message().unwrap().len(), 511, "cut back to a character boundary");
        let ok = Failure::new(ErrorCode::Ok, "fine").normalized();
        assert_eq!((ok.code(), ok.message()), (ErrorCode::Module, None));
        let nul = Failure::new(ErrorCode::NotReady, "a\0b").normalized();
        assert_eq!((nul.code(), nul.message()), (ErrorCode::Module, None));
        let wrong = Failure::module("m")
            .with_detail(InvalidParamsDetail::new(InvalidParamsReason::MalformedCbor))
            .normalized();
        assert_eq!((wrong.code(), wrong.detail().is_none()), (ErrorCode::Module, true));
        let bad_key = Failure::invalid_params(InvalidParamsDetail::at(
            InvalidParamsReason::SchemaMismatch,
            vec![PathSegment::Key("a\0".into())],
        ))
        .normalized();
        assert_eq!(bad_key.code(), ErrorCode::Module);
        let good = Failure::invalid_params(InvalidParamsDetail::new(
            InvalidParamsReason::NonDeterministicCbor,
        ));
        assert_eq!(good.normalized(), good);
    }

    #[test]
    fn payload_failures_as_the_kit() {
        let e = |h: &[u8]| decode(h, &DecodeOptions::PAYLOAD).unwrap_err();
        let f = Failure::invalid_payload(ErrorCode::InvalidParams, &e(&[0x18]));
        assert_eq!(f.detail(), Some(&InvalidParamsDetail::new(InvalidParamsReason::MalformedCbor)));
        assert_eq!(f.message(), None);
        let f = Failure::invalid_payload(ErrorCode::InvalidParams, &e(&[0x18, 0x01]));
        assert_eq!(f.detail().unwrap().reason, InvalidParamsReason::NonDeterministicCbor);
        let strict = decode(&[0x61, 0xff], &DecodeOptions::STRICT).unwrap_err();
        let f = Failure::invalid_payload(ErrorCode::InvalidParams, &strict);
        assert_eq!(f.detail().unwrap().path, Some(vec![]));
        let mut deep = vec![0x81u8; 1024];
        deep.push(0x80);
        let f = Failure::invalid_payload(ErrorCode::InvalidParams, &e(&deep));
        assert_eq!((f.code(), f.detail()), (ErrorCode::InvalidParams, None));
        let f = Failure::invalid_payload(ErrorCode::Module, &e(&[0x18]));
        assert_eq!(f.detail(), None, "only INVALID_PARAMS carries detail");
    }

    #[test]
    fn debug_shows_no_text() {
        let f = Failure::module("secret key 42");
        assert!(!format!("{f:?}").contains("secret"));
    }

    #[test]
    fn cut() {
        assert_eq!(utf8_cut(b"abc", 5), 3);
        assert_eq!(utf8_cut("aé".as_bytes(), 2), 1);
        assert_eq!(utf8_cut("€".as_bytes(), 1), 0);
    }
}
