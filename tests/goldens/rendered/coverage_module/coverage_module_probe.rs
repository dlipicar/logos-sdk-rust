// coverage_module_probe.rs: the Rust side of the coverage_module layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of coverage_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::coverage_module_types as t__;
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
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_8_t", size_of::<t__::C::logos_tstr_size_8_t>(), align_of::<t__::C::logos_tstr_size_8_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_coverage_Flag_AR_False_t", size_of::<t__::C::logos_coverage_Flag_AR_False_t>(), align_of::<t__::C::logos_coverage_Flag_AR_False_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Flag_AR_False_t", "n", offset_of!(t__::C::logos_coverage_Flag_AR_False_t, n), size_of::<u8>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Flag_AR_False_t", "on", offset_of!(t__::C::logos_coverage_Flag_AR_False_t, on), size_of::<bool>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_coverage_Flag_AR_True_t", size_of::<t__::C::logos_coverage_Flag_AR_True_t>(), align_of::<t__::C::logos_coverage_Flag_AR_True_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Flag_AR_True_t", "n", offset_of!(t__::C::logos_coverage_Flag_AR_True_t, n), size_of::<u8>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Flag_AR_True_t", "on", offset_of!(t__::C::logos_coverage_Flag_AR_True_t, on), size_of::<bool>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_coverage_Level_KIND_t", size_of::<t__::C::logos_coverage_Level_KIND_t>(), align_of::<t__::C::logos_coverage_Level_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_coverage_Level_CASE_Neg1", t__::C::LOGOS_ARM_coverage_Level_CASE_Neg1));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_coverage_Level_CASE_Neg2", t__::C::LOGOS_ARM_coverage_Level_CASE_Neg2));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_coverage_Level_CASE_Num0", t__::C::LOGOS_ARM_coverage_Level_CASE_Num0));
    w__(&mut o__, format!("struct {} {} {}", "logos_coverage_Level_t", size_of::<t__::C::logos_coverage_Level_t>(), align_of::<t__::C::logos_coverage_Level_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Level_t", "kind", offset_of!(t__::C::logos_coverage_Level_t, kind), size_of::<t__::C::logos_coverage_Level_KIND_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_coverage_Sign_AR_Neg1_t", size_of::<t__::C::logos_coverage_Sign_AR_Neg1_t>(), align_of::<t__::C::logos_coverage_Sign_AR_Neg1_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Sign_AR_Neg1_t", "sign", offset_of!(t__::C::logos_coverage_Sign_AR_Neg1_t, sign), size_of::<i64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Sign_AR_Neg1_t", "v", offset_of!(t__::C::logos_coverage_Sign_AR_Neg1_t, v), size_of::<i16>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_coverage_Sign_AR_Num1_t", size_of::<t__::C::logos_coverage_Sign_AR_Num1_t>(), align_of::<t__::C::logos_coverage_Sign_AR_Num1_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Sign_AR_Num1_t", "sign", offset_of!(t__::C::logos_coverage_Sign_AR_Num1_t, sign), size_of::<u64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Sign_AR_Num1_t", "v", offset_of!(t__::C::logos_coverage_Sign_AR_Num1_t, v), size_of::<i16>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_coverage_Widths_t", size_of::<t__::C::logos_coverage_Widths_t>(), align_of::<t__::C::logos_coverage_Widths_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Widths_t", "code", offset_of!(t__::C::logos_coverage_Widths_t, code), size_of::<t__::C::logos_tstr_size_8_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Widths_t", "short_", offset_of!(t__::C::logos_coverage_Widths_t, short_), size_of::<i16>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Widths_t", "small", offset_of!(t__::C::logos_coverage_Widths_t, small), size_of::<u8>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Widths_t", "word", offset_of!(t__::C::logos_coverage_Widths_t, word), size_of::<i32>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_coverage_Flag_KIND_t", size_of::<t__::C::logos_coverage_Flag_KIND_t>(), align_of::<t__::C::logos_coverage_Flag_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_coverage_Flag_CASE_False", t__::C::LOGOS_ARM_coverage_Flag_CASE_False));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_coverage_Flag_CASE_True", t__::C::LOGOS_ARM_coverage_Flag_CASE_True));
    w__(&mut o__, format!("struct {} {} {}", "logos_coverage_Flag_t", size_of::<t__::C::logos_coverage_Flag_t>(), align_of::<t__::C::logos_coverage_Flag_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Flag_t", "kind", offset_of!(t__::C::logos_coverage_Flag_t, kind), size_of::<t__::C::logos_coverage_Flag_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Flag_t", "value", offset_of!(t__::C::logos_coverage_Flag_t, value), size_of::<t__::C::logos_coverage_Flag_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_coverage_Flag_t", "arm_False", offset_of!(t__::C::logos_coverage_Flag_t, value) + offset_of!(t__::C::logos_coverage_Flag_t_value, arm_False), size_of::<t__::C::logos_coverage_Flag_AR_False_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_coverage_Flag_t", "arm_True", offset_of!(t__::C::logos_coverage_Flag_t, value) + offset_of!(t__::C::logos_coverage_Flag_t_value, arm_True), size_of::<t__::C::logos_coverage_Flag_AR_True_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_coverage_Sign_KIND_t", size_of::<t__::C::logos_coverage_Sign_KIND_t>(), align_of::<t__::C::logos_coverage_Sign_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_coverage_Sign_CASE_Neg1", t__::C::LOGOS_ARM_coverage_Sign_CASE_Neg1));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_coverage_Sign_CASE_Num1", t__::C::LOGOS_ARM_coverage_Sign_CASE_Num1));
    w__(&mut o__, format!("struct {} {} {}", "logos_coverage_Sign_t", size_of::<t__::C::logos_coverage_Sign_t>(), align_of::<t__::C::logos_coverage_Sign_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Sign_t", "kind", offset_of!(t__::C::logos_coverage_Sign_t, kind), size_of::<t__::C::logos_coverage_Sign_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_coverage_Sign_t", "value", offset_of!(t__::C::logos_coverage_Sign_t, value), size_of::<t__::C::logos_coverage_Sign_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_coverage_Sign_t", "arm_Neg1", offset_of!(t__::C::logos_coverage_Sign_t, value) + offset_of!(t__::C::logos_coverage_Sign_t_value, arm_Neg1), size_of::<t__::C::logos_coverage_Sign_AR_Neg1_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_coverage_Sign_t", "arm_Num1", offset_of!(t__::C::logos_coverage_Sign_t, value) + offset_of!(t__::C::logos_coverage_Sign_t_value, arm_Num1), size_of::<t__::C::logos_coverage_Sign_AR_Num1_t>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("coverage.flag", &t__::coverage::S__Flag, sdk__::typed::round_trip::<t__::coverage::Flag>),
    ("coverage.level", &t__::coverage::S__Level, sdk__::typed::round_trip::<t__::coverage::Level>),
    ("coverage.mark_request", &t__::coverage::S__MarkRequest, sdk__::typed::round_trip::<t__::coverage::MarkRequest>),
    ("coverage.mark_response", &t__::coverage::S__MarkResponse, sdk__::typed::round_trip::<t__::coverage::MarkResponse>),
    ("coverage.sign", &t__::coverage::S__Sign, sdk__::typed::round_trip::<t__::coverage::Sign>),
    ("coverage.widths", &t__::coverage::S__Widths, sdk__::typed::round_trip::<t__::coverage::Widths>),
];
