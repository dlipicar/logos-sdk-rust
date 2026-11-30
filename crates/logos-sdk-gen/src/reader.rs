//! The description reader [G602] (Fable G5): the types, codec and schema `logos-sdk-gen` renders
//! from the format's own description, `lcn_NS_description.lcnbd`, which core ships beside
//! `description.cddl`. A description is validated against the format's schema, built as those
//! types, then turned into the renderer's model. The reader was bootstrapped once from spike 2's
//! walk over the decoded value; rendering the format's description with this reader gives the
//! committed reader back, byte for byte (the fixpoint check).

use crate::format_types::lcn::description as f;
use crate::model::*;
use logos_sdk::cbor::{self, DecodeOptions, Value};
use logos_sdk::typed::{self, Encode};

type R<T> = Result<T, String>;

/// The model of a decoded description, which must be a value of the format's schema.
pub fn read(v: &Value) -> R<Description> {
    let d = typed::from_value::<f::Description>(v, false)
        .map_err(|e| format!("not a value of the description format: {e}"))?;
    description(d)
}

/// The text a unit variant of the format encodes as: its literal, as the format's description
/// carries it.
fn literal_text<T: Encode>(x: &T) -> R<String> {
    let v = cbor::decode(&typed::to_cbor(x), &DecodeOptions::STRICT).map_err(|e| e.to_string())?;
    v.as_str().map(str::to_owned).ok_or_else(|| "a literal that is not text".into())
}

fn description(d: f::Description) -> R<Description> {
    let c = d.context;
    Ok(Description {
        context: Context {
            spec_revision: c.spec_revision,
            commitment_model: c.commitment_model,
            hash_profile: c.hash_profile,
            hash_suite: c.hash_suite,
            common_root: c.common_root,
            c_mapping_revision: c.c_mapping_revision,
        },
        binding: d
            .binding
            .map(|b| -> R<Binding> {
                Ok(Binding {
                    module: b.module.into_string(),
                    provider: b.provider,
                    exports: b.exports.into_iter().map(symbol).collect::<R<_>>()?,
                    async_api: b.async_api,
                    call_surface: b.call_surface,
                })
            })
            .transpose()?,
        documents: d.documents.into_iter().map(document).collect::<R<_>>()?,
        configuration: d
            .configuration
            .map(|cfg| -> R<Configuration> {
                Ok(Configuration {
                    document: document(cfg.document)?,
                    root: cfg.root,
                    live: cfg.live,
                })
            })
            .transpose()?,
        surface: surface(d.surface),
        c: layout(d.c)?,
    })
}

fn surface(s: f::Surface) -> Surface {
    Surface {
        methods: s
            .methods
            .into_iter()
            .map(|m| SurfaceCall {
                bare: m.bare,
                name: m.name,
                namespace: m.namespace,
                request: m.request,
                response: m.response,
                doc: m.doc,
                sensitive_request: m.sensitive_request,
                sensitive_response: m.sensitive_response,
            })
            .collect(),
        events: s
            .events
            .into_iter()
            .map(|e| SurfaceEmit { id: e.id, namespace: e.namespace, doc: e.doc })
            .collect(),
    }
}

fn symbol(s: f::Symbol) -> R<Symbol> {
    Ok(Symbol { kind: literal_text(&s.kind)?, name: s.name })
}

fn document(d: f::Document) -> R<Document> {
    let declarations = d
        .declarations
        .into_iter()
        .map(|x| -> R<Declaration> {
            Ok(match x {
                f::Declaration::LcnNsDescriptionBodyDeclaration(b) => {
                    Declaration { name: b.name, subtree: b.subtree, body: Some(node(b.body)?) }
                }
                f::Declaration::LcnNsDescriptionMethodDeclaration(m) => {
                    Declaration { name: m.name, subtree: m.subtree, body: None }
                }
            })
        })
        .collect::<R<_>>()?;
    Ok(Document {
        place: Place::parse(&literal_text(&d.place)?)?,
        role: literal_text(&d.role)?,
        namespace: d.namespace,
        root: d.root,
        declarations,
    })
}

fn node(n: f::Node) -> R<Node> {
    Ok(match n {
        f::Node::Primitive(p) => Node::Primitive(
            Scalar::parse(&literal_text(&p.scalar)?)?,
            p.size.map(|s| (s.min, s.max)),
        ),
        f::Node::Literal(l) => Node::Literal(match l.literal {
            f::Literal::LcnNsDescriptionBoolLiteral(x) => Literal::Bool(x.value_bool),
            f::Literal::LcnNsDescriptionUnsignedLiteral(x) => Literal::Unsigned(x.value_unsigned),
            f::Literal::LcnNsDescriptionSignedLiteral(x) => Literal::Signed(x.value_signed),
            f::Literal::LcnNsDescriptionTextLiteral(x) => Literal::Text(x.value_text),
        }),
        f::Node::Map(m) => Node::Map(
            m.fields
                .into_iter()
                .map(|x| -> R<Field> {
                    Ok(Field { name: x.name, optional: x.optional, node: node(x.node)? })
                })
                .collect::<R<_>>()?,
            m.order,
        ),
        f::Node::List(l) => Node::List(Box::new(node(*l.element)?)),
        f::Node::Tuple(t) => Node::Tuple(t.items.into_iter().map(node).collect::<R<_>>()?),
        f::Node::Choice(c) => {
            Node::Choice(c.arms.into_iter().map(node).collect::<R<_>>()?, plan(c.plan)?)
        }
        f::Node::LocalReference(r) => Node::LocalRef(r.target),
        f::Node::ImportedReference(r) => Node::ImportedRef(
            match r.document {
                f::Node_ImportedReference_Document::Uint32(i) => Some(i),
                f::Node_ImportedReference_Document::Common => None,
            },
            r.target,
        ),
    })
}

fn plan(p: f::Plan) -> R<Plan> {
    Ok(match p {
        f::Plan::Leaf(l) => Plan::Leaf(l.arm),
        f::Plan::Test(t) => Plan::Test(
            Test::parse(&literal_text(&t.test)?)?,
            t.field,
            t.branches
                .into_iter()
                .map(|b| -> R<Branch> {
                    Ok(Branch { outcome: outcome(b.outcome), next: b.next.map(plan).transpose()? })
                })
                .collect::<R<_>>()?,
        ),
    })
}

fn outcome(o: f::Outcome) -> Outcome {
    match o {
        f::Outcome::Major(m) => Outcome::Major(m.major),
        f::Outcome::Literal(l) => Outcome::Literal(match l.literal {
            f::PlanLiteral::Bool(x) => PlanLiteral::Bool(x.value_bool),
            f::PlanLiteral::Uint(x) => PlanLiteral::Uint(x.value_unsigned),
            f::PlanLiteral::Nint(x) => PlanLiteral::Nint(x.value_negative),
            f::PlanLiteral::Tstr(x) => PlanLiteral::Tstr(x.value_text),
        }),
        f::Outcome::Length(l) => Outcome::Length(l.length),
        f::Outcome::Absent(_) => Outcome::Absent,
        f::Outcome::Other(_) => Outcome::Other,
        f::Outcome::NotApplicable(_) => Outcome::NotApplicable,
    }
}

fn segment(s: f::Segment) -> Segment {
    match s {
        f::Segment::Field(x) => Segment::Field(x.field),
        f::Segment::ListElement(_) => Segment::ListElement,
        f::Segment::TuplePosition(x) => Segment::TuplePosition(x.index),
        f::Segment::ChoiceArm(x) => Segment::ChoiceArm(x.index),
    }
}

fn member(m: f::CMember) -> R<CMember> {
    Ok(CMember {
        name: m.name,
        raw: m.raw,
        role: literal_text(&m.role)?,
        ctype: m.ctype,
        array_size: m.array_size,
        by_pointer: m.by_pointer,
        element: m.element,
        target: m.target,
        list_target: m.list_target,
        recursive: m.recursive,
        path: m.path.into_iter().map(segment).collect(),
    })
}

fn case(k: f::CCase) -> CCase {
    CCase { name: k.name, label: k.label, value: k.value, arm: k.arm }
}

fn layout(c: f::CLayout) -> R<CLayout> {
    let defs = c
        .defs
        .into_iter()
        .map(|d| -> R<CDef> {
            Ok(match d {
                f::CDef::Alias(a) => CDef::Alias { type_name: a.type_name, aliased: a.aliased },
                f::CDef::Struct(s) => CDef::Struct(CAggregate {
                    key: s.key,
                    doc: s.doc,
                    path: s.path.into_iter().map(segment).collect(),
                    type_name: s.type_name,
                    members: s.members.into_iter().map(member).collect::<R<_>>()?,
                }),
                f::CDef::Choice(x) => CDef::Choice(
                    CAggregate {
                        key: x.key,
                        doc: x.doc,
                        path: x.path.into_iter().map(segment).collect(),
                        type_name: x.type_name,
                        members: x.members.into_iter().map(member).collect::<R<_>>()?,
                    },
                    CChoice {
                        kind_name: x.kind_name,
                        cases: x.cases.into_iter().map(case).collect(),
                    },
                ),
                f::CDef::Enum(e) => CDef::Enum(CEnum {
                    key: e.key,
                    doc: e.doc,
                    path: e.path.into_iter().map(segment).collect(),
                    type_name: e.type_name,
                    cases: e.cases.into_iter().map(case).collect(),
                }),
            })
        })
        .collect::<R<_>>()?;
    let halves = c
        .halves
        .into_iter()
        .map(|h| -> R<CHalf> {
            Ok(CHalf {
                name: h.name,
                doc: h.doc,
                members: h.members.into_iter().map(member).collect::<R<_>>()?,
            })
        })
        .collect::<R<_>>()?;
    let methods = c
        .methods
        .into_iter()
        .map(|m| -> R<CMethod> {
            Ok(CMethod {
                name: m.name,
                bare: m.bare,
                request: m.request,
                response: m.response,
                doc: m.doc,
                fn_typedef: m.fn_typedef,
                call: m.call,
                params: m
                    .params
                    .into_iter()
                    .map(|p| -> R<CParam> {
                        Ok(CParam {
                            name: p.name,
                            ctype: p.ctype,
                            array_size: p.array_size,
                            role: literal_text(&p.role)?,
                            member: p.member,
                        })
                    })
                    .collect::<R<_>>()?,
            })
        })
        .collect::<R<_>>()?;
    Ok(CLayout {
        stem: c.stem,
        headers: c.headers,
        constraints: c.constraints.into_iter().map(|k| (k.name, k.aliased)).collect(),
        defs,
        halves,
        methods,
    })
}
