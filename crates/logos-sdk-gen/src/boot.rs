//! Stage 0 of the description reader [G602] (Fable G5): spike 2's walk over the decoded value
//! (`sdk-scratch/spikes/spike2/reader.rs`), kept only to render the generated reader from
//! `lcn_NS_description.lcnbd` once. The commit after this one replaces it with that reader.

use crate::model::*;
use logos_sdk::cbor::Value;

type R<T> = Result<T, String>;

fn get<'a>(v: &'a Value, key: &str) -> R<&'a Value> {
    v.get(key).ok_or_else(|| format!("no key {key}"))
}

fn opt<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.get(key)
}

fn text(v: &Value) -> R<String> {
    v.as_str().map(str::to_owned).ok_or_else(|| "not text".into())
}

fn arr(v: &Value) -> R<&[Value]> {
    v.as_array().ok_or_else(|| "not an array".into())
}

fn num(v: &Value) -> R<u64> {
    v.as_u64().ok_or_else(|| "not a uint".into())
}

fn boolean(v: &Value) -> R<bool> {
    v.as_bool().ok_or_else(|| "not a bool".into())
}

fn small(v: &Value) -> R<u32> {
    u32::try_from(num(v)?).map_err(|_| "not a uint32".into())
}

fn texts(v: &Value, key: &str) -> R<String> {
    text(get(v, key)?)
}

/// The model of a decoded description.
pub fn read(v: &Value) -> R<Description> {
    let c = get(v, "context")?;
    let root = get(c, "common_root")?.as_bytes().ok_or("common_root is not bytes")?;
    let context = Context {
        spec_revision: texts(c, "spec_revision")?,
        commitment_model: texts(c, "commitment_model")?,
        hash_profile: texts(c, "hash_profile")?,
        hash_suite: texts(c, "hash_suite")?,
        common_root: root.try_into().map_err(|_| "common_root is not 32 bytes")?,
        c_mapping_revision: small(get(c, "c_mapping_revision")?)?,
    };
    let binding = match opt(v, "binding") {
        None => None,
        Some(b) => Some(Binding {
            module: texts(b, "module")?,
            exports: arr(get(b, "exports")?)?
                .iter()
                .map(|s| Ok(Symbol { kind: texts(s, "kind")?, name: texts(s, "name")? }))
                .collect::<R<_>>()?,
            call_surface: opt(b, "call_surface")
                .map(|x| x.as_bytes().map(<[u8]>::to_vec).ok_or("call_surface is not bytes"))
                .transpose()?,
        }),
    };
    let documents = arr(get(v, "documents")?)?.iter().map(document).collect::<R<_>>()?;
    Ok(Description { context, binding, documents, c: layout(get(v, "c")?)? })
}

fn document(d: &Value) -> R<Document> {
    let place = Place::parse(&texts(d, "place")?)?;
    let declarations = arr(get(d, "declarations")?)?
        .iter()
        .map(|x| {
            Ok(Declaration { name: texts(x, "name")?, body: opt(x, "body").map(node).transpose()? })
        })
        .collect::<R<_>>()?;
    Ok(Document { place, namespace: texts(d, "namespace")?, declarations })
}

fn node(n: &Value) -> R<Node> {
    Ok(match texts(n, "node")?.as_str() {
        "primitive" => {
            let size = match opt(n, "size") {
                None => None,
                Some(s) => Some((num(get(s, "min")?)?, num(get(s, "max")?)?)),
            };
            Node::Primitive(Scalar::parse(&texts(n, "scalar")?)?, size)
        }
        "literal" => {
            let l = get(n, "literal")?;
            Node::Literal(match texts(l, "scalar")?.as_str() {
                "bool" => Literal::Bool(boolean(get(l, "value_bool")?)?),
                "uint64" => Literal::Unsigned(num(get(l, "value_unsigned")?)?),
                "int64" => Literal::Signed(
                    get(l, "value_signed")?.as_i64().ok_or("value_signed is not an int64")?,
                ),
                "tstr" => Literal::Text(texts(l, "value_text")?),
                s => return Err(format!("unknown literal scalar {s}")),
            })
        }
        "map" => {
            let fields = arr(get(n, "fields")?)?
                .iter()
                .map(|f| {
                    Ok(Field {
                        name: texts(f, "name")?,
                        optional: boolean(get(f, "optional")?)?,
                        node: node(get(f, "node")?)?,
                    })
                })
                .collect::<R<_>>()?;
            let order = arr(get(n, "order")?)?.iter().map(small).collect::<R<_>>()?;
            Node::Map(fields, order)
        }
        "list" => Node::List(Box::new(node(get(n, "element")?)?)),
        "tuple" => Node::Tuple(arr(get(n, "items")?)?.iter().map(node).collect::<R<_>>()?),
        "choice" => Node::Choice(
            arr(get(n, "arms")?)?.iter().map(node).collect::<R<_>>()?,
            plan(get(n, "plan")?)?,
        ),
        "local-reference" => Node::LocalRef(texts(n, "target")?),
        "imported-reference" => {
            let d = get(n, "document")?;
            let doc = if d.as_str() == Some("common") { None } else { Some(small(d)?) };
            Node::ImportedRef(doc, texts(n, "target")?)
        }
        k => return Err(format!("unknown node {k}")),
    })
}

fn plan(p: &Value) -> R<Plan> {
    Ok(match texts(p, "plan")?.as_str() {
        "leaf" => Plan::Leaf(small(get(p, "arm")?)?),
        "test" => {
            let test = Test::parse(&texts(p, "test")?)?;
            let field = opt(p, "field").map(text).transpose()?;
            let branches = arr(get(p, "branches")?)?
                .iter()
                .map(|b| {
                    Ok(Branch {
                        outcome: outcome(get(b, "outcome")?)?,
                        next: opt(b, "next").map(plan).transpose()?,
                    })
                })
                .collect::<R<_>>()?;
            Plan::Test(test, field, branches)
        }
        k => return Err(format!("unknown plan {k}")),
    })
}

fn outcome(o: &Value) -> R<Outcome> {
    Ok(match texts(o, "outcome")?.as_str() {
        "major" => Outcome::Major(
            u8::try_from(num(get(o, "major")?)?).map_err(|_| "major is not a uint8")?,
        ),
        "literal" => {
            let l = get(o, "literal")?;
            Outcome::Literal(match texts(l, "cbor")?.as_str() {
                "bool" => PlanLiteral::Bool(boolean(get(l, "value_bool")?)?),
                "uint" => PlanLiteral::Uint(num(get(l, "value_unsigned")?)?),
                "nint" => PlanLiteral::Nint(num(get(l, "value_negative")?)?),
                "tstr" => PlanLiteral::Tstr(texts(l, "value_text")?),
                c => return Err(format!("unknown plan literal {c}")),
            })
        }
        "length" => Outcome::Length(num(get(o, "length")?)?),
        "absent" => Outcome::Absent,
        "other" => Outcome::Other,
        "not-applicable" => Outcome::NotApplicable,
        k => return Err(format!("unknown outcome {k}")),
    })
}

fn segment(s: &Value) -> R<Segment> {
    Ok(match texts(s, "segment")?.as_str() {
        "field" => Segment::Field(texts(s, "field")?),
        "list-element" => Segment::ListElement,
        "tuple-position" => Segment::TuplePosition(small(get(s, "index")?)?),
        "choice-arm" => Segment::ChoiceArm(small(get(s, "index")?)?),
        k => return Err(format!("unknown segment {k}")),
    })
}

fn member(m: &Value) -> R<CMember> {
    Ok(CMember {
        name: texts(m, "name")?,
        ctype: texts(m, "ctype")?,
        array_size: opt(m, "array_size").map(num).transpose()?,
        recursive: boolean(get(m, "recursive")?)?,
    })
}

fn aggregate(d: &Value) -> R<CAggregate> {
    Ok(CAggregate {
        key: texts(d, "key")?,
        doc: small(get(d, "doc")?)?,
        path: arr(get(d, "path")?)?.iter().map(segment).collect::<R<_>>()?,
        type_name: texts(d, "type_name")?,
        members: arr(get(d, "members")?)?.iter().map(member).collect::<R<_>>()?,
    })
}

fn cases(d: &Value) -> R<Vec<CCase>> {
    arr(get(d, "cases")?)?
        .iter()
        .map(|x| {
            Ok(CCase {
                name: texts(x, "name")?,
                label: texts(x, "label")?,
                value: small(get(x, "value")?)?,
                arm: small(get(x, "arm")?)?,
            })
        })
        .collect()
}

fn layout(c: &Value) -> R<CLayout> {
    let constraints = arr(get(c, "constraints")?)?
        .iter()
        .map(|x| Ok((texts(x, "name")?, texts(x, "aliased")?)))
        .collect::<R<_>>()?;
    let defs = arr(get(c, "defs")?)?
        .iter()
        .map(|d| {
            Ok(match texts(d, "def")?.as_str() {
                "alias" => {
                    CDef::Alias { type_name: texts(d, "type_name")?, aliased: texts(d, "aliased")? }
                }
                "struct" => CDef::Struct(aggregate(d)?),
                "choice" => CDef::Choice(
                    aggregate(d)?,
                    CChoice { kind_name: texts(d, "kind_name")?, cases: cases(d)? },
                ),
                "enum" => CDef::Enum(CEnum {
                    key: texts(d, "key")?,
                    doc: small(get(d, "doc")?)?,
                    path: arr(get(d, "path")?)?.iter().map(segment).collect::<R<_>>()?,
                    type_name: texts(d, "type_name")?,
                    cases: cases(d)?,
                }),
                k => return Err(format!("unknown def {k}")),
            })
        })
        .collect::<R<_>>()?;
    let methods = arr(get(c, "methods")?)?
        .iter()
        .map(|m| {
            Ok(CMethod {
                name: texts(m, "name")?,
                fn_typedef: texts(m, "fn_typedef")?,
                call: opt(m, "call").map(text).transpose()?,
                params: arr(get(m, "params")?)?
                    .iter()
                    .map(|p| {
                        Ok(CParam {
                            name: texts(p, "name")?,
                            ctype: texts(p, "ctype")?,
                            array_size: opt(p, "array_size").map(num).transpose()?,
                            role: texts(p, "role")?,
                        })
                    })
                    .collect::<R<_>>()?,
            })
        })
        .collect::<R<_>>()?;
    Ok(CLayout {
        stem: texts(c, "stem")?,
        headers: arr(get(c, "headers")?)?.iter().map(text).collect::<R<_>>()?,
        constraints,
        defs,
        methods,
    })
}
