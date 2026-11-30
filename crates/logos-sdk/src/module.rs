//! A module library's exported symbols [SPEC INTERFACE §2.6] and what they forward to
//! (stepSDK-plan §7.1 R2; planning's ruling for R2 and C2, 2026-11-26).
//!
//! `logos-sdk-gen` writes, for each module binding, `<stem>_module.rs`: every symbol of the
//! binding's export list as an `extern "C"` function with the header's signature. Two are
//! complete as description data: `_MODULE_name` returns the binding's module name and
//! `_MODULE_call_surface` the binding's call-surface descriptor. The others forward to a
//! [`Hooks`] implementation, which the crate that includes the module file names as `Hooks`
//! beside it:
//!
//! ```ignore
//! type Hooks = logos_sdk::module::Unimplemented;
//! #[path = "generated/shapes_module_module.rs"]
//! mod shapes_module_module;
//! ```
//!
//! The provider runtime (R3) implements [`Hooks`]; until then a module library links
//! [`Unimplemented`], which refuses every call.

use crate::abi::{
    LogosAsyncProviderApi, LogosModuleContext, LogosModuleInitInput, LogosResponseOwner,
    LogosResult,
};
use crate::diag;
use crate::failure::ErrorCode;
use std::ffi::{CStr, c_char, c_void};

/// A module binding, as its description gives it.
#[derive(Debug)]
pub struct Binding {
    /// The runtime module name, which `_MODULE_name` returns.
    pub module: &'static CStr,
    /// The exported symbols, by kind, in the export list's order.
    pub exports: &'static [(&'static str, &'static str)],
    /// The call-surface descriptor `_MODULE_call_surface` returns, for a provider.
    pub call_surface: Option<&'static [u8]>,
    /// The qualified name of each method with a `_CALL_` function, by its index in [`Hooks::call`].
    pub methods: &'static [&'static str],
}

/// What a module file's symbols forward to. Every function receives the binding and the
/// symbol's arguments unchanged; it is called from the exported symbol, on the caller's thread.
///
/// # Safety
///
/// The arguments are the ABI's: pointers the runtime passes, valid as INTERFACE §2.6 states for
/// each symbol. An implementation upholds the header's contract for each return value.
pub trait Hooks {
    /// `_MODULE_init`.
    ///
    /// # Safety
    ///
    /// `input` and `out_context` are the runtime's (INTERFACE §2.6).
    unsafe fn init(
        binding: &'static Binding,
        input: *const LogosModuleInitInput,
        out_context: *mut *mut LogosModuleContext,
    ) -> LogosResult;

    /// `_MODULE_destroy`.
    ///
    /// # Safety
    ///
    /// `module` is an instance `init` returned, destroyed once.
    unsafe fn destroy(binding: &'static Binding, module: *mut LogosModuleContext);

    /// `_MODULE_apply_configuration`.
    ///
    /// # Safety
    ///
    /// `module` is a live instance; `configuration` holds `len` bytes.
    unsafe fn apply_configuration(
        binding: &'static Binding,
        module: *mut LogosModuleContext,
        configuration: *const u8,
        len: usize,
    ) -> LogosResult;

    /// `_MODULE_free`.
    ///
    /// # Safety
    ///
    /// `ptr` is null or a response buffer this library returned for `module`.
    unsafe fn free(binding: &'static Binding, module: *mut LogosModuleContext, ptr: *mut c_void);

    /// `_MODULE_dispatch`.
    ///
    /// # Safety
    ///
    /// The runtime's arguments (INTERFACE §2.6).
    unsafe fn dispatch(
        binding: &'static Binding,
        module: *mut LogosModuleContext,
        method: *const c_char,
        params: *const u8,
        params_len: usize,
        out_response: *mut *mut u8,
        out_response_len: *mut usize,
    ) -> LogosResult;

    /// A `_CALL_` function: the method by its index in [`Binding::methods`], the module
    /// context, the response owner, and the address of each further parameter in the
    /// header's order.
    ///
    /// # Safety
    ///
    /// Each address points to a parameter of the C type the header gives it.
    unsafe fn call(
        binding: &'static Binding,
        method: usize,
        module: *mut LogosModuleContext,
        response_owner: *mut LogosResponseOwner,
        params: &[*const c_void],
    ) -> LogosResult;

    /// `_MODULE_async_api`: returns the immutable static async provider descriptor when the
    /// module exports the deferred surface (INTERFACE §2.9.2).
    fn async_api(_binding: &'static Binding) -> Option<&'static LogosAsyncProviderApi> {
        None
    }
}

/// The hooks of a module library with no implementation behind its symbols: R2's test
/// libraries, whose symbols exist to be exported and checked. Every call fails with
/// `LOGOS_ERR_MODULE`.
#[derive(Debug)]
pub enum Unimplemented {}

fn unimplemented(binding: &Binding, symbol: &str) -> LogosResult {
    diag::enter();
    let name = binding.module.to_string_lossy();
    diag::fail(ErrorCode::Module, &format!("{name}: {symbol} has no implementation"))
}

impl Hooks for Unimplemented {
    unsafe fn init(
        binding: &'static Binding,
        _input: *const LogosModuleInitInput,
        _out_context: *mut *mut LogosModuleContext,
    ) -> LogosResult {
        unimplemented(binding, "init")
    }

    unsafe fn destroy(_binding: &'static Binding, _module: *mut LogosModuleContext) {
        diag::enter();
    }

    unsafe fn apply_configuration(
        binding: &'static Binding,
        _module: *mut LogosModuleContext,
        _configuration: *const u8,
        _len: usize,
    ) -> LogosResult {
        unimplemented(binding, "apply_configuration")
    }

    unsafe fn free(
        _binding: &'static Binding,
        _module: *mut LogosModuleContext,
        _ptr: *mut c_void,
    ) {
        diag::enter();
    }

    unsafe fn dispatch(
        binding: &'static Binding,
        _module: *mut LogosModuleContext,
        _method: *const c_char,
        _params: *const u8,
        _params_len: usize,
        _out_response: *mut *mut u8,
        _out_response_len: *mut usize,
    ) -> LogosResult {
        unimplemented(binding, "dispatch")
    }

    unsafe fn call(
        binding: &'static Binding,
        method: usize,
        _module: *mut LogosModuleContext,
        _response_owner: *mut LogosResponseOwner,
        _params: &[*const c_void],
    ) -> LogosResult {
        let name = binding.methods.get(method).copied().unwrap_or("an unknown method");
        unimplemented(binding, name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static BINDING: Binding = Binding {
        module: c"stub_module",
        exports: &[("name", "logos_stub_module_MODULE_name")],
        call_surface: None,
        methods: &["stub.ping"],
    };

    #[test]
    fn unimplemented_refuses() {
        // SAFETY: the stub reads none of its pointer arguments.
        let r = unsafe {
            <Unimplemented as Hooks>::call(
                &BINDING,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &[],
            )
        };
        assert_eq!(r.code, ErrorCode::Module.raw());
        // SAFETY: a failed result's message is a NUL-terminated string in this thread's buffer.
        let m = unsafe { CStr::from_ptr(r.message) };
        assert_eq!(m.to_str().unwrap(), "stub_module: stub.ping has no implementation");
    }
}
