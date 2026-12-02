//! Shared-mode provider renderer (`<stem>_provider.rs`) for `logos-sdk-gen`
//! (stepSDK-plan §3.2, §7.1 R3).
//!
//! For a module binding, `<stem>_provider.rs` writes:
//! - `pub trait Provider: Send + Sync + 'static`: `init`, optional `destroy`, optional
//!   `apply_configuration`, and one method per exposed method of `surface.methods` (wrapping
//!   marked requests/responses in `logos_sdk::wipe::Sensitive`);
//! - iterative C-mirror ↔ `Value` converters (`c_in_*`, `c_out_*`) for every struct/choice in
//!   `c.defs` using `logos_sdk::convert::{InFrame, OutFrame, run_in, run_out}` (O(1) native stack
//!   even at depth 1024);
//! - `pub struct Runtime<M>(PhantomData<M>)` implementing `logos_sdk::provider::SharedRuntime`,
//!   which handles `init`, `destroy`, `apply_configuration`, `dispatch`, and every typed `_CALL_`
//!   function.
//!
//! A module crate wires its `cdylib` exports with two lines beside `<stem>_module.rs`:
//! ```ignore
//! pub type Hooks = logos_sdk::provider::SharedHooks<my_module_provider::Runtime<MyModule>>;
//! ```

use crate::model::*;
use crate::names::{camel, ident, lit, modules, split};
use crate::rust::ALLOWS;
use std::collections::HashMap;
use std::fmt::Write as _;

type R<T> = Result<T, String>;

/// Information the main renderer passes to the provider renderer.
pub struct ProviderContext<'a> {
    pub d: &'a Description,
    pub sdk: &'a str,
    /// Maps `(doc_index, owner_decl_name, schema_path)` to the Rust type path under `t__::`.
    pub rust_type_at: &'a HashMap<(usize, String, Vec<Segment>), String>,
    /// Rust path under `t__::configuration::` for `configuration.root`, if configured.
    pub config_root_ty: Option<String>,
}

/// Leaf C scalar kinds after resolving constraint typedefs and `CDef::Alias` chains.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CLeaf {
    Bool,
    Uint(u8),
    Int(u8),
    Text,
    ErrorCode,
    BstrSize0,
    TupleSize0,
}

/// Classification of a single C type (after resolving aliases and constraints).
#[derive(Clone, Debug, PartialEq, Eq)]
enum CTarget {
    Leaf(CLeaf),
    /// Aggregate in `d.c.defs` by its `type_name`.
    LocalAgg(String),
    /// Fixed common aggregate in `logos_sdk::convert` by its C `type_name`.
    CommonAgg(&'static str),
}

const COMMON_AGGS: &[&str] = &[
    "logos_schema_commitment_t",
    "logos_error_detail_t",
    "logos_invalid_params_reason_t",
    "logos_invalid_params_path_segment_t",
    "logos_invalid_params_detail_t",
];

struct Gen<'a> {
    ctx: &'a ProviderContext<'a>,
    d: &'a Description,
    aliases: HashMap<String, String>,
    aggs: HashMap<String, usize>,
    halves: HashMap<(u32, String), &'a CHalf>,
    decls: HashMap<(usize, String), &'a Declaration>,
}

/// Renders `<stem>_provider.rs` for a module binding; `None` if the description has no binding.
pub fn render_provider(ctx: &ProviderContext<'_>) -> R<Option<String>> {
    let d = ctx.d;
    let Some(binding) = &d.binding else { return Ok(None) };

    let mut aliases = HashMap::new();
    for (name, aliased) in &d.c.constraints {
        aliases.insert(name.clone(), aliased.clone());
    }
    let mut aggs = HashMap::new();
    for (idx, def) in d.c.defs.iter().enumerate() {
        match def {
            CDef::Alias { type_name, aliased } => {
                aliases.insert(type_name.clone(), aliased.clone());
            }
            CDef::Struct(a) | CDef::Choice(a, _) => {
                aggs.insert(a.type_name.clone(), idx);
            }
            CDef::Enum(_) => {}
        }
    }
    let mut halves = HashMap::new();
    for h in &d.c.halves {
        halves.insert((h.doc, h.name.clone()), h);
    }
    let mut decls = HashMap::new();
    for (di, doc) in d.documents.iter().enumerate() {
        for decl in &doc.declarations {
            decls.insert((di, decl.name.clone()), decl);
        }
    }

    let g = Gen { ctx, d, aliases, aggs, halves, decls };
    g.emit(binding).map(Some)
}

impl<'a> Gen<'a> {
    fn emit(&self, binding: &Binding) -> R<String> {
        let stem = &self.d.c.stem;
        let mut o = String::new();
        let _ = writeln!(
            o,
            "// {stem}_provider.rs: the shared-mode provider trait, C converters and runtime\n\
             // bridge of module {}, rendered by logos-sdk-gen from description format version 1.\n\
             // A sibling of {stem}_types. Do not edit.\n{ALLOWS}\n",
            binding.module
        );
        let _ = writeln!(o, "use super::{stem}_types as t__;");
        let _ = writeln!(o, "use {} as sdk__;\n", self.ctx.sdk);

        self.emit_trait(&mut o)?;
        self.emit_confined_trait(&mut o)?;
        self.emit_converters(&mut o)?;
        self.emit_runtime(&mut o)?;
        self.emit_confined_runtime(&mut o)?;
        Ok(o)
    }

    fn decl_rust_path(&self, doc: usize, qname: &str) -> R<String> {
        if let Some(p) = self.ctx.rust_type_at.get(&(doc, qname.to_owned(), Vec::new())) {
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

    fn emit_trait(&self, o: &mut String) -> R<()> {
        let _ = writeln!(
            o,
            "/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8)."
        );
        let _ = writeln!(o, "#[rustfmt::skip]\npub trait Provider: Send + Sync + 'static {{");
        if let Some(cfg_ty) = &self.ctx.config_root_ty {
            let _ = writeln!(
                o,
                "    /// Initializes a module instance with its checked configuration.\n    \
                 fn init(init: sdk__::provider::ModuleInit, config: t__::configuration::{cfg_ty}) -> \
                 ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;"
            );
        } else {
            let _ = writeln!(
                o,
                "    /// Initializes a module instance.\n    \
                 fn init(init: sdk__::provider::ModuleInit) -> \
                 ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;"
            );
        }
        let _ = writeln!(
            o,
            "    /// Optional teardown hook run during `_MODULE_destroy`.\n    \
             fn destroy(self) where Self: Sized {{}}"
        );
        if let (Some(cfg), Some(cfg_ty)) = (&self.d.configuration, &self.ctx.config_root_ty) {
            if cfg.live {
                let _ = writeln!(
                    o,
                    "    /// Applies a live configuration update (CONFIG §8).\n    \
                     fn apply_configuration(&self, config: t__::configuration::{cfg_ty}) -> \
                     ::core::result::Result<(), sdk__::failure::Failure>;"
                );
            }
        }
        for m in &self.d.surface.methods {
            let fn_name = Self::method_ident(&m.bare);
            let req_ty = self.decl_rust_path(m.doc as usize, &m.request)?;
            let resp_ty = self.decl_rust_path(m.doc as usize, &m.response)?;
            let req_arg = if m.sensitive_request {
                format!("sdk__::wipe::Sensitive<{req_ty}>")
            } else {
                req_ty
            };
            let resp_ret = if m.sensitive_response {
                format!("sdk__::wipe::Sensitive<{resp_ty}>")
            } else {
                resp_ty
            };
            let _ = writeln!(
                o,
                "    /// Handles `{}` (`{}`).\n    \
                 fn {fn_name}(&self, request: {req_arg}) -> \
                 ::core::result::Result<{resp_ret}, sdk__::failure::Failure>;",
                m.bare, m.name
            );
        }
        let _ = writeln!(o, "}}\n");
        Ok(())
    }

    fn emit_confined_trait(&self, o: &mut String) -> R<()> {
        let _ = writeln!(
            o,
            "/// The confined-mode provider trait for this module (G335, INTERFACE §2.9.2).\n\
             /// The module type need not be `Send` or `Sync`: it is created, invoked, destroyed,\n\
             /// and dropped exclusively on its confined module thread."
        );
        let _ = writeln!(
            o,
            "#[rustfmt::skip]\npub trait ConfinedProvider: ::core::marker::Sized + 'static {{"
        );
        if let Some(cfg_ty) = &self.ctx.config_root_ty {
            let _ = writeln!(
                o,
                "    /// Initializes a confined module instance on its module thread with its checked configuration.\n    \
                 fn init(init: sdk__::async_provider::ConfinedModuleInit, config: t__::configuration::{cfg_ty}) -> \
                 ::core::result::Result<Self, sdk__::failure::Failure>;"
            );
        } else {
            let _ = writeln!(
                o,
                "    /// Initializes a confined module instance on its module thread.\n    \
                 fn init(init: sdk__::async_provider::ConfinedModuleInit) -> \
                 ::core::result::Result<Self, sdk__::failure::Failure>;"
            );
        }
        let _ = writeln!(
            o,
            "    /// Optional teardown hook run on the module thread during destroy step 2 (Fable S6).\n    \
             fn destroy(&self) {{}}"
        );
        if let (Some(cfg), Some(cfg_ty)) = (&self.d.configuration, &self.ctx.config_root_ty) {
            if cfg.live {
                let _ = writeln!(
                    o,
                    "    /// Applies a live configuration update on the module thread (CONFIG §8).\n    \
                     fn apply_configuration(&self, config: t__::configuration::{cfg_ty}) -> \
                     ::core::result::Result<(), sdk__::failure::Failure>;"
                );
            }
        }
        for m in &self.d.surface.methods {
            let fn_name = Self::method_ident(&m.bare);
            let req_ty = self.decl_rust_path(m.doc as usize, &m.request)?;
            let resp_ty = self.decl_rust_path(m.doc as usize, &m.response)?;
            let req_arg = if m.sensitive_request {
                format!("sdk__::wipe::Sensitive<{req_ty}>")
            } else {
                req_ty
            };
            let resp_ret = if m.sensitive_response {
                format!("sdk__::wipe::Sensitive<{resp_ty}>")
            } else {
                resp_ty
            };
            let _ = writeln!(
                o,
                "    /// Handles `{}` (`{}`) asynchronously on the confined module thread.\n    \
                 fn {fn_name}(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: {req_arg}) -> \
                 ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<{resp_ret}, sdk__::failure::Failure>> + 'static>>;",
                m.bare, m.name
            );
        }
        let _ = writeln!(o, "}}\n");
        Ok(())
    }

    // Type / schema resolution helpers ---------------------------------------------------------

    /// Resolves a C type spelling (after stripping `const` / `*` if requested) to its `CTarget`.
    fn classify_ctype(&self, raw_ctype: &str) -> R<CTarget> {
        let mut cur = raw_ctype.trim().to_owned();
        for _ in 0..64 {
            if let Some(next) = self.aliases.get(&cur) {
                cur = next.trim().to_owned();
                continue;
            }
            break;
        }
        if let Some(&common) = COMMON_AGGS.iter().find(|&&n| n == cur.as_str()) {
            return Ok(CTarget::CommonAgg(common));
        }
        if self.aggs.contains_key(&cur) {
            return Ok(CTarget::LocalAgg(cur));
        }
        let leaf = match cur.as_str() {
            "bool" => CLeaf::Bool,
            "uint8_t" => CLeaf::Uint(8),
            "uint16_t" => CLeaf::Uint(16),
            "uint32_t" => CLeaf::Uint(32),
            "uint64_t" => CLeaf::Uint(64),
            "int8_t" => CLeaf::Int(8),
            "int16_t" => CLeaf::Int(16),
            "int32_t" => CLeaf::Int(32),
            "int64_t" => CLeaf::Int(64),
            "const char*" | "const char *" => CLeaf::Text,
            "logos_error_code_t" => CLeaf::ErrorCode,
            "logos_bstr_size_0_t" => CLeaf::BstrSize0,
            "logos_tuple_size_0_t" => CLeaf::TupleSize0,
            other => {
                return Err(format!(
                    "provider_gen: cannot classify C type {raw_ctype:?} (resolved {other:?})"
                ));
            }
        };
        Ok(CTarget::Leaf(leaf))
    }

    fn c_rust_type(&self, c_name: &str) -> R<String> {
        let mut cur = c_name.trim().to_owned();
        if COMMON_AGGS.contains(&cur.as_str())
            || cur == "logos_error_code_t"
            || cur == "logos_bstr_size_0_t"
            || cur == "logos_tuple_size_0_t"
        {
            return Ok(format!("sdk__::abi::c::{cur}"));
        }
        if self.aggs.contains_key(&cur) || self.aliases.contains_key(&cur) {
            return Ok(format!("t__::C::{cur}"));
        }
        cur = cur.replace('*', " * ");
        let toks: Vec<&str> = cur.split_whitespace().collect();
        match toks.as_slice() {
            ["bool"] => Ok("bool".into()),
            ["uint8_t"] => Ok("u8".into()),
            ["uint16_t"] => Ok("u16".into()),
            ["uint32_t"] => Ok("u32".into()),
            ["uint64_t"] => Ok("u64".into()),
            ["int8_t"] => Ok("i8".into()),
            ["int16_t"] => Ok("i16".into()),
            ["int32_t"] => Ok("i32".into()),
            ["int64_t"] => Ok("i64".into()),
            ["size_t"] => Ok("usize".into()),
            ["const", "char", "*"] => Ok("*const ::std::ffi::c_char".into()),
            ["const", "uint8_t", "*"] => Ok("*const u8".into()),
            _ => Err(format!("provider_gen: cannot spell Rust C type for {c_name:?}")),
        }
    }

    fn step_in_path(&self, target: &CTarget) -> Option<String> {
        match target {
            CTarget::LocalAgg(n) => Some(format!("c_in_{n}")),
            CTarget::CommonAgg(n) => Some(format!("sdk__::convert::c_in_{n}")),
            CTarget::Leaf(_) => None,
        }
    }

    fn step_out_path(&self, target: &CTarget) -> Option<String> {
        match target {
            CTarget::LocalAgg(n) => Some(format!("c_out_{n}")),
            CTarget::CommonAgg(n) => Some(format!("sdk__::convert::c_out_{n}")),
            CTarget::Leaf(_) => None,
        }
    }

    /// Walks `path` from declaration `owner` in `doc` and resolves references.
    fn node_at(&self, doc: usize, owner: &str, path: &[Segment]) -> R<(usize, &'a Node)> {
        let decl = self
            .decls
            .get(&(doc, owner.to_owned()))
            .ok_or_else(|| format!("provider_gen: missing declaration {owner} in doc {doc}"))?;
        let mut cur_doc = doc;
        let mut cur = decl
            .body
            .as_ref()
            .ok_or_else(|| format!("provider_gen: declaration {owner} has no body"))?;
        for seg in path {
            (cur_doc, cur) = self.deref_node(cur_doc, cur)?;
            cur = match (cur, seg) {
                (Node::Map(fields, _), Segment::Field(name)) => {
                    &fields
                        .iter()
                        .find(|f| f.name == *name)
                        .ok_or_else(|| format!("provider_gen: {owner}: no field {name}"))?
                        .node
                }
                (Node::List(el), Segment::ListElement) => el,
                (Node::Tuple(items), Segment::TuplePosition(k)) => items
                    .get(*k as usize)
                    .ok_or_else(|| format!("provider_gen: {owner}: no tuple item {k}"))?,
                (Node::Choice(arms, _), Segment::ChoiceArm(k)) => arms
                    .get(*k as usize)
                    .ok_or_else(|| format!("provider_gen: {owner}: no choice arm {k}"))?,
                _ => {
                    return Err(format!("provider_gen: {owner}: cannot step {seg:?} on {cur:?}"));
                }
            };
        }
        self.deref_node(cur_doc, cur)
    }

    fn deref_node(&self, mut doc: usize, mut n: &'a Node) -> R<(usize, &'a Node)> {
        for _ in 0..64 {
            match n {
                Node::LocalRef(target) => {
                    let decl = self
                        .decls
                        .get(&(doc, target.clone()))
                        .ok_or_else(|| format!("provider_gen: missing local ref {target}"))?;
                    n = decl.body.as_ref().ok_or("method as local ref")?;
                }
                Node::ImportedRef(Some(d2), target) => {
                    doc = *d2 as usize;
                    let decl = self
                        .decls
                        .get(&(doc, target.clone()))
                        .ok_or_else(|| format!("provider_gen: missing imported ref {target}"))?;
                    n = decl.body.as_ref().ok_or("method as imported ref")?;
                }
                _ => return Ok((doc, n)),
            }
        }
        Err("provider_gen: reference cycle".into())
    }

    /// Expression producing `Result<Value, String>` (or `Value` with `?`) from a leaf C expression `e`.
    fn read_leaf(leaf: CLeaf, e: &str) -> String {
        match leaf {
            CLeaf::Bool => format!("sdk__::cbor::Value::Bool({e})"),
            CLeaf::Uint(64) => format!("sdk__::cbor::Value::Uint({e})"),
            CLeaf::Uint(_) => format!("sdk__::cbor::Value::Uint(u64::from({e}))"),
            CLeaf::Int(64) => format!("sdk__::convert::in_signed({e})"),
            CLeaf::Int(_) => format!("sdk__::convert::in_signed(i64::from({e}))"),
            CLeaf::Text => format!("unsafe {{ sdk__::arena::in_text({e})? }}"),
            CLeaf::ErrorCode => format!("sdk__::convert::in_error_code({e})"),
            CLeaf::BstrSize0 => {
                format!("{{ let _ = {e}; sdk__::cbor::Value::Bytes(::std::vec::Vec::new()) }}")
            }
            CLeaf::TupleSize0 => {
                format!("{{ let _ = {e}; sdk__::cbor::Value::Array(::std::vec::Vec::new()) }}")
            }
        }
    }

    /// Expression producing the leaf C value (using `?`) from `&Value` expression `v` and arena `a__`.
    fn write_leaf(leaf: CLeaf, v: &str) -> String {
        match leaf {
            CLeaf::Bool => format!("sdk__::convert::out_bool({v})?"),
            CLeaf::Uint(8) => format!("sdk__::convert::out_u8({v})?"),
            CLeaf::Uint(16) => format!("sdk__::convert::out_u16({v})?"),
            CLeaf::Uint(32) => format!("sdk__::convert::out_u32({v})?"),
            CLeaf::Uint(_) => format!("sdk__::convert::out_u64({v})?"),
            CLeaf::Int(8) => format!("sdk__::convert::out_i8({v})?"),
            CLeaf::Int(16) => format!("sdk__::convert::out_i16({v})?"),
            CLeaf::Int(32) => format!("sdk__::convert::out_i32({v})?"),
            CLeaf::Int(_) => format!("sdk__::convert::out_i64({v})?"),
            CLeaf::Text => format!("sdk__::convert::out_text(a__, {v})?"),
            CLeaf::ErrorCode => format!("sdk__::convert::out_error_code({v})?"),
            CLeaf::BstrSize0 => format!("sdk__::convert::out_bstr_size_0({v})?"),
            CLeaf::TupleSize0 => format!("sdk__::convert::out_tuple_size_0({v})?"),
        }
    }

    fn literal_value_expr(l: &Literal) -> String {
        match l {
            Literal::Bool(b) => format!("sdk__::cbor::Value::Bool({b})"),
            Literal::Unsigned(n) => format!("sdk__::cbor::Value::Uint({n}u64)"),
            Literal::Signed(n) => format!("sdk__::convert::in_signed({n}i64)"),
            Literal::Text(t) => format!("sdk__::cbor::Value::text({})", lit(t)),
        }
    }

    // Converters for every CDef::Struct and CDef::Choice ---------------------------------------

    fn emit_converters(&self, o: &mut String) -> R<()> {
        for def in &self.d.c.defs {
            match def {
                CDef::Struct(a) => self.emit_struct_converters(o, a)?,
                CDef::Choice(a, c) => self.emit_choice_converters(o, a, c)?,
                CDef::Alias { .. } | CDef::Enum(_) => {}
            }
        }
        Ok(())
    }

    fn emit_struct_converters(&self, o: &mut String, a: &CAggregate) -> R<()> {
        let owner = a.key.split('#').next().unwrap_or("");
        let (_, node) = self.node_at(a.doc as usize, owner, &a.path)?;
        match node {
            Node::Primitive(Scalar::Bstr, size) => self.emit_bstr_struct(o, a, *size),
            Node::List(_) => self.emit_list_struct(o, a),
            Node::Tuple(items) => self.emit_tuple_struct(o, a, items.len()),
            Node::Map(fields, _) => self.emit_map_struct(o, a, fields),
            other => Err(format!(
                "provider_gen: unexpected node {other:?} for CDef::Struct {}",
                a.type_name
            )),
        }
    }

    fn emit_bstr_struct(&self, o: &mut String, a: &CAggregate, size: Option<(u64, u64)>) -> R<()> {
        let tn = &a.type_name;
        match size {
            Some((0, 0)) => {
                let _ = writeln!(
                    o,
                    "#[rustfmt::skip]\nunsafe fn c_in_{tn}(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {{\n    \
                     sdk__::convert::depth_check(f__.depth)?;\n    \
                     ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(::std::vec::Vec::new())))\n}}\n\
                     #[rustfmt::skip]\nunsafe fn c_out_{tn}<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {{\n    \
                     sdk__::convert::depth_check(f__.depth)?;\n    \
                     let _ = sdk__::convert::out_bstr_size_0(f__.v)?;\n    \
                     ::core::result::Result::Ok(::core::option::Option::None)\n}}\n"
                );
            }
            Some((n, m)) if n == m && n > 0 => {
                let _ = writeln!(
                    o,
                    "#[rustfmt::skip]\nunsafe fn c_in_{tn}(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {{\n    \
                     sdk__::convert::depth_check(f__.depth)?;\n    \
                     let s__ = unsafe {{ &*f__.src.cast::<t__::C::{tn}>() }};\n    \
                     ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))\n}}\n\
                     #[rustfmt::skip]\nunsafe fn c_out_{tn}<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {{\n    \
                     sdk__::convert::depth_check(f__.depth)?;\n    \
                     let d__ = unsafe {{ &mut *f__.dst.cast::<t__::C::{tn}>() }};\n    \
                     sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;\n    \
                     ::core::result::Result::Ok(::core::option::Option::None)\n}}\n"
                );
            }
            _ => {
                let _ = writeln!(
                    o,
                    "#[rustfmt::skip]\nunsafe fn c_in_{tn}(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {{\n    \
                     sdk__::convert::depth_check(f__.depth)?;\n    \
                     let s__ = unsafe {{ &*f__.src.cast::<t__::C::{tn}>() }};\n    \
                     ::core::result::Result::Ok(sdk__::convert::InAction::Done(unsafe {{ sdk__::arena::in_bytes(s__.data, s__.len)? }}))\n}}\n\
                     #[rustfmt::skip]\nunsafe fn c_out_{tn}<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {{\n    \
                     sdk__::convert::depth_check(f__.depth)?;\n    \
                     let d__ = unsafe {{ &mut *f__.dst.cast::<t__::C::{tn}>() }};\n    \
                     let (p__, n__) = sdk__::convert::out_bytes(a__, f__.v)?;\n    \
                     d__.data = p__; d__.len = n__;\n    \
                     ::core::result::Result::Ok(::core::option::Option::None)\n}}\n"
                );
            }
        }
        Ok(())
    }

    fn emit_list_struct(&self, o: &mut String, a: &CAggregate) -> R<()> {
        let tn = &a.type_name;
        let items_m =
            a.members.iter().find(|m| m.role == "list").ok_or("list struct without list member")?;
        let count_m = a
            .members
            .iter()
            .find(|m| m.role == "count")
            .ok_or("list struct without count member")?;
        let iname = ident(&items_m.name);
        let cname = ident(&count_m.name);
        let elem_ctype = items_m.element.as_deref().ok_or("list member missing element")?;
        let target = self.classify_ctype(elem_ctype)?;
        let elem_rty = self.c_rust_type(elem_ctype)?;
        match &target {
            CTarget::Leaf(leaf) => {
                let rd = Self::read_leaf(*leaf, "el__");
                let wr = Self::write_leaf(*leaf, "x__");
                let _ = writeln!(
                    o,
                    "#[rustfmt::skip]\nunsafe fn c_in_{tn}(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {{\n    \
                     sdk__::convert::depth_check(f__.depth)?;\n    \
                     let s__ = unsafe {{ &*f__.src.cast::<t__::C::{tn}>() }};\n    \
                     let n__ = sdk__::arena::counted(s__.{iname}, s__.{cname})?;\n    \
                     let mut out__ = sdk__::convert::PartialArray::new(n__);\n    \
                     for i__ in 0..n__ {{ let el__ = unsafe {{ *s__.{iname}.add(i__) }}; out__.push({rd}); }}\n    \
                     ::core::result::Result::Ok(sdk__::convert::InAction::Done(out__.finish()))\n}}\n\
                     #[rustfmt::skip]\nunsafe fn c_out_{tn}<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {{\n    \
                     sdk__::convert::depth_check(f__.depth)?;\n    \
                     let d__ = unsafe {{ &mut *f__.dst.cast::<t__::C::{tn}>() }};\n    \
                     let xs__ = f__.v.as_array().ok_or_else(|| ::std::string::String::from(\"expected array\"))?;\n    \
                     let buf__ = a__.list::<{elem_rty}>(xs__.len())?;\n    \
                     for (i__, x__) in xs__.iter().enumerate() {{ unsafe {{ *buf__.add(i__) = {wr}; }} }}\n    \
                     d__.{iname} = buf__.cast_const(); d__.{cname} = xs__.len();\n    \
                     ::core::result::Result::Ok(::core::option::Option::None)\n}}\n"
                );
            }
            _ => {
                let step_in = self.step_in_path(&target).unwrap();
                let step_out = self.step_out_path(&target).unwrap();
                let _ = writeln!(
                    o,
                    "#[rustfmt::skip]\nunsafe fn c_in_{tn}(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {{\n    \
                     sdk__::convert::depth_check(f__.depth)?;\n    \
                     let s__ = unsafe {{ &*f__.src.cast::<t__::C::{tn}>() }};\n    \
                     if f__.pc == 0 {{\n        \
                         let n__ = sdk__::arena::counted(s__.{iname}, s__.{cname})?;\n        \
                         if n__ == 0 {{ return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::std::vec::Vec::new()))); }}\n        \
                         f__.list = ::std::vec::Vec::with_capacity(n__);\n        \
                         f__.i = 1; f__.pc = 1;\n        \
                         return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new({step_in}, s__.{iname}.cast(), f__.depth + 1)));\n    \
                     }}\n    \
                     if let ::core::option::Option::Some(v__) = inc__ {{ f__.list.push(v__); }}\n    \
                     if f__.i < s__.{cname} {{\n        \
                         let idx__ = f__.i; f__.i += 1;\n        \
                         return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new({step_in}, unsafe {{ s__.{iname}.add(idx__) }}.cast(), f__.depth + 1)));\n    \
                     }}\n    \
                     ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list))))\n}}\n\
                     #[rustfmt::skip]\nunsafe fn c_out_{tn}<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {{\n    \
                     sdk__::convert::depth_check(f__.depth)?;\n    \
                     let d__ = unsafe {{ &mut *f__.dst.cast::<t__::C::{tn}>() }};\n    \
                     let xs__ = f__.v.as_array().ok_or_else(|| ::std::string::String::from(\"expected array\"))?;\n    \
                     if f__.pc == 0 {{\n        \
                         let buf__ = a__.list::<{elem_rty}>(xs__.len())?;\n        \
                         d__.{iname} = buf__.cast_const(); d__.{cname} = xs__.len();\n        \
                         if xs__.is_empty() {{ return ::core::result::Result::Ok(::core::option::Option::None); }}\n        \
                         f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1;\n        \
                         return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, &xs__[0], buf__.cast(), f__.depth + 1)));\n    \
                     }}\n    \
                     if f__.i < xs__.len() {{\n        \
                         let idx__ = f__.i; f__.i += 1;\n        \
                         let dst__ = unsafe {{ f__.list_dst.cast::<{elem_rty}>().add(idx__) }};\n        \
                         return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, &xs__[idx__], dst__.cast(), f__.depth + 1)));\n    \
                     }}\n    \
                     ::core::result::Result::Ok(::core::option::Option::None)\n}}\n"
                );
            }
        }
        Ok(())
    }

    fn emit_tuple_struct(&self, o: &mut String, a: &CAggregate, len: usize) -> R<()> {
        let tn = &a.type_name;
        if len == 0 {
            let _ = writeln!(
                o,
                "#[rustfmt::skip]\nunsafe fn c_in_{tn}(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {{\n    \
                 sdk__::convert::depth_check(f__.depth)?;\n    \
                 ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::std::vec::Vec::new())))\n}}\n\
                 #[rustfmt::skip]\nunsafe fn c_out_{tn}<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {{\n    \
                 sdk__::convert::depth_check(f__.depth)?;\n    \
                 let _ = sdk__::convert::out_tuple_size_0(f__.v)?;\n    \
                 ::core::result::Result::Ok(::core::option::Option::None)\n}}\n"
            );
            return Ok(());
        }

        // c_in: one step per member index `k`, using `f__.pc`
        let _ = writeln!(
            o,
            "#[rustfmt::skip]\nunsafe fn c_in_{tn}(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {{\n    \
             sdk__::convert::depth_check(f__.depth)?;\n    \
             let s__ = unsafe {{ &*f__.src.cast::<t__::C::{tn}>() }};\n    \
             if let ::core::option::Option::Some(v__) = inc__.take() {{ f__.list.push(v__); }}\n    \
             loop {{ match f__.pc {{"
        );
        for (k, m) in a.members.iter().enumerate() {
            let mn = ident(&m.name);
            let next_pc = k + 1;
            if let Some(n) = m.array_size {
                let _ = writeln!(
                    o,
                    "        {k} => {{ f__.list.push(sdk__::cbor::Value::Bytes(s__.{mn}[..{n}].to_vec())); f__.pc = {next_pc}; }}"
                );
                continue;
            }
            let target = self.classify_ctype(&m.ctype)?;
            match &target {
                CTarget::Leaf(leaf) => {
                    let rd = Self::read_leaf(*leaf, &format!("s__.{mn}"));
                    let _ = writeln!(
                        o,
                        "        {k} => {{ f__.list.push({rd}); f__.pc = {next_pc}; }}"
                    );
                }
                _ => {
                    let step_in = self.step_in_path(&target).unwrap();
                    let ptr_expr = if m.recursive {
                        format!("sdk__::arena::present(s__.{mn})?.cast()")
                    } else {
                        format!("(&raw const s__.{mn}).cast()")
                    };
                    let _ = writeln!(
                        o,
                        "        {k} => {{ f__.pc = {next_pc}; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new({step_in}, {ptr_expr}, f__.depth + 1))); }}"
                    );
                }
            }
        }
        let _ = writeln!(
            o,
            "        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))),\n    }} }}\n}}\n"
        );

        // c_out
        let _ = writeln!(
            o,
            "#[rustfmt::skip]\nunsafe fn c_out_{tn}<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {{\n    \
             sdk__::convert::depth_check(f__.depth)?;\n    \
             let d__ = unsafe {{ &mut *f__.dst.cast::<t__::C::{tn}>() }};\n    \
             let xs__ = f__.v.as_array().ok_or_else(|| ::std::string::String::from(\"expected tuple\"))?;\n    \
             if xs__.len() != {len} {{ return ::core::result::Result::Err(::std::string::String::from(\"tuple length mismatch\")); }}\n    \
             loop {{ match f__.pc {{"
        );
        for (k, m) in a.members.iter().enumerate() {
            let mn = ident(&m.name);
            let next_pc = k + 1;
            if m.array_size.is_some() {
                let _ = writeln!(
                    o,
                    "        {k} => {{ sdk__::convert::out_exact_bytes(&xs__[{k}], &mut d__.{mn})?; f__.pc = {next_pc}; }}"
                );
                continue;
            }
            let target = self.classify_ctype(&m.ctype)?;
            match &target {
                CTarget::Leaf(leaf) => {
                    let wr = Self::write_leaf(*leaf, &format!("&xs__[{k}]"));
                    let _ =
                        writeln!(o, "        {k} => {{ d__.{mn} = {wr}; f__.pc = {next_pc}; }}");
                }
                _ => {
                    let step_out = self.step_out_path(&target).unwrap();
                    if m.recursive {
                        let cty = self.c_rust_type(&m.ctype)?;
                        let _ = writeln!(
                            o,
                            "        {k} => {{ let p__ = a__.boxed::<{cty}>()?; d__.{mn} = p__.cast_const(); f__.pc = {next_pc}; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, &xs__[{k}], p__.cast(), f__.depth + 1))); }}"
                        );
                    } else {
                        let _ = writeln!(
                            o,
                            "        {k} => {{ f__.pc = {next_pc}; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, &xs__[{k}], (&raw mut d__.{mn}).cast(), f__.depth + 1))); }}"
                        );
                    }
                }
            }
        }
        let _ = writeln!(
            o,
            "        _ => return ::core::result::Result::Ok(::core::option::Option::None),\n    }} }}\n}}\n"
        );
        Ok(())
    }

    fn emit_map_struct(&self, o: &mut String, a: &CAggregate, fields: &[Field]) -> R<()> {
        let tn = &a.type_name;
        if fields.is_empty() {
            let _ = writeln!(
                o,
                "#[rustfmt::skip]\nunsafe fn c_in_{tn}(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {{\n    \
                 sdk__::convert::depth_check(f__.depth)?;\n    \
                 ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::std::vec::Vec::new())))\n}}\n\
                 #[rustfmt::skip]\nunsafe fn c_out_{tn}<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {{\n    \
                 sdk__::convert::depth_check(f__.depth)?;\n    \
                 ::core::result::Result::Ok(::core::option::Option::None)\n}}\n"
            );
            return Ok(());
        }

        // Group members by field name using `m.path`.
        let groups = self.group_map_members(fields, &a.members)?;

        // --- c_in ---
        let mut in_arms = Vec::new();
        let mut pc = 0usize;
        for g in &groups {
            let fname_lit = lit(&g.field.name);
            let pres_guard = g.presence.map(|pm| {
                format!("if !s__.{} {{ f__.pc = NEXT_PC; continue; }} ", ident(&pm.name))
            });
            match &g.shape {
                FieldShape::Leaf(m, leaf) => {
                    let mn = ident(&m.name);
                    let rd = Self::read_leaf(*leaf, &format!("s__.{mn}"));
                    let next = pc + 1;
                    let guard =
                        pres_guard.as_deref().unwrap_or("").replace("NEXT_PC", &next.to_string());
                    in_arms.push(format!(
                        "        {pc} => {{ {guard}f__.entries.push((sdk__::cbor::Value::text({fname_lit}), {rd})); f__.pc = {next}; }}"
                    ));
                    pc = next;
                }
                FieldShape::Array(m, n) => {
                    let mn = ident(&m.name);
                    let next = pc + 1;
                    let guard =
                        pres_guard.as_deref().unwrap_or("").replace("NEXT_PC", &next.to_string());
                    in_arms.push(format!(
                        "        {pc} => {{ {guard}f__.entries.push((sdk__::cbor::Value::text({fname_lit}), sdk__::cbor::Value::Bytes(s__.{mn}[..{n}].to_vec()))); f__.pc = {next}; }}"
                    ));
                    pc = next;
                }
                FieldShape::Bytes(bm, lm) => {
                    let bn = ident(&bm.name);
                    let ln = ident(&lm.name);
                    let next = pc + 1;
                    let guard =
                        pres_guard.as_deref().unwrap_or("").replace("NEXT_PC", &next.to_string());
                    in_arms.push(format!(
                        "        {pc} => {{ {guard}let v__ = unsafe {{ sdk__::arena::in_bytes(s__.{bn}, s__.{ln})? }}; f__.entries.push((sdk__::cbor::Value::text({fname_lit}), v__)); f__.pc = {next}; }}"
                    ));
                    pc = next;
                }
                FieldShape::Agg(m, target) => {
                    let mn = ident(&m.name);
                    let step_in = self.step_in_path(target).unwrap();
                    let recv_pc = pc + 1;
                    let next = pc + 2;
                    let guard =
                        pres_guard.as_deref().unwrap_or("").replace("NEXT_PC", &next.to_string());
                    let ptr_expr = if m.recursive {
                        format!("sdk__::arena::present(s__.{mn})?.cast()")
                    } else {
                        format!("(&raw const s__.{mn}).cast()")
                    };
                    in_arms.push(format!(
                        "        {pc} => {{ {guard}f__.pc = {recv_pc}; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new({step_in}, {ptr_expr}, f__.depth + 1))); }}"
                    ));
                    in_arms.push(format!(
                        "        {recv_pc} => {{ f__.entries.push((sdk__::cbor::Value::text({fname_lit}), inc__.take().unwrap())); f__.pc = {next}; }}"
                    ));
                    pc = next;
                }
                FieldShape::ListLeaf(lm, cm, leaf) => {
                    let ln = ident(&lm.name);
                    let cn = ident(&cm.name);
                    let rd = Self::read_leaf(*leaf, "el__");
                    let next = pc + 1;
                    let guard =
                        pres_guard.as_deref().unwrap_or("").replace("NEXT_PC", &next.to_string());
                    in_arms.push(format!(
                        "        {pc} => {{ {guard}let n__ = sdk__::arena::counted(s__.{ln}, s__.{cn})?; let mut out__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ {{ let el__ = unsafe {{ *s__.{ln}.add(i__) }}; out__.push({rd}); }} f__.entries.push((sdk__::cbor::Value::text({fname_lit}), out__.finish())); f__.pc = {next}; }}"
                    ));
                    pc = next;
                }
                FieldShape::ListAgg(lm, cm, target) => {
                    let ln = ident(&lm.name);
                    let cn = ident(&cm.name);
                    let step_in = self.step_in_path(target).unwrap();
                    let loop_pc = pc + 1;
                    let next = pc + 2;
                    let guard =
                        pres_guard.as_deref().unwrap_or("").replace("NEXT_PC", &next.to_string());
                    in_arms.push(format!(
                        "        {pc} => {{ {guard}let n__ = sdk__::arena::counted(s__.{ln}, s__.{cn})?; if n__ == 0 {{ f__.entries.push((sdk__::cbor::Value::text({fname_lit}), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = {next}; }} else {{ f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = {loop_pc}; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new({step_in}, s__.{ln}.cast(), f__.depth + 2))); }} }}"
                    ));
                    in_arms.push(format!(
                        "        {loop_pc} => {{ if let ::core::option::Option::Some(v__) = inc__.take() {{ f__.list.push(v__); }} if f__.i < s__.{cn} {{ let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new({step_in}, unsafe {{ s__.{ln}.add(idx__) }}.cast(), f__.depth + 2))); }} f__.entries.push((sdk__::cbor::Value::text({fname_lit}), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = {next}; }}"
                    ));
                    pc = next;
                }
                FieldShape::InlineTuple(items) => {
                    let n_items = items.len();
                    let start_pc = pc;
                    // Reserve 1 pc for setup + 2 per item (push/recv) + 1 finish
                    let item_base = start_pc + 1;
                    let finish_pc = item_base + n_items * 2;
                    let next = finish_pc + 1;
                    let guard =
                        pres_guard.as_deref().unwrap_or("").replace("NEXT_PC", &next.to_string());
                    in_arms.push(format!(
                        "        {start_pc} => {{ {guard}f__.list = ::std::vec::Vec::with_capacity({n_items}); f__.pc = {item_base}; }}"
                    ));
                    for (idx, (im, itarget)) in items.iter().enumerate() {
                        let ipc = item_base + idx * 2;
                        let r_pc = ipc + 1;
                        let nxt = ipc + 2;
                        let mn = ident(&im.name);
                        if let Some(arr_n) = im.array_size {
                            in_arms.push(format!(
                                "        {ipc} => {{ f__.list.push(sdk__::cbor::Value::Bytes(s__.{mn}[..{arr_n}].to_vec())); f__.pc = {nxt}; }}"
                            ));
                        } else {
                            match itarget {
                                CTarget::Leaf(leaf) => {
                                    let rd = Self::read_leaf(*leaf, &format!("s__.{mn}"));
                                    in_arms.push(format!(
                                        "        {ipc} => {{ f__.list.push({rd}); f__.pc = {nxt}; }}"
                                    ));
                                }
                                _ => {
                                    let step_in = self.step_in_path(itarget).unwrap();
                                    let ptr_expr = if im.recursive {
                                        format!("sdk__::arena::present(s__.{mn})?.cast()")
                                    } else {
                                        format!("(&raw const s__.{mn}).cast()")
                                    };
                                    in_arms.push(format!(
                                        "        {ipc} => {{ f__.pc = {r_pc}; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new({step_in}, {ptr_expr}, f__.depth + 2))); }}"
                                    ));
                                    in_arms.push(format!(
                                        "        {r_pc} => {{ f__.list.push(inc__.take().unwrap()); f__.pc = {nxt}; }}"
                                    ));
                                }
                            }
                        }
                    }
                    in_arms.push(format!(
                        "        {finish_pc} => {{ f__.entries.push((sdk__::cbor::Value::text({fname_lit}), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = {next}; }}"
                    ));
                    pc = next;
                }
            }
        }
        let _ = writeln!(
            o,
            "#[rustfmt::skip]\nunsafe fn c_in_{tn}(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {{\n    \
             sdk__::convert::depth_check(f__.depth)?;\n    \
             let s__ = unsafe {{ &*f__.src.cast::<t__::C::{tn}>() }};\n    \
             loop {{ match f__.pc {{\n{}\n        \
             _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),\n    }} }}\n}}\n",
            in_arms.join("\n")
        );

        // --- c_out ---
        let mut out_arms = Vec::new();
        let mut opc = 0usize;
        for g in &groups {
            let fname_lit = lit(&g.field.name);
            let lookup = |next_pc: usize| -> String {
                if let Some(pm) = g.presence {
                    let pn = ident(&pm.name);
                    format!(
                        "let ::core::option::Option::Some(fv__) = f__.v.get({fname_lit}) else {{ d__.{pn} = false; f__.pc = {next_pc}; continue; }}; d__.{pn} = true; "
                    )
                } else {
                    format!(
                        "let fv__ = f__.v.get({fname_lit}).ok_or_else(|| ::std::string::String::from(\"missing field\"))?; "
                    )
                }
            };
            match &g.shape {
                FieldShape::Leaf(m, leaf) => {
                    let mn = ident(&m.name);
                    let wr = Self::write_leaf(*leaf, "fv__");
                    let next = opc + 1;
                    let lk = lookup(next);
                    out_arms.push(format!(
                        "        {opc} => {{ {lk}d__.{mn} = {wr}; f__.pc = {next}; }}"
                    ));
                    opc = next;
                }
                FieldShape::Array(m, _) => {
                    let mn = ident(&m.name);
                    let next = opc + 1;
                    let lk = lookup(next);
                    out_arms.push(format!(
                        "        {opc} => {{ {lk}sdk__::convert::out_exact_bytes(fv__, &mut d__.{mn})?; f__.pc = {next}; }}"
                    ));
                    opc = next;
                }
                FieldShape::Bytes(bm, lm) => {
                    let bn = ident(&bm.name);
                    let ln = ident(&lm.name);
                    let next = opc + 1;
                    let lk = lookup(next);
                    out_arms.push(format!(
                        "        {opc} => {{ {lk}let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; d__.{bn} = p__; d__.{ln} = n__; f__.pc = {next}; }}"
                    ));
                    opc = next;
                }
                FieldShape::Agg(m, target) => {
                    let mn = ident(&m.name);
                    let step_out = self.step_out_path(target).unwrap();
                    let next = opc + 1;
                    let lk = lookup(next);
                    if m.recursive {
                        let cty = self.c_rust_type(&m.ctype)?;
                        out_arms.push(format!(
                            "        {opc} => {{ {lk}let p__ = a__.boxed::<{cty}>()?; d__.{mn} = p__.cast_const(); f__.pc = {next}; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, fv__, p__.cast(), f__.depth + 1))); }}"
                        ));
                    } else {
                        out_arms.push(format!(
                            "        {opc} => {{ {lk}f__.pc = {next}; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, fv__, (&raw mut d__.{mn}).cast(), f__.depth + 1))); }}"
                        ));
                    }
                    opc = next;
                }
                FieldShape::ListLeaf(lm, cm, leaf) => {
                    let ln = ident(&lm.name);
                    let cn = ident(&cm.name);
                    let elem_rty =
                        self.c_rust_type(lm.element.as_deref().ok_or("list missing element")?)?;
                    let wr = Self::write_leaf(*leaf, "x__");
                    let next = opc + 1;
                    let lk = lookup(next);
                    out_arms.push(format!(
                        "        {opc} => {{ {lk}let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from(\"expected list\"))?; let buf__ = a__.list::<{elem_rty}>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() {{ unsafe {{ *buf__.add(i__) = {wr}; }} }} d__.{ln} = buf__.cast_const(); d__.{cn} = xs__.len(); f__.pc = {next}; }}"
                    ));
                    opc = next;
                }
                FieldShape::ListAgg(lm, cm, target) => {
                    let ln = ident(&lm.name);
                    let cn = ident(&cm.name);
                    let elem_rty =
                        self.c_rust_type(lm.element.as_deref().ok_or("list missing element")?)?;
                    let step_out = self.step_out_path(target).unwrap();
                    let loop_pc = opc + 1;
                    let next = opc + 2;
                    let lk = lookup(next);
                    out_arms.push(format!(
                        "        {opc} => {{ {lk}let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from(\"expected list\"))?; let buf__ = a__.list::<{elem_rty}>(xs__.len())?; d__.{ln} = buf__.cast_const(); d__.{cn} = xs__.len(); if xs__.is_empty() {{ f__.pc = {next}; }} else {{ f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = {loop_pc}; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, &xs__[0], buf__.cast(), f__.depth + 2))); }} }}"
                    ));
                    out_arms.push(format!(
                        "        {loop_pc} => {{ let xs__ = f__.v.get({fname_lit}).and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from(\"expected list\"))?; if f__.i < xs__.len() {{ let idx__ = f__.i; f__.i += 1; let dst__ = unsafe {{ f__.list_dst.cast::<{elem_rty}>().add(idx__) }}; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, &xs__[idx__], dst__.cast(), f__.depth + 2))); }} f__.pc = {next}; }}"
                    ));
                    opc = next;
                }
                FieldShape::InlineTuple(items) => {
                    let n_items = items.len();
                    let next = opc + n_items;
                    for (idx, (im, itarget)) in items.iter().enumerate() {
                        let ipc = opc + idx;
                        let nxt = ipc + 1;
                        let mn = ident(&im.name);
                        let lk = if idx == 0 {
                            lookup(next)
                        } else {
                            format!(
                                "let fv__ = f__.v.get({fname_lit}).ok_or_else(|| ::std::string::String::from(\"missing field\"))?; "
                            )
                        };
                        let arr_get = format!(
                            "let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from(\"expected tuple\"))?; if xs__.len() != {n_items} {{ return ::core::result::Result::Err(::std::string::String::from(\"tuple length\")); }} "
                        );
                        if im.array_size.is_some() {
                            out_arms.push(format!(
                                "        {ipc} => {{ {lk}{arr_get}sdk__::convert::out_exact_bytes(&xs__[{idx}], &mut d__.{mn})?; f__.pc = {nxt}; }}"
                            ));
                        } else {
                            match itarget {
                                CTarget::Leaf(leaf) => {
                                    let wr = Self::write_leaf(*leaf, &format!("&xs__[{idx}]"));
                                    out_arms.push(format!(
                                        "        {ipc} => {{ {lk}{arr_get}d__.{mn} = {wr}; f__.pc = {nxt}; }}"
                                    ));
                                }
                                _ => {
                                    let step_out = self.step_out_path(itarget).unwrap();
                                    if im.recursive {
                                        let cty = self.c_rust_type(&im.ctype)?;
                                        out_arms.push(format!(
                                            "        {ipc} => {{ {lk}{arr_get}let p__ = a__.boxed::<{cty}>()?; d__.{mn} = p__.cast_const(); f__.pc = {nxt}; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, &xs__[{idx}], p__.cast(), f__.depth + 2))); }}"
                                        ));
                                    } else {
                                        out_arms.push(format!(
                                            "        {ipc} => {{ {lk}{arr_get}f__.pc = {nxt}; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, &xs__[{idx}], (&raw mut d__.{mn}).cast(), f__.depth + 2))); }}"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                    opc = next;
                }
            }
        }
        let _ = writeln!(
            o,
            "#[rustfmt::skip]\nunsafe fn c_out_{tn}<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {{\n    \
             sdk__::convert::depth_check(f__.depth)?;\n    \
             let d__ = unsafe {{ &mut *f__.dst.cast::<t__::C::{tn}>() }};\n    \
             loop {{ match f__.pc {{\n{}\n        \
             _ => return ::core::result::Result::Ok(::core::option::Option::None),\n    }} }}\n}}\n",
            out_arms.join("\n")
        );
        Ok(())
    }

    fn emit_choice_converters(&self, o: &mut String, a: &CAggregate, c: &CChoice) -> R<()> {
        let tn = &a.type_name;
        let owner = a.key.split('#').next().unwrap_or("");
        let (_, node) = self.node_at(a.doc as usize, owner, &a.path)?;
        let Node::Choice(arms, _) = node else {
            return Err(format!("provider_gen: CDef::Choice {tn} is not a Choice node"));
        };
        let rust_ty = self
            .ctx
            .rust_type_at
            .get(&(a.doc as usize, owner.to_owned(), a.path.clone()))
            .ok_or_else(|| format!("provider_gen: no Rust type for choice {}", a.key))?;

        // c_in
        let mut in_cases = Vec::new();
        for case in &c.cases {
            let arm_node = arms.get(case.arm as usize).ok_or("choice arm out of range")?;
            let (_, resolved_arm) = self.deref_node(a.doc as usize, arm_node)?;
            let arm_member =
                a.members.iter().find(|m| m.path.first() == Some(&Segment::ChoiceArm(case.arm)));
            match resolved_arm {
                Node::Literal(l) => {
                    let lv = Self::literal_value_expr(l);
                    in_cases.push(format!(
                        "        {} => ::core::result::Result::Ok(sdk__::convert::InAction::Done({lv})),",
                        case.value
                    ));
                }
                Node::Tuple(items) if items.is_empty() => {
                    in_cases.push(format!(
                        "        {} => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Array(::std::vec::Vec::new()))),",
                        case.value
                    ));
                }
                _ => {
                    let m = arm_member.ok_or_else(|| {
                        format!("provider_gen: choice {tn} arm {} missing union member", case.arm)
                    })?;
                    let mn = ident(&m.name);
                    if let Some(arr_n) = m.array_size {
                        in_cases.push(format!(
                            "        {} => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(unsafe {{ s__.value.{mn} }}[..{arr_n}].to_vec()))),",
                            case.value
                        ));
                    } else {
                        let target = self.classify_ctype(&m.ctype)?;
                        match &target {
                            CTarget::Leaf(leaf) => {
                                let rd =
                                    Self::read_leaf(*leaf, &format!("unsafe {{ s__.value.{mn} }}"));
                                in_cases.push(format!(
                                    "        {} => ::core::result::Result::Ok(sdk__::convert::InAction::Done({rd})),",
                                    case.value
                                ));
                            }
                            _ => {
                                let step_in = self.step_in_path(&target).unwrap();
                                let ptr_expr = if m.recursive {
                                    format!(
                                        "sdk__::arena::present(unsafe {{ s__.value.{mn} }})?.cast()"
                                    )
                                } else {
                                    format!("(unsafe {{ &raw const s__.value.{mn} }}).cast()")
                                };
                                in_cases.push(format!(
                                    "        {} => {{ f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new({step_in}, {ptr_expr}, f__.depth + 1))) }}",
                                    case.value
                                ));
                            }
                        }
                    }
                }
            }
        }
        let _ = writeln!(
            o,
            "#[rustfmt::skip]\nunsafe fn c_in_{tn}(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {{\n    \
             sdk__::convert::depth_check(f__.depth)?;\n    \
             if f__.pc == 1 {{ return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }}\n    \
             let s__ = unsafe {{ &*f__.src.cast::<t__::C::{tn}>() }};\n    \
             match s__.kind {{\n{}\n        \
             k__ => ::core::result::Result::Err(::std::format!(\"invalid discriminant {{k__}} for {tn}\")),\n    }}\n}}\n",
            in_cases.join("\n")
        );

        // c_out
        let mut out_cases = Vec::new();
        for case in &c.cases {
            let arm_node = arms.get(case.arm as usize).ok_or("choice arm out of range")?;
            let (_, resolved_arm) = self.deref_node(a.doc as usize, arm_node)?;
            let arm_member =
                a.members.iter().find(|m| m.path.first() == Some(&Segment::ChoiceArm(case.arm)));
            match resolved_arm {
                Node::Literal(_) => {
                    out_cases.push(format!(
                        "        {} => {{ d__.kind = {}; ::core::result::Result::Ok(::core::option::Option::None) }}",
                        case.arm, case.value
                    ));
                }
                Node::Tuple(items) if items.is_empty() => {
                    out_cases.push(format!(
                        "        {} => {{ d__.kind = {}; ::core::result::Result::Ok(::core::option::Option::None) }}",
                        case.arm, case.value
                    ));
                }
                _ => {
                    let m = arm_member.ok_or("missing union member")?;
                    let mn = ident(&m.name);
                    if m.array_size.is_some() {
                        out_cases.push(format!(
                            "        {} => {{ d__.kind = {}; let mut arr__ = unsafe {{ ::core::mem::zeroed() }}; sdk__::convert::out_exact_bytes(f__.v, &mut arr__)?; d__.value.{mn} = arr__; ::core::result::Result::Ok(::core::option::Option::None) }}",
                            case.arm, case.value
                        ));
                    } else {
                        let target = self.classify_ctype(&m.ctype)?;
                        match &target {
                            CTarget::Leaf(leaf) => {
                                let wr = Self::write_leaf(*leaf, "f__.v");
                                out_cases.push(format!(
                                    "        {} => {{ d__.kind = {}; d__.value.{mn} = {wr}; ::core::result::Result::Ok(::core::option::Option::None) }}",
                                    case.arm, case.value
                                ));
                            }
                            _ => {
                                let step_out = self.step_out_path(&target).unwrap();
                                if m.recursive {
                                    let cty = self.c_rust_type(&m.ctype)?;
                                    out_cases.push(format!(
                                        "        {} => {{ d__.kind = {}; let p__ = a__.boxed::<{cty}>()?; d__.value.{mn} = p__.cast_const(); ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, f__.v, p__.cast(), f__.depth + 1))) }}",
                                        case.arm, case.value
                                    ));
                                } else {
                                    out_cases.push(format!(
                                        "        {} => {{ d__.kind = {}; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new({step_out}, f__.v, (unsafe {{ &raw mut d__.value.{mn} }}).cast(), f__.depth + 1))) }}",
                                        case.arm, case.value
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
        let _ = writeln!(
            o,
            "#[rustfmt::skip]\nunsafe fn c_out_{tn}<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {{\n    \
             sdk__::convert::depth_check(f__.depth)?;\n    \
             if f__.pc == 1 {{ return ::core::result::Result::Ok(::core::option::Option::None); }}\n    \
             f__.pc = 1;\n    \
             let d__ = unsafe {{ &mut *f__.dst.cast::<t__::C::{tn}>() }};\n    \
             let arm__ = sdk__::schema::select_arm(<t__::{rust_ty} as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from(\"no matching choice arm\"))?;\n    \
             match arm__ {{\n{}\n        \
             _ => ::core::result::Result::Err(::std::string::String::from(\"unexpected choice arm\")),\n    }}\n}}\n",
            out_cases.join("\n")
        );
        Ok(())
    }

    // SharedRuntime implementation (init, destroy, apply_configuration, dispatch, call) --------

    fn emit_runtime(&self, o: &mut String) -> R<()> {
        let declares_events = !self.d.surface.events.is_empty();
        let config_roots = if self.d.configuration.is_some() {
            "::core::option::Option::Some(t__::configuration::ROOTS)"
        } else {
            "::core::option::Option::None"
        };
        let _ = writeln!(
            o,
            "/// Shared-mode runtime bridge for `logos_sdk::provider::SharedHooks<Runtime<M>>`.\n\
             #[derive(Debug)]\n\
             pub struct Runtime<M>(::core::marker::PhantomData<fn() -> M>);\n\n\
             #[rustfmt::skip]\n\
             impl<M: Provider> sdk__::provider::SharedRuntime for Runtime<M> {{\n    \
             const DECLARES_EVENTS: bool = {declares_events};\n    \
             const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = {config_roots};\n    \
             type Instance = M;\n"
        );

        // create
        if let Some(cfg_ty) = &self.ctx.config_root_ty {
            let _ = writeln!(
                o,
                "    fn create(mut init: sdk__::provider::ModuleInit) -> ::core::result::Result<M, sdk__::failure::Failure> {{\n        \
                 let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, \"the module declares a configuration\"))?;\n        \
                 let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::{cfg_ty}>(raw__, &t__::configuration::ROOTS)?;\n        \
                 init.configuration_revision = ::core::option::Option::Some(rev__);\n        \
                 M::init(init, cfg__)\n    }}\n"
            );
        } else {
            let _ = writeln!(
                o,
                "    fn create(init: sdk__::provider::ModuleInit) -> ::core::result::Result<M, sdk__::failure::Failure> {{\n        \
                 M::init(init)\n    }}\n"
            );
        }

        // destroy
        let _ = writeln!(o, "    fn destroy(instance: M) {{ M::destroy(instance); }}\n");

        // apply_configuration
        if let (Some(cfg), Some(cfg_ty)) = (&self.d.configuration, &self.ctx.config_root_ty) {
            if cfg.live {
                let _ = writeln!(
                    o,
                    "    fn apply_configuration(instance: &M, bytes: &[u8]) -> ::core::result::Result<(), sdk__::failure::Failure> {{\n        \
                     let (cfg__, _) = sdk__::provider::check_configuration_input::<t__::configuration::{cfg_ty}>(bytes, &t__::configuration::ROOTS)?;\n        \
                     instance.apply_configuration(cfg__)\n    }}\n"
                );
            }
        }

        // dispatch
        let _ = writeln!(
            o,
            "    fn dispatch(instance: &M, bare: &str, params: &[u8]) -> ::core::result::Result<::std::vec::Vec<u8>, sdk__::failure::Failure> {{\n        \
             match bare {{"
        );
        for m in &self.d.surface.methods {
            let bare_lit = lit(&m.bare);
            let fn_name = Self::method_ident(&m.bare);
            let req_ty = self.decl_rust_path(m.doc as usize, &m.request)?;
            let resp_ty = self.decl_rust_path(m.doc as usize, &m.response)?;
            let sreq = m.sensitive_request;
            let sresp = m.sensitive_response;
            let pass_req = if sreq { "sdk__::wipe::Sensitive::new(req__)" } else { "req__" };
            let ref_resp = if sresp { "resp__.expose()" } else { "&resp__" };
            let _ = writeln!(
                o,
                "            {bare_lit} => {{\n                \
                 let req__ = sdk__::provider::decode_request::<{req_ty}>(params, {sreq})?;\n                \
                 let resp__ = instance.{fn_name}({pass_req})?;\n                \
                 sdk__::provider::encode_checked_response::<{resp_ty}>({ref_resp}, {sresp})\n            }}"
            );
        }
        let _ = writeln!(
            o,
            "            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!(\"unknown method {{bare}}\"))),\n        }}\n    }}\n"
        );

        // call (typed _CALL_ functions)
        let calls: Vec<&CMethod> = self.d.c.methods.iter().filter(|m| m.call.is_some()).collect();
        let _ = writeln!(
            o,
            "    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {{\n        \
             match method {{"
        );
        for (idx, cm) in calls.iter().enumerate() {
            let sc = self
                .d
                .surface
                .methods
                .iter()
                .find(|s| s.name == cm.name)
                .ok_or_else(|| format!("provider_gen: CMethod {} not in surface", cm.name))?;
            self.emit_call_arm(o, idx, cm, sc, false)?;
        }
        let _ = writeln!(
            o,
            "            _ => sdk__::diag::fail(sdk__::failure::ErrorCode::Module, \"unknown typed method index\"),\n        }}\n    }}\n}}\n"
        );
        Ok(())
    }

    fn emit_confined_runtime(&self, o: &mut String) -> R<()> {
        let declares_events = !self.d.surface.events.is_empty();
        let config_roots = if self.d.configuration.is_some() {
            "::core::option::Option::Some(t__::configuration::ROOTS)"
        } else {
            "::core::option::Option::None"
        };
        let config_live = self.d.configuration.as_ref().map(|c| c.live).unwrap_or(false);
        let _ = writeln!(
            o,
            "/// Confined-mode runtime bridge for `logos_sdk::async_provider::ConfinedHooks<ConfinedRuntime<M>>`.\n\
             pub struct ConfinedRuntime<M>(::std::rc::Rc<M>);\n\n\
             #[rustfmt::skip]\n\
             impl<M: ConfinedProvider> sdk__::async_provider::ConfinedRuntime for ConfinedRuntime<M> {{\n    \
             const HAS_EVENTS: bool = {declares_events};\n    \
             const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = {config_roots};\n    \
             const CONFIG_LIVE: bool = {config_live};\n"
        );

        // init
        if let Some(cfg_ty) = &self.ctx.config_root_ty {
            let _ = writeln!(
                o,
                "    fn init(mut init: sdk__::async_provider::ConfinedModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> {{\n        \
                 let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, \"the module declares a configuration\"))?;\n        \
                 let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::{cfg_ty}>(raw__, &t__::configuration::ROOTS)?;\n        \
                 init.configuration_revision = ::core::option::Option::Some(rev__);\n        \
                 M::init(init, cfg__).map(|m__| ConfinedRuntime(::std::rc::Rc::new(m__)))\n    }}\n"
            );
        } else {
            let _ = writeln!(
                o,
                "    fn init(init: sdk__::async_provider::ConfinedModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> {{\n        \
                 M::init(init).map(|m__| ConfinedRuntime(::std::rc::Rc::new(m__)))\n    }}\n"
            );
        }

        // destroy
        let _ = writeln!(o, "    fn destroy(&self) {{ self.0.destroy(); }}\n");

        // apply_configuration
        if let (Some(cfg), Some(cfg_ty)) = (&self.d.configuration, &self.ctx.config_root_ty) {
            if cfg.live {
                let _ = writeln!(
                    o,
                    "    fn apply_configuration(&self, bytes: &[u8]) -> ::core::result::Result<(), sdk__::failure::Failure> {{\n        \
                     let (cfg__, _) = sdk__::provider::check_configuration_input::<t__::configuration::{cfg_ty}>(bytes, &t__::configuration::ROOTS)?;\n        \
                     self.0.apply_configuration(cfg__)\n    }}\n"
                );
            }
        }

        // dispatch_async. [SPEC INTERFACE §1.4.1] Which method the parameters are for is known only
        // inside, so a module with a marked request wipes them whatever becomes of the future.
        let marked = self.d.surface.methods.iter().any(|m| m.sensitive_request);
        let (own_params, params) = if marked {
            ("let params = sdk__::wipe::Sensitive::new(params);\n        ", "params.expose()")
        } else {
            ("", "&params")
        };
        let _ = writeln!(
            o,
            "    fn dispatch_async(self: ::std::rc::Rc<Self>, method: ::std::string::String, params: ::std::vec::Vec<u8>, inv: sdk__::async_provider::Invocation) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<(::std::vec::Vec<u8>, bool), sdk__::failure::Failure>> + 'static>> {{\n        \
             {own_params}::std::boxed::Box::pin(async move {{\n            \
             match method.as_str() {{"
        );
        for m in &self.d.surface.methods {
            let bare_lit = lit(&m.bare);
            let fn_name = Self::method_ident(&m.bare);
            let req_ty = self.decl_rust_path(m.doc as usize, &m.request)?;
            let resp_ty = self.decl_rust_path(m.doc as usize, &m.response)?;
            let sreq = m.sensitive_request;
            let sresp = m.sensitive_response;
            let pass_req = if sreq { "sdk__::wipe::Sensitive::new(req__)" } else { "req__" };
            let ref_resp = if sresp { "resp__.expose()" } else { "&resp__" };
            let _ = writeln!(
                o,
                "                {bare_lit} => {{\n                    \
                 let req__ = sdk__::provider::decode_request::<{req_ty}>({params}, {sreq})?;\n                    \
                 let resp__ = M::{fn_name}(::std::rc::Rc::clone(&self.0), inv, {pass_req}).await?;\n                    \
                 let bytes__ = sdk__::provider::encode_checked_response::<{resp_ty}>({ref_resp}, {sresp})?;\n                    \
                 ::core::result::Result::Ok((bytes__, {sresp}))\n                }}"
            );
        }
        let _ = writeln!(
            o,
            "                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!(\"unknown method {{method}}\"))),\n            }}\n        }})\n    }}\n"
        );

        // call_typed
        let calls: Vec<&CMethod> = self.d.c.methods.iter().filter(|m| m.call.is_some()).collect();
        let _ = writeln!(
            o,
            "    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {{\n        \
             match method {{"
        );
        for (idx, cm) in calls.iter().enumerate() {
            let sc = self
                .d
                .surface
                .methods
                .iter()
                .find(|s| s.name == cm.name)
                .ok_or_else(|| format!("provider_gen: CMethod {} not in surface", cm.name))?;
            self.emit_call_arm(o, idx, cm, sc, true)?;
        }
        let _ = writeln!(
            o,
            "            _ => ::std::boxed::Box::pin(async {{ sdk__::diag::fail(sdk__::failure::ErrorCode::Module, \"unknown typed method index\") }}),\n        }}\n    }}\n}}"
        );
        Ok(())
    }

    fn emit_call_arm(
        &self,
        o: &mut String,
        idx: usize,
        cm: &CMethod,
        sc: &SurfaceCall,
        confined: bool,
    ) -> R<()> {
        let fn_name = Self::method_ident(&sc.bare);
        let req_ty = self.decl_rust_path(sc.doc as usize, &sc.request)?;
        let resp_ty = self.decl_rust_path(sc.doc as usize, &sc.response)?;
        let sreq = sc.sensitive_request;
        let sresp = sc.sensitive_response;

        // Collect non-(module, response-owner) params with their index in `params`.
        let rest: Vec<(usize, &CParam)> = cm
            .params
            .iter()
            .filter(|p| p.role != "module" && p.role != "response-owner")
            .enumerate()
            .collect();

        let _ = writeln!(o, "            {idx} => {{");

        // 1. Check EVERY output pointer is non-null BEFORE doing any work or touching any output.
        let mut out_addrs = Vec::new();
        for &(pi, p) in &rest {
            if p.role == "response" || p.role == "response-member" {
                let pty = self.param_rust_type(p)?;
                let ret_null = if confined {
                    "::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, \"null output parameter\") })"
                } else {
                    "sdk__::diag::fail(sdk__::failure::ErrorCode::Module, \"null output parameter\")"
                };
                let _ = writeln!(
                    o,
                    "                let out_{pi}__: {pty} = unsafe {{ *params[{pi}].cast::<{pty}>() }};\n                \
                     if out_{pi}__.is_null() {{ return {ret_null}; }}"
                );
                if confined {
                    out_addrs.push((pi, pty));
                }
            }
        }

        // 2. Read request C inputs -> `mut req_val__: Value`
        let _ = writeln!(
            o,
            "                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {{"
        );
        if let Some(&(pi, p)) = rest.iter().find(|(_, p)| p.role == "request") {
            let pty = self.param_rust_type(p)?;
            let base = p.ctype.trim_start_matches("const ").trim_end_matches('*').trim();
            let target = self.classify_ctype(base)?;
            let step_in = self.step_in_path(&target).ok_or("request choice is not aggregate")?;
            let _ = writeln!(
                o,
                "                    let ptr__: {pty} = unsafe {{ *params[{pi}].cast::<{pty}>() }};\n                    \
                 let ptr__ = sdk__::arena::present(ptr__)?;\n                    \
                 unsafe {{ sdk__::convert::run_in(sdk__::convert::InFrame::new({step_in}, ptr__.cast(), 0)) }}"
            );
        } else {
            let half = self.halves.get(&(cm.doc, cm.request.clone()));
            let (_, req_node) = self.node_at(cm.doc as usize, &cm.request, &[])?;
            let Node::Map(req_fields, _) = req_node else {
                return Err(format!("provider_gen: request {} is not map or choice", cm.request));
            };
            if req_fields.is_empty() {
                let _ = writeln!(
                    o,
                    "                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))"
                );
            } else {
                let half =
                    half.ok_or_else(|| format!("provider_gen: missing CHalf for {}", cm.request))?;
                let mut mem_to_param: HashMap<usize, (usize, &CParam)> = HashMap::new();
                for &(pi, p) in &rest {
                    if p.role == "request-member" {
                        if let Some(mi) = p.member {
                            mem_to_param.insert(mi as usize, (pi, p));
                        }
                    }
                }
                let groups = self.group_map_members(req_fields, &half.members)?;
                let _ = writeln!(
                    o,
                    "                    let mut entries__ = sdk__::convert::PartialMap::new({});",
                    groups.len()
                );
                for g in &groups {
                    let fname_lit = lit(&g.field.name);
                    let has_guard = if let Some(pm_idx) = g.presence_idx {
                        let (pi, p) = mem_to_param[&pm_idx];
                        let pty = self.param_rust_type(p)?;
                        Some(format!(
                            "let pres__ = unsafe {{ *params[{pi}].cast::<{pty}>() }}; if pres__ {{ "
                        ))
                    } else {
                        None
                    };
                    if let Some(ref hg) = has_guard {
                        let _ = write!(o, "                    {hg}");
                    } else {
                        let _ = write!(o, "                    ");
                    }
                    match &g.shape_idx {
                        FieldShapeIdx::Leaf(mi, leaf) => {
                            let (pi, p) = mem_to_param[mi];
                            let pty = self.param_rust_type(p)?;
                            let m = &half.members[*mi];
                            if m.by_pointer {
                                let _ = write!(
                                    o,
                                    "let ptr__: {pty} = unsafe {{ *params[{pi}].cast::<{pty}>() }}; let ptr__ = sdk__::arena::present(ptr__)?; let val__ = unsafe {{ *ptr__ }}; entries__.entry({fname_lit}, {});",
                                    Self::read_leaf(*leaf, "val__")
                                );
                            } else {
                                let _ = write!(
                                    o,
                                    "let val__: {pty} = unsafe {{ *params[{pi}].cast::<{pty}>() }}; entries__.entry({fname_lit}, {});",
                                    Self::read_leaf(*leaf, "val__")
                                );
                            }
                        }
                        FieldShapeIdx::Array(mi, n) => {
                            let (pi, p) = mem_to_param[mi];
                            let pty = self.param_rust_type(p)?;
                            let _ = write!(
                                o,
                                "let ptr__: {pty} = unsafe {{ *params[{pi}].cast::<{pty}>() }}; let ptr__ = sdk__::arena::present(ptr__)?; entries__.entry({fname_lit}, sdk__::cbor::Value::Bytes(unsafe {{ (&*ptr__)[..{n}].to_vec() }}));"
                            );
                        }
                        FieldShapeIdx::Bytes(bmi, lmi) => {
                            let (bpi, bp) = mem_to_param[bmi];
                            let (lpi, lp) = mem_to_param[lmi];
                            let bty = self.param_rust_type(bp)?;
                            let lty = self.param_rust_type(lp)?;
                            let _ = write!(
                                o,
                                "let bp__: {bty} = unsafe {{ *params[{bpi}].cast::<{bty}>() }}; let bl__: {lty} = unsafe {{ *params[{lpi}].cast::<{lty}>() }}; entries__.entry({fname_lit}, unsafe {{ sdk__::arena::in_bytes(bp__, bl__)? }});"
                            );
                        }
                        FieldShapeIdx::Agg(mi, target) => {
                            let (pi, p) = mem_to_param[mi];
                            let pty = self.param_rust_type(p)?;
                            let step_in = self.step_in_path(target).unwrap();
                            let _ = write!(
                                o,
                                "let ptr__: {pty} = unsafe {{ *params[{pi}].cast::<{pty}>() }}; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe {{ sdk__::convert::run_in(sdk__::convert::InFrame::new({step_in}, ptr__.cast(), 1))? }}; entries__.entry({fname_lit}, v__);"
                            );
                        }
                        FieldShapeIdx::ListLeaf(lmi, cmi, leaf) => {
                            let (lpi, lp) = mem_to_param[lmi];
                            let (cpi, cp) = mem_to_param[cmi];
                            let lty = self.param_rust_type(lp)?;
                            let cty = self.param_rust_type(cp)?;
                            let rd = Self::read_leaf(*leaf, "el__");
                            let _ = write!(
                                o,
                                "let lp__: {lty} = unsafe {{ *params[{lpi}].cast::<{lty}>() }}; let lc__: {cty} = unsafe {{ *params[{cpi}].cast::<{cty}>() }}; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ {{ let el__ = unsafe {{ *lp__.add(i__) }}; xs__.push({rd}); }} entries__.entry({fname_lit}, xs__.finish());"
                            );
                        }
                        FieldShapeIdx::ListAgg(lmi, cmi, target) => {
                            let (lpi, lp) = mem_to_param[lmi];
                            let (cpi, cp) = mem_to_param[cmi];
                            let lty = self.param_rust_type(lp)?;
                            let cty = self.param_rust_type(cp)?;
                            let step_in = self.step_in_path(target).unwrap();
                            let _ = write!(
                                o,
                                "let lp__: {lty} = unsafe {{ *params[{lpi}].cast::<{lty}>() }}; let lc__: {cty} = unsafe {{ *params[{cpi}].cast::<{cty}>() }}; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ {{ let v__ = unsafe {{ sdk__::convert::run_in(sdk__::convert::InFrame::new({step_in}, lp__.add(i__).cast(), 2))? }}; xs__.push(v__); }} entries__.entry({fname_lit}, xs__.finish());"
                            );
                        }
                        FieldShapeIdx::InlineTuple(items) => {
                            let _ = write!(
                                o,
                                "let mut xs__ = sdk__::convert::PartialArray::new({}); ",
                                items.len()
                            );
                            for (imi, itarget) in items {
                                let (ipi, ip) = mem_to_param[imi];
                                let ity = self.param_rust_type(ip)?;
                                let im = &half.members[*imi];
                                if let Some(arr_n) = im.array_size {
                                    let _ = write!(
                                        o,
                                        "{{ let ptr__: {ity} = unsafe {{ *params[{ipi}].cast::<{ity}>() }}; let ptr__ = sdk__::arena::present(ptr__)?; xs__.push(sdk__::cbor::Value::Bytes(unsafe {{ (&*ptr__)[..{arr_n}].to_vec() }})); }} "
                                    );
                                } else {
                                    match itarget {
                                        CTarget::Leaf(leaf) => {
                                            if im.by_pointer {
                                                let _ = write!(
                                                    o,
                                                    "{{ let ptr__: {ity} = unsafe {{ *params[{ipi}].cast::<{ity}>() }}; let ptr__ = sdk__::arena::present(ptr__)?; let val__ = unsafe {{ *ptr__ }}; xs__.push({}); }} ",
                                                    Self::read_leaf(*leaf, "val__")
                                                );
                                            } else {
                                                let _ = write!(
                                                    o,
                                                    "{{ let val__: {ity} = unsafe {{ *params[{ipi}].cast::<{ity}>() }}; xs__.push({}); }} ",
                                                    Self::read_leaf(*leaf, "val__")
                                                );
                                            }
                                        }
                                        _ => {
                                            let step_in = self.step_in_path(itarget).unwrap();
                                            let _ = write!(
                                                o,
                                                "{{ let ptr__: {ity} = unsafe {{ *params[{ipi}].cast::<{ity}>() }}; let ptr__ = sdk__::arena::present(ptr__)?; xs__.push(unsafe {{ sdk__::convert::run_in(sdk__::convert::InFrame::new({step_in}, ptr__.cast(), 2))? }}); }} "
                                            );
                                        }
                                    }
                                }
                            }
                            let _ = write!(o, "entries__.entry({fname_lit}, xs__.finish());");
                        }
                    }
                    if has_guard.is_some() {
                        let _ = writeln!(o, " }}");
                    } else {
                        let _ = writeln!(o);
                    }
                }
                let _ = writeln!(
                    o,
                    "                    ::core::result::Result::Ok(entries__.finish())"
                );
            }
        }
        let ret_err_e = if confined {
            "return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) })"
        } else {
            "return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__)"
        };
        let ret_err_f = if confined {
            "return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) })"
        } else {
            "return sdk__::diag::failure_result(&f__)"
        };
        let _ = writeln!(
            o,
            "                }})();\n                \
             let mut req_val__ = match req_res__ {{\n                    \
                 ::core::result::Result::Ok(v__) => v__,\n                    \
                 ::core::result::Result::Err(e__) => {ret_err_e},\n                }};\n                \
             let req__ = match sdk__::provider::validate_request_value::<{req_ty}>(&mut req_val__, {sreq}) {{\n                    \
                 ::core::result::Result::Ok(v__) => v__,\n                    \
                 ::core::result::Result::Err(f__) => {ret_err_f},\n                }};"
        );

        // 3. Call handler
        // Confined mode's future owns the request before it is first polled, so it is marked outside.
        let pass_req = match (sreq, confined) {
            (true, false) => "sdk__::wipe::Sensitive::new(req__)",
            _ => "req__",
        };
        let ref_resp = if sresp { "resp__.expose()" } else { "&resp__" };
        if confined {
            let mark_req = if sreq {
                "let req__ = sdk__::wipe::Sensitive::new(req__);\n                "
            } else {
                ""
            };
            let _ = writeln!(o, "                let owner_addr__ = response_owner as usize;");
            for (pi, _) in &out_addrs {
                let _ = writeln!(o, "                let out_{pi}_addr__ = out_{pi}__ as usize;");
            }
            let _ = writeln!(
                o,
                "                {mark_req}let m__ = ::std::rc::Rc::clone(&self.0);\n                \
                 let live__ = inv.clone();\n                \
                 ::std::boxed::Box::pin(async move {{\n                \
                 let resp__ = match M::{fn_name}(m__, inv, {pass_req}).await {{\n                    \
                     ::core::result::Result::Ok(v__) => v__,\n                    \
                     ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),\n                }};\n                \
                 let mut resp_val__ = match sdk__::provider::response_to_checked_value::<{resp_ty}>({ref_resp}, {sresp}) {{\n                    \
                     ::core::result::Result::Ok(v__) => v__,\n                    \
                     ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),\n                }};"
            );
        } else {
            let _ = writeln!(
                o,
                "                let resp__ = match instance.{fn_name}({pass_req}) {{\n                    \
                     ::core::result::Result::Ok(v__) => v__,\n                    \
                     ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),\n                }};\n                \
                 let mut resp_val__ = match sdk__::provider::response_to_checked_value::<{resp_ty}>({ref_resp}, {sresp}) {{\n                    \
                     ::core::result::Result::Ok(v__) => v__,\n                    \
                     ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),\n                }};"
            );
        }

        // 4. Write response into local C temps using a CallArena; commit ONLY on success!
        let _ = writeln!(o, "                let mut arena__ = sdk__::arena::CallArena::new();");
        let mut commits = Vec::new();
        for &(pi, p) in &rest {
            if p.role == "response" || p.role == "response-member" {
                let target_ty = self.out_pointee_rust_type(p)?;
                let pty = self.param_rust_type(p)?;
                let _ = writeln!(
                    o,
                    "                let mut loc_{pi}__: {target_ty} = unsafe {{ ::core::mem::zeroed() }};"
                );
                if confined {
                    commits.push(format!("unsafe {{ *(out_{pi}_addr__ as {pty}) = loc_{pi}__; }}"));
                } else {
                    commits.push(format!("unsafe {{ *out_{pi}__ = loc_{pi}__; }}"));
                }
            }
        }
        let _ = writeln!(
            o,
            "                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {{"
        );
        if let Some(&(pi, p)) = rest.iter().find(|(_, p)| p.role == "response") {
            let base = p.ctype.trim_end_matches('*').trim();
            let target = self.classify_ctype(base)?;
            let step_out = self.step_out_path(&target).ok_or("response choice not aggregate")?;
            let _ = writeln!(
                o,
                "                    unsafe {{ sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new({step_out}, &resp_val__, (&raw mut loc_{pi}__).cast(), 0)) }}"
            );
        } else {
            let half = self.halves.get(&(cm.doc, cm.response.clone()));
            let (_, resp_node) = self.node_at(cm.doc as usize, &cm.response, &[])?;
            let Node::Map(resp_fields, _) = resp_node else {
                return Err(format!("provider_gen: response {} is not map or choice", cm.response));
            };
            if !resp_fields.is_empty() {
                let half =
                    half.ok_or_else(|| format!("provider_gen: missing CHalf for {}", cm.response))?;
                let mut mem_to_param: HashMap<usize, (usize, &CParam)> = HashMap::new();
                for &(pi, p) in &rest {
                    if p.role == "response-member" {
                        if let Some(mi) = p.member {
                            mem_to_param.insert(mi as usize, (pi, p));
                        }
                    }
                }
                let groups = self.group_map_members(resp_fields, &half.members)?;
                for g in &groups {
                    let fname_lit = lit(&g.field.name);
                    if let Some(pm_idx) = g.presence_idx {
                        let (ppi, _) = mem_to_param[&pm_idx];
                        let _ = writeln!(
                            o,
                            "                    if let ::core::option::Option::Some(fv__) = resp_val__.get({fname_lit}) {{ loc_{ppi}__ = true;"
                        );
                    } else {
                        let _ = writeln!(
                            o,
                            "                    {{ let fv__ = resp_val__.get({fname_lit}).ok_or_else(|| ::std::string::String::from(\"missing response field\"))?;"
                        );
                    }
                    match &g.shape_idx {
                        FieldShapeIdx::Leaf(mi, leaf) => {
                            let (pi, _) = mem_to_param[mi];
                            let wr = Self::write_leaf(*leaf, "fv__");
                            let _ = writeln!(o, "                        loc_{pi}__ = {wr};");
                        }
                        FieldShapeIdx::Array(mi, _) => {
                            let (pi, _) = mem_to_param[mi];
                            let _ = writeln!(
                                o,
                                "                        sdk__::convert::out_exact_bytes(fv__, &mut loc_{pi}__)?;"
                            );
                        }
                        FieldShapeIdx::Bytes(bmi, lmi) => {
                            let (bpi, _) = mem_to_param[bmi];
                            let (lpi, _) = mem_to_param[lmi];
                            let _ = writeln!(
                                o,
                                "                        let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; loc_{bpi}__ = p__; loc_{lpi}__ = n__;"
                            );
                        }
                        FieldShapeIdx::Agg(mi, target) => {
                            let (pi, _) = mem_to_param[mi];
                            let step_out = self.step_out_path(target).unwrap();
                            let _ = writeln!(
                                o,
                                "                        unsafe {{ sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new({step_out}, fv__, (&raw mut loc_{pi}__).cast(), 1))? }};"
                            );
                        }
                        FieldShapeIdx::ListLeaf(lmi, cmi, leaf) => {
                            let (lpi, lp) = mem_to_param[lmi];
                            let (cpi, _) = mem_to_param[cmi];
                            let lm = &half.members[*lmi];
                            let elem_rty = self.c_rust_type(
                                lm.element.as_deref().ok_or("list missing element")?,
                            )?;
                            let wr = Self::write_leaf(*leaf, "x__");
                            let cast = if self.out_pointee_rust_type(lp)?.starts_with("*const ") {
                                ".cast_const()"
                            } else {
                                ""
                            };
                            let _ = writeln!(
                                o,
                                "                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from(\"expected list\"))?; let buf__ = a__.list::<{elem_rty}>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() {{ unsafe {{ *buf__.add(i__) = {wr}; }} }} loc_{lpi}__ = buf__{cast}; loc_{cpi}__ = xs__.len();"
                            );
                        }
                        FieldShapeIdx::ListAgg(lmi, cmi, target) => {
                            let (lpi, lp) = mem_to_param[lmi];
                            let (cpi, _) = mem_to_param[cmi];
                            let lm = &half.members[*lmi];
                            let elem_rty = self.c_rust_type(
                                lm.element.as_deref().ok_or("list missing element")?,
                            )?;
                            let step_out = self.step_out_path(target).unwrap();
                            let cast = if self.out_pointee_rust_type(lp)?.starts_with("*const ") {
                                ".cast_const()"
                            } else {
                                ""
                            };
                            let _ = writeln!(
                                o,
                                "                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from(\"expected list\"))?; let buf__ = a__.list::<{elem_rty}>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() {{ unsafe {{ sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new({step_out}, x__, buf__.add(i__).cast(), 2))? }}; }} loc_{lpi}__ = buf__{cast}; loc_{cpi}__ = xs__.len();"
                            );
                        }
                        FieldShapeIdx::InlineTuple(items) => {
                            let n_items = items.len();
                            let _ = writeln!(
                                o,
                                "                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from(\"expected tuple\"))?; if xs__.len() != {n_items} {{ return ::core::result::Result::Err(::std::string::String::from(\"tuple length\")); }}"
                            );
                            for (tidx, (imi, itarget)) in items.iter().enumerate() {
                                let (ipi, _) = mem_to_param[imi];
                                let im = &half.members[*imi];
                                if im.array_size.is_some() {
                                    let _ = writeln!(
                                        o,
                                        "                        sdk__::convert::out_exact_bytes(&xs__[{tidx}], &mut loc_{ipi}__)?;"
                                    );
                                } else {
                                    match itarget {
                                        CTarget::Leaf(leaf) => {
                                            let wr =
                                                Self::write_leaf(*leaf, &format!("&xs__[{tidx}]"));
                                            let _ = writeln!(
                                                o,
                                                "                        loc_{ipi}__ = {wr};"
                                            );
                                        }
                                        _ => {
                                            let step_out = self.step_out_path(itarget).unwrap();
                                            let _ = writeln!(
                                                o,
                                                "                        unsafe {{ sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new({step_out}, &xs__[{tidx}], (&raw mut loc_{ipi}__).cast(), 2))? }};"
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let _ = writeln!(o, "                    }}");
                }
            }
            let _ = writeln!(o, "                    ::core::result::Result::Ok(())");
        }
        // [SPEC INTERFACE §2.4] Confined mode answers MODULE_ERROR for a failed instance, so that is
        // decided before anything is written. Shared mode leaves the handler's own result as it is.
        let decide = if confined {
            "if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }\n                "
        } else {
            ""
        };
        let owner_commit = if confined {
            "unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }"
        } else {
            "unsafe { *response_owner = arena__.into_owner(); }"
        };
        let close_block =
            if confined { "                })\n            }" } else { "            }" };
        let _ = writeln!(
            o,
            "                }})(&mut arena__);\n                \
             if {sresp} {{ sdk__::wipe::Wipe::wipe(&mut resp_val__); }}\n                \
             if let ::core::result::Result::Err(e__) = out_res__ {{\n                    \
                 return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);\n                }}\n                \
             {decide}{}\n                \
             {owner_commit}\n                \
             sdk__::diag::ok_result()\n{close_block}",
            commits.join(" ")
        );
        Ok(())
    }

    fn param_rust_type(&self, p: &CParam) -> R<String> {
        match p.array_size {
            None => self.ctype_rust(&p.ctype),
            Some(n) => {
                let (ptr, base) = match p.ctype.strip_prefix("const ") {
                    Some(b) => ("*const", b),
                    None => ("*mut", p.ctype.as_str()),
                };
                Ok(format!("{ptr} [{}; {n}]", self.ctype_rust(base)?))
            }
        }
    }

    /// For an output parameter `*mut T`, returns `T`.
    fn out_pointee_rust_type(&self, p: &CParam) -> R<String> {
        let full = self.param_rust_type(p)?;
        full.strip_prefix("*mut ")
            .map(str::to_owned)
            .ok_or_else(|| format!("provider_gen: output param {} is not *mut ({full})", p.name))
    }

    fn ctype_rust(&self, c: &str) -> R<String> {
        let mut tokens =
            c.replace('*', " * ").split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let mut konst = false;
        if tokens.first().map(String::as_str) == Some("const") {
            konst = true;
            tokens.remove(0);
        }
        if tokens.is_empty() {
            return Err(format!("empty C type {c:?}"));
        }
        let base = tokens.remove(0);
        let mut out = match base.as_str() {
            "bool" => "bool".to_owned(),
            "char" => "::std::ffi::c_char".into(),
            "void" => "::std::ffi::c_void".into(),
            "size_t" => "usize".into(),
            "uint8_t" | "uint16_t" | "uint32_t" | "uint64_t" => {
                format!("u{}", &base[4..base.len() - 2])
            }
            "int8_t" | "int16_t" | "int32_t" | "int64_t" => {
                format!("i{}", &base[3..base.len() - 2])
            }
            b if self.aggs.contains_key(b) || self.aliases.contains_key(b) => {
                format!("t__::C::{b}")
            }
            b if b.starts_with("logos_") => format!("sdk__::abi::c::{b}"),
            b => return Err(format!("unknown C base type {b} in {c:?}")),
        };
        for tok in tokens {
            match tok.as_str() {
                "const" => konst = true,
                "*" => {
                    out = format!("{} {out}", if konst { "*const" } else { "*mut" });
                    konst = false;
                }
                t => return Err(format!("unexpected token {t} in {c:?}")),
            }
        }
        Ok(out)
    }
    fn group_map_members<'b>(
        &self,
        fields: &'b [Field],
        members: &'b [CMember],
    ) -> R<Vec<FieldGroup<'b>>> {
        let mut by_field: HashMap<&str, Vec<(usize, &'b CMember)>> = HashMap::new();
        for (i, m) in members.iter().enumerate() {
            if let Some(Segment::Field(fname)) = m.path.first() {
                by_field.entry(fname.as_str()).or_default().push((i, m));
            }
        }
        let mut groups = Vec::with_capacity(fields.len());
        for f in fields {
            let list = by_field
                .get(f.name.as_str())
                .ok_or_else(|| format!("provider_gen: missing C members for field {}", f.name))?;
            let mut presence = None;
            let mut presence_idx = None;
            let mut rest = Vec::new();
            for &(mi, m) in list {
                if m.role == "presence" {
                    presence = Some(m);
                    presence_idx = Some(mi);
                } else {
                    rest.push((mi, m));
                }
            }
            let (shape, shape_idx) = match rest.as_slice() {
                [(mi, m)] => {
                    if let Some(n) = m.array_size {
                        (FieldShape::Array(m, n), FieldShapeIdx::Array(*mi, n))
                    } else if m.path.len() >= 2 && matches!(m.path[1], Segment::TuplePosition(_)) {
                        let t = self.classify_ctype(&m.ctype)?;
                        (
                            FieldShape::InlineTuple(vec![(m, t.clone())]),
                            FieldShapeIdx::InlineTuple(vec![(*mi, t)]),
                        )
                    } else {
                        let t = self.classify_ctype(&m.ctype)?;
                        match t {
                            CTarget::Leaf(leaf) => {
                                (FieldShape::Leaf(m, leaf), FieldShapeIdx::Leaf(*mi, leaf))
                            }
                            other => {
                                (FieldShape::Agg(m, other.clone()), FieldShapeIdx::Agg(*mi, other))
                            }
                        }
                    }
                }
                [(mi0, m0), (mi1, m1)] if m0.role == "bytes" && m1.role == "len" => {
                    (FieldShape::Bytes(m0, m1), FieldShapeIdx::Bytes(*mi0, *mi1))
                }
                [(mi0, m0), (mi1, m1)] if m0.role == "list" && m1.role == "count" => {
                    let elem = m0.element.as_deref().ok_or("list member missing element")?;
                    let t = self.classify_ctype(elem)?;
                    match t {
                        CTarget::Leaf(leaf) => (
                            FieldShape::ListLeaf(m0, m1, leaf),
                            FieldShapeIdx::ListLeaf(*mi0, *mi1, leaf),
                        ),
                        other => (
                            FieldShape::ListAgg(m0, m1, other.clone()),
                            FieldShapeIdx::ListAgg(*mi0, *mi1, other),
                        ),
                    }
                }
                items
                    if !items.is_empty()
                        && items.iter().all(|(_, m)| {
                            m.path.len() >= 2 && matches!(m.path[1], Segment::TuplePosition(_))
                        }) =>
                {
                    let mut v_ref = Vec::with_capacity(items.len());
                    let mut v_idx = Vec::with_capacity(items.len());
                    for &(mi, m) in items {
                        let t = if m.array_size.is_some() {
                            CTarget::Leaf(CLeaf::BstrSize0)
                        } else {
                            self.classify_ctype(&m.ctype)?
                        };
                        v_ref.push((m, t.clone()));
                        v_idx.push((mi, t));
                    }
                    (FieldShape::InlineTuple(v_ref), FieldShapeIdx::InlineTuple(v_idx))
                }
                other => {
                    return Err(format!(
                        "provider_gen: unsupported member group for field {}: {} members",
                        f.name,
                        other.len()
                    ));
                }
            };
            groups.push(FieldGroup { field: f, presence, presence_idx, shape, shape_idx });
        }
        Ok(groups)
    }
}

struct FieldGroup<'a> {
    field: &'a Field,
    presence: Option<&'a CMember>,
    presence_idx: Option<usize>,
    shape: FieldShape<'a>,
    shape_idx: FieldShapeIdx,
}

enum FieldShape<'a> {
    Leaf(&'a CMember, CLeaf),
    Array(&'a CMember, u64),
    Bytes(&'a CMember, &'a CMember),
    Agg(&'a CMember, CTarget),
    ListLeaf(&'a CMember, &'a CMember, CLeaf),
    ListAgg(&'a CMember, &'a CMember, CTarget),
    InlineTuple(Vec<(&'a CMember, CTarget)>),
}

enum FieldShapeIdx {
    Leaf(usize, CLeaf),
    Array(usize, u64),
    Bytes(usize, usize),
    Agg(usize, CTarget),
    ListLeaf(usize, usize, CLeaf),
    ListAgg(usize, usize, CTarget),
    InlineTuple(Vec<(usize, CTarget)>),
}
