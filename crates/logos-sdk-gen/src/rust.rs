//! The Rust renderer (stepSDK-plan §3.2, §3.6): a description's types, their codec, their
//! schema statics for the validator, the C mirror of its header and its export list. A renderer
//! formats and never derives (§2.2): the type graph, the plans, the encoding order, the arm
//! labels and the C declarations are the description's.
//!
//! Type mapping [IMPL]:
//! - a map is a struct, its fields in canonical order, an optional field an `Option`; a
//!   required literal field has no field, since the encoder writes it and the validator checks it;
//! - a choice is an enum, one variant per arm named by the arm's label in the C choice def, a
//!   literal or empty-tuple arm a unit variant;
//! - a non-empty tuple is a tuple struct, the empty tuple `()`; a list is a `Vec`;
//! - `tstr` is `String`, or `BoundedText` with a `.size`; `bstr` is `Vec<u8>`, `[u8; N]` for an
//!   exact size, else `BoundedBytes`;
//! - any other literal position is a unit struct whose codec writes and reads the literal;
//! - a declaration whose body is a primitive, a list or a reference is a newtype;
//! - a by-value edge to a type that reaches its owner again is boxed.
//!
//! Each type's schema node is the static `S__<Type>`, public for a declaration.
//!
//! For a module binding, `<stem>_module.rs` defines every symbol of the export list with the
//! header's signature (planning's ruling for R2, 2026-11-26): `_MODULE_name` and
//! `_MODULE_call_surface` return the description's data, and the others forward to the
//! `logos_sdk::module::Hooks` the including crate names `Hooks` beside the file.
//!
//! An inline type is named `<Owner>_<Part>_…` by its schema path: a field's name, `Item` for a
//! list element, `T<i>` for a tuple position, an arm's label.

use crate::model::*;
use crate::names::{camel, ident, lit, modules, split};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

type R<T> = Result<T, String>;

/// The renderer's settings (G603).
#[derive(Clone, Debug)]
pub struct Settings {
    /// The path generated code names the SDK by: `::logos_sdk` unless the crate reaches it
    /// through a re-export.
    pub sdk_path: String,
    /// Export `_MODULE_async_api` (INTERFACE §2.9.2) in `<stem>_module.rs`, `.exports`, and `.map`.
    pub async_api: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { sdk_path: "::logos_sdk".into(), async_api: false }
    }
}

/// The lints a generated file allows, so it compiles cleanly in a crate that warns on more.
pub const ALLOWS: &str = "#![allow(dead_code, missing_docs, missing_debug_implementations, \
missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, \
unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, \
unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, \
clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]";

const OPT: &str = "::core::option::Option";
const VEC: &str = "::std::vec::Vec";
const BOX: &str = "::std::boxed::Box";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Struct,
    Enum,
    Tuple,
    Unit,
    Empty,
    Newtype,
}

/// A Rust type the renderer writes: a declaration's, or an inline one at a path in it.
#[derive(Debug)]
struct Ty<'a> {
    name: String,
    doc: usize,
    owner: String,
    path: Vec<Segment>,
    node: &'a Node,
    statik: String,
    decl: bool,
    kind: Kind,
}

/// The rendered files of one description.
pub struct Rendered {
    /// `<stem>_types.rs`.
    pub types: String,
    /// `<stem>_probe.rs`: the Rust side of the layout probe, and the declarations for checks.
    pub probe_rs: String,
    /// `<stem>_probe.c`: the C side of the layout probe.
    pub probe_c: String,
    /// `<stem>_module.rs`, for a module binding: its exported symbols.
    pub module: Option<String>,
    /// `<stem>_provider.rs`, for a module binding: the shared and confined provider traits, C
    /// converters and runtime bridges.
    pub provider: Option<String>,
    /// `<stem>_client.rs`, for a module binding: the typed consumer client over `Route`.
    pub client: Option<String>,
}

struct Renderer<'a> {
    d: &'a Description,
    sdk: String,
    async_api: bool,
    allow_indexed_fallback: bool,
    tys: Vec<Ty<'a>>,
    at: HashMap<(usize, String, Vec<Segment>), usize>,
    decls: HashMap<(usize, String), usize>,
    /// Each choice's arm names by arm, from its C def's labels: (document, owner, path).
    labels: HashMap<(usize, String, Vec<Segment>), BTreeMap<u32, String>>,
    boxed: HashSet<(usize, usize)>,
    /// Type names taken, by namespace.
    names: HashMap<String, HashSet<String>>,
}

/// A module's anonymous statics, numbered in the order they are written.
#[derive(Default)]
struct Statics {
    out: String,
    n: usize,
}

impl Statics {
    fn add(&mut self, prefix: &str, ty: &str, value: &str) -> String {
        self.n += 1;
        let name = format!("{prefix}__{}", self.n);
        let _ = writeln!(self.out, "static {name}: {ty} = {value};");
        name
    }
}

/// Renders a description.
pub fn render(d: &Description, settings: &Settings) -> R<Rendered> {
    let mut r = Renderer {
        d,
        sdk: settings.sdk_path.clone(),
        async_api: settings.async_api,
        allow_indexed_fallback: false,
        tys: Vec::new(),
        at: HashMap::new(),
        decls: HashMap::new(),
        labels: HashMap::new(),
        boxed: HashSet::new(),
        names: HashMap::new(),
    };
    r.read_labels()?;
    r.collect()?;
    r.compute_boxes();
    let mut rust_type_at: HashMap<(usize, String, Vec<Segment>), String> = HashMap::new();
    for ty in &r.tys {
        let mut p = String::new();
        for m in modules(&d.documents[ty.doc].namespace) {
            p.push_str(&m);
            p.push_str("::");
        }
        p.push_str(&ty.name);
        rust_type_at.insert((ty.doc, ty.owner.clone(), ty.path.clone()), p);
    }
    let config_root_ty = if let Some(cfg) = &d.configuration {
        let (ns, local) = split(&cfg.root)?;
        let mut p = String::new();
        for m in modules(ns) {
            p.push_str(&m);
            p.push_str("::");
        }
        p.push_str(&camel(local));
        Some(p)
    } else {
        None
    };
    let pctx = crate::provider_gen::ProviderContext {
        d,
        sdk: &settings.sdk_path,
        rust_type_at: &rust_type_at,
        config_root_ty,
    };
    Ok(Rendered {
        types: r.types_file()?,
        probe_rs: r.probe_rs()?,
        probe_c: r.probe_c()?,
        module: r.module_rs()?,
        provider: crate::provider_gen::render_provider(&pctx)?,
        client: crate::client_gen::render_client(&pctx)?,
    })
}

fn rendered(doc: &Document) -> bool {
    doc.place != Place::Extends
}

fn prim(s: Scalar, size: Option<(u64, u64)>, sdk: &str) -> String {
    match (s, size) {
        (Scalar::Bool, _) => "bool".into(),
        (Scalar::Uint(b), _) => format!("u{b}"),
        (Scalar::Int(b), _) => format!("i{b}"),
        (Scalar::Tstr, None) => "::std::string::String".into(),
        (Scalar::Tstr, Some((a, b))) => format!("{sdk}::typed::BoundedText<{a}, {b}>"),
        (Scalar::Bstr, None) => format!("{VEC}<u8>"),
        (Scalar::Bstr, Some((a, b))) if a == b => format!("[u8; {a}]"),
        (Scalar::Bstr, Some((a, b))) => format!("{sdk}::typed::BoundedBytes<{a}, {b}>"),
    }
}

fn schema_literal(l: &Literal) -> String {
    let v = match l {
        Literal::Bool(b) => format!("Bool({b})"),
        Literal::Unsigned(n) => format!("Uint({n})"),
        Literal::Signed(n) if *n >= 0 => format!("Uint({n})"),
        Literal::Signed(n) => format!("Nint({})", !(*n as u64)),
        Literal::Text(t) => format!("Text({})", lit(t)),
    };
    format!("sdk__::schema::Literal::{v}")
}

fn plan_literal(l: &PlanLiteral) -> String {
    let v = match l {
        PlanLiteral::Bool(b) => format!("Bool({b})"),
        PlanLiteral::Uint(n) => format!("Uint({n})"),
        PlanLiteral::Nint(n) => format!("Nint({n})"),
        PlanLiteral::Tstr(t) => format!("Text({})", lit(t)),
    };
    format!("sdk__::schema::Literal::{v}")
}

/// The statements that write the literal `l`.
fn write_literal(l: &Literal) -> String {
    match l {
        Literal::Bool(b) => format!("sdk__::cbor::write_bool(s__, {b});"),
        Literal::Unsigned(n) => format!("sdk__::cbor::write_uint(s__, {n});"),
        Literal::Signed(n) => format!("sdk__::cbor::write_int(s__, {n});"),
        Literal::Text(t) => format!("sdk__::cbor::write_text(s__, {});", lit(t)),
    }
}

fn is_literal(n: &Node) -> bool {
    matches!(n, Node::Literal(_))
}

fn is_empty_tuple(n: &Node) -> bool {
    matches!(n, Node::Tuple(items) if items.is_empty())
}

/// Whether a child at this position is its own Rust type.
fn makes_type(n: &Node, omitted_literal: bool) -> Option<Kind> {
    match n {
        Node::Map(..) => Some(Kind::Struct),
        Node::Choice(..) => Some(Kind::Enum),
        Node::Tuple(items) if !items.is_empty() => Some(Kind::Tuple),
        Node::Literal(_) if !omitted_literal => Some(Kind::Unit),
        _ => None,
    }
}

impl<'a> Renderer<'a> {
    fn read_labels(&mut self) -> R<()> {
        for def in &self.d.c.defs {
            let (key, doc, path, cases) = match def {
                CDef::Choice(a, c) => (&a.key, a.doc, &a.path, &c.cases),
                CDef::Enum(e) => (&e.key, e.doc, &e.path, &e.cases),
                _ => continue,
            };
            let owner = key.split('#').next().unwrap_or_default().to_owned();
            // A label of decimal digits is an indexed choice's, and then its arm's index; any
            // other is a word. A choice's labels are all words or all indices.
            let indexed = |l: &str| !l.is_empty() && l.bytes().all(|b| b.is_ascii_digit());
            if cases.iter().any(|c| indexed(&c.label)) && !cases.iter().all(|c| indexed(&c.label)) {
                return Err(format!("{key}: its labels mix words and indices"));
            }
            let mut by_arm = BTreeMap::new();
            for case in cases {
                if indexed(&case.label) && case.label != case.arm.to_string() {
                    return Err(format!(
                        "{key}: the index label {} on arm {}",
                        case.label, case.arm
                    ));
                }
                let name = if indexed(&case.label) {
                    format!("Arm{}", case.label)
                } else {
                    camel(&case.label)
                };
                if by_arm.insert(case.arm, name).is_some() {
                    return Err(format!("{key}: two cases for arm {}", case.arm));
                }
            }
            self.labels.insert((doc as usize, owner, path.clone()), by_arm);
        }
        Ok(())
    }

    // Collection -------------------------------------------------------------------------------

    fn collect(&mut self) -> R<()> {
        let d: &'a Description = self.d;
        for (di, doc) in d.documents.iter().enumerate() {
            if !rendered(doc) {
                continue;
            }
            for decl in &doc.declarations {
                let Some(body) = &decl.body else { continue };
                let (ns, local) = split(&decl.name)?;
                if ns != doc.namespace {
                    return Err(format!("{}: not in namespace {}", decl.name, doc.namespace));
                }
                let kind = match body {
                    Node::Map(..) => Kind::Struct,
                    Node::Choice(..) => Kind::Enum,
                    Node::Tuple(items) if items.is_empty() => Kind::Empty,
                    Node::Tuple(_) => Kind::Tuple,
                    Node::Literal(_) => Kind::Unit,
                    _ => Kind::Newtype,
                };
                let name = camel(local);
                let t = self.push(Ty {
                    statik: format!("S__{name}"),
                    name: name.clone(),
                    doc: di,
                    owner: decl.name.clone(),
                    path: Vec::new(),
                    node: body,
                    decl: true,
                    kind,
                })?;
                self.decls.insert((di, decl.name.clone()), t);
                self.inner(di, &decl.name, &name, body, &[])?;
            }
        }
        Ok(())
    }

    fn push(&mut self, t: Ty<'a>) -> R<usize> {
        let ns = &self.d.documents[t.doc].namespace;
        if !self.names.entry(ns.clone()).or_default().insert(t.name.clone()) {
            return Err(format!("{}: the Rust name {} is taken in {ns}", t.owner, t.name));
        }
        let i = self.tys.len();
        self.at.insert((t.doc, t.owner.clone(), t.path.clone()), i);
        self.tys.push(t);
        Ok(i)
    }

    /// An arm's name part, from its label in the choice's C def (`read_labels`): a word through
    /// `camel`, or `Arm<n>` for an indexed choice's label `n`. An arm with no label is an error
    /// (except in a configuration schema, which has no C header).
    fn arm_part(&self, doc: usize, owner: &str, choice_path: &[Segment], arm: u32) -> R<String> {
        if let Some(name) = self
            .labels
            .get(&(doc, owner.to_owned(), choice_path.to_vec()))
            .and_then(|by_arm| by_arm.get(&arm))
        {
            return Ok(name.clone());
        }
        if self.allow_indexed_fallback {
            return Ok(format!("Arm{arm}"));
        }
        Err(format!("{owner} {choice_path:?}: arm {arm} has no label in a C def"))
    }

    fn part(&self, doc: usize, owner: &str, path: &[Segment], i: usize) -> R<String> {
        Ok(match &path[i] {
            Segment::Field(f) => camel(f),
            Segment::ListElement => "Item".into(),
            Segment::TuplePosition(k) => format!("T{k}"),
            Segment::ChoiceArm(k) => self.arm_part(doc, owner, &path[..i], *k)?,
        })
    }

    fn inline_name(
        &self,
        doc: usize,
        owner: &str,
        owner_name: &str,
        path: &[Segment],
    ) -> R<String> {
        let mut s = owner_name.to_owned();
        for i in 0..path.len() {
            s.push('_');
            s.push_str(&self.part(doc, owner, path, i)?);
        }
        Ok(s)
    }

    fn inner(
        &mut self,
        doc: usize,
        owner: &str,
        owner_name: &str,
        node: &'a Node,
        path: &[Segment],
    ) -> R<()> {
        for (seg, child, omitted) in children(node) {
            let mut p = path.to_vec();
            p.push(seg);
            if let Some(kind) = makes_type(child, omitted) {
                let name = self.inline_name(doc, owner, owner_name, &p)?;
                self.push(Ty {
                    statik: format!("S__{name}"),
                    name,
                    doc,
                    owner: owner.to_owned(),
                    path: p.clone(),
                    node: child,
                    decl: false,
                    kind,
                })?;
            }
            self.inner(doc, owner, owner_name, child, &p)?;
        }
        Ok(())
    }

    // Boxes ------------------------------------------------------------------------------------

    /// The type a position holds by value, when it is one of ours.
    fn target(&self, doc: usize, owner: &str, node: &Node, path: &[Segment]) -> R<Option<usize>> {
        Ok(match node {
            Node::LocalRef(n) => Some(self.decl(doc, n)?),
            Node::ImportedRef(Some(d), n) => Some(self.decl(*d as usize, n)?),
            Node::ImportedRef(None, _) | Node::List(_) | Node::Primitive(..) => None,
            _ => self.at.get(&(doc, owner.to_owned(), path.to_vec())).copied(),
        })
    }

    fn decl(&self, doc: usize, name: &str) -> R<usize> {
        self.decls.get(&(doc, name.to_owned())).copied().ok_or_else(|| {
            format!("{name}: no rendered declaration of that name in document {doc}")
        })
    }

    /// Every position of `t` that holds a value, with its node and path.
    fn positions(&self, t: usize) -> Vec<(&'a Node, Vec<Segment>)> {
        let ty = &self.tys[t];
        match ty.kind {
            Kind::Newtype => vec![(ty.node, ty.path.clone())],
            Kind::Unit | Kind::Empty => Vec::new(),
            _ => children(ty.node)
                .into_iter()
                .filter(|(_, n, omitted)| !(*omitted || ty.kind == Kind::Enum && is_unit_arm(n)))
                .map(|(seg, n, _)| {
                    let mut p = ty.path.clone();
                    p.push(seg);
                    (n, p)
                })
                .collect(),
        }
    }

    fn by_value(&self, t: usize) -> Vec<usize> {
        let ty = &self.tys[t];
        self.positions(t)
            .into_iter()
            .filter_map(|(n, p)| self.target(ty.doc, &ty.owner, n, &p).ok().flatten())
            .collect()
    }

    fn compute_boxes(&mut self) {
        let edges: Vec<Vec<usize>> = (0..self.tys.len()).map(|t| self.by_value(t)).collect();
        for (t, targets) in edges.iter().enumerate() {
            for &u in targets {
                // Whether `u` reaches `t` by value.
                let mut seen = HashSet::new();
                let mut stack = vec![u];
                while let Some(x) = stack.pop() {
                    if x == t {
                        self.boxed.insert((t, u));
                        break;
                    }
                    if seen.insert(x) {
                        stack.extend(edges[x].iter().copied());
                    }
                }
            }
        }
    }

    // Paths ------------------------------------------------------------------------------------

    fn depth(&self, doc: usize) -> usize {
        self.d.documents[doc].namespace.split('.').count()
    }

    /// The path from `from`'s module to `item` in `to`'s module.
    fn path_to(&self, from: usize, to: usize, item: &str) -> String {
        if self.d.documents[from].namespace == self.d.documents[to].namespace {
            return item.to_owned();
        }
        let mut s = "super::".repeat(self.depth(from));
        for m in modules(&self.d.documents[to].namespace) {
            s.push_str(&m);
            s.push_str("::");
        }
        s.push_str(item);
        s
    }

    fn common_path(target: &str, item: impl Fn(&str) -> String) -> R<String> {
        let (ns, local) = split(target)?;
        let mut s = "sdk__::common::".to_owned();
        for m in modules(ns) {
            s.push_str(&m);
            s.push_str("::");
        }
        s.push_str(&item(local));
        Ok(s)
    }

    /// The Rust type of the value `node` at `path` of `t`, seen from `t`'s module; `direct`
    /// for a position `t` holds by value, where a box may be needed.
    fn rty(&self, t: usize, node: &Node, path: &[Segment], direct: bool) -> R<String> {
        let ty = &self.tys[t];
        let named = |u: usize| -> String {
            let s = self.path_to(ty.doc, self.tys[u].doc, &self.tys[u].name);
            if direct && self.boxed.contains(&(t, u)) { format!("{BOX}<{s}>") } else { s }
        };
        Ok(match node {
            Node::Primitive(s, size) => prim(*s, *size, "sdk__"),
            Node::Tuple(items) if items.is_empty() => "()".into(),
            Node::List(e) => {
                let mut p = path.to_vec();
                p.push(Segment::ListElement);
                format!("{VEC}<{}>", self.rty(t, e, &p, false)?)
            }
            Node::ImportedRef(None, n) => Self::common_path(n, camel)?,
            _ => match self.target(ty.doc, &ty.owner, node, path)? {
                Some(u) => named(u),
                None => return Err(format!("{}: no type at {path:?}", ty.owner)),
            },
        })
    }

    /// The path to the static of the type at a reference.
    fn static_of(&self, t: usize, node: &Node, path: &[Segment]) -> R<Option<String>> {
        let ty = &self.tys[t];
        if let Node::ImportedRef(None, n) = node {
            return Ok(Some(Self::common_path(n, |l| format!("S__{}", camel(l)))?));
        }
        Ok(self
            .target(ty.doc, &ty.owner, node, path)?
            .map(|u| self.path_to(ty.doc, self.tys[u].doc, &self.tys[u].statik)))
    }

    // Codec ------------------------------------------------------------------------------------

    fn boxed_at(&self, t: usize, node: &Node, path: &[Segment], direct: bool) -> R<bool> {
        let ty = &self.tys[t];
        Ok(direct
            && match self.target(ty.doc, &ty.owner, node, path)? {
                Some(u) => self.boxed.contains(&(t, u)),
                None => false,
            })
    }

    /// Statements that encode `e`, an expression of type `&T` for the position's type `T`.
    fn enc(
        &self,
        t: usize,
        node: &Node,
        path: &[Segment],
        e: &str,
        d: usize,
        direct: bool,
    ) -> R<String> {
        Ok(match node {
            Node::Primitive(s, size) => match (s, size) {
                (Scalar::Bool, _) => format!("sdk__::cbor::write_bool(s__, *({e}));"),
                (Scalar::Uint(64), _) => format!("sdk__::cbor::write_uint(s__, *({e}));"),
                (Scalar::Uint(_), _) => {
                    format!("sdk__::cbor::write_uint(s__, u64::from(*({e})));")
                }
                (Scalar::Int(64), _) => format!("sdk__::cbor::write_int(s__, *({e}));"),
                (Scalar::Int(_), _) => format!("sdk__::cbor::write_int(s__, i64::from(*({e})));"),
                (Scalar::Tstr, None) => format!("sdk__::cbor::write_text(s__, {e});"),
                (Scalar::Tstr, Some(_)) => format!("sdk__::cbor::write_text(s__, ({e}).as_str());"),
                (Scalar::Bstr, Some((a, b))) if a != b => {
                    format!("sdk__::cbor::write_bytes(s__, ({e}).as_bytes());")
                }
                (Scalar::Bstr, _) => format!("sdk__::cbor::write_bytes(s__, {e});"),
            },
            Node::Tuple(items) if items.is_empty() => {
                format!("let _ = {e}; sdk__::cbor::write_array_head(s__, 0);")
            }
            Node::List(el) => {
                let mut p = path.to_vec();
                p.push(Segment::ListElement);
                let inner = self.enc(t, el, &p, &format!("x{d}__"), d + 1, false)?;
                format!(
                    "{{ let l{d}__ = {e}; sdk__::cbor::write_array_head(s__, l{d}__.len()); \
                     for x{d}__ in l{d}__.iter() {{ {inner} }} }}"
                )
            }
            _ => {
                if self.boxed_at(t, node, path, direct)? {
                    format!("sdk__::typed::Encode::encode(&**({e}), s__);")
                } else {
                    format!("sdk__::typed::Encode::encode({e}, s__);")
                }
            }
        })
    }

    /// An expression of the position's type built from `e`, an expression of type `&Value`
    /// the schema accepts; it may use `?` in a function returning an `Option`.
    fn dec(
        &self,
        t: usize,
        node: &Node,
        path: &[Segment],
        e: &str,
        d: usize,
        direct: bool,
    ) -> R<String> {
        Ok(match node {
            Node::Primitive(s, size) => match (s, size) {
                (Scalar::Bool, _) => format!("({e}).as_bool()?"),
                (Scalar::Uint(64), _) => format!("({e}).as_u64()?"),
                (Scalar::Uint(b), _) => format!("<u{b}>::try_from(({e}).as_u64()?).ok()?"),
                (Scalar::Int(64), _) => format!("({e}).as_i64()?"),
                (Scalar::Int(b), _) => format!("<i{b}>::try_from(({e}).as_i64()?).ok()?"),
                (Scalar::Tstr, None) => format!("::std::string::String::from(({e}).as_str()?)"),
                (Scalar::Tstr, Some(_)) => {
                    format!("<{}>::new(({e}).as_str()?).ok()?", prim(*s, *size, "sdk__"))
                }
                (Scalar::Bstr, None) => format!("({e}).as_bytes()?.to_vec()"),
                (Scalar::Bstr, Some((a, b))) if a == b => {
                    format!("<[u8; {a}]>::try_from(({e}).as_bytes()?).ok()?")
                }
                (Scalar::Bstr, Some(_)) => {
                    format!("<{}>::new(({e}).as_bytes()?).ok()?", prim(*s, *size, "sdk__"))
                }
            },
            Node::Tuple(items) if items.is_empty() => format!("{{ let _ = {e}; }}"),
            Node::List(el) => {
                let mut p = path.to_vec();
                p.push(Segment::ListElement);
                let ety = self.rty(t, el, &p, false)?;
                let inner = self.dec(t, el, &p, &format!("x{d}__"), d + 1, false)?;
                format!(
                    "{{ let xs{d}__ = ({e}).as_array()?; \
                     let mut o{d}__: {VEC}<{ety}> = {VEC}::with_capacity(xs{d}__.len()); \
                     for x{d}__ in xs{d}__ {{ o{d}__.push({inner}); }} o{d}__ }}"
                )
            }
            _ => {
                let ty = self.rty(t, node, path, false)?;
                let built = format!("<{ty} as sdk__::typed::FromValid>::from_valid({e})?");
                if self.boxed_at(t, node, path, direct)? {
                    format!("{BOX}::new({built})")
                } else {
                    built
                }
            }
        })
    }

    // Schema statics ---------------------------------------------------------------------------

    /// A `&'static Node` for the node at `path` of `t`.
    fn node_ref(&self, cx: &mut Statics, t: usize, node: &Node, path: &[Segment]) -> R<String> {
        let ty = &self.tys[t];
        match node {
            Node::Primitive(s, None) => {
                let name = match s {
                    Scalar::Bool => "BOOL".to_owned(),
                    Scalar::Uint(b) => format!("UINT{b}"),
                    Scalar::Int(b) => format!("INT{b}"),
                    Scalar::Tstr => "TSTR".into(),
                    Scalar::Bstr => "BSTR".into(),
                };
                return Ok(format!("&sdk__::schema::{name}"));
            }
            Node::LocalRef(_) | Node::ImportedRef(..) => {
                return Ok(format!("&{}", self.static_of(t, node, path)?.unwrap_or_default()));
            }
            _ => {}
        }
        if let Some(&u) = self.at.get(&(ty.doc, ty.owner.clone(), path.to_vec())) {
            return Ok(format!("&{}", self.tys[u].statik));
        }
        let value = self.node_value(cx, t, node, path)?;
        Ok(format!("&{}", cx.add("N", "sdk__::schema::Node", &value)))
    }

    /// The `Node` value of the node at `path` of `t`.
    fn node_value(&self, cx: &mut Statics, t: usize, node: &Node, path: &[Segment]) -> R<String> {
        let child = |seg: Segment| {
            let mut p = path.to_vec();
            p.push(seg);
            p
        };
        Ok(match node {
            Node::Primitive(s, size) => {
                let size = match size {
                    None => "sdk__::schema::Size::ANY".to_owned(),
                    Some((a, b)) => format!("sdk__::schema::Size {{ min: {a}, max: {b} }}"),
                };
                match s {
                    Scalar::Bool => "sdk__::schema::Node::Bool".into(),
                    Scalar::Uint(b) => format!("sdk__::schema::Node::Uint({})", uint_max(*b)),
                    Scalar::Int(b) => format!("sdk__::schema::Node::Int({})", uint_max(*b) >> 1),
                    Scalar::Tstr => format!("sdk__::schema::Node::Text({size})"),
                    Scalar::Bstr => format!("sdk__::schema::Node::Bytes({size})"),
                }
            }
            Node::Literal(l) => format!("sdk__::schema::Node::Literal({})", schema_literal(l)),
            Node::Map(fields, _) => {
                let mut items = Vec::new();
                for f in fields {
                    let r =
                        self.node_ref(cx, t, &f.node, &child(Segment::Field(f.name.clone())))?;
                    items.push(format!(
                        "sdk__::schema::Field {{ name: {}, optional: {}, node: {r} }}",
                        lit(&f.name),
                        f.optional
                    ));
                }
                let arr = cx.add(
                    "F",
                    &format!("[sdk__::schema::Field; {}]", items.len()),
                    &format!("[{}]", items.join(", ")),
                );
                format!("sdk__::schema::Node::Map(&{arr})")
            }
            Node::List(e) => {
                format!(
                    "sdk__::schema::Node::List({})",
                    self.node_ref(cx, t, e, &child(Segment::ListElement))?
                )
            }
            Node::Tuple(items) => {
                let mut refs = Vec::new();
                for (i, n) in items.iter().enumerate() {
                    refs.push(self.node_ref(cx, t, n, &child(Segment::TuplePosition(i as u32)))?);
                }
                let arr = self.node_array(cx, &refs);
                format!("sdk__::schema::Node::Tuple(&{arr})")
            }
            Node::Choice(arms, plan) => {
                let mut refs = Vec::new();
                for (i, n) in arms.iter().enumerate() {
                    refs.push(self.node_ref(cx, t, n, &child(Segment::ChoiceArm(i as u32)))?);
                }
                let arr = self.node_array(cx, &refs);
                let p = self.plan(cx, plan);
                format!("sdk__::schema::Node::Choice(&{arr}, &{p})")
            }
            Node::LocalRef(_) | Node::ImportedRef(..) => {
                format!("sdk__::schema::Node::Ref({})", self.node_ref(cx, t, node, path)?)
            }
        })
    }

    fn node_array(&self, cx: &mut Statics, refs: &[String]) -> String {
        cx.add(
            "I",
            &format!("[&sdk__::schema::Node; {}]", refs.len()),
            &format!("[{}]", refs.join(", ")),
        )
    }

    fn plan(&self, cx: &mut Statics, plan: &Plan) -> String {
        let value = match plan {
            Plan::Leaf(arm) => format!("sdk__::schema::Plan::Leaf({arm})"),
            Plan::Test(test, field, branches) => {
                let mut bs = Vec::new();
                for b in branches {
                    let outcome = match &b.outcome {
                        Outcome::Major(m) => format!("Major({m})"),
                        Outcome::Literal(l) => format!("Literal({})", plan_literal(l)),
                        Outcome::Length(n) => format!("Length({n})"),
                        Outcome::Absent => "Absent".into(),
                        Outcome::Other => "Other".into(),
                        Outcome::NotApplicable => "NotApplicable".into(),
                    };
                    let next = match &b.next {
                        Some(p) => format!("{OPT}::Some(&{})", self.plan(cx, p)),
                        None => format!("{OPT}::None"),
                    };
                    bs.push(format!(
                        "sdk__::schema::Branch {{ outcome: sdk__::schema::Outcome::{outcome}, \
                         next: {next} }}"
                    ));
                }
                let arr = cx.add(
                    "B",
                    &format!("[sdk__::schema::Branch; {}]", bs.len()),
                    &format!("[{}]", bs.join(", ")),
                );
                let test = match test {
                    Test::MajorType => "MajorType",
                    Test::ScalarLiteral => "ScalarLiteral",
                    Test::TupleLength => "TupleLength",
                    Test::FieldLiteral => "FieldLiteral",
                };
                let field = lit(field.as_deref().unwrap_or(""));
                format!("sdk__::schema::Plan::Test(sdk__::schema::Test::{test}, {field}, &{arr})")
            }
        };
        cx.add("P", "sdk__::schema::Plan", &value)
    }

    // Types ------------------------------------------------------------------------------------

    fn arm_variant(&self, t: usize, i: usize) -> R<String> {
        let ty = &self.tys[t];
        self.arm_part(ty.doc, &ty.owner, &ty.path, i as u32)
    }

    /// One type: its definition, codec, wipe, schema and static.
    fn type_items(&self, cx: &mut Statics, t: usize) -> R<String> {
        let ty = &self.tys[t];
        let name = &ty.name;
        let mut o = String::new();
        let derive = "#[derive(Clone, Debug, PartialEq, Eq)]";
        let (def, encode, from_valid, wipe) = match (ty.kind, ty.node) {
            (Kind::Struct, Node::Map(fields, order)) => {
                let mut def = format!("{derive}\npub struct {name} {{\n");
                let mut dec = String::new();
                let mut wipe = String::new();
                let mut seen = HashSet::new();
                for f in fields {
                    let fname = ident(&f.name);
                    if !seen.insert(fname.clone()) {
                        return Err(format!("{}: field {fname} twice", ty.owner));
                    }
                    if !f.optional && is_literal(&f.node) {
                        continue;
                    }
                    let mut p = ty.path.clone();
                    p.push(Segment::Field(f.name.clone()));
                    let fty = self.rty(t, &f.node, &p, true)?;
                    let key = lit(&f.name);
                    if f.optional {
                        let _ = writeln!(def, "    pub {fname}: {OPT}<{fty}>,");
                        let inner = self.dec(t, &f.node, &p, "x1__", 2, true)?;
                        let _ = write!(
                            dec,
                            "{fname}: match v__.get({key}) {{ {OPT}::Some(x1__) => \
                             {OPT}::Some({inner}), {OPT}::None => {OPT}::None }}, "
                        );
                        let w = wipe_code(&f.node, "x1__", 2);
                        let _ = write!(
                            wipe,
                            "if let {OPT}::Some(x1__) = &mut self.{fname} {{ {w} }} \
                             self.{fname} = {OPT}::None; "
                        );
                    } else {
                        let _ = writeln!(def, "    pub {fname}: {fty},");
                        let inner =
                            self.dec(t, &f.node, &p, &format!("v__.get({key})?"), 1, true)?;
                        let _ = write!(dec, "{fname}: {inner}, ");
                        let _ = write!(
                            wipe,
                            "{} ",
                            wipe_code(&f.node, &format!("&mut self.{fname}"), 1)
                        );
                    }
                }
                def.push('}');
                let required = fields.iter().filter(|f| !f.optional).count();
                let optional: Vec<String> = fields
                    .iter()
                    .filter(|f| f.optional)
                    .map(|f| format!(" + usize::from(self.{}.is_some())", ident(&f.name)))
                    .collect();
                let mut enc = format!(
                    "sdk__::cbor::write_map_head(s__, {required}usize{}); ",
                    optional.concat()
                );
                for &i in order {
                    let f = fields.get(i as usize).ok_or_else(|| {
                        format!("{}: order names field {i} of {}", ty.owner, fields.len())
                    })?;
                    let fname = ident(&f.name);
                    let key = format!("sdk__::cbor::write_text(s__, {});", lit(&f.name));
                    let mut p = ty.path.clone();
                    p.push(Segment::Field(f.name.clone()));
                    if let (false, Node::Literal(l)) = (f.optional, &f.node) {
                        let _ = write!(enc, "{key} {} ", write_literal(l));
                    } else if f.optional {
                        let inner = self.enc(t, &f.node, &p, "x1__", 2, true)?;
                        let _ = write!(
                            enc,
                            "if let {OPT}::Some(x1__) = &self.{fname} {{ {key} {inner} }} "
                        );
                    } else {
                        let inner = self.enc(t, &f.node, &p, &format!("&self.{fname}"), 1, true)?;
                        let _ = write!(enc, "{key} {inner} ");
                    }
                }
                if order.len() != fields.len() {
                    return Err(format!(
                        "{}: order has {} of {} fields",
                        ty.owner,
                        order.len(),
                        fields.len()
                    ));
                }
                (def, enc, format!("{OPT}::Some(Self {{ {dec}}})"), wipe)
            }
            (Kind::Enum, Node::Choice(arms, _)) => {
                let mut def = format!("{derive}\npub enum {name} {{\n");
                let mut enc = String::from("match self { ");
                let mut dec = format!("match sdk__::schema::select_arm(&{}, v__)? {{ ", ty.statik);
                let mut wipe = String::from("match self { ");
                let mut seen = HashSet::new();
                for (i, arm) in arms.iter().enumerate() {
                    let v = self.arm_variant(t, i)?;
                    if !seen.insert(v.clone()) {
                        return Err(format!("{}: two arms named {v}", ty.owner));
                    }
                    let mut p = ty.path.clone();
                    p.push(Segment::ChoiceArm(i as u32));
                    match arm {
                        Node::Literal(l) => {
                            let _ = writeln!(def, "    {v},");
                            let _ = write!(enc, "Self::{v} => {{ {} }} ", write_literal(l));
                            let _ = write!(dec, "{i} => {OPT}::Some(Self::{v}), ");
                            let _ = write!(wipe, "Self::{v} => {{}} ");
                        }
                        Node::Tuple(items) if items.is_empty() => {
                            let _ = writeln!(def, "    {v},");
                            let _ = write!(
                                enc,
                                "Self::{v} => {{ sdk__::cbor::write_array_head(s__, 0); }} "
                            );
                            let _ = write!(dec, "{i} => {OPT}::Some(Self::{v}), ");
                            let _ = write!(wipe, "Self::{v} => {{}} ");
                        }
                        _ => {
                            let aty = self.rty(t, arm, &p, true)?;
                            let _ = writeln!(def, "    {v}({aty}),");
                            let e = self.enc(t, arm, &p, "x1__", 2, true)?;
                            let _ = write!(enc, "Self::{v}(x1__) => {{ {e} }} ");
                            let b = self.dec(t, arm, &p, "v__", 1, true)?;
                            let _ = write!(dec, "{i} => {OPT}::Some(Self::{v}({b})), ");
                            let w = wipe_code(arm, "x1__", 2);
                            let _ = write!(wipe, "Self::{v}(x1__) => {{ {w} }} ");
                        }
                    }
                }
                def.push('}');
                enc.push('}');
                let _ = write!(dec, "_ => {OPT}::None }}");
                wipe.push('}');
                (def, enc, dec, wipe)
            }
            (Kind::Tuple, Node::Tuple(items)) => {
                let mut tys = Vec::new();
                let mut enc = format!("sdk__::cbor::write_array_head(s__, {}); ", items.len());
                let mut dec = Vec::new();
                let mut wipe = String::new();
                for (i, n) in items.iter().enumerate() {
                    let mut p = ty.path.clone();
                    p.push(Segment::TuplePosition(i as u32));
                    tys.push(format!("pub {}", self.rty(t, n, &p, true)?));
                    let _ = write!(enc, "{} ", self.enc(t, n, &p, &format!("&self.{i}"), 1, true)?);
                    dec.push(self.dec(t, n, &p, &format!("t__.get({i})?"), 1, true)?);
                    let _ = write!(wipe, "{} ", wipe_code(n, &format!("&mut self.{i}"), 1));
                }
                (
                    format!("{derive}\npub struct {name}({});", tys.join(", ")),
                    enc,
                    format!("let t__ = v__.as_array()?; {OPT}::Some(Self({}))", dec.join(", ")),
                    wipe,
                )
            }
            (Kind::Unit, Node::Literal(l)) => (
                format!(
                    "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct {name};"
                ),
                write_literal(l),
                format!("let _ = v__; {OPT}::Some(Self)"),
                String::new(),
            ),
            (Kind::Empty, _) => (
                format!(
                    "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct {name};"
                ),
                "sdk__::cbor::write_array_head(s__, 0);".into(),
                format!("let _ = v__; {OPT}::Some(Self)"),
                String::new(),
            ),
            (Kind::Newtype, n) => {
                let p = ty.path.clone();
                let inner = self.rty(t, n, &p, true)?;
                (
                    format!("{derive}\npub struct {name}(pub {inner});"),
                    self.enc(t, n, &p, "&self.0", 1, true)?,
                    format!("{OPT}::Some(Self({}))", self.dec(t, n, &p, "v__", 1, true)?),
                    wipe_code(n, "&mut self.0", 1),
                )
            }
            _ => return Err(format!("{}: a {:?} type of another node", ty.owner, ty.kind)),
        };
        let _ = writeln!(o, "{def}");
        let _ = writeln!(
            o,
            "impl sdk__::typed::Encode for {name} {{ fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) {{ {encode} }} }}"
        );
        let _ = writeln!(
            o,
            "impl sdk__::typed::FromValid for {name} {{ fn from_valid(v__: &sdk__::cbor::Value) -> {OPT}<Self> {{ {from_valid} }} }}"
        );
        let _ =
            writeln!(o, "impl sdk__::wipe::Wipe for {name} {{ fn wipe(&mut self) {{ {wipe}}} }}");
        let _ = writeln!(
            o,
            "impl sdk__::typed::Typed for {name} {{ fn schema() -> &'static sdk__::schema::Node {{ &{} }} }}",
            ty.statik
        );
        if ty.decl
            && self.d.surface.events.iter().any(|e| e.doc as usize == ty.doc && e.id == ty.owner)
        {
            let _ = writeln!(
                o,
                "impl sdk__::provider::Event for {name} {{ const EVENT_ID: &'static ::core::ffi::CStr = c{}; }}",
                lit(&ty.owner)
            );
        }
        let value = self.node_value(cx, t, ty.node, &ty.path)?;
        let vis = if ty.decl { "pub " } else { "" };
        let _ = writeln!(o, "{vis}static {}: sdk__::schema::Node = {value};", ty.statik);
        Ok(o)
    }

    // Files ------------------------------------------------------------------------------------

    fn types_file(&self) -> R<String> {
        let stem = &self.d.c.stem;
        let mut o = String::new();
        let _ = writeln!(
            o,
            "// {stem}_types.rs: the Rust types, codec and schema of the {stem} description,\n\
             // rendered by logos-sdk-gen from description format version 1. Do not edit."
        );
        let _ = writeln!(o, "{ALLOWS}\n");
        let c = &self.d.context;
        let root: Vec<String> = c.common_root.iter().map(|b| format!("0x{b:02x}")).collect();
        let sdk = &self.sdk;
        let _ = writeln!(
            o,
            "/// The pins the description was described under.\n#[rustfmt::skip]\n\
             pub static CONTEXT: {sdk}::schema::Context = {sdk}::schema::Context {{ \
             spec_revision: {}, commitment_model: {}, hash_profile: {}, hash_suite: {}, \
             common_root: [{}], c_mapping_revision: {} }};\n",
            lit(&c.spec_revision),
            lit(&c.commitment_model),
            lit(&c.hash_profile),
            lit(&c.hash_suite),
            root.join(", "),
            c.c_mapping_revision
        );
        if let Some(b) = &self.d.binding {
            let syms: Vec<String> =
                b.exports.iter().map(|s| format!("({}, {})", lit(&s.kind), lit(&s.name))).collect();
            let _ = writeln!(
                o,
                "/// The module {}'s exported symbols, by kind, in order (INTERFACE §2.4, §2.6).\n\
                 #[rustfmt::skip]\npub const EXPORTS: &[(&str, &str)] = &[{}];\n",
                b.module,
                syms.join(", ")
            );
        }
        // The namespace modules, nested by segment.
        let mut tree: BTreeMap<Vec<String>, Vec<usize>> = BTreeMap::new();
        for (di, doc) in self.d.documents.iter().enumerate() {
            if rendered(doc) {
                tree.entry(modules(&doc.namespace)).or_default().push(di);
            }
        }
        let mut bodies: BTreeMap<Vec<String>, String> = BTreeMap::new();
        for (m, docs) in &tree {
            let mut cx = Statics::default();
            let mut body = String::new();
            for &di in docs {
                for t in 0..self.tys.len() {
                    if self.tys[t].doc == di {
                        body.push_str(&self.type_items(&mut cx, t)?);
                    }
                }
            }
            body.push_str(&cx.out);
            bodies.insert(m.clone(), body);
        }
        o.push_str(&Self::nest(&bodies, &[], &self.sdk));
        if let Some(cfg) = &self.d.configuration {
            o.push_str(&self.configuration_mod(cfg)?);
        }
        o.push_str(&self.c_mirror()?);
        Ok(o)
    }

    fn configuration_mod(&self, cfg: &Configuration) -> R<String> {
        let root_decl = cfg
            .document
            .declarations
            .iter()
            .find(|d| d.name == cfg.root)
            .ok_or_else(|| format!("configuration root {} not found", cfg.root))?;
        let dummy = Description {
            context: self.d.context.clone(),
            binding: None,
            documents: vec![cfg.document.clone()],
            configuration: None,
            surface: Surface { methods: Vec::new(), events: Vec::new() },
            c: CLayout {
                stem: String::new(),
                headers: Vec::new(),
                constraints: Vec::new(),
                defs: Vec::new(),
                halves: Vec::new(),
                methods: Vec::new(),
            },
        };
        let mut cr = Renderer {
            d: &dummy,
            sdk: self.sdk.clone(),
            async_api: false,
            allow_indexed_fallback: true,
            tys: Vec::new(),
            at: HashMap::new(),
            decls: HashMap::new(),
            labels: HashMap::new(),
            boxed: HashSet::new(),
            names: HashMap::new(),
        };
        cr.collect()?;
        cr.compute_boxes();
        let mut bodies: BTreeMap<Vec<String>, String> = BTreeMap::new();
        let mut cx = Statics::default();
        let mut body = String::new();
        for t in 0..cr.tys.len() {
            body.push_str(&cr.type_items(&mut cx, t)?);
        }
        body.push_str(&cx.out);
        bodies.insert(modules(&cfg.document.namespace), body);
        let sroot: Vec<String> = cfg.document.root.iter().map(|b| format!("0x{b:02x}")).collect();
        let stroot: Vec<String> = root_decl.subtree.iter().map(|b| format!("0x{b:02x}")).collect();
        let sdk = &self.sdk;
        let mut o = String::new();
        let _ = writeln!(
            o,
            "/// The module's configuration types and commitment roots (CONFIG §2, §6).\n#[rustfmt::skip]\npub mod configuration {{"
        );
        let _ = writeln!(
            o,
            "pub static ROOTS: {sdk}::provider::ConfigurationRoots = {sdk}::provider::ConfigurationRoots {{ \
             schema_root: [{}], subtree_root: [{}] }};",
            sroot.join(", "),
            stroot.join(", ")
        );
        o.push_str(&Self::nest(&bodies, &[], sdk));
        let _ = writeln!(o, "}}");
        Ok(o)
    }

    /// The modules under `prefix`, with their bodies.
    fn nest(bodies: &BTreeMap<Vec<String>, String>, prefix: &[String], sdk: &str) -> String {
        let mut children: Vec<&String> = Vec::new();
        for k in bodies.keys() {
            if k.len() > prefix.len() && k.starts_with(prefix) {
                let c = &k[prefix.len()];
                if !children.contains(&c) {
                    children.push(c);
                }
            }
        }
        let mut o = String::new();
        for c in children {
            let mut p = prefix.to_vec();
            p.push(c.clone());
            let _ = writeln!(o, "#[rustfmt::skip]\npub mod {c} {{");
            if let Some(body) = bodies.get(&p) {
                let _ = writeln!(o, "use {sdk} as sdk__;");
                o.push_str(body);
            }
            o.push_str(&Self::nest(bodies, &p, sdk));
            let _ = writeln!(o, "}}");
        }
        o
    }

    // The C mirror -----------------------------------------------------------------------------

    fn c_names(&self) -> HashSet<&str> {
        let mut s: HashSet<&str> = self.d.c.constraints.iter().map(|(n, _)| n.as_str()).collect();
        for def in &self.d.c.defs {
            s.insert(def.type_name());
            if let CDef::Choice(_, c) = def {
                s.insert(&c.kind_name);
            }
        }
        s
    }

    /// A C type spelled before a name, in Rust; `local` prefixes this header's own names.
    fn ctype(&self, c: &str, local: &str) -> R<String> {
        let ours = self.c_names();
        let mut tokens =
            c.replace('*', " * ").split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let mut konst = false;
        if tokens.first().map(String::as_str) == Some("const") {
            konst = true;
            tokens.remove(0);
        }
        if tokens.is_empty() {
            return Err(format!("the C type {c:?} has no base type"));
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
            b if ours.contains(b) => format!("{local}{b}"),
            b if b.starts_with("logos_") => format!("sdk__::abi::c::{b}"),
            b => return Err(format!("the C type {c:?}: unknown base type {b}")),
        };
        for tok in tokens {
            match tok.as_str() {
                "const" => konst = true,
                "*" => {
                    out = format!("{} {out}", if konst { "*const" } else { "*mut" });
                    konst = false;
                }
                t => return Err(format!("the C type {c:?}: unexpected {t}")),
            }
        }
        Ok(out)
    }

    fn member_type(&self, m: &CMember, local: &str) -> R<String> {
        let t = self.ctype(&m.ctype, local)?;
        Ok(match (m.recursive, m.array_size) {
            (true, _) => format!("*const {t}"),
            (false, Some(n)) => format!("[{t}; {n}]"),
            (false, None) => t,
        })
    }

    fn c_mirror(&self) -> R<String> {
        let mut o = format!(
            "/// The C mirror of {}: its declarations, laid out as the C compiler lays them out.\n\
             #[rustfmt::skip]\npub mod C {{\nuse {} as sdk__;\n",
            self.d.c.headers.first().map(String::as_str).unwrap_or(""),
            self.sdk
        );
        for (name, aliased) in &self.d.c.constraints {
            let _ = writeln!(o, "pub type {name} = {};", self.ctype(aliased, "")?);
        }
        for def in &self.d.c.defs {
            match def {
                CDef::Alias { type_name, aliased } => {
                    let _ = writeln!(o, "pub type {type_name} = {};", self.ctype(aliased, "")?);
                }
                CDef::Struct(a) => {
                    let _ = writeln!(
                        o,
                        "#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {} {{",
                        a.type_name
                    );
                    for m in &a.members {
                        let _ = writeln!(
                            o,
                            "    pub {}: {},",
                            ident(&m.name),
                            self.member_type(m, "")?
                        );
                    }
                    let _ = writeln!(o, "}}");
                }
                CDef::Enum(e) => {
                    // [SPEC INTERFACE §2, §5.1] The default enum representation, an `int`.
                    let _ = writeln!(o, "pub type {} = ::core::ffi::c_int;", e.type_name);
                    for case in &e.cases {
                        let _ = writeln!(
                            o,
                            "pub const {}: {} = {};",
                            case.name, e.type_name, case.value
                        );
                    }
                }
                CDef::Choice(a, c) => {
                    let _ = writeln!(o, "pub type {} = u32;", c.kind_name);
                    for case in &c.cases {
                        let _ = writeln!(
                            o,
                            "pub const {}: {} = {};",
                            case.name, c.kind_name, case.value
                        );
                    }
                    if !a.members.is_empty() {
                        let _ = writeln!(
                            o,
                            "#[repr(C)]\n#[derive(Clone, Copy)]\npub union {}_value {{",
                            a.type_name
                        );
                        for m in &a.members {
                            let _ = writeln!(
                                o,
                                "    pub {}: {},",
                                ident(&m.name),
                                self.member_type(m, "")?
                            );
                        }
                        let _ = writeln!(o, "}}");
                    }
                    let _ = writeln!(
                        o,
                        "#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {} {{",
                        a.type_name
                    );
                    let _ = writeln!(o, "    pub kind: {},", c.kind_name);
                    if !a.members.is_empty() {
                        let _ = writeln!(o, "    pub value: {}_value,", a.type_name);
                    }
                    let _ = writeln!(o, "}}");
                }
            }
        }
        for m in &self.d.c.methods {
            let params: Vec<String> =
                m.params.iter().map(|p| self.param_type(p, "")).collect::<R<_>>()?;
            let _ = writeln!(
                o,
                "pub type {} = unsafe extern \"C\" fn({}) -> sdk__::abi::c::logos_result_t;",
                m.fn_typedef,
                params.join(", ")
            );
        }
        o.push_str("}\n");
        Ok(o)
    }

    /// A method parameter's Rust type; `local` prefixes this header's own names.
    fn param_type(&self, p: &CParam, local: &str) -> R<String> {
        match p.array_size {
            None => self.ctype(&p.ctype, local),
            Some(n) => {
                let (ptr, base) = match p.ctype.strip_prefix("const ") {
                    Some(b) => ("*const", b),
                    None => ("*mut", p.ctype.as_str()),
                };
                Ok(format!("{ptr} [{}; {n}]", self.ctype(base, local)?))
            }
        }
    }

    // The module file ---------------------------------------------------------------------------

    /// `<stem>_module.rs`: every symbol of the binding's export list.
    fn module_rs(&self) -> R<Option<String>> {
        let Some(b) = &self.d.binding else { return Ok(None) };
        let stem = &self.d.c.stem;
        let l = "t__::C::";
        let a = "sdk__::abi::c::";
        let calls: Vec<&CMethod> = self.d.c.methods.iter().filter(|m| m.call.is_some()).collect();
        let mut o = format!(
            "// {stem}_module.rs: the exported symbols of module {}, rendered by logos-sdk-gen from\n\
             // description format version 1. A sibling of {stem}_types; the including crate names\n\
             // the `logos_sdk::module::Hooks` they forward to as `Hooks` beside it. Do not edit.\n\
             {ALLOWS}\n\nuse super::{stem}_types as t__;\nuse {} as sdk__;\ntype H__ = super::Hooks;\n\n",
            b.module, self.sdk
        );
        if b.module.contains('\0') || b.module.contains('"') || b.module.contains('\\') {
            return Err(format!("the module name {:?} is not a plain C string", b.module));
        }
        let surface = match &b.call_surface {
            Some(bytes) => {
                let items: Vec<String> = bytes.iter().map(|x| format!("0x{x:02x}")).collect();
                let _ = writeln!(
                    o,
                    "/// The call-surface descriptor `_MODULE_call_surface` returns (INTERFACE §2.6).\n\
                     #[rustfmt::skip]\nstatic CALL_SURFACE: [u8; {}] = [{}];\n",
                    bytes.len(),
                    items.join(", ")
                );
                format!("{OPT}::Some(&CALL_SURFACE)")
            }
            None => format!("{OPT}::None"),
        };
        let methods: Vec<String> = calls.iter().map(|m| lit(&m.name)).collect();
        let _ = writeln!(
            o,
            "/// The binding the hooks receive.\n#[rustfmt::skip]\n\
             pub static BINDING: sdk__::module::Binding = sdk__::module::Binding {{ \
             module: c{}, exports: t__::EXPORTS, call_surface: {surface}, methods: &[{}] }};\n",
            lit(&b.module),
            methods.join(", ")
        );
        let hook = "<H__ as sdk__::module::Hooks>";
        for s in &b.exports {
            let n = &s.name;
            let f = match s.kind.as_str() {
                "name" => format!(
                    "pub extern \"C\" fn {n}() -> *const ::core::ffi::c_char {{ BINDING.module.as_ptr() }}"
                ),
                "init" => format!(
                    "pub unsafe extern \"C\" fn {n}(input: *const {a}logos_module_init_input_t, \
                     out_context: *mut *mut {a}logos_module_context_t) -> {a}logos_result_t {{\n    \
                     // SAFETY: the runtime's arguments, passed on unchanged.\n    \
                     unsafe {{ {hook}::init(&BINDING, input, out_context) }}\n}}"
                ),
                "destroy" => format!(
                    "pub unsafe extern \"C\" fn {n}(module: *mut {a}logos_module_context_t) {{\n    \
                     // SAFETY: the runtime's arguments, passed on unchanged.\n    \
                     unsafe {{ {hook}::destroy(&BINDING, module) }}\n}}"
                ),
                "apply_configuration" => format!(
                    "pub unsafe extern \"C\" fn {n}(module: *mut {a}logos_module_context_t, \
                     configuration_cbor: *const u8, configuration_cbor_len: usize) -> {a}logos_result_t {{\n    \
                     // SAFETY: the runtime's arguments, passed on unchanged.\n    \
                     unsafe {{ {hook}::apply_configuration(&BINDING, module, configuration_cbor, configuration_cbor_len) }}\n}}"
                ),
                "call_surface" => format!(
                    "pub unsafe extern \"C\" fn {n}(out_len: *mut usize) -> *const u8 {{\n    \
                     let s: &'static [u8] = match BINDING.call_surface {{ {OPT}::Some(s) => s, {OPT}::None => &[] }};\n    \
                     if !out_len.is_null() {{\n        \
                     // SAFETY: a non-null `out_len` is the caller's to write.\n        \
                     unsafe {{ *out_len = s.len() }};\n    }}\n    s.as_ptr()\n}}"
                ),
                "free" => format!(
                    "pub unsafe extern \"C\" fn {n}(module: *mut {a}logos_module_context_t, ptr: *mut ::core::ffi::c_void) {{\n    \
                     // SAFETY: the runtime's arguments, passed on unchanged.\n    \
                     unsafe {{ {hook}::free(&BINDING, module, ptr) }}\n}}"
                ),
                "dispatch" => format!(
                    "pub unsafe extern \"C\" fn {n}(module: *mut {a}logos_module_context_t, \
                     method: *const ::core::ffi::c_char, params_cbor: *const u8, params_len: usize, \
                     out_response_cbor: *mut *mut u8, out_response_len: *mut usize) -> {a}logos_result_t {{\n    \
                     // SAFETY: the runtime's arguments, passed on unchanged.\n    \
                     unsafe {{ {hook}::dispatch(&BINDING, module, method, params_cbor, params_len, \
                     out_response_cbor, out_response_len) }}\n}}"
                ),
                "call" => {
                    let (i, m) = calls
                        .iter()
                        .enumerate()
                        .find(|(_, m)| m.call.as_deref() == Some(n.as_str()))
                        .ok_or_else(|| format!("{n}: an exported call no C method names"))?;
                    let mut params = Vec::new();
                    let mut module = None;
                    let mut owner = None;
                    let mut rest = Vec::new();
                    for p in &m.params {
                        let pname = ident(&p.name);
                        params.push(format!("{pname}: {}", self.param_type(p, l)?));
                        match p.role.as_str() {
                            "module" => module = Some(pname),
                            "response-owner" => owner = Some(pname),
                            _ => rest.push(format!("(&raw const {pname}).cast()")),
                        }
                    }
                    let module = module.ok_or_else(|| format!("{n}: no module parameter"))?;
                    let owner = owner.ok_or_else(|| format!("{n}: no response-owner parameter"))?;
                    format!(
                        "pub unsafe extern \"C\" fn {n}({}) -> {a}logos_result_t {{\n    \
                         let p__: [*const ::core::ffi::c_void; {}] = [{}];\n    \
                         // SAFETY: the runtime's arguments, passed on unchanged, and the addresses\n    \
                         // of the others, which outlive the call.\n    \
                         unsafe {{ {hook}::call(&BINDING, {i}, {module}, {owner}, &p__) }}\n}}",
                        params.join(", "),
                        rest.len(),
                        rest.join(", ")
                    )
                }
                k => return Err(format!("{n}: an exported symbol of unknown kind {k}")),
            };
            let _ = writeln!(
                o,
                "/// `{n}` (INTERFACE §2.6).\n#[rustfmt::skip]\n#[unsafe(no_mangle)]\n{f}\n"
            );
        }
        if self.async_api {
            if let Some(sym) = &b.async_api {
                let _ = writeln!(
                    o,
                    "/// `{sym}` (INTERFACE §2.9.2).\n#[rustfmt::skip]\n#[unsafe(no_mangle)]\n\
                     pub extern \"C\" fn {sym}() -> *const {a}logos_async_provider_api_t {{\n    \
                     match {hook}::async_api(&BINDING) {{\n        \
                     {OPT}::Some(p) => p,\n        \
                     {OPT}::None => ::core::ptr::null(),\n    }}\n}}\n"
                );
            }
        }
        Ok(Some(o))
    }

    // The layout probe -------------------------------------------------------------------------

    /// Each figure the probe prints, as (C printf line, Rust format line).
    fn figures(&self) -> R<Vec<(String, String)>> {
        let mut f = Vec::new();
        let l = "t__::C::";
        let typedef = |name: &str| {
            (
                format!(
                    "printf(\"typedef %s %zu %zu\\n\", \"{name}\", sizeof({name}), alignof({name}));"
                ),
                format!(
                    "w__(&mut o__, format!(\"typedef {{}} {{}} {{}}\", \"{name}\", size_of::<{l}{name}>(), align_of::<{l}{name}>()));"
                ),
            )
        };
        let structure = |name: &str| {
            (
                format!(
                    "printf(\"struct %s %zu %zu\\n\", \"{name}\", sizeof({name}), alignof({name}));"
                ),
                format!(
                    "w__(&mut o__, format!(\"struct {{}} {{}} {{}}\", \"{name}\", size_of::<{l}{name}>(), align_of::<{l}{name}>()));"
                ),
            )
        };
        let member = |t: &str, cname: &str, rname: &str, rty: &str| {
            (
                format!(
                    "printf(\"member %s.%s %zu %zu\\n\", \"{t}\", \"{cname}\", offsetof({t}, {cname}), sizeof((({t} *)0)->{cname}));"
                ),
                format!(
                    "w__(&mut o__, format!(\"member {{}}.{{}} {{}} {{}}\", \"{t}\", \"{cname}\", offset_of!({l}{t}, {rname}), size_of::<{rty}>()));"
                ),
            )
        };
        let constant = |name: &str| {
            (
                format!("printf(\"case %s %u\\n\", \"{name}\", (unsigned)({name}));"),
                format!("w__(&mut o__, format!(\"case {{}} {{}}\", \"{name}\", {l}{name}));"),
            )
        };
        for (name, _) in &self.d.c.constraints {
            f.push(typedef(name));
        }
        for def in &self.d.c.defs {
            match def {
                CDef::Alias { type_name, .. } => f.push(typedef(type_name)),
                CDef::Struct(a) => {
                    f.push(structure(&a.type_name));
                    for m in &a.members {
                        f.push(member(
                            &a.type_name,
                            &m.name,
                            &ident(&m.name),
                            &self.member_type(m, l)?,
                        ));
                    }
                }
                CDef::Enum(e) => {
                    f.push(typedef(&e.type_name));
                    for case in &e.cases {
                        f.push(constant(&case.name));
                    }
                }
                CDef::Choice(a, c) => {
                    f.push(typedef(&c.kind_name));
                    for case in &c.cases {
                        f.push(constant(&case.name));
                    }
                    f.push(structure(&a.type_name));
                    f.push(member(&a.type_name, "kind", "kind", &format!("{l}{}", c.kind_name)));
                    if !a.members.is_empty() {
                        let u = format!("{}_value", a.type_name);
                        f.push(member(&a.type_name, "value", "value", &format!("{l}{u}")));
                        for m in &a.members {
                            let t = &a.type_name;
                            let cname = &m.name;
                            f.push((
                                format!("printf(\"member %s.value.%s %zu %zu\\n\", \"{t}\", \"{cname}\", offsetof({t}, value.{cname}), sizeof((({t} *)0)->value.{cname}));"),
                                format!(
                                    "w__(&mut o__, format!(\"member {{}}.value.{{}} {{}} {{}}\", \"{t}\", \"{cname}\", offset_of!({l}{t}, value) + offset_of!({l}{u}, {}), size_of::<{}>()));",
                                    ident(cname),
                                    self.member_type(m, l)?
                                ),
                            ));
                        }
                    }
                }
            }
        }
        Ok(f)
    }

    fn probe_c(&self) -> R<String> {
        let stem = &self.d.c.stem;
        let header = self.d.c.headers.first().ok_or("the description names no header")?;
        let mut o = format!(
            "/* {stem}_probe.c: the C side of the {stem} layout probe, rendered by logos-sdk-gen.\n   \
             It prints each size, alignment, offset and case value of {header}. Do not edit. */\n\
             #include <stdalign.h>\n#include <stddef.h>\n#include <stdio.h>\n\n#include \"{header}\"\n\n\
             int main(void) {{\n"
        );
        for (c, _) in self.figures()? {
            let _ = writeln!(o, "    {c}");
        }
        o.push_str("    return 0;\n}\n");
        Ok(o)
    }

    fn probe_rs(&self) -> R<String> {
        let stem = &self.d.c.stem;
        let mut o = format!(
            "// {stem}_probe.rs: the Rust side of the {stem} layout probe, and its declarations\n\
             // for the checks, rendered by logos-sdk-gen. A sibling of {stem}_types. Do not edit.\n\
             {ALLOWS}\n\nuse super::{stem}_types as t__;\nuse {} as sdk__;\n\n",
            self.sdk
        );
        o.push_str(
            "fn w__(o: &mut ::std::string::String, line: ::std::string::String) {\n    \
             o.push_str(&line);\n    o.push('\\n');\n}\n\n\
             /// The figures the C probe prints, in its order.\n#[rustfmt::skip]\n\
             pub fn layout() -> ::std::string::String {\n    \
             use ::core::mem::{align_of, offset_of, size_of};\n    \
             let mut o__ = ::std::string::String::new();\n",
        );
        for (_, r) in self.figures()? {
            let _ = writeln!(o, "    {r}");
        }
        o.push_str("    o__\n}\n\n");
        let mut decls = Vec::new();
        for ty in &self.tys {
            if ty.decl {
                let mut p = "t__::".to_owned();
                for m in modules(&self.d.documents[ty.doc].namespace) {
                    p.push_str(&m);
                    p.push_str("::");
                }
                decls.push(format!(
                    "    ({}, &{p}{}, sdk__::typed::round_trip::<{p}{}>),",
                    lit(&ty.owner),
                    ty.statik,
                    ty.name
                ));
            }
        }
        let _ = writeln!(
            o,
            "/// Each declaration: its name, its schema node and its round trip.\n#[rustfmt::skip]\n\
             pub static DECLARATIONS: &[(&str, &sdk__::schema::Node, fn(&sdk__::cbor::Value) -> \
             {OPT}<{VEC}<u8>>)] = &[\n{}\n];",
            decls.join("\n")
        );
        Ok(o)
    }
}

/// Statements that wipe `e`, an expression of type `&mut T` for a value of `node`.
fn wipe_code(node: &Node, e: &str, d: usize) -> String {
    match node {
        Node::Tuple(items) if items.is_empty() => format!("let _ = {e};"),
        Node::List(el) => {
            let inner = wipe_code(el, &format!("x{d}__"), d + 1);
            format!(
                "{{ let l{d}__ = {e}; for x{d}__ in l{d}__.iter_mut() {{ {inner} }} \
                 sdk__::typed::wipe_storage(l{d}__); }}"
            )
        }
        _ => format!("sdk__::wipe::Wipe::wipe({e});"),
    }
}

fn uint_max(bits: u8) -> u64 {
    if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 }
}

fn is_unit_arm(n: &Node) -> bool {
    is_literal(n) || is_empty_tuple(n)
}

/// The child positions of a node: segment, node, and whether it is a required literal field,
/// which has no Rust field. A choice's literal and empty-tuple arms are unit variants.
fn children(node: &Node) -> Vec<(Segment, &Node, bool)> {
    match node {
        Node::Map(fields, _) => fields
            .iter()
            .map(|f| (Segment::Field(f.name.clone()), &f.node, !f.optional && is_literal(&f.node)))
            .collect(),
        Node::List(e) => vec![(Segment::ListElement, &**e, false)],
        Node::Tuple(items) => items
            .iter()
            .enumerate()
            .map(|(i, n)| (Segment::TuplePosition(i as u32), n, false))
            .collect(),
        Node::Choice(arms, _) => arms
            .iter()
            .enumerate()
            .map(|(i, n)| (Segment::ChoiceArm(i as u32), n, is_literal(n)))
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn common() -> Description {
        crate::read::read(logos_sdk::COMMON_DESCRIPTION).unwrap()
    }

    /// The cases of the common choice `logos.invalid_params_reason`.
    fn reason(d: &mut Description) -> &mut [CCase] {
        d.c.defs
            .iter_mut()
            .find_map(|def| match def {
                CDef::Choice(a, c) if a.key == "logos.invalid_params_reason" => {
                    Some(c.cases.as_mut_slice())
                }
                _ => None,
            })
            .unwrap()
    }

    #[test]
    fn the_common_description_renders() {
        assert!(render(&common(), &Settings::default()).is_ok());
    }

    /// Two labels of one choice that format to one Rust name are refused.
    #[test]
    fn two_arms_named_alike_are_refused() {
        let mut d = common();
        reason(&mut d)[0].label = "SCHEMA_ERROR".into();
        reason(&mut d)[1].label = "Schema_error".into();
        let e = render(&d, &Settings::default()).err().unwrap();
        assert_eq!(e, "logos.invalid_params_reason: two arms named SchemaError");
    }

    /// A choice's labels are all words or all indices, and an index label is its arm's.
    #[test]
    fn labels_are_words_or_indices() {
        let mut d = common();
        reason(&mut d)[0].label = "0".into();
        let e = render(&d, &Settings::default()).err().unwrap();
        assert_eq!(e, "logos.invalid_params_reason: its labels mix words and indices");
        let mut d = common();
        for c in reason(&mut d) {
            c.label = c.arm.to_string();
        }
        assert!(render(&d, &Settings::default()).is_ok());
        reason(&mut d)[0].label = "7".into();
        let e = render(&d, &Settings::default()).err().unwrap();
        assert!(e.starts_with("logos.invalid_params_reason: the index label 7 on arm "), "{e}");
    }

    /// Two schema names that format to one Rust type name in a namespace are refused.
    #[test]
    fn two_types_named_alike_are_refused() {
        let mut d = common();
        let decls = &mut d.documents[0].declarations;
        let mut twin = decls.iter().find(|x| x.name == "logos.error_detail").unwrap().clone();
        twin.name = "logos.error_DETAIL".into();
        decls.push(twin);
        let e = render(&d, &Settings::default()).err().unwrap();
        assert_eq!(e, "logos.error_DETAIL: the Rust name ErrorDetail is taken in logos");
    }
}
