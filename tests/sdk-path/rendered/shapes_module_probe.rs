// shapes_module_probe.rs: the Rust side of the shapes_module layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of shapes_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::shapes_module_types as t__;
use ::sdk_reexport::sdk as sdk__;

fn w__(o: &mut ::std::string::String, line: ::std::string::String) {
    o.push_str(&line);
    o.push('\n');
}

/// The figures the C probe prints, in its order.
#[rustfmt::skip]
pub fn layout() -> ::std::string::String {
    use ::core::mem::{align_of, offset_of, size_of};
    let mut o__ = ::std::string::String::new();
    w__(&mut o__, format!("typedef {} {} {}", "logos_bstr_size_1_16_t", size_of::<t__::C::logos_bstr_size_1_16_t>(), align_of::<t__::C::logos_bstr_size_1_16_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_8_t", size_of::<t__::C::logos_tstr_size_1_8_t>(), align_of::<t__::C::logos_tstr_size_1_8_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Blob_t", size_of::<t__::C::logos_shapes_Blob_t>(), align_of::<t__::C::logos_shapes_Blob_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Blob_t", "data", offset_of!(t__::C::logos_shapes_Blob_t, data), size_of::<t__::C::logos_bstr_size_1_16_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Blob_t", "len", offset_of!(t__::C::logos_shapes_Blob_t, len), size_of::<usize>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_shapes_Counter_t", size_of::<t__::C::logos_shapes_Counter_t>(), align_of::<t__::C::logos_shapes_Counter_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Digest_t", size_of::<t__::C::logos_shapes_Digest_t>(), align_of::<t__::C::logos_shapes_Digest_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Digest_t", "data", offset_of!(t__::C::logos_shapes_Digest_t, data), size_of::<[u8; 4]>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Entry_AR_Dir_t", size_of::<t__::C::logos_shapes_Entry_AR_Dir_t>(), align_of::<t__::C::logos_shapes_Entry_AR_Dir_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Entry_AR_Dir_t", "entries", offset_of!(t__::C::logos_shapes_Entry_AR_Dir_t, entries), size_of::<*const *const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Entry_AR_Dir_t", "entries_count", offset_of!(t__::C::logos_shapes_Entry_AR_Dir_t, entries_count), size_of::<usize>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Entry_AR_Dir_t", "kind", offset_of!(t__::C::logos_shapes_Entry_AR_Dir_t, kind), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Entry_AR_Dir_t", "path", offset_of!(t__::C::logos_shapes_Entry_AR_Dir_t, path), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Entry_AR_File_t", size_of::<t__::C::logos_shapes_Entry_AR_File_t>(), align_of::<t__::C::logos_shapes_Entry_AR_File_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Entry_AR_File_t", "kind", offset_of!(t__::C::logos_shapes_Entry_AR_File_t, kind), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Entry_AR_File_t", "path", offset_of!(t__::C::logos_shapes_Entry_AR_File_t, path), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_shapes_Leaf_t", size_of::<t__::C::logos_shapes_Leaf_t>(), align_of::<t__::C::logos_shapes_Leaf_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Names_t", size_of::<t__::C::logos_shapes_Names_t>(), align_of::<t__::C::logos_shapes_Names_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Names_t", "items", offset_of!(t__::C::logos_shapes_Names_t, items), size_of::<*const t__::C::logos_tstr_size_1_8_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Names_t", "count", offset_of!(t__::C::logos_shapes_Names_t, count), size_of::<usize>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Pair_t", size_of::<t__::C::logos_shapes_Pair_t>(), align_of::<t__::C::logos_shapes_Pair_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pair_t", "item_0", offset_of!(t__::C::logos_shapes_Pair_t, item_0), size_of::<*const t__::C::logos_shapes_Tree_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pair_t", "item_1", offset_of!(t__::C::logos_shapes_Pair_t, item_1), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Pick_request_AR_Id_t", size_of::<t__::C::logos_shapes_Pick_request_AR_Id_t>(), align_of::<t__::C::logos_shapes_Pick_request_AR_Id_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pick_request_AR_Id_t", "by", offset_of!(t__::C::logos_shapes_Pick_request_AR_Id_t, by), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pick_request_AR_Id_t", "id", offset_of!(t__::C::logos_shapes_Pick_request_AR_Id_t, id), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Pick_request_AR_Name_t", size_of::<t__::C::logos_shapes_Pick_request_AR_Name_t>(), align_of::<t__::C::logos_shapes_Pick_request_AR_Name_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pick_request_AR_Name_t", "by", offset_of!(t__::C::logos_shapes_Pick_request_AR_Name_t, by), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pick_request_AR_Name_t", "name", offset_of!(t__::C::logos_shapes_Pick_request_AR_Name_t, name), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Pick_response_AR_False_t", size_of::<t__::C::logos_shapes_Pick_response_AR_False_t>(), align_of::<t__::C::logos_shapes_Pick_response_AR_False_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pick_response_AR_False_t", "found", offset_of!(t__::C::logos_shapes_Pick_response_AR_False_t, found), size_of::<bool>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_request_E_LI_t", size_of::<t__::C::logos_shapes_Reflect_request_E_LI_t>(), align_of::<t__::C::logos_shapes_Reflect_request_E_LI_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_E_LI_t", "data", offset_of!(t__::C::logos_shapes_Reflect_request_E_LI_t, data), size_of::<[u8; 4]>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_request_F_LI_t", size_of::<t__::C::logos_shapes_Reflect_request_F_LI_t>(), align_of::<t__::C::logos_shapes_Reflect_request_F_LI_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_F_LI_t", "item_0", offset_of!(t__::C::logos_shapes_Reflect_request_F_LI_t, item_0), size_of::<u64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_F_LI_t", "item_1", offset_of!(t__::C::logos_shapes_Reflect_request_F_LI_t, item_1), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_request_G_AR_Tuple1_t", size_of::<t__::C::logos_shapes_Reflect_request_G_AR_Tuple1_t>(), align_of::<t__::C::logos_shapes_Reflect_request_G_AR_Tuple1_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_G_AR_Tuple1_t", "item_0", offset_of!(t__::C::logos_shapes_Reflect_request_G_AR_Tuple1_t, item_0), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_request_G_AR_Tuple2_t", size_of::<t__::C::logos_shapes_Reflect_request_G_AR_Tuple2_t>(), align_of::<t__::C::logos_shapes_Reflect_request_G_AR_Tuple2_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_G_AR_Tuple2_t", "item_0", offset_of!(t__::C::logos_shapes_Reflect_request_G_AR_Tuple2_t, item_0), size_of::<u64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_G_AR_Tuple2_t", "item_1", offset_of!(t__::C::logos_shapes_Reflect_request_G_AR_Tuple2_t, item_1), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_request_H_TU1_t", size_of::<t__::C::logos_shapes_Reflect_request_H_TU1_t>(), align_of::<t__::C::logos_shapes_Reflect_request_H_TU1_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_H_TU1_t", "data", offset_of!(t__::C::logos_shapes_Reflect_request_H_TU1_t, data), size_of::<*const u8>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_H_TU1_t", "len", offset_of!(t__::C::logos_shapes_Reflect_request_H_TU1_t, len), size_of::<usize>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_request_V_t", size_of::<t__::C::logos_shapes_Reflect_request_V_t>(), align_of::<t__::C::logos_shapes_Reflect_request_V_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_V_t", "w", offset_of!(t__::C::logos_shapes_Reflect_request_V_t, w), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_V_t", "has_x", offset_of!(t__::C::logos_shapes_Reflect_request_V_t, has_x), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_V_t", "x", offset_of!(t__::C::logos_shapes_Reflect_request_V_t, x), size_of::<t__::C::logos_tstr_size_1_8_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_response_E_LI_t", size_of::<t__::C::logos_shapes_Reflect_response_E_LI_t>(), align_of::<t__::C::logos_shapes_Reflect_response_E_LI_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_E_LI_t", "data", offset_of!(t__::C::logos_shapes_Reflect_response_E_LI_t, data), size_of::<[u8; 4]>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_response_F_LI_t", size_of::<t__::C::logos_shapes_Reflect_response_F_LI_t>(), align_of::<t__::C::logos_shapes_Reflect_response_F_LI_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_F_LI_t", "item_0", offset_of!(t__::C::logos_shapes_Reflect_response_F_LI_t, item_0), size_of::<u64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_F_LI_t", "item_1", offset_of!(t__::C::logos_shapes_Reflect_response_F_LI_t, item_1), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_response_G_AR_Tuple1_t", size_of::<t__::C::logos_shapes_Reflect_response_G_AR_Tuple1_t>(), align_of::<t__::C::logos_shapes_Reflect_response_G_AR_Tuple1_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_G_AR_Tuple1_t", "item_0", offset_of!(t__::C::logos_shapes_Reflect_response_G_AR_Tuple1_t, item_0), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_response_G_AR_Tuple2_t", size_of::<t__::C::logos_shapes_Reflect_response_G_AR_Tuple2_t>(), align_of::<t__::C::logos_shapes_Reflect_response_G_AR_Tuple2_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_G_AR_Tuple2_t", "item_0", offset_of!(t__::C::logos_shapes_Reflect_response_G_AR_Tuple2_t, item_0), size_of::<u64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_G_AR_Tuple2_t", "item_1", offset_of!(t__::C::logos_shapes_Reflect_response_G_AR_Tuple2_t, item_1), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_response_H_TU1_t", size_of::<t__::C::logos_shapes_Reflect_response_H_TU1_t>(), align_of::<t__::C::logos_shapes_Reflect_response_H_TU1_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_H_TU1_t", "data", offset_of!(t__::C::logos_shapes_Reflect_response_H_TU1_t, data), size_of::<*const u8>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_H_TU1_t", "len", offset_of!(t__::C::logos_shapes_Reflect_response_H_TU1_t, len), size_of::<usize>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_response_V_t", size_of::<t__::C::logos_shapes_Reflect_response_V_t>(), align_of::<t__::C::logos_shapes_Reflect_response_V_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_V_t", "w", offset_of!(t__::C::logos_shapes_Reflect_response_V_t, w), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_V_t", "has_x", offset_of!(t__::C::logos_shapes_Reflect_response_V_t, has_x), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_V_t", "x", offset_of!(t__::C::logos_shapes_Reflect_response_V_t, x), size_of::<t__::C::logos_tstr_size_1_8_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_shapes_Value_KIND_t", size_of::<t__::C::logos_shapes_Value_KIND_t>(), align_of::<t__::C::logos_shapes_Value_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Value_CASE_Bool", t__::C::LOGOS_ARM_shapes_Value_CASE_Bool));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Value_CASE_Tstr", t__::C::LOGOS_ARM_shapes_Value_CASE_Tstr));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Value_CASE_Uint64", t__::C::LOGOS_ARM_shapes_Value_CASE_Uint64));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Value_t", size_of::<t__::C::logos_shapes_Value_t>(), align_of::<t__::C::logos_shapes_Value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Value_t", "kind", offset_of!(t__::C::logos_shapes_Value_t, kind), size_of::<t__::C::logos_shapes_Value_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Value_t", "value", offset_of!(t__::C::logos_shapes_Value_t, value), size_of::<t__::C::logos_shapes_Value_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Value_t", "arm_Bool", offset_of!(t__::C::logos_shapes_Value_t, value) + offset_of!(t__::C::logos_shapes_Value_t_value, arm_Bool), size_of::<bool>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Value_t", "arm_Tstr", offset_of!(t__::C::logos_shapes_Value_t, value) + offset_of!(t__::C::logos_shapes_Value_t_value, arm_Tstr), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Value_t", "arm_Uint64", offset_of!(t__::C::logos_shapes_Value_t, value) + offset_of!(t__::C::logos_shapes_Value_t_value, arm_Uint64), size_of::<u64>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_shapes_Entry_KIND_t", size_of::<t__::C::logos_shapes_Entry_KIND_t>(), align_of::<t__::C::logos_shapes_Entry_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Entry_CASE_Dir", t__::C::LOGOS_ARM_shapes_Entry_CASE_Dir));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Entry_CASE_File", t__::C::LOGOS_ARM_shapes_Entry_CASE_File));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Entry_t", size_of::<t__::C::logos_shapes_Entry_t>(), align_of::<t__::C::logos_shapes_Entry_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Entry_t", "kind", offset_of!(t__::C::logos_shapes_Entry_t, kind), size_of::<t__::C::logos_shapes_Entry_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Entry_t", "value", offset_of!(t__::C::logos_shapes_Entry_t, value), size_of::<t__::C::logos_shapes_Entry_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Entry_t", "arm_Dir", offset_of!(t__::C::logos_shapes_Entry_t, value) + offset_of!(t__::C::logos_shapes_Entry_t_value, arm_Dir), size_of::<t__::C::logos_shapes_Entry_AR_Dir_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Entry_t", "arm_File", offset_of!(t__::C::logos_shapes_Entry_t, value) + offset_of!(t__::C::logos_shapes_Entry_t_value, arm_File), size_of::<t__::C::logos_shapes_Entry_AR_File_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_shapes_Pick_request_KIND_t", size_of::<t__::C::logos_shapes_Pick_request_KIND_t>(), align_of::<t__::C::logos_shapes_Pick_request_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Pick_request_CASE_Id", t__::C::LOGOS_ARM_shapes_Pick_request_CASE_Id));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Pick_request_CASE_Name", t__::C::LOGOS_ARM_shapes_Pick_request_CASE_Name));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Pick_request_t", size_of::<t__::C::logos_shapes_Pick_request_t>(), align_of::<t__::C::logos_shapes_Pick_request_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pick_request_t", "kind", offset_of!(t__::C::logos_shapes_Pick_request_t, kind), size_of::<t__::C::logos_shapes_Pick_request_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pick_request_t", "value", offset_of!(t__::C::logos_shapes_Pick_request_t, value), size_of::<t__::C::logos_shapes_Pick_request_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Pick_request_t", "arm_Id", offset_of!(t__::C::logos_shapes_Pick_request_t, value) + offset_of!(t__::C::logos_shapes_Pick_request_t_value, arm_Id), size_of::<t__::C::logos_shapes_Pick_request_AR_Id_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Pick_request_t", "arm_Name", offset_of!(t__::C::logos_shapes_Pick_request_t, value) + offset_of!(t__::C::logos_shapes_Pick_request_t_value, arm_Name), size_of::<t__::C::logos_shapes_Pick_request_AR_Name_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_shapes_Reflect_request_G_KIND_t", size_of::<t__::C::logos_shapes_Reflect_request_G_KIND_t>(), align_of::<t__::C::logos_shapes_Reflect_request_G_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Reflect_request_G_CASE_Tuple1", t__::C::LOGOS_ARM_shapes_Reflect_request_G_CASE_Tuple1));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Reflect_request_G_CASE_Tuple2", t__::C::LOGOS_ARM_shapes_Reflect_request_G_CASE_Tuple2));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Reflect_request_G_CASE_shapes_Value", t__::C::LOGOS_ARM_shapes_Reflect_request_G_CASE_shapes_Value));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_request_G_t", size_of::<t__::C::logos_shapes_Reflect_request_G_t>(), align_of::<t__::C::logos_shapes_Reflect_request_G_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_G_t", "kind", offset_of!(t__::C::logos_shapes_Reflect_request_G_t, kind), size_of::<t__::C::logos_shapes_Reflect_request_G_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_request_G_t", "value", offset_of!(t__::C::logos_shapes_Reflect_request_G_t, value), size_of::<t__::C::logos_shapes_Reflect_request_G_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Reflect_request_G_t", "arm_Tuple1", offset_of!(t__::C::logos_shapes_Reflect_request_G_t, value) + offset_of!(t__::C::logos_shapes_Reflect_request_G_t_value, arm_Tuple1), size_of::<t__::C::logos_shapes_Reflect_request_G_AR_Tuple1_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Reflect_request_G_t", "arm_Tuple2", offset_of!(t__::C::logos_shapes_Reflect_request_G_t, value) + offset_of!(t__::C::logos_shapes_Reflect_request_G_t_value, arm_Tuple2), size_of::<t__::C::logos_shapes_Reflect_request_G_AR_Tuple2_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Reflect_request_G_t", "arm_shapes_Value", offset_of!(t__::C::logos_shapes_Reflect_request_G_t, value) + offset_of!(t__::C::logos_shapes_Reflect_request_G_t_value, arm_shapes_Value), size_of::<t__::C::logos_shapes_Value_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_shapes_Reflect_response_G_KIND_t", size_of::<t__::C::logos_shapes_Reflect_response_G_KIND_t>(), align_of::<t__::C::logos_shapes_Reflect_response_G_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Reflect_response_G_CASE_Tuple1", t__::C::LOGOS_ARM_shapes_Reflect_response_G_CASE_Tuple1));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Reflect_response_G_CASE_Tuple2", t__::C::LOGOS_ARM_shapes_Reflect_response_G_CASE_Tuple2));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Reflect_response_G_CASE_shapes_Value", t__::C::LOGOS_ARM_shapes_Reflect_response_G_CASE_shapes_Value));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Reflect_response_G_t", size_of::<t__::C::logos_shapes_Reflect_response_G_t>(), align_of::<t__::C::logos_shapes_Reflect_response_G_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_G_t", "kind", offset_of!(t__::C::logos_shapes_Reflect_response_G_t, kind), size_of::<t__::C::logos_shapes_Reflect_response_G_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Reflect_response_G_t", "value", offset_of!(t__::C::logos_shapes_Reflect_response_G_t, value), size_of::<t__::C::logos_shapes_Reflect_response_G_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Reflect_response_G_t", "arm_Tuple1", offset_of!(t__::C::logos_shapes_Reflect_response_G_t, value) + offset_of!(t__::C::logos_shapes_Reflect_response_G_t_value, arm_Tuple1), size_of::<t__::C::logos_shapes_Reflect_response_G_AR_Tuple1_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Reflect_response_G_t", "arm_Tuple2", offset_of!(t__::C::logos_shapes_Reflect_response_G_t, value) + offset_of!(t__::C::logos_shapes_Reflect_response_G_t_value, arm_Tuple2), size_of::<t__::C::logos_shapes_Reflect_response_G_AR_Tuple2_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Reflect_response_G_t", "arm_shapes_Value", offset_of!(t__::C::logos_shapes_Reflect_response_G_t, value) + offset_of!(t__::C::logos_shapes_Reflect_response_G_t_value, arm_shapes_Value), size_of::<t__::C::logos_shapes_Value_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Tree_t", size_of::<t__::C::logos_shapes_Tree_t>(), align_of::<t__::C::logos_shapes_Tree_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Tree_t", "kids", offset_of!(t__::C::logos_shapes_Tree_t, kids), size_of::<*const t__::C::logos_shapes_Tree_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Tree_t", "kids_count", offset_of!(t__::C::logos_shapes_Tree_t, kids_count), size_of::<usize>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Tree_t", "has_left", offset_of!(t__::C::logos_shapes_Tree_t, has_left), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Tree_t", "left", offset_of!(t__::C::logos_shapes_Tree_t, left), size_of::<*const t__::C::logos_shapes_Tree_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Tree_t", "tag", offset_of!(t__::C::logos_shapes_Tree_t, tag), size_of::<t__::C::logos_shapes_Leaf_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Tree_t", "has_twin", offset_of!(t__::C::logos_shapes_Tree_t, has_twin), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Tree_t", "twin", offset_of!(t__::C::logos_shapes_Tree_t, twin), size_of::<*const t__::C::logos_shapes_Pair_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Pick_response_AR_True_t", size_of::<t__::C::logos_shapes_Pick_response_AR_True_t>(), align_of::<t__::C::logos_shapes_Pick_response_AR_True_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pick_response_AR_True_t", "entry", offset_of!(t__::C::logos_shapes_Pick_response_AR_True_t, entry), size_of::<t__::C::logos_shapes_Entry_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pick_response_AR_True_t", "found", offset_of!(t__::C::logos_shapes_Pick_response_AR_True_t, found), size_of::<bool>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_shapes_Pick_response_KIND_t", size_of::<t__::C::logos_shapes_Pick_response_KIND_t>(), align_of::<t__::C::logos_shapes_Pick_response_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Pick_response_CASE_False", t__::C::LOGOS_ARM_shapes_Pick_response_CASE_False));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_shapes_Pick_response_CASE_True", t__::C::LOGOS_ARM_shapes_Pick_response_CASE_True));
    w__(&mut o__, format!("struct {} {} {}", "logos_shapes_Pick_response_t", size_of::<t__::C::logos_shapes_Pick_response_t>(), align_of::<t__::C::logos_shapes_Pick_response_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pick_response_t", "kind", offset_of!(t__::C::logos_shapes_Pick_response_t, kind), size_of::<t__::C::logos_shapes_Pick_response_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_shapes_Pick_response_t", "value", offset_of!(t__::C::logos_shapes_Pick_response_t, value), size_of::<t__::C::logos_shapes_Pick_response_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Pick_response_t", "arm_False", offset_of!(t__::C::logos_shapes_Pick_response_t, value) + offset_of!(t__::C::logos_shapes_Pick_response_t_value, arm_False), size_of::<t__::C::logos_shapes_Pick_response_AR_False_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_shapes_Pick_response_t", "arm_True", offset_of!(t__::C::logos_shapes_Pick_response_t, value) + offset_of!(t__::C::logos_shapes_Pick_response_t_value, arm_True), size_of::<t__::C::logos_shapes_Pick_response_AR_True_t>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("shapes.blob", &t__::shapes::S__Blob, sdk__::typed::round_trip::<t__::shapes::Blob>),
    ("shapes.counter", &t__::shapes::S__Counter, sdk__::typed::round_trip::<t__::shapes::Counter>),
    ("shapes.digest", &t__::shapes::S__Digest, sdk__::typed::round_trip::<t__::shapes::Digest>),
    ("shapes.entry", &t__::shapes::S__Entry, sdk__::typed::round_trip::<t__::shapes::Entry>),
    ("shapes.leaf", &t__::shapes::S__Leaf, sdk__::typed::round_trip::<t__::shapes::Leaf>),
    ("shapes.names", &t__::shapes::S__Names, sdk__::typed::round_trip::<t__::shapes::Names>),
    ("shapes.pair", &t__::shapes::S__Pair, sdk__::typed::round_trip::<t__::shapes::Pair>),
    ("shapes.pick_request", &t__::shapes::S__PickRequest, sdk__::typed::round_trip::<t__::shapes::PickRequest>),
    ("shapes.pick_response", &t__::shapes::S__PickResponse, sdk__::typed::round_trip::<t__::shapes::PickResponse>),
    ("shapes.ping_request", &t__::shapes::S__PingRequest, sdk__::typed::round_trip::<t__::shapes::PingRequest>),
    ("shapes.ping_response", &t__::shapes::S__PingResponse, sdk__::typed::round_trip::<t__::shapes::PingResponse>),
    ("shapes.reflect_request", &t__::shapes::S__ReflectRequest, sdk__::typed::round_trip::<t__::shapes::ReflectRequest>),
    ("shapes.reflect_response", &t__::shapes::S__ReflectResponse, sdk__::typed::round_trip::<t__::shapes::ReflectResponse>),
    ("shapes.tree", &t__::shapes::S__Tree, sdk__::typed::round_trip::<t__::shapes::Tree>),
    ("shapes.value", &t__::shapes::S__Value, sdk__::typed::round_trip::<t__::shapes::Value>),
];
