// fetch_fake_module_probe.rs: the Rust side of the fetch_fake_module layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of fetch_fake_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::fetch_fake_module_types as t__;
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
    w__(&mut o__, format!("typedef {} {} {}", "logos_bstr_size_0_1048576_t", size_of::<t__::C::logos_bstr_size_0_1048576_t>(), align_of::<t__::C::logos_bstr_size_0_1048576_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_256_t", size_of::<t__::C::logos_tstr_size_1_256_t>(), align_of::<t__::C::logos_tstr_size_1_256_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_fetch_fake_Set_readiness_request_Held_LI_t", size_of::<t__::C::logos_fetch_fake_Set_readiness_request_Held_LI_t>(), align_of::<t__::C::logos_fetch_fake_Set_readiness_request_Held_LI_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_fetch_fake_Set_readiness_request_Held_LI_t", "data", offset_of!(t__::C::logos_fetch_fake_Set_readiness_request_Held_LI_t, data), size_of::<sdk__::abi::c::logos_bstr_size_1_4096_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_fetch_fake_Set_readiness_request_Held_LI_t", "len", offset_of!(t__::C::logos_fetch_fake_Set_readiness_request_Held_LI_t, len), size_of::<usize>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_fetch_fake_Set_readiness_request_Readiness_KIND_t", size_of::<t__::C::logos_fetch_fake_Set_readiness_request_Readiness_KIND_t>(), align_of::<t__::C::logos_fetch_fake_Set_readiness_request_Readiness_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Offline", t__::C::LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Offline));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Ready", t__::C::LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Ready));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Starting", t__::C::LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Starting));
    w__(&mut o__, format!("struct {} {} {}", "logos_fetch_fake_Set_readiness_request_Readiness_t", size_of::<t__::C::logos_fetch_fake_Set_readiness_request_Readiness_t>(), align_of::<t__::C::logos_fetch_fake_Set_readiness_request_Readiness_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_fetch_fake_Set_readiness_request_Readiness_t", "kind", offset_of!(t__::C::logos_fetch_fake_Set_readiness_request_Readiness_t, kind), size_of::<t__::C::logos_fetch_fake_Set_readiness_request_Readiness_KIND_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_lcn_NS_storage_fetch_Failure_Code_KIND_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Failure_Code_KIND_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Failure_Code_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Invalid_length", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Invalid_length));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Invalid_locator", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Invalid_locator));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Not_ready", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Not_ready));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Out_of_range", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Out_of_range));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Unavailable", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Unavailable));
    w__(&mut o__, format!("struct {} {} {}", "logos_lcn_NS_storage_fetch_Failure_Code_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Failure_Code_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Failure_Code_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Failure_Code_t", "kind", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Failure_Code_t, kind), size_of::<t__::C::logos_lcn_NS_storage_fetch_Failure_Code_KIND_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_lcn_NS_storage_fetch_Locator_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Locator_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Locator_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Locator_t", "data", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Locator_t, data), size_of::<sdk__::abi::c::logos_bstr_size_1_4096_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Locator_t", "len", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Locator_t, len), size_of::<usize>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t", "data", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t, data), size_of::<t__::C::logos_bstr_size_0_1048576_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t", "data_len", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t, data_len), size_of::<usize>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_lcn_NS_storage_fetch_Readiness_KIND_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Readiness_KIND_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Readiness_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Offline", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Offline));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Ready", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Ready));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Starting", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Starting));
    w__(&mut o__, format!("struct {} {} {}", "logos_lcn_NS_storage_fetch_Readiness_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Readiness_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Readiness_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Readiness_t", "kind", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Readiness_t, kind), size_of::<t__::C::logos_lcn_NS_storage_fetch_Readiness_KIND_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t", "size", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t, size), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_lcn_NS_storage_fetch_Failure_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Failure_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Failure_t", "code", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Failure_t, code), size_of::<t__::C::logos_lcn_NS_storage_fetch_Failure_Code_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Failure_t", "has_detail", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Failure_t, has_detail), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Failure_t", "detail", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Failure_t, detail), size_of::<t__::C::logos_tstr_size_1_256_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t", "readiness", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t, readiness), size_of::<t__::C::logos_lcn_NS_storage_fetch_Readiness_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_lcn_NS_storage_fetch_Failure_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t", "failure", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t, failure), size_of::<t__::C::logos_lcn_NS_storage_fetch_Failure_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_lcn_NS_storage_fetch_Read_object_response_KIND_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_KIND_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Read_object_response_CASE_Map_data", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Read_object_response_CASE_Map_data));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Read_object_response_CASE_Map_failure", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Read_object_response_CASE_Map_failure));
    w__(&mut o__, format!("struct {} {} {}", "logos_lcn_NS_storage_fetch_Read_object_response_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Read_object_response_t", "kind", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t, kind), size_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Read_object_response_t", "value", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t, value), size_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_lcn_NS_storage_fetch_Read_object_response_t", "arm_Map_data", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t, value) + offset_of!(t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t_value, arm_Map_data), size_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_lcn_NS_storage_fetch_Read_object_response_t", "arm_Map_failure", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t, value) + offset_of!(t__::C::logos_lcn_NS_storage_fetch_Read_object_response_t_value, arm_Map_failure), size_of::<t__::C::logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_lcn_NS_storage_fetch_Stat_object_response_KIND_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_KIND_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Stat_object_response_CASE_Map_failure", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Stat_object_response_CASE_Map_failure));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_lcn_NS_storage_fetch_Stat_object_response_CASE_Map_size", t__::C::LOGOS_ARM_lcn_NS_storage_fetch_Stat_object_response_CASE_Map_size));
    w__(&mut o__, format!("struct {} {} {}", "logos_lcn_NS_storage_fetch_Stat_object_response_t", size_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t>(), align_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Stat_object_response_t", "kind", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t, kind), size_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_lcn_NS_storage_fetch_Stat_object_response_t", "value", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t, value), size_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_lcn_NS_storage_fetch_Stat_object_response_t", "arm_Map_failure", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t, value) + offset_of!(t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t_value, arm_Map_failure), size_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_lcn_NS_storage_fetch_Stat_object_response_t", "arm_Map_size", offset_of!(t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t, value) + offset_of!(t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_t_value, arm_Map_size), size_of::<t__::C::logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("fetch_fake.set_fault_request", &t__::fetch_fake::S__SetFaultRequest, sdk__::typed::round_trip::<t__::fetch_fake::SetFaultRequest>),
    ("fetch_fake.set_fault_response", &t__::fetch_fake::S__SetFaultResponse, sdk__::typed::round_trip::<t__::fetch_fake::SetFaultResponse>),
    ("fetch_fake.set_readiness_request", &t__::fetch_fake::S__SetReadinessRequest, sdk__::typed::round_trip::<t__::fetch_fake::SetReadinessRequest>),
    ("fetch_fake.set_readiness_response", &t__::fetch_fake::S__SetReadinessResponse, sdk__::typed::round_trip::<t__::fetch_fake::SetReadinessResponse>),
    ("lcn.storage_fetch.failure", &t__::lcn::storage_fetch::S__Failure, sdk__::typed::round_trip::<t__::lcn::storage_fetch::Failure>),
    ("lcn.storage_fetch.fetch_readiness_changed_event", &t__::lcn::storage_fetch::S__FetchReadinessChangedEvent, sdk__::typed::round_trip::<t__::lcn::storage_fetch::FetchReadinessChangedEvent>),
    ("lcn.storage_fetch.fetch_readiness_request", &t__::lcn::storage_fetch::S__FetchReadinessRequest, sdk__::typed::round_trip::<t__::lcn::storage_fetch::FetchReadinessRequest>),
    ("lcn.storage_fetch.fetch_readiness_response", &t__::lcn::storage_fetch::S__FetchReadinessResponse, sdk__::typed::round_trip::<t__::lcn::storage_fetch::FetchReadinessResponse>),
    ("lcn.storage_fetch.locator", &t__::lcn::storage_fetch::S__Locator, sdk__::typed::round_trip::<t__::lcn::storage_fetch::Locator>),
    ("lcn.storage_fetch.read_object_request", &t__::lcn::storage_fetch::S__ReadObjectRequest, sdk__::typed::round_trip::<t__::lcn::storage_fetch::ReadObjectRequest>),
    ("lcn.storage_fetch.read_object_response", &t__::lcn::storage_fetch::S__ReadObjectResponse, sdk__::typed::round_trip::<t__::lcn::storage_fetch::ReadObjectResponse>),
    ("lcn.storage_fetch.readiness", &t__::lcn::storage_fetch::S__Readiness, sdk__::typed::round_trip::<t__::lcn::storage_fetch::Readiness>),
    ("lcn.storage_fetch.stat_object_request", &t__::lcn::storage_fetch::S__StatObjectRequest, sdk__::typed::round_trip::<t__::lcn::storage_fetch::StatObjectRequest>),
    ("lcn.storage_fetch.stat_object_response", &t__::lcn::storage_fetch::S__StatObjectResponse, sdk__::typed::round_trip::<t__::lcn::storage_fetch::StatObjectResponse>),
];
