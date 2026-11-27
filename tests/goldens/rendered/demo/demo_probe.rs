// demo_probe.rs: the Rust side of the demo layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of demo_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::demo_types as t__;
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
    w__(&mut o__, format!("typedef {} {} {}", "logos_tstr_size_1_8_t", size_of::<t__::C::logos_tstr_size_1_8_t>(), align_of::<t__::C::logos_tstr_size_1_8_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_demo_Counter_t", size_of::<t__::C::logos_demo_Counter_t>(), align_of::<t__::C::logos_demo_Counter_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_Entry_AR_Dir_t", size_of::<t__::C::logos_demo_Entry_AR_Dir_t>(), align_of::<t__::C::logos_demo_Entry_AR_Dir_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Entry_AR_Dir_t", "entries", offset_of!(t__::C::logos_demo_Entry_AR_Dir_t, entries), size_of::<*const *const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Entry_AR_Dir_t", "entries_count", offset_of!(t__::C::logos_demo_Entry_AR_Dir_t, entries_count), size_of::<usize>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Entry_AR_Dir_t", "kind", offset_of!(t__::C::logos_demo_Entry_AR_Dir_t, kind), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Entry_AR_Dir_t", "path", offset_of!(t__::C::logos_demo_Entry_AR_Dir_t, path), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_Entry_AR_File_t", size_of::<t__::C::logos_demo_Entry_AR_File_t>(), align_of::<t__::C::logos_demo_Entry_AR_File_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Entry_AR_File_t", "kind", offset_of!(t__::C::logos_demo_Entry_AR_File_t, kind), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Entry_AR_File_t", "path", offset_of!(t__::C::logos_demo_Entry_AR_File_t, path), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_K_E_LI_t", size_of::<t__::C::logos_demo_K_E_LI_t>(), align_of::<t__::C::logos_demo_K_E_LI_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_E_LI_t", "data", offset_of!(t__::C::logos_demo_K_E_LI_t, data), size_of::<[u8; 4]>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_K_F_LI_t", size_of::<t__::C::logos_demo_K_F_LI_t>(), align_of::<t__::C::logos_demo_K_F_LI_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_F_LI_t", "item_0", offset_of!(t__::C::logos_demo_K_F_LI_t, item_0), size_of::<u64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_F_LI_t", "item_1", offset_of!(t__::C::logos_demo_K_F_LI_t, item_1), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_K_G_AR_Tuple1_t", size_of::<t__::C::logos_demo_K_G_AR_Tuple1_t>(), align_of::<t__::C::logos_demo_K_G_AR_Tuple1_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_G_AR_Tuple1_t", "item_0", offset_of!(t__::C::logos_demo_K_G_AR_Tuple1_t, item_0), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_K_G_AR_Tuple2_t", size_of::<t__::C::logos_demo_K_G_AR_Tuple2_t>(), align_of::<t__::C::logos_demo_K_G_AR_Tuple2_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_G_AR_Tuple2_t", "item_0", offset_of!(t__::C::logos_demo_K_G_AR_Tuple2_t, item_0), size_of::<u64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_G_AR_Tuple2_t", "item_1", offset_of!(t__::C::logos_demo_K_G_AR_Tuple2_t, item_1), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_K_H_TU1_t", size_of::<t__::C::logos_demo_K_H_TU1_t>(), align_of::<t__::C::logos_demo_K_H_TU1_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_H_TU1_t", "data", offset_of!(t__::C::logos_demo_K_H_TU1_t, data), size_of::<*const u8>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_H_TU1_t", "len", offset_of!(t__::C::logos_demo_K_H_TU1_t, len), size_of::<usize>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_demo_Leaf_t", size_of::<t__::C::logos_demo_Leaf_t>(), align_of::<t__::C::logos_demo_Leaf_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_Names_t", size_of::<t__::C::logos_demo_Names_t>(), align_of::<t__::C::logos_demo_Names_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Names_t", "items", offset_of!(t__::C::logos_demo_Names_t, items), size_of::<*const t__::C::logos_tstr_size_1_8_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Names_t", "count", offset_of!(t__::C::logos_demo_Names_t, count), size_of::<usize>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_Pair_t", size_of::<t__::C::logos_demo_Pair_t>(), align_of::<t__::C::logos_demo_Pair_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Pair_t", "item_0", offset_of!(t__::C::logos_demo_Pair_t, item_0), size_of::<*const t__::C::logos_demo_Tree_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Pair_t", "item_1", offset_of!(t__::C::logos_demo_Pair_t, item_1), size_of::<u64>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_demo_Record_Sub_Inner_KIND_t", size_of::<t__::C::logos_demo_Record_Sub_Inner_KIND_t>(), align_of::<t__::C::logos_demo_Record_Sub_Inner_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_demo_Record_Sub_Inner_CASE_Tstr", t__::C::LOGOS_ARM_demo_Record_Sub_Inner_CASE_Tstr));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_demo_Record_Sub_Inner_CASE_Uint64", t__::C::LOGOS_ARM_demo_Record_Sub_Inner_CASE_Uint64));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_Record_Sub_Inner_t", size_of::<t__::C::logos_demo_Record_Sub_Inner_t>(), align_of::<t__::C::logos_demo_Record_Sub_Inner_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Record_Sub_Inner_t", "kind", offset_of!(t__::C::logos_demo_Record_Sub_Inner_t, kind), size_of::<t__::C::logos_demo_Record_Sub_Inner_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Record_Sub_Inner_t", "value", offset_of!(t__::C::logos_demo_Record_Sub_Inner_t, value), size_of::<t__::C::logos_demo_Record_Sub_Inner_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_demo_Record_Sub_Inner_t", "arm_Tstr", offset_of!(t__::C::logos_demo_Record_Sub_Inner_t, value) + offset_of!(t__::C::logos_demo_Record_Sub_Inner_t_value, arm_Tstr), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_demo_Record_Sub_Inner_t", "arm_Uint64", offset_of!(t__::C::logos_demo_Record_Sub_Inner_t, value) + offset_of!(t__::C::logos_demo_Record_Sub_Inner_t_value, arm_Uint64), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_V_t", size_of::<t__::C::logos_demo_V_t>(), align_of::<t__::C::logos_demo_V_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_V_t", "x", offset_of!(t__::C::logos_demo_V_t, x), size_of::<u64>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_demo_Value_KIND_t", size_of::<t__::C::logos_demo_Value_KIND_t>(), align_of::<t__::C::logos_demo_Value_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_demo_Value_CASE_Bool", t__::C::LOGOS_ARM_demo_Value_CASE_Bool));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_demo_Value_CASE_Tstr", t__::C::LOGOS_ARM_demo_Value_CASE_Tstr));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_demo_Value_CASE_Uint64", t__::C::LOGOS_ARM_demo_Value_CASE_Uint64));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_Value_t", size_of::<t__::C::logos_demo_Value_t>(), align_of::<t__::C::logos_demo_Value_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Value_t", "kind", offset_of!(t__::C::logos_demo_Value_t, kind), size_of::<t__::C::logos_demo_Value_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Value_t", "value", offset_of!(t__::C::logos_demo_Value_t, value), size_of::<t__::C::logos_demo_Value_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_demo_Value_t", "arm_Bool", offset_of!(t__::C::logos_demo_Value_t, value) + offset_of!(t__::C::logos_demo_Value_t_value, arm_Bool), size_of::<bool>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_demo_Value_t", "arm_Tstr", offset_of!(t__::C::logos_demo_Value_t, value) + offset_of!(t__::C::logos_demo_Value_t_value, arm_Tstr), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_demo_Value_t", "arm_Uint64", offset_of!(t__::C::logos_demo_Value_t, value) + offset_of!(t__::C::logos_demo_Value_t_value, arm_Uint64), size_of::<u64>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_demo_Entry_KIND_t", size_of::<t__::C::logos_demo_Entry_KIND_t>(), align_of::<t__::C::logos_demo_Entry_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_demo_Entry_CASE_Dir", t__::C::LOGOS_ARM_demo_Entry_CASE_Dir));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_demo_Entry_CASE_File", t__::C::LOGOS_ARM_demo_Entry_CASE_File));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_Entry_t", size_of::<t__::C::logos_demo_Entry_t>(), align_of::<t__::C::logos_demo_Entry_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Entry_t", "kind", offset_of!(t__::C::logos_demo_Entry_t, kind), size_of::<t__::C::logos_demo_Entry_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Entry_t", "value", offset_of!(t__::C::logos_demo_Entry_t, value), size_of::<t__::C::logos_demo_Entry_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_demo_Entry_t", "arm_Dir", offset_of!(t__::C::logos_demo_Entry_t, value) + offset_of!(t__::C::logos_demo_Entry_t_value, arm_Dir), size_of::<t__::C::logos_demo_Entry_AR_Dir_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_demo_Entry_t", "arm_File", offset_of!(t__::C::logos_demo_Entry_t, value) + offset_of!(t__::C::logos_demo_Entry_t_value, arm_File), size_of::<t__::C::logos_demo_Entry_AR_File_t>()));
    w__(&mut o__, format!("typedef {} {} {}", "logos_demo_K_G_KIND_t", size_of::<t__::C::logos_demo_K_G_KIND_t>(), align_of::<t__::C::logos_demo_K_G_KIND_t>()));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_demo_K_G_CASE_Tuple1", t__::C::LOGOS_ARM_demo_K_G_CASE_Tuple1));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_demo_K_G_CASE_Tuple2", t__::C::LOGOS_ARM_demo_K_G_CASE_Tuple2));
    w__(&mut o__, format!("case {} {}", "LOGOS_ARM_demo_K_G_CASE_demo_V", t__::C::LOGOS_ARM_demo_K_G_CASE_demo_V));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_K_G_t", size_of::<t__::C::logos_demo_K_G_t>(), align_of::<t__::C::logos_demo_K_G_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_G_t", "kind", offset_of!(t__::C::logos_demo_K_G_t, kind), size_of::<t__::C::logos_demo_K_G_KIND_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_G_t", "value", offset_of!(t__::C::logos_demo_K_G_t, value), size_of::<t__::C::logos_demo_K_G_t_value>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_demo_K_G_t", "arm_Tuple1", offset_of!(t__::C::logos_demo_K_G_t, value) + offset_of!(t__::C::logos_demo_K_G_t_value, arm_Tuple1), size_of::<t__::C::logos_demo_K_G_AR_Tuple1_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_demo_K_G_t", "arm_Tuple2", offset_of!(t__::C::logos_demo_K_G_t, value) + offset_of!(t__::C::logos_demo_K_G_t_value, arm_Tuple2), size_of::<t__::C::logos_demo_K_G_AR_Tuple2_t>()));
    w__(&mut o__, format!("member {}.value.{} {} {}", "logos_demo_K_G_t", "arm_demo_V", offset_of!(t__::C::logos_demo_K_G_t, value) + offset_of!(t__::C::logos_demo_K_G_t_value, arm_demo_V), size_of::<t__::C::logos_demo_V_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_Record_Sub_t", size_of::<t__::C::logos_demo_Record_Sub_t>(), align_of::<t__::C::logos_demo_Record_Sub_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Record_Sub_t", "inner", offset_of!(t__::C::logos_demo_Record_Sub_t, inner), size_of::<t__::C::logos_demo_Record_Sub_Inner_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_Tree_t", size_of::<t__::C::logos_demo_Tree_t>(), align_of::<t__::C::logos_demo_Tree_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Tree_t", "kids", offset_of!(t__::C::logos_demo_Tree_t, kids), size_of::<*const t__::C::logos_demo_Tree_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Tree_t", "kids_count", offset_of!(t__::C::logos_demo_Tree_t, kids_count), size_of::<usize>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Tree_t", "has_left", offset_of!(t__::C::logos_demo_Tree_t, has_left), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Tree_t", "left", offset_of!(t__::C::logos_demo_Tree_t, left), size_of::<*const t__::C::logos_demo_Tree_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Tree_t", "tag", offset_of!(t__::C::logos_demo_Tree_t, tag), size_of::<t__::C::logos_demo_Leaf_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Tree_t", "has_twin", offset_of!(t__::C::logos_demo_Tree_t, has_twin), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Tree_t", "twin", offset_of!(t__::C::logos_demo_Tree_t, twin), size_of::<*const t__::C::logos_demo_Pair_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_K_t", size_of::<t__::C::logos_demo_K_t>(), align_of::<t__::C::logos_demo_K_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "a", offset_of!(t__::C::logos_demo_K_t, a), size_of::<u64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "b", offset_of!(t__::C::logos_demo_K_t, b), size_of::<i64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "c", offset_of!(t__::C::logos_demo_K_t, c), size_of::<*const ::std::ffi::c_char>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "d", offset_of!(t__::C::logos_demo_K_t, d), size_of::<[u8; 32]>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "e", offset_of!(t__::C::logos_demo_K_t, e), size_of::<*const t__::C::logos_demo_K_E_LI_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "e_count", offset_of!(t__::C::logos_demo_K_t, e_count), size_of::<usize>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "f", offset_of!(t__::C::logos_demo_K_t, f), size_of::<*const t__::C::logos_demo_K_F_LI_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "f_count", offset_of!(t__::C::logos_demo_K_t, f_count), size_of::<usize>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "g", offset_of!(t__::C::logos_demo_K_t, g), size_of::<t__::C::logos_demo_K_G_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "has_h", offset_of!(t__::C::logos_demo_K_t, has_h), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "h_0", offset_of!(t__::C::logos_demo_K_t, h_0), size_of::<u64>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "h_1", offset_of!(t__::C::logos_demo_K_t, h_1), size_of::<t__::C::logos_demo_K_H_TU1_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "i", offset_of!(t__::C::logos_demo_K_t, i), size_of::<sdk__::abi::c::logos_schema_commitment_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "j", offset_of!(t__::C::logos_demo_K_t, j), size_of::<sdk__::abi::c::logos_tuple_size_0_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "l", offset_of!(t__::C::logos_demo_K_t, l), size_of::<sdk__::abi::c::logos_bstr_size_0_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "m", offset_of!(t__::C::logos_demo_K_t, m), size_of::<i8>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "n", offset_of!(t__::C::logos_demo_K_t, n), size_of::<u16>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "o", offset_of!(t__::C::logos_demo_K_t, o), size_of::<t__::C::logos_demo_Counter_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "p", offset_of!(t__::C::logos_demo_K_t, p), size_of::<sdk__::abi::c::logos_error_code_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "q", offset_of!(t__::C::logos_demo_K_t, q), size_of::<sdk__::abi::c::logos_error_detail_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_K_t", "type", offset_of!(t__::C::logos_demo_K_t, r#type), size_of::<t__::C::logos_demo_Names_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_demo_Record_t", size_of::<t__::C::logos_demo_Record_t>(), align_of::<t__::C::logos_demo_Record_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_demo_Record_t", "sub", offset_of!(t__::C::logos_demo_Record_t, sub), size_of::<t__::C::logos_demo_Record_Sub_t>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("demo.counter", &t__::demo::S__Counter, sdk__::typed::round_trip::<t__::demo::Counter>),
    ("demo.entry", &t__::demo::S__Entry, sdk__::typed::round_trip::<t__::demo::Entry>),
    ("demo.k", &t__::demo::S__K, sdk__::typed::round_trip::<t__::demo::K>),
    ("demo.leaf", &t__::demo::S__Leaf, sdk__::typed::round_trip::<t__::demo::Leaf>),
    ("demo.names", &t__::demo::S__Names, sdk__::typed::round_trip::<t__::demo::Names>),
    ("demo.pair", &t__::demo::S__Pair, sdk__::typed::round_trip::<t__::demo::Pair>),
    ("demo.record", &t__::demo::S__Record, sdk__::typed::round_trip::<t__::demo::Record>),
    ("demo.tree", &t__::demo::S__Tree, sdk__::typed::round_trip::<t__::demo::Tree>),
    ("demo.v", &t__::demo::S__V, sdk__::typed::round_trip::<t__::demo::V>),
    ("demo.value", &t__::demo::S__Value, sdk__::typed::round_trip::<t__::demo::Value>),
];
