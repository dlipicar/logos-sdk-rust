// recursive_probe.rs: the Rust side of the recursive layout probe, and its declarations
// for the checks, rendered by logos-sdk-gen. A sibling of recursive_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::recursive_types as t__;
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
    w__(&mut o__, format!("struct {} {} {}", "logos_recursive_Left_t", size_of::<t__::C::logos_recursive_Left_t>(), align_of::<t__::C::logos_recursive_Left_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_recursive_Left_t", "has_right", offset_of!(t__::C::logos_recursive_Left_t, has_right), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_recursive_Left_t", "right", offset_of!(t__::C::logos_recursive_Left_t, right), size_of::<*const t__::C::logos_recursive_Right_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_recursive_Node_t", size_of::<t__::C::logos_recursive_Node_t>(), align_of::<t__::C::logos_recursive_Node_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_recursive_Node_t", "has_next", offset_of!(t__::C::logos_recursive_Node_t, has_next), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_recursive_Node_t", "next", offset_of!(t__::C::logos_recursive_Node_t, next), size_of::<*const t__::C::logos_recursive_Node_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_recursive_Node_t", "value", offset_of!(t__::C::logos_recursive_Node_t, value), size_of::<u64>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_recursive_Right_t", size_of::<t__::C::logos_recursive_Right_t>(), align_of::<t__::C::logos_recursive_Right_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_recursive_Right_t", "has_left", offset_of!(t__::C::logos_recursive_Right_t, has_left), size_of::<bool>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_recursive_Right_t", "left", offset_of!(t__::C::logos_recursive_Right_t, left), size_of::<*const t__::C::logos_recursive_Left_t>()));
    w__(&mut o__, format!("struct {} {} {}", "logos_recursive_Branch_t", size_of::<t__::C::logos_recursive_Branch_t>(), align_of::<t__::C::logos_recursive_Branch_t>()));
    w__(&mut o__, format!("member {}.{} {} {}", "logos_recursive_Branch_t", "node", offset_of!(t__::C::logos_recursive_Branch_t, node), size_of::<t__::C::logos_recursive_Node_t>()));
    o__
}

/// Each declaration: its name, its schema node and its round trip.
#[rustfmt::skip]
pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> ::core::option::Option<::std::vec::Vec<u8>>)] = &[
    ("recursive.branch", &t__::recursive::S__Branch, sdk__::typed::round_trip::<t__::recursive::Branch>),
    ("recursive.left", &t__::recursive::S__Left, sdk__::typed::round_trip::<t__::recursive::Left>),
    ("recursive.node", &t__::recursive::S__Node, sdk__::typed::round_trip::<t__::recursive::Node>),
    ("recursive.right", &t__::recursive::S__Right, sdk__::typed::round_trip::<t__::recursive::Right>),
];
