//! Typed consumer client renderer (`<stem>_client.rs`) for `logos-sdk-gen`
//! (stepSDK-plan §3.5, §7.1 R5).
//!
//! For every provider module binding, `<stem>_client.rs` emits:
//! - `pub struct Client` wrapping `logos_sdk::consumer::Route`;
//! - for every exposed method:
//!   - `<bare>(&self, request) -> Result<Resp, Failure>` (blocking sync call),
//!   - `<bare>_async(&self, request, timeout_ms) -> AsyncCall<Resp>` (runtime-neutral future),
//!   - `prepare_<bare>(&self, request, timeout_ms, on_done) -> Result<PreparedCall, Failure>`
//!     (callback form);
//! - for every declared event:
//!   - `subscribe_<event>(&self, on_event, on_end) -> Result<Subscription, Failure>`.

use crate::names::{camel, ident, lit, modules, split};
use crate::provider_gen::ProviderContext;
use crate::rust::ALLOWS;
use std::collections::HashMap;
use std::fmt::Write as _;

type R<T> = Result<T, String>;

fn decl_rust_path(ctx: &ProviderContext<'_>, doc: usize, qname: &str) -> R<String> {
    if let Some(p) = ctx.rust_type_at.get(&(doc, qname.to_owned(), Vec::new())) {
        return Ok(format!("t__::{p}"));
    }
    let (ns, local) = split(qname)?;
    let mut s = "t__::".to_owned();
    for m in modules(ns) {
        s.push_str(&m);
        s.push_str("::");
    }
    s.push_str(&camel(local));
    Ok(s)
}

fn method_ident(bare: &str) -> String {
    ident(&bare.replace('.', "_"))
}

/// Renders `<stem>_client.rs` for a module binding; `None` if the description has no binding.
pub fn render_client(ctx: &ProviderContext<'_>) -> R<Option<String>> {
    let d = ctx.d;
    let Some(binding) = &d.binding else { return Ok(None) };
    let stem = &d.c.stem;

    let mut o = String::new();
    let _ = writeln!(
        o,
        "// {stem}_client.rs: typed consumer client for module {}, rendered by logos-sdk-gen\n\
         // from description format version 1. A sibling of {stem}_types. Do not edit.\n{ALLOWS}\n",
        binding.module
    );
    let _ = writeln!(o, "use super::{stem}_types as t__;");
    let _ = writeln!(o, "use {} as sdk__;\n", ctx.sdk);

    let _ = writeln!(
        o,
        "/// Typed consumer client over a materialized [`sdk__::consumer::Route`].\n\
         #[derive(Clone, Debug)]\n\
         pub struct Client {{\n    \
         route: sdk__::consumer::Route,\n\
         }}\n\n\
         #[rustfmt::skip]\n\
         impl Client {{\n    \
         /// Wraps a materialized route.\n    \
         pub fn new(route: sdk__::consumer::Route) -> Self {{ Self {{ route }} }}\n\n    \
         /// Borrows the underlying route handle.\n    \
         pub fn route(&self) -> &sdk__::consumer::Route {{ &self.route }}\n"
    );

    for m in &d.surface.methods {
        let bare_lit = lit(&m.bare);
        let fn_name = method_ident(&m.bare);
        let async_name = ident(&format!("{}_async", m.bare.replace('.', "_")));
        let prep_name = ident(&format!("prepare_{}", m.bare.replace('.', "_")));
        let req_ty = decl_rust_path(ctx, m.doc as usize, &m.request)?;
        let resp_ty = decl_rust_path(ctx, m.doc as usize, &m.response)?;
        let sreq = m.sensitive_request;
        let sresp = m.sensitive_response;
        let req_param =
            if sreq { format!("&sdk__::wipe::Sensitive<{req_ty}>") } else { format!("&{req_ty}") };
        let req_ref = if sreq { "request.expose()" } else { "request" };
        let resp_ret =
            if sresp { format!("sdk__::wipe::Sensitive<{resp_ty}>") } else { resp_ty.clone() };

        // Sync call
        if sresp {
            let _ = writeln!(
                o,
                "    /// Blocking call to `{}` (`{}`).\n    \
                 pub fn {fn_name}(&self, request: {req_param}) -> ::core::result::Result<{resp_ret}, sdk__::failure::Failure> {{\n        \
                 self.route.call_typed::<{req_ty}, {resp_ty}>({bare_lit}, {req_ref}, {sreq}, true).map(sdk__::wipe::Sensitive::new)\n    }}\n",
                m.bare, m.name
            );
        } else {
            let _ = writeln!(
                o,
                "    /// Blocking call to `{}` (`{}`).\n    \
                 pub fn {fn_name}(&self, request: {req_param}) -> ::core::result::Result<{resp_ret}, sdk__::failure::Failure> {{\n        \
                 self.route.call_typed::<{req_ty}, {resp_ty}>({bare_lit}, {req_ref}, {sreq}, false)\n    }}\n",
                m.bare, m.name
            );
        }

        // Async future call
        if sresp {
            let _ = writeln!(
                o,
                "    /// Asynchronous future call to `{}` (`{}`).\n    \
                 pub fn {async_name}(&self, request: {req_param}, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<{resp_ret}> {{\n        \
                 self.route.call_async_sensitive::<{req_ty}, {resp_ty}>({bare_lit}, {req_ref}, timeout_ms, {sreq})\n    }}\n",
                m.bare, m.name
            );
        } else {
            let _ = writeln!(
                o,
                "    /// Asynchronous future call to `{}` (`{}`).\n    \
                 pub fn {async_name}(&self, request: {req_param}, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<{resp_ret}> {{\n        \
                 self.route.call_async_typed::<{req_ty}, {resp_ty}>({bare_lit}, {req_ref}, timeout_ms, {sreq}, false)\n    }}\n",
                m.bare, m.name
            );
        }

        // Prepared callback call
        if sresp {
            let _ = writeln!(
                o,
                "    /// Prepares an asynchronous callback call to `{}` (`{}`).\n    \
                 pub fn {prep_name}(&self, request: {req_param}, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<{resp_ret}, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {{\n        \
                 self.route.prepare_typed::<{req_ty}, {resp_ty}>({bare_lit}, {req_ref}, timeout_ms, {sreq}, true, move |r__| on_done(r__.map(sdk__::wipe::Sensitive::new)))\n    }}\n",
                m.bare, m.name
            );
        } else {
            let _ = writeln!(
                o,
                "    /// Prepares an asynchronous callback call to `{}` (`{}`).\n    \
                 pub fn {prep_name}(&self, request: {req_param}, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<{resp_ret}, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {{\n        \
                 self.route.prepare_typed::<{req_ty}, {resp_ty}>({bare_lit}, {req_ref}, timeout_ms, {sreq}, false, on_done)\n    }}\n",
                m.bare, m.name
            );
        }
    }

    // Event subscriptions: use short local name if unique, else full underscored id.
    let mut local_counts: HashMap<&str, usize> = HashMap::new();
    for e in &d.surface.events {
        let local = e.id.rsplit('.').next().unwrap_or(&e.id);
        *local_counts.entry(local).or_insert(0) += 1;
    }
    for e in &d.surface.events {
        let local = e.id.rsplit('.').next().unwrap_or(&e.id);
        let raw_suffix = if local_counts.get(local).copied().unwrap_or(0) == 1 {
            local.to_owned()
        } else {
            e.id.replace('.', "_")
        };
        let fn_name = ident(&format!("subscribe_{raw_suffix}"));
        let ev_ty = decl_rust_path(ctx, e.doc as usize, &e.id)?;
        let _ = writeln!(
            o,
            "    /// Subscribes to event `{}` (G339 1024 delivery bound).\n    \
             pub fn {fn_name}(&self, on_event: impl ::core::ops::Fn({ev_ty}) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {{\n        \
             self.route.subscribe::<{ev_ty}>(on_event, on_end)\n    }}\n",
            e.id
        );
    }

    let _ = writeln!(o, "}}");
    Ok(Some(o))
}
