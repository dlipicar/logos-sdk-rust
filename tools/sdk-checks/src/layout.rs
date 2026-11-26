//! The layout leg (stepSDK-plan §2.2, §6.4): Rust's mirrors of `logos_types.h` against the C
//! compiler of the target.
//!
//! `layout-c` writes a C program from Rust's own `size_of`, `align_of`, `offset_of!` and
//! constants. Each figure is a `_Static_assert` against the header, so the program compiles only
//! when they all agree, and its `main` prints the C compiler's figures, which `layout-rust`
//! prints from Rust's side for a plain diff. `layout-coverage` checks that every type and macro
//! name in the header is among those checked, so a member or constant Rust lacks cannot pass
//! unseen (a missing member also changes the size).

use logos_sdk::abi::*;
use logos_sdk::failure::{ErrorCode, InvalidParamsReason};
use std::collections::BTreeSet;
use std::mem::offset_of;

/// One figure: a label, the C expression, Rust's value.
struct Check {
    label: String,
    c_expr: String,
    rust: usize,
}

fn check(label: impl Into<String>, c_expr: impl Into<String>, rust: usize) -> Check {
    Check { label: label.into(), c_expr: c_expr.into(), rust }
}

/// A struct's size, alignment and every member's offset.
macro_rules! layout {
    ($out:ident, $rust:ty, $c:literal, [$($f:ident),* $(,)?]) => {{
        $out.push(check(concat!($c, " size"), concat!("sizeof(", $c, ")"), size_of::<$rust>()));
        $out.push(check(concat!($c, " align"), concat!("_Alignof(", $c, ")"), align_of::<$rust>()));
        $(
            $out.push(check(
                concat!($c, ".", stringify!($f)),
                concat!("offsetof(", $c, ", ", stringify!($f), ")"),
                offset_of!($rust, $f),
            ));
        )*
    }};
}

/// A scalar or pointer typedef's size and alignment.
macro_rules! scalar {
    ($out:ident, $rust:ty, $c:literal) => {{
        $out.push(check(concat!($c, " size"), concat!("sizeof(", $c, ")"), size_of::<$rust>()));
        $out.push(check(concat!($c, " align"), concat!("_Alignof(", $c, ")"), align_of::<$rust>()));
    }};
}

fn checks() -> Vec<Check> {
    let mut c = Vec::new();
    // Scalar and function-pointer typedefs.
    scalar!(c, LogosErrorCode, "logos_error_code_t");
    scalar!(c, LogosBstrSize1_4096, "logos_bstr_size_1_4096_t");
    scalar!(c, LogosInvalidParamsReasonKind, "logos_invalid_params_reason_kind_t");
    scalar!(c, LogosInvalidParamsPathSegmentKind, "logos_invalid_params_path_segment_kind_t");
    scalar!(c, LogosSubscriptionId, "logos_subscription_id_t");
    scalar!(c, Option<LogosAsyncCompleteFn>, "logos_async_complete_fn");
    scalar!(c, Option<LogosPublishFn>, "logos_publish_fn");
    scalar!(c, Option<LogosEventHandler>, "logos_event_handler_t");
    scalar!(c, Option<LogosRouteEndHandler>, "logos_route_end_handler_t");
    scalar!(c, Option<LogosSubscriptionEndHandler>, "logos_subscription_end_handler_t");
    // Common schema value types.
    layout!(c, LogosBstrSize0, "logos_bstr_size_0_t", [_empty]);
    layout!(c, LogosTupleSize0, "logos_tuple_size_0_t", [_empty]);
    layout!(c, LogosErrorDetail, "logos_error_detail_t", [data, len]);
    layout!(c, LogosInvalidParamsReason, "logos_invalid_params_reason_t", [kind]);
    layout!(c, LogosInvalidParamsPathSegment, "logos_invalid_params_path_segment_t", [kind, value]);
    // The anonymous union: its size, and its arms at its start.
    let seg = "logos_invalid_params_path_segment_t";
    c.push(check(
        format!("{seg}.value size"),
        format!("sizeof((({seg}*)0)->value)"),
        size_of::<LogosInvalidParamsPathSegmentValue>(),
    ));
    for arm in ["arm_0", "arm_1"] {
        c.push(check(
            format!("{seg}.value.{arm}"),
            format!("offsetof({seg}, value.{arm})"),
            offset_of!(LogosInvalidParamsPathSegment, value),
        ));
    }
    layout!(
        c,
        LogosInvalidParamsDetail,
        "logos_invalid_params_detail_t",
        [has_path, path, path_count, reason]
    );
    layout!(
        c,
        LogosSchemaCommitment,
        "logos_schema_commitment_t",
        [commitment_model, hash_profile, hash_suite, schema_root]
    );
    // Results and owners.
    layout!(c, LogosResult, "logos_result_t", [code, message, detail, detail_len]);
    layout!(c, LogosResponseOwner, "logos_response_owner_t", [state, release]);
    // Initialization, invocation context and asynchronous calls.
    layout!(c, LogosUtf8View, "logos_utf8_view_t", [data, len]);
    layout!(
        c,
        LogosCallerView,
        "logos_caller_view_t",
        [kind, runtime_instance_id, module_instance_id]
    );
    layout!(c, LogosInvocationContext, "logos_invocation_context_t", [vtable, state]);
    layout!(
        c,
        LogosInvocationContextVtable,
        "logos_invocation_context_vtable_t",
        [abi_version, struct_size, caller, is_cancelled, publish]
    );
    layout!(c, LogosInvocationAccess, "logos_invocation_access_t", [state, current]);
    layout!(
        c,
        LogosAsyncOptions,
        "logos_async_options_t",
        [abi_version, struct_size, has_timeout, timeout_ms]
    );
    layout!(
        c,
        LogosAsyncCallbacks,
        "logos_async_callbacks_t",
        [abi_version, struct_size, complete, user_data]
    );
    layout!(c, LogosAsyncCall, "logos_async_call_t", [vtable, state]);
    layout!(
        c,
        LogosAsyncCallVtable,
        "logos_async_call_vtable_t",
        [abi_version, struct_size, submit, cancel, release]
    );
    layout!(
        c,
        LogosProviderInvocation,
        "logos_provider_invocation_t",
        [
            abi_version,
            struct_size,
            method,
            params_cbor,
            params_cbor_len,
            context,
            complete,
            execution_release
        ]
    );
    layout!(
        c,
        LogosAsyncProviderApi,
        "logos_async_provider_api_t",
        [abi_version, struct_size, submit, request_cancel]
    );
    layout!(
        c,
        LogosModuleInitInput,
        "logos_module_init_input_t",
        [
            abi_version,
            struct_size,
            runtime_control,
            publish_user_data,
            publish,
            state_dir,
            configuration_cbor,
            configuration_cbor_len,
            invocation_access
        ]
    );
    // Runtime Control and routes.
    layout!(c, LogosRuntimeControlBinding, "logos_runtime_control_binding_t", [vtable, state]);
    layout!(c, LogosRouteHandle, "logos_route_handle_t", [vtable, state]);
    layout!(
        c,
        LogosRuntimeControlVtable,
        "logos_runtime_control_vtable_t",
        [
            abi_version,
            struct_size,
            call,
            release_response,
            subscribe,
            unsubscribe,
            materialize_route,
            connect_remote,
            release,
            prepare_call,
            observe_subscription_end
        ]
    );
    layout!(
        c,
        LogosRouteVtable,
        "logos_route_vtable_t",
        [
            abi_version,
            struct_size,
            call,
            release_response,
            subscribe,
            unsubscribe,
            release,
            prepare_call,
            observe_end,
            observe_subscription_end
        ]
    );
    // Integer constants.
    let ints: [(&str, usize); 17] = [
        ("LOGOS_C_MAPPING_REVISION", LOGOS_C_MAPPING_REVISION as usize),
        ("LOGOS_ERROR_MESSAGE_MAX_LEN", LOGOS_ERROR_MESSAGE_MAX_LEN),
        ("LOGOS_ERROR_DETAIL_MAX_LEN", LOGOS_ERROR_DETAIL_MAX_LEN),
        ("LOGOS_ASYNC_CALL_ABI_VERSION", LOGOS_ASYNC_CALL_ABI_VERSION as usize),
        ("LOGOS_ASYNC_PROVIDER_ABI_VERSION", LOGOS_ASYNC_PROVIDER_ABI_VERSION as usize),
        ("LOGOS_INVOCATION_CONTEXT_ABI_VERSION", LOGOS_INVOCATION_CONTEXT_ABI_VERSION as usize),
        ("LOGOS_CALLER_MODULE", LOGOS_CALLER_MODULE as usize),
        ("LOGOS_CALLER_SYSTEM_SERVICE", LOGOS_CALLER_SYSTEM_SERVICE as usize),
        ("LOGOS_MODULE_INIT_ABI_VERSION", LOGOS_MODULE_INIT_ABI_VERSION as usize),
        (
            "LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION",
            LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION as usize,
        ),
        ("LOGOS_ROUTE_VTABLE_ABI_VERSION", LOGOS_ROUTE_VTABLE_ABI_VERSION as usize),
        ("LOGOS_INVALID_PARAMS_REASON_ARM_0", LOGOS_INVALID_PARAMS_REASON_ARM_0 as usize),
        ("LOGOS_INVALID_PARAMS_REASON_ARM_1", LOGOS_INVALID_PARAMS_REASON_ARM_1 as usize),
        ("LOGOS_INVALID_PARAMS_REASON_ARM_2", LOGOS_INVALID_PARAMS_REASON_ARM_2 as usize),
        ("LOGOS_INVALID_PARAMS_REASON_ARM_3", LOGOS_INVALID_PARAMS_REASON_ARM_3 as usize),
        (
            "LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_0",
            LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_0 as usize,
        ),
        (
            "LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_1",
            LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_1 as usize,
        ),
    ];
    for (name, v) in ints {
        c.push(check(name, format!("(size_t)({name})"), v));
    }
    for code in ErrorCode::ALL {
        c.push(check(code.c_name(), format!("(size_t)({})", code.c_name()), code.raw().0 as usize));
    }
    // The reasons' arm order, as `failure` maps them.
    for r in InvalidParamsReason::ARMS {
        let arm = format!("LOGOS_INVALID_PARAMS_REASON_ARM_{}", r.c_kind());
        c.push(check(
            format!("{arm} is {}", r.as_str()),
            format!("(size_t)({arm})"),
            r.c_kind() as usize,
        ));
    }
    c
}

/// The string literal macros and Rust's values.
fn literals() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = [
        ("LOGOS_INVALID_PARAMS_REASON_ARM_0_LITERAL", LOGOS_INVALID_PARAMS_REASON_ARM_0_LITERAL),
        ("LOGOS_INVALID_PARAMS_REASON_ARM_1_LITERAL", LOGOS_INVALID_PARAMS_REASON_ARM_1_LITERAL),
        ("LOGOS_INVALID_PARAMS_REASON_ARM_2_LITERAL", LOGOS_INVALID_PARAMS_REASON_ARM_2_LITERAL),
        ("LOGOS_INVALID_PARAMS_REASON_ARM_3_LITERAL", LOGOS_INVALID_PARAMS_REASON_ARM_3_LITERAL),
        (
            "LOGOS_SCHEMA_COMMITMENT_COMMITMENT_MODEL_LITERAL",
            LOGOS_SCHEMA_COMMITMENT_COMMITMENT_MODEL_LITERAL,
        ),
        (
            "LOGOS_SCHEMA_COMMITMENT_HASH_PROFILE_LITERAL",
            LOGOS_SCHEMA_COMMITMENT_HASH_PROFILE_LITERAL,
        ),
        ("LOGOS_SCHEMA_COMMITMENT_HASH_SUITE_LITERAL", LOGOS_SCHEMA_COMMITMENT_HASH_SUITE_LITERAL),
    ]
    .iter()
    .map(|(n, s)| (n.to_string(), s.to_str().expect("ASCII literals").to_string()))
    .collect();
    // `failure`'s reasons must be the header's arms, in order.
    for r in InvalidParamsReason::ARMS {
        v.push((
            format!("LOGOS_INVALID_PARAMS_REASON_ARM_{}_LITERAL", r.c_kind()),
            r.as_str().to_string(),
        ));
    }
    v
}

/// The `LOGOS_C_CONTEXT_*` macro names, from the identifiers' bytes.
fn context_macros() -> Vec<String> {
    [
        ("MODEL", LOGOS_C_CONTEXT_MODEL),
        ("PROFILE", LOGOS_C_CONTEXT_PROFILE),
        ("SUITE", LOGOS_C_CONTEXT_SUITE),
    ]
    .iter()
    .map(|(k, id)| format!("LOGOS_C_CONTEXT_{k}_{}", logos_sdk::cbor::hex(id.as_bytes())))
    .collect()
}

fn c_string(s: &str) -> String {
    assert!(s.bytes().all(|b| (0x20..0x7f).contains(&b) && b != b'"' && b != b'\\'));
    format!("\"{s}\"")
}

/// The C program.
pub fn c_program() -> String {
    let mut out = String::new();
    out.push_str(
        "/* Written by sdk-checks layout-c: Rust's figures for logos_types.h, which this\n",
    );
    out.push_str(
        " * C compiler checks. It compiles only if they all agree; main prints C's own. */\n",
    );
    out.push_str("#include <stddef.h>\n#include <stdio.h>\n#include <string.h>\n");
    out.push_str("#include \"logos_types.h\"\n\n");
    for m in context_macros() {
        out.push_str(&format!("#ifndef {m}\n#error \"{m} is not defined\"\n#endif\n"));
    }
    out.push('\n');
    for c in checks() {
        out.push_str(&format!(
            "_Static_assert(({}) == {}u, {});\n",
            c.c_expr,
            c.rust,
            c_string(&format!("Rust: {} is {}", c.label, c.rust))
        ));
    }
    out.push_str("\nint main(void) {\n    int failures = 0;\n");
    for c in checks() {
        out.push_str(&format!(
            "    printf(\"%s %zu\\n\", {}, (size_t)({}));\n",
            c_string(&c.label),
            c.c_expr
        ));
    }
    for (name, value) in literals() {
        out.push_str(&format!(
            "    if (strcmp({name}, {}) == 0) printf(\"%s ok\\n\", {}); else {{ printf(\"FAIL %s\\n\", {}); failures++; }}\n",
            c_string(&value),
            c_string(&format!("{name} == {value}")),
            c_string(&format!("{name} == {value}")),
        ));
    }
    for m in context_macros() {
        out.push_str(&format!("    printf(\"%s defined\\n\", {});\n", c_string(&m)));
    }
    out.push_str("    return failures != 0;\n}\n");
    out
}

/// Rust's figures, in the C program's output format.
pub fn rust_table() -> String {
    let mut out = String::new();
    for c in checks() {
        out.push_str(&format!("{} {}\n", c.label, c.rust));
    }
    for (name, value) in literals() {
        out.push_str(&format!("{name} == {value} ok\n"));
    }
    for m in context_macros() {
        out.push_str(&format!("{m} defined\n"));
    }
    out
}

/// The type and macro names of `header` that no check covers.
pub fn uncovered(header: &str) -> Vec<String> {
    let program = c_program();
    let mut names = BTreeSet::new();
    let bytes = header.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let is_ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
        if is_ident(bytes[i]) && (i == 0 || !is_ident(bytes[i - 1])) {
            let start = i;
            while i < bytes.len() && is_ident(bytes[i]) {
                i += 1;
            }
            let word = &header[start..i];
            let typed =
                word.starts_with("logos_") && (word.ends_with("_t") || word.ends_with("_fn"));
            if typed || word.starts_with("LOGOS_") {
                names.insert(word.to_string());
            }
        } else {
            i += 1;
        }
    }
    // The include guard, and the opaque context, which has no layout.
    let exempt = ["LOGOS_TYPES_H", "logos_module_context_t"];
    names
        .into_iter()
        .filter(|n| !exempt.contains(&n.as_str()))
        .filter(|n| {
            // A name counts as covered when the program names it as a whole word.
            let mut found = false;
            let mut from = 0;
            while let Some(p) = program[from..].find(n.as_str()) {
                let s = from + p;
                let e = s + n.len();
                let before = program[..s].bytes().last();
                let after = program[e..].bytes().next();
                let edge =
                    |b: Option<u8>| b.is_none_or(|b| !(b.is_ascii_alphanumeric() || b == b'_'));
                if edge(before) && edge(after) {
                    found = true;
                    break;
                }
                from = e;
            }
            !found
        })
        .collect()
}
