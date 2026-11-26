// quiet_module_module.rs: the exported symbols of module quiet_module, rendered by logos-sdk-gen from
// description format version 1. A sibling of quiet_module_types; the including crate names
// the `logos_sdk::module::Hooks` they forward to as `Hooks` beside it. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::quiet_module_types as t__;
use ::logos_sdk as sdk__;
type H__ = super::Hooks;

/// The binding the hooks receive.
#[rustfmt::skip]
pub static BINDING: sdk__::module::Binding = sdk__::module::Binding { module: c"quiet_module", exports: t__::EXPORTS, call_surface: ::core::option::Option::None, methods: &[] };

/// `logos_quiet_module_MODULE_name` (INTERFACE §2.6).
#[rustfmt::skip]
#[unsafe(no_mangle)]
pub extern "C" fn logos_quiet_module_MODULE_name() -> *const ::core::ffi::c_char { BINDING.module.as_ptr() }

/// `logos_quiet_module_MODULE_init` (INTERFACE §2.6).
#[rustfmt::skip]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn logos_quiet_module_MODULE_init(input: *const sdk__::abi::c::logos_module_init_input_t, out_context: *mut *mut sdk__::abi::c::logos_module_context_t) -> sdk__::abi::c::logos_result_t {
    // SAFETY: the runtime's arguments, passed on unchanged.
    unsafe { <H__ as sdk__::module::Hooks>::init(&BINDING, input, out_context) }
}

/// `logos_quiet_module_MODULE_destroy` (INTERFACE §2.6).
#[rustfmt::skip]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn logos_quiet_module_MODULE_destroy(module: *mut sdk__::abi::c::logos_module_context_t) {
    // SAFETY: the runtime's arguments, passed on unchanged.
    unsafe { <H__ as sdk__::module::Hooks>::destroy(&BINDING, module) }
}

