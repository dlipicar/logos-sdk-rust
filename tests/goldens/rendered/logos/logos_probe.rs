// logos_probe.rs: the Rust side of the logos layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of logos_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::logos_types as t__;
use ::logos_sdk as sdk__;

fn w__(o: &mut ::std::string::String, line: ::std::string::String) {
    o.push_str(&line);
    o.push('\n');
}

/// The figures the C probe prints, in its order.
#[rustfmt::skip]
pub fn layout() -> ::std::string::String {
    use ::core::mem::{align_of, offset_of, size_of};
    let mut o__ = ::std::string::String::new();
    w__(&mut o__, format!("typedef {} {} {}", "logos_bstr_size_1_4096_t", size_of::<t__::C::logos_bstr_size_1_4096_t>(), align_of::<t__::C::logos_bstr_size_1_4096_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_error_code_t", size_of::<t__::C::logos_error_code_t>(), align_of::<t__::C::logos_error_code_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_OK", t__::C::LOGOS_OK));
    w__(&mut o__, format!("case {} {}", "LOGOS_ERR_METHOD_NOT_FOUND", t__::C::LOGOS_ERR_METHOD_NOT_FOUND));
    w__(&mut o__, format!("case {} {}", "LOGOS_ERR_INVALID_PARAMS", t__::C::LOGOS_ERR_INVALID_PARAMS));
    w__(&mut o__, format!("case {} {}", "LOGOS_ERR_MODULE", t__::C::LOGOS_ERR_MODULE));
    w__(&mut o__, format!("case {} {}", "LOGOS_ERR_NOT_AUTHORISED", t__::C::LOGOS_ERR_NOT_AUTHORISED));
    w__(&mut o__, format!("case {} {}", "LOGOS_ERR_TRANSPORT", t__::C::LOGOS_ERR_TRANSPORT));
    w__(&mut o__, format!("case {} {}", "LOGOS_ERR_TIMEOUT", t__::C::LOGOS_ERR_TIMEOUT));
    w__(&mut o__, format!("case {} {}", "LOGOS_ERR_VERSION_MISMATCH", t__::C::LOGOS_ERR_VERSION_MISMATCH));
    w__(&mut o__, format!("case {} {}", "LOGOS_ERR_NOT_READY", t__::C::LOGOS_ERR_NOT_READY));
    w__(&mut o__, format!("case {} {}", "LOGOS_ERR_CANCELLED", t__::C::LOGOS_ERR_CANCELLED));
    w__(&mut o__, format!("struct {} {} {}", "logos_error_detail_t", size_of::<t__::C::logos_error_detail_t>(), align_of::<t__::C::logos_error_detail_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_error_detail_t", "data", offset_of!(t__::C::logos_error_detail_t, data), size_of::<t__::C::logos_bstr_size_1_4096_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_error_detail_t", "len", offset_of!(t__::C::logos_error_detail_t, len), size_of::<usize>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_invalid_params_path_segment_kind_t", size_of::<t__::C::logos_invalid_params_path_segment_kind_t>(), align_of::<t__::C::logos_invalid_params_path_segment_kind_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_0", t__::C::LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_0));
    w__(&mut o__, format!("case {} {}", "LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_1", t__::C::LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_1));
    w__(&mut o__, format!("struct {} {} {}", "logos_invalid_params_path_segment_t", size_of::<t__::C::logos_invalid_params_path_segment_t>(), align_of::<t__::C::logos_invalid_params_path_segment_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_invalid_params_path_segment_t", "kind", offset_of!(t__::C::logos_invalid_params_path_segment_t, kind), size_of::<t__::C::logos_invalid_params_path_segment_kind_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_invalid_params_path_segment_t", "value", offset_of!(t__::C::logos_invalid_params_path_segment_t, value), size_of::<t__::C::logos_invalid_params_path_segment_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_invalid_params_path_segment_t", "arm_0", offset_of!(t__::C::logos_invalid_params_path_segment_t, value) + offset_of!(t__::C::logos_invalid_params_path_segment_t_value, arm_0), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_invalid_params_path_segment_t", "arm_1", offset_of!(t__::C::logos_invalid_params_path_segment_t, value) + offset_of!(t__::C::logos_invalid_params_path_segment_t_value, arm_1), size_of::<u64>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_invalid_params_reason_kind_t", size_of::<t__::C::logos_invalid_params_reason_kind_t>(), align_of::<t__::C::logos_invalid_params_reason_kind_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_INVALID_PARAMS_REASON_ARM_0", t__::C::LOGOS_INVALID_PARAMS_REASON_ARM_0));
    w__(&mut o__, format!("case {} {}", "LOGOS_INVALID_PARAMS_REASON_ARM_1", t__::C::LOGOS_INVALID_PARAMS_REASON_ARM_1));
    w__(&mut o__, format!("case {} {}", "LOGOS_INVALID_PARAMS_REASON_ARM_2", t__::C::LOGOS_INVALID_PARAMS_REASON_ARM_2));
    w__(&mut o__, format!("case {} {}", "LOGOS_INVALID_PARAMS_REASON_ARM_3", t__::C::LOGOS_INVALID_PARAMS_REASON_ARM_3));
    w__(&mut o__, format!("struct {} {} {}", "logos_invalid_params_reason_t", size_of::<t__::C::logos_invalid_params_reason_t>(), align_of::<t__::C::logos_invalid_params_reason_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_invalid_params_reason_t", "kind", offset_of!(t__::C::logos_invalid_params_reason_t, kind), size_of::<t__::C::logos_invalid_params_reason_kind_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_schema_commitment_t", size_of::<t__::C::logos_schema_commitment_t>(), align_of::<t__::C::logos_schema_commitment_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_schema_commitment_t", "commitment_model", offset_of!(t__::C::logos_schema_commitment_t, commitment_model), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_schema_commitment_t", "hash_profile", offset_of!(t__::C::logos_schema_commitment_t, hash_profile), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_schema_commitment_t", "hash_suite", offset_of!(t__::C::logos_schema_commitment_t, hash_suite), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_schema_commitment_t", "schema_root", offset_of!(t__::C::logos_schema_commitment_t, schema_root), size_of::<[u8; 32]>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_invalid_params_detail_t", size_of::<t__::C::logos_invalid_params_detail_t>(), align_of::<t__::C::logos_invalid_params_detail_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_invalid_params_detail_t", "has_path", offset_of!(t__::C::logos_invalid_params_detail_t, has_path), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_invalid_params_detail_t", "path", offset_of!(t__::C::logos_invalid_params_detail_t, path), size_of::<*const t__::C::logos_invalid_params_path_segment_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_invalid_params_detail_t", "path_count", offset_of!(t__::C::logos_invalid_params_detail_t, path_count), size_of::<usize>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_invalid_params_detail_t", "reason", offset_of!(t__::C::logos_invalid_params_detail_t, reason), size_of::<t__::C::logos_invalid_params_reason_t>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("logos.error_code", &t__::logos::S__ErrorCode, sdk__::typed::round_trip::<t__::logos::ErrorCode>),
    ("logos.error_detail", &t__::logos::S__ErrorDetail, sdk__::typed::round_trip::<t__::logos::ErrorDetail>),
    ("logos.invalid_params_detail", &t__::logos::S__InvalidParamsDetail, sdk__::typed::round_trip::<t__::logos::InvalidParamsDetail>),
    ("logos.invalid_params_path_segment", &t__::logos::S__InvalidParamsPathSegment, sdk__::typed::round_trip::<t__::logos::InvalidParamsPathSegment>),
    ("logos.invalid_params_reason", &t__::logos::S__InvalidParamsReason, sdk__::typed::round_trip::<t__::logos::InvalidParamsReason>),
    ("logos.schema_commitment", &t__::logos::S__SchemaCommitment, sdk__::typed::round_trip::<t__::logos::SchemaCommitment>),
    ("logos.schema_request", &t__::logos::S__SchemaRequest, sdk__::typed::round_trip::<t__::logos::SchemaRequest>),
    ("logos.schema_response", &t__::logos::S__SchemaResponse, sdk__::typed::round_trip::<t__::logos::SchemaResponse>),
];
