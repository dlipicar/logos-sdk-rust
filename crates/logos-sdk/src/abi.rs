//! The fixed ABI types of `logos_types.h` [SPEC INTERFACE §5.2], as `repr(C)` mirrors.
//!
//! These are the declarations every module and every Runtime shares, at C mapping revision 4
//! (`LOGOS_C_MAPPING_REVISION`). The header itself is the reference: the layout check
//! (`tools/sdk-checks`, `layout-c` and `layout-rust`) compiles a probe from these mirrors against
//! the header with the target's C compiler, and compares every size, alignment, member offset
//! and constant (stepSDK-plan §2.2, §6.4). The probe guards data, not function signatures
//! (Fable P14).
//!
//! Naming [IMPL]: a C typedef `logos_<name>_t` is `Logos<Name>` in CamelCase; members keep their C
//! names; macros and enumerators keep their C names as constants. A function pointer member is an
//! `Option` of the function type, which has the layout of a nullable C function pointer.
//!
//! Error codes are a transparent integer, never a Rust `enum`: a value from C outside the
//! allocated range must be representable (INTERFACE §5.1). `crate::failure::ErrorCode` is the
//! checked form.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::marker::{PhantomData, PhantomPinned};

/// `LOGOS_C_MAPPING_REVISION`: the C mapping these declarations follow [SPEC INTERFACE §2].
pub const LOGOS_C_MAPPING_REVISION: u32 = 4;

/// The commitment context the header names in its `LOGOS_C_CONTEXT_*` macros, whose suffix is the
/// identifier's bytes in hex. The layout check derives the macro names from these.
pub const LOGOS_C_CONTEXT_MODEL: &str = "logos.commitment-model.2026-10";
/// See [`LOGOS_C_CONTEXT_MODEL`].
pub const LOGOS_C_CONTEXT_PROFILE: &str = "logos.hash-profile.2026-08.choice-index";
/// See [`LOGOS_C_CONTEXT_MODEL`].
pub const LOGOS_C_CONTEXT_SUITE: &str = "logos.hash-suite.blake3-256";

// -- Error codes --------------------------------------------------------------------------------

/// `logos_error_code_t`: a C `enum` with the size of `int`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogosErrorCode(pub c_int);

/// `LOGOS_OK`
pub const LOGOS_OK: LogosErrorCode = LogosErrorCode(0);
/// `LOGOS_ERR_METHOD_NOT_FOUND`
pub const LOGOS_ERR_METHOD_NOT_FOUND: LogosErrorCode = LogosErrorCode(1);
/// `LOGOS_ERR_INVALID_PARAMS`
pub const LOGOS_ERR_INVALID_PARAMS: LogosErrorCode = LogosErrorCode(2);
/// `LOGOS_ERR_MODULE`
pub const LOGOS_ERR_MODULE: LogosErrorCode = LogosErrorCode(3);
/// `LOGOS_ERR_NOT_AUTHORISED`
pub const LOGOS_ERR_NOT_AUTHORISED: LogosErrorCode = LogosErrorCode(4);
/// `LOGOS_ERR_TRANSPORT`
pub const LOGOS_ERR_TRANSPORT: LogosErrorCode = LogosErrorCode(5);
/// `LOGOS_ERR_TIMEOUT`
pub const LOGOS_ERR_TIMEOUT: LogosErrorCode = LogosErrorCode(6);
/// `LOGOS_ERR_VERSION_MISMATCH`
pub const LOGOS_ERR_VERSION_MISMATCH: LogosErrorCode = LogosErrorCode(7);
/// `LOGOS_ERR_NOT_READY`
pub const LOGOS_ERR_NOT_READY: LogosErrorCode = LogosErrorCode(8);
/// `LOGOS_ERR_CANCELLED`
pub const LOGOS_ERR_CANCELLED: LogosErrorCode = LogosErrorCode(9);

// -- Common schema value types ------------------------------------------------------------------

/// `logos_bstr_size_0_t`: the C value of a zero-size byte string.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct LogosBstrSize0 {
    pub _empty: u8,
}

/// `logos_tuple_size_0_t`: the C value of an empty tuple.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct LogosTupleSize0 {
    pub _empty: u8,
}

/// `LOGOS_INVALID_PARAMS_REASON_ARM_0_LITERAL`. The arms are in the header's order.
pub const LOGOS_INVALID_PARAMS_REASON_ARM_0_LITERAL: &CStr = c"malformed-cbor";
/// `LOGOS_INVALID_PARAMS_REASON_ARM_1_LITERAL`
pub const LOGOS_INVALID_PARAMS_REASON_ARM_1_LITERAL: &CStr = c"schema-mismatch";
/// `LOGOS_INVALID_PARAMS_REASON_ARM_2_LITERAL`
pub const LOGOS_INVALID_PARAMS_REASON_ARM_2_LITERAL: &CStr = c"non-deterministic-cbor";
/// `LOGOS_INVALID_PARAMS_REASON_ARM_3_LITERAL`
pub const LOGOS_INVALID_PARAMS_REASON_ARM_3_LITERAL: &CStr = c"configuration-schema-mismatch";

/// `LOGOS_SCHEMA_COMMITMENT_COMMITMENT_MODEL_LITERAL`
pub const LOGOS_SCHEMA_COMMITMENT_COMMITMENT_MODEL_LITERAL: &CStr =
    c"logos.commitment-model.2026-10";
/// `LOGOS_SCHEMA_COMMITMENT_HASH_PROFILE_LITERAL`
pub const LOGOS_SCHEMA_COMMITMENT_HASH_PROFILE_LITERAL: &CStr =
    c"logos.hash-profile.2026-08.choice-index";
/// `LOGOS_SCHEMA_COMMITMENT_HASH_SUITE_LITERAL`
pub const LOGOS_SCHEMA_COMMITMENT_HASH_SUITE_LITERAL: &CStr = c"logos.hash-suite.blake3-256";

/// `logos_bstr_size_1_4096_t`
pub type LogosBstrSize1_4096 = *const u8;

/// `logos_error_detail_t` (`struct logos_bstr_error_detail`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LogosErrorDetail {
    pub data: LogosBstrSize1_4096,
    pub len: usize,
}

/// `logos_invalid_params_reason_kind_t`
pub type LogosInvalidParamsReasonKind = u32;
/// `LOGOS_INVALID_PARAMS_REASON_ARM_0`
pub const LOGOS_INVALID_PARAMS_REASON_ARM_0: LogosInvalidParamsReasonKind = 0;
/// `LOGOS_INVALID_PARAMS_REASON_ARM_1`
pub const LOGOS_INVALID_PARAMS_REASON_ARM_1: LogosInvalidParamsReasonKind = 1;
/// `LOGOS_INVALID_PARAMS_REASON_ARM_2`
pub const LOGOS_INVALID_PARAMS_REASON_ARM_2: LogosInvalidParamsReasonKind = 2;
/// `LOGOS_INVALID_PARAMS_REASON_ARM_3`
pub const LOGOS_INVALID_PARAMS_REASON_ARM_3: LogosInvalidParamsReasonKind = 3;

/// `logos_invalid_params_reason_t`
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LogosInvalidParamsReason {
    pub kind: LogosInvalidParamsReasonKind,
}

/// `logos_invalid_params_path_segment_kind_t`
pub type LogosInvalidParamsPathSegmentKind = u32;
/// `LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_0` (a text key)
pub const LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_0: LogosInvalidParamsPathSegmentKind = 0;
/// `LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_1` (an index)
pub const LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_1: LogosInvalidParamsPathSegmentKind = 1;

/// The anonymous `value` union of `logos_invalid_params_path_segment_t`.
#[repr(C)]
#[derive(Clone, Copy)]
pub union LogosInvalidParamsPathSegmentValue {
    pub arm_0: *const c_char,
    pub arm_1: u64,
}

impl std::fmt::Debug for LogosInvalidParamsPathSegmentValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LogosInvalidParamsPathSegmentValue { .. }")
    }
}

/// `logos_invalid_params_path_segment_t`
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LogosInvalidParamsPathSegment {
    pub kind: LogosInvalidParamsPathSegmentKind,
    pub value: LogosInvalidParamsPathSegmentValue,
}

/// `logos_invalid_params_detail_t`
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LogosInvalidParamsDetail {
    pub has_path: bool,
    pub path: *const LogosInvalidParamsPathSegment,
    pub path_count: usize,
    pub reason: LogosInvalidParamsReason,
}

/// `logos_schema_commitment_t`
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LogosSchemaCommitment {
    pub commitment_model: *const c_char,
    pub hash_profile: *const c_char,
    pub hash_suite: *const c_char,
    pub schema_root: [u8; 32],
}

// -- Result type --------------------------------------------------------------------------------

/// `LOGOS_ERROR_MESSAGE_MAX_LEN`
pub const LOGOS_ERROR_MESSAGE_MAX_LEN: usize = 512;
/// `LOGOS_ERROR_DETAIL_MAX_LEN`
pub const LOGOS_ERROR_DETAIL_MAX_LEN: usize = 4096;

/// `logos_result_t`
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LogosResult {
    pub code: LogosErrorCode,
    /// Human-readable; may be null.
    pub message: *const c_char,
    /// Optional encoded detail; may be null.
    pub detail: *const u8,
    pub detail_len: usize,
}

impl LogosResult {
    /// `LOGOS_OK` with no message and no detail.
    pub const OK: LogosResult = LogosResult {
        code: LOGOS_OK,
        message: std::ptr::null(),
        detail: std::ptr::null(),
        detail_len: 0,
    };
}

// -- Response ownership -------------------------------------------------------------------------

/// `logos_response_owner_t` [SPEC INTERFACE §2.7.1].
#[repr(C)]
#[derive(Debug)]
pub struct LogosResponseOwner {
    pub state: *mut c_void,
    pub release: Option<unsafe extern "C" fn(state: *mut c_void)>,
}

impl LogosResponseOwner {
    /// The empty owner: both members null.
    pub const EMPTY: LogosResponseOwner =
        LogosResponseOwner { state: std::ptr::null_mut(), release: None };

    /// Whether this is the empty owner.
    pub fn is_empty(&self) -> bool {
        self.release.is_none() && self.state.is_null()
    }

    /// `logos_response_owner_clear`: resets the owner, then runs the previous release, if any.
    /// Clearing a cleared owner performs no release.
    ///
    /// # Safety
    ///
    /// The owner must hold an ownership right the caller has not given up: its release must still
    /// be valid to run on its state, once (IF §2.7.1).
    pub unsafe fn clear(&mut self) {
        let previous = std::mem::replace(self, LogosResponseOwner::EMPTY);
        if let Some(release) = previous.release {
            // SAFETY: the caller holds the owner's right to release, per this function's contract.
            unsafe { release(previous.state) };
        }
    }
}

// -- Module initialization and per-instance context ---------------------------------------------

/// An opaque C type: never constructed, dereferenced or sized on the Rust side.
macro_rules! opaque {
    ($(#[$m:meta])* $name:ident) => {
        $(#[$m])*
        #[repr(C)]
        pub struct $name {
            _private: [u8; 0],
            _marker: PhantomData<(*mut u8, PhantomPinned)>,
        }
        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(stringify!($name))
            }
        }
    };
}

opaque!(
    /// `logos_module_context_t`: module-owned state for one instance. ABI callers never
    /// dereference or free it.
    LogosModuleContext
);

/// `LOGOS_ASYNC_CALL_ABI_VERSION`
pub const LOGOS_ASYNC_CALL_ABI_VERSION: u32 = 1;
/// `LOGOS_ASYNC_PROVIDER_ABI_VERSION`
pub const LOGOS_ASYNC_PROVIDER_ABI_VERSION: u32 = 1;
/// `LOGOS_INVOCATION_CONTEXT_ABI_VERSION`
pub const LOGOS_INVOCATION_CONTEXT_ABI_VERSION: u32 = 1;
/// `LOGOS_CALLER_MODULE`
pub const LOGOS_CALLER_MODULE: u32 = 1;
/// `LOGOS_CALLER_SYSTEM_SERVICE`
pub const LOGOS_CALLER_SYSTEM_SERVICE: u32 = 2;

/// `logos_utf8_view_t`
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LogosUtf8View {
    pub data: *const u8,
    pub len: usize,
}

/// `logos_caller_view_t`
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LogosCallerView {
    pub kind: u32,
    pub runtime_instance_id: LogosUtf8View,
    pub module_instance_id: LogosUtf8View,
}

/// `logos_invocation_context_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosInvocationContext {
    pub vtable: *const LogosInvocationContextVtable,
    pub state: *mut c_void,
}

/// `logos_invocation_context_vtable_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosInvocationContextVtable {
    pub abi_version: u32,
    pub struct_size: usize,
    pub caller: Option<
        unsafe extern "C" fn(
            invocation: *const LogosInvocationContext,
            out_caller: *mut LogosCallerView,
        ) -> LogosResult,
    >,
    pub is_cancelled:
        Option<unsafe extern "C" fn(invocation: *const LogosInvocationContext) -> bool>,
    pub publish: Option<
        unsafe extern "C" fn(
            invocation: *const LogosInvocationContext,
            event_name: *const c_char,
            cbor_data: *const u8,
            cbor_data_len: usize,
        ) -> LogosResult,
    >,
}

/// `logos_invocation_access_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosInvocationAccess {
    pub state: *mut c_void,
    pub current: Option<unsafe extern "C" fn(state: *mut c_void) -> *const LogosInvocationContext>,
}

/// `logos_async_complete_fn`
pub type LogosAsyncCompleteFn = unsafe extern "C" fn(
    user_data: *mut c_void,
    result: LogosResult,
    response_cbor: *const u8,
    response_cbor_len: usize,
    owner: LogosResponseOwner,
);

/// `logos_async_options_t`
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LogosAsyncOptions {
    pub abi_version: u32,
    pub struct_size: usize,
    pub has_timeout: bool,
    pub timeout_ms: u64,
}

/// `logos_async_callbacks_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosAsyncCallbacks {
    pub abi_version: u32,
    pub struct_size: usize,
    pub complete: Option<LogosAsyncCompleteFn>,
    pub user_data: *mut c_void,
}

/// `logos_async_call_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosAsyncCall {
    pub vtable: *const LogosAsyncCallVtable,
    pub state: *mut c_void,
}

/// `logos_async_call_vtable_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosAsyncCallVtable {
    pub abi_version: u32,
    pub struct_size: usize,
    pub submit: Option<unsafe extern "C" fn(call: *mut LogosAsyncCall)>,
    pub cancel: Option<unsafe extern "C" fn(call: *mut LogosAsyncCall)>,
    pub release: Option<unsafe extern "C" fn(call: *mut LogosAsyncCall)>,
}

/// `logos_provider_invocation_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosProviderInvocation {
    pub abi_version: u32,
    pub struct_size: usize,
    pub method: *const c_char,
    pub params_cbor: *const u8,
    pub params_cbor_len: usize,
    pub context: *const LogosInvocationContext,
    pub complete: Option<
        unsafe extern "C" fn(
            invocation: *mut LogosProviderInvocation,
            result: LogosResult,
            response_cbor: *const u8,
            response_cbor_len: usize,
            owner: LogosResponseOwner,
        ),
    >,
    pub execution_release: Option<unsafe extern "C" fn(invocation: *mut LogosProviderInvocation)>,
}

/// `logos_async_provider_api_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosAsyncProviderApi {
    pub abi_version: u32,
    pub struct_size: usize,
    pub submit: Option<
        unsafe extern "C" fn(
            module: *mut LogosModuleContext,
            invocation: *mut LogosProviderInvocation,
        ),
    >,
    pub request_cancel: Option<
        unsafe extern "C" fn(
            module: *mut LogosModuleContext,
            invocation: *mut LogosProviderInvocation,
        ),
    >,
}

/// `LOGOS_MODULE_INIT_ABI_VERSION`
pub const LOGOS_MODULE_INIT_ABI_VERSION: u32 = 3;

/// `logos_publish_fn`
pub type LogosPublishFn = unsafe extern "C" fn(
    user_data: *mut c_void,
    event_name: *const c_char,
    cbor_data: *const u8,
    cbor_data_len: usize,
) -> LogosErrorCode;

/// `logos_module_init_input_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosModuleInitInput {
    pub abi_version: u32,
    pub struct_size: usize,
    pub runtime_control: *const LogosRuntimeControlBinding,
    pub publish_user_data: *mut c_void,
    pub publish: Option<LogosPublishFn>,
    pub state_dir: *const c_char,
    pub configuration_cbor: *const u8,
    pub configuration_cbor_len: usize,
    pub invocation_access: LogosInvocationAccess,
}

// -- Runtime Control binding and route handle ---------------------------------------------------

/// `LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION`
pub const LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION: u32 = 3;
/// `LOGOS_ROUTE_VTABLE_ABI_VERSION`
pub const LOGOS_ROUTE_VTABLE_ABI_VERSION: u32 = 3;

/// `logos_subscription_id_t`
pub type LogosSubscriptionId = u64;

/// `logos_event_handler_t`
pub type LogosEventHandler = unsafe extern "C" fn(
    event_name: *const c_char,
    cbor_data: *const u8,
    cbor_data_len: usize,
    user_data: *mut c_void,
);

/// `logos_route_end_handler_t`
pub type LogosRouteEndHandler =
    unsafe extern "C" fn(reason: LogosErrorCode, user_data: *mut c_void);

/// `logos_subscription_end_handler_t`
pub type LogosSubscriptionEndHandler = unsafe extern "C" fn(
    subscription_id: LogosSubscriptionId,
    reason: LogosErrorCode,
    user_data: *mut c_void,
);

/// `logos_runtime_control_binding_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosRuntimeControlBinding {
    pub vtable: *const LogosRuntimeControlVtable,
    pub state: *mut c_void,
}

/// `logos_route_handle_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosRouteHandle {
    pub vtable: *const LogosRouteVtable,
    pub state: *mut c_void,
}

/// `logos_runtime_control_vtable_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosRuntimeControlVtable {
    pub abi_version: u32,
    pub struct_size: usize,
    pub call: Option<
        unsafe extern "C" fn(
            binding: *const LogosRuntimeControlBinding,
            method: *const c_char,
            params_cbor: *const u8,
            params_cbor_len: usize,
            out_response_cbor: *mut *mut u8,
            out_response_cbor_len: *mut usize,
        ) -> LogosResult,
    >,
    pub release_response: Option<
        unsafe extern "C" fn(
            binding: *const LogosRuntimeControlBinding,
            response_cbor: *mut u8,
            response_cbor_len: usize,
        ),
    >,
    pub subscribe: Option<
        unsafe extern "C" fn(
            binding: *const LogosRuntimeControlBinding,
            event_name: *const c_char,
            handler: Option<LogosEventHandler>,
            user_data: *mut c_void,
            out_subscription_id: *mut LogosSubscriptionId,
        ) -> LogosResult,
    >,
    pub unsubscribe: Option<
        unsafe extern "C" fn(
            binding: *const LogosRuntimeControlBinding,
            subscription_id: LogosSubscriptionId,
        ) -> LogosResult,
    >,
    pub materialize_route: Option<
        unsafe extern "C" fn(
            binding: *const LogosRuntimeControlBinding,
            route_id: *const c_char,
            expected_contract_root: *const [u8; 32],
            schema_cbor: *const u8,
            schema_cbor_len: usize,
            out_route: *mut LogosRouteHandle,
        ) -> LogosResult,
    >,
    pub connect_remote: Option<
        unsafe extern "C" fn(
            binding: *const LogosRuntimeControlBinding,
            endpoint_cbor: *const u8,
            endpoint_cbor_len: usize,
            expected_contract_root: *const [u8; 32],
            out_binding: *mut LogosRuntimeControlBinding,
        ) -> LogosResult,
    >,
    pub release: Option<unsafe extern "C" fn(binding: *mut LogosRuntimeControlBinding)>,
    pub prepare_call: Option<
        unsafe extern "C" fn(
            binding: *const LogosRuntimeControlBinding,
            method: *const c_char,
            params_cbor: *const u8,
            params_cbor_len: usize,
            options: *const LogosAsyncOptions,
            callbacks: *const LogosAsyncCallbacks,
            out_call: *mut LogosAsyncCall,
        ) -> LogosResult,
    >,
    pub observe_subscription_end: Option<
        unsafe extern "C" fn(
            binding: *const LogosRuntimeControlBinding,
            handler: Option<LogosSubscriptionEndHandler>,
            user_data: *mut c_void,
        ) -> LogosResult,
    >,
}

/// `logos_route_vtable_t`
#[repr(C)]
#[derive(Debug)]
pub struct LogosRouteVtable {
    pub abi_version: u32,
    pub struct_size: usize,
    pub call: Option<
        unsafe extern "C" fn(
            route: *mut LogosRouteHandle,
            method: *const c_char,
            params_cbor: *const u8,
            params_cbor_len: usize,
            out_response_cbor: *mut *mut u8,
            out_response_cbor_len: *mut usize,
        ) -> LogosResult,
    >,
    pub release_response: Option<
        unsafe extern "C" fn(
            route: *mut LogosRouteHandle,
            response_cbor: *mut u8,
            response_cbor_len: usize,
        ),
    >,
    pub subscribe: Option<
        unsafe extern "C" fn(
            route: *mut LogosRouteHandle,
            event_name: *const c_char,
            handler: Option<LogosEventHandler>,
            user_data: *mut c_void,
            out_subscription_id: *mut LogosSubscriptionId,
        ) -> LogosResult,
    >,
    pub unsubscribe: Option<
        unsafe extern "C" fn(
            route: *mut LogosRouteHandle,
            subscription_id: LogosSubscriptionId,
        ) -> LogosResult,
    >,
    pub release: Option<unsafe extern "C" fn(route: *mut LogosRouteHandle)>,
    pub prepare_call: Option<
        unsafe extern "C" fn(
            route: *mut LogosRouteHandle,
            method: *const c_char,
            params_cbor: *const u8,
            params_cbor_len: usize,
            options: *const LogosAsyncOptions,
            callbacks: *const LogosAsyncCallbacks,
            out_call: *mut LogosAsyncCall,
        ) -> LogosResult,
    >,
    pub observe_end: Option<
        unsafe extern "C" fn(
            route: *mut LogosRouteHandle,
            handler: Option<LogosRouteEndHandler>,
            user_data: *mut c_void,
        ) -> LogosResult,
    >,
    pub observe_subscription_end: Option<
        unsafe extern "C" fn(
            route: *mut LogosRouteHandle,
            handler: Option<LogosSubscriptionEndHandler>,
            user_data: *mut c_void,
        ) -> LogosResult,
    >,
}

/// The C names of `logos_types.h`, as aliases of the types above: what a rendered contract's C
/// mirror names for a type it does not declare itself (stepSDK-plan §6.4). The rendered common
/// schema has its own mirror of the common types, checked against the same header; these are
/// the ones the runtime uses.
#[allow(non_camel_case_types)]
pub mod c {
    /// `logos_error_code_t`.
    pub type logos_error_code_t = super::LogosErrorCode;
    /// `logos_bstr_size_0_t`.
    pub type logos_bstr_size_0_t = super::LogosBstrSize0;
    /// `logos_tuple_size_0_t`.
    pub type logos_tuple_size_0_t = super::LogosTupleSize0;
    /// `logos_bstr_size_1_4096_t`.
    pub type logos_bstr_size_1_4096_t = super::LogosBstrSize1_4096;
    /// `logos_error_detail_t`.
    pub type logos_error_detail_t = super::LogosErrorDetail;
    /// `logos_invalid_params_reason_kind_t`.
    pub type logos_invalid_params_reason_kind_t = super::LogosInvalidParamsReasonKind;
    /// `logos_invalid_params_reason_t`.
    pub type logos_invalid_params_reason_t = super::LogosInvalidParamsReason;
    /// `logos_invalid_params_path_segment_kind_t`.
    pub type logos_invalid_params_path_segment_kind_t = super::LogosInvalidParamsPathSegmentKind;
    /// `logos_invalid_params_path_segment_t`.
    pub type logos_invalid_params_path_segment_t = super::LogosInvalidParamsPathSegment;
    /// `logos_invalid_params_detail_t`.
    pub type logos_invalid_params_detail_t = super::LogosInvalidParamsDetail;
    /// `logos_schema_commitment_t`.
    pub type logos_schema_commitment_t = super::LogosSchemaCommitment;
    /// `logos_result_t`.
    pub type logos_result_t = super::LogosResult;
    /// `logos_response_owner_t`.
    pub type logos_response_owner_t = super::LogosResponseOwner;
    /// `logos_utf8_view_t`.
    pub type logos_utf8_view_t = super::LogosUtf8View;
    /// `logos_caller_view_t`.
    pub type logos_caller_view_t = super::LogosCallerView;
    /// `logos_module_context_t`.
    pub type logos_module_context_t = super::LogosModuleContext;
    /// `logos_invocation_context_t`.
    pub type logos_invocation_context_t = super::LogosInvocationContext;
    /// `logos_invocation_context_vtable_t`.
    pub type logos_invocation_context_vtable_t = super::LogosInvocationContextVtable;
    /// `logos_invocation_access_t`.
    pub type logos_invocation_access_t = super::LogosInvocationAccess;
    /// `logos_async_complete_fn`.
    pub type logos_async_complete_fn = super::LogosAsyncCompleteFn;
    /// `logos_async_options_t`.
    pub type logos_async_options_t = super::LogosAsyncOptions;
    /// `logos_async_callbacks_t`.
    pub type logos_async_callbacks_t = super::LogosAsyncCallbacks;
    /// `logos_async_call_t`.
    pub type logos_async_call_t = super::LogosAsyncCall;
    /// `logos_async_call_vtable_t`.
    pub type logos_async_call_vtable_t = super::LogosAsyncCallVtable;
    /// `logos_provider_invocation_t`.
    pub type logos_provider_invocation_t = super::LogosProviderInvocation;
    /// `logos_async_provider_api_t`.
    pub type logos_async_provider_api_t = super::LogosAsyncProviderApi;
    /// `logos_publish_fn`.
    pub type logos_publish_fn = super::LogosPublishFn;
    /// `logos_module_init_input_t`.
    pub type logos_module_init_input_t = super::LogosModuleInitInput;
    /// `logos_subscription_id_t`.
    pub type logos_subscription_id_t = super::LogosSubscriptionId;
    /// `logos_event_handler_t`.
    pub type logos_event_handler_t = super::LogosEventHandler;
    /// `logos_route_end_handler_t`.
    pub type logos_route_end_handler_t = super::LogosRouteEndHandler;
    /// `logos_subscription_end_handler_t`.
    pub type logos_subscription_end_handler_t = super::LogosSubscriptionEndHandler;
    /// `logos_runtime_control_binding_t`.
    pub type logos_runtime_control_binding_t = super::LogosRuntimeControlBinding;
    /// `logos_route_handle_t`.
    pub type logos_route_handle_t = super::LogosRouteHandle;
    /// `logos_runtime_control_vtable_t`.
    pub type logos_runtime_control_vtable_t = super::LogosRuntimeControlVtable;
    /// `logos_route_vtable_t`.
    pub type logos_route_vtable_t = super::LogosRouteVtable;
}
