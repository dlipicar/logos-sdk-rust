//! The schema graph a rendered description holds as static data, and the validator that checks
//! a decoded value against it [SPEC COMMITMENT §3.1, §9.1; INTERFACE §4.5] (stepSDK-plan §3.6).
//!
//! `logos-sdk-gen` writes each declaration's body as a [`Node`] static, with every reference
//! pointing at the declaration it names and every choice carrying the structural selection plan
//! the description holds (COMMITMENT §3.1; G9). Nothing here derives a plan or a root: the
//! renderer formats what the description carries, and this module walks it.
//!
//! [`validate`] and [`select`] are the kit's `validateAt` and `select` (`commitment/choice.nim`
//! at SDK-1's `159ee44`), check for check and in the same order, so a value fails at the same
//! path in both. Like the kit's, the validator keeps its frames on the heap: the native stack
//! does not grow with the payload depth, and every depth up to [`MAX_DEPTH`] is checked on any
//! thread [SPEC INTERFACE §4.5.1] (the kit's I51).

use crate::cbor::{DEFAULT_MAX_DEPTH, Value};

/// [G59] Maps, lists and tuples above a container, at most this many less one: the kit's
/// `DefaultMaxDepth`, the payload depth limit.
pub const MAX_DEPTH: usize = DEFAULT_MAX_DEPTH;

/// One schema node (COMMITMENT §9.1 `schema-node`).
#[derive(Debug)]
pub enum Node {
    /// `bool`.
    Bool,
    /// `uint8` to `uint64`: an unsigned integer up to the width's largest value.
    Uint(u64),
    /// `int8` to `int64`: `top` is the width's largest value, so the node takes `0..=top` and
    /// `-1 - top..=-1`.
    Int(u64),
    /// `tstr`, its length in bytes within the bounds: UTF-8 with no U+0000 (INTERFACE l.476).
    Text(Size),
    /// `bstr`, its length within the bounds.
    Bytes(Size),
    /// An exact value (INTERFACE l.452).
    Literal(Literal),
    /// A closed map: its fields in canonical field-name order (COMMITMENT l.207).
    Map(&'static [Field]),
    /// `[* element]`.
    List(&'static Node),
    /// A fixed-length tuple (INTERFACE l.454).
    Tuple(&'static [&'static Node]),
    /// A choice: its arms in canonical order and its selection plan.
    Choice(&'static [&'static Node], &'static Plan),
    /// A declaration whose body is a reference: the body it names.
    Ref(&'static Node),
}

/// A string's or byte string's `.size` bounds, minimum and maximum; `0..=u64::MAX` when the
/// schema gives none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    /// The fewest bytes.
    pub min: u64,
    /// The most bytes.
    pub max: u64,
}

impl Size {
    /// No bound.
    pub const ANY: Size = Size { min: 0, max: u64::MAX };
}

/// A map field.
#[derive(Debug)]
pub struct Field {
    /// The text key.
    pub name: &'static str,
    /// `? name: ...`.
    pub optional: bool,
    /// Its value's node.
    pub node: &'static Node,
}

/// A scalar a literal node or a plan compares with, as its CBOR value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Literal {
    /// `false` or `true`.
    Bool(bool),
    /// Major type 0.
    Uint(u64),
    /// Major type 1: the value is `-1 - n`.
    Nint(u64),
    /// Major type 3.
    Text(&'static str),
}

/// A structural selection plan (COMMITMENT §3.1): a leaf holds one canonical arm index; a test
/// lists every outcome of its test, and an outcome that keeps no candidate has no next plan.
#[derive(Debug)]
pub enum Plan {
    /// The one candidate arm.
    Leaf(u32),
    /// A test, the map field a map-field-literal test observes (empty for the others), and
    /// the test's outcomes.
    Test(Test, &'static str, &'static [Branch]),
}

/// What a plan test observes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Test {
    /// The value's CBOR major type.
    MajorType,
    /// A scalar's value.
    ScalarLiteral,
    /// An array's length.
    TupleLength,
    /// The value of the map field the test names.
    FieldLiteral,
}

/// One outcome of a test, and the plan for the values that fall in it.
#[derive(Debug)]
pub struct Branch {
    /// The outcome.
    pub outcome: Outcome,
    /// `None` when the outcome keeps no candidate arm.
    pub next: Option<&'static Plan>,
}

/// A test's outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The major type is this one.
    Major(u8),
    /// The observed scalar is this literal.
    Literal(Literal),
    /// The array has this length.
    Length(u64),
    /// The map has no such field.
    Absent,
    /// An observed value that no listed literal or length is.
    Other,
    /// A value the test observes nothing of.
    NotApplicable,
}

/// The primitives without bounds, for rendered schemas to share.
pub static BOOL: Node = Node::Bool;
/// `uint8`.
pub static UINT8: Node = Node::Uint(u8::MAX as u64);
/// `uint16`.
pub static UINT16: Node = Node::Uint(u16::MAX as u64);
/// `uint32`.
pub static UINT32: Node = Node::Uint(u32::MAX as u64);
/// `uint64`.
pub static UINT64: Node = Node::Uint(u64::MAX);
/// `int8`.
pub static INT8: Node = Node::Int(i8::MAX as u64);
/// `int16`.
pub static INT16: Node = Node::Int(i16::MAX as u64);
/// `int32`.
pub static INT32: Node = Node::Int(i32::MAX as u64);
/// `int64`.
pub static INT64: Node = Node::Int(i64::MAX as u64);
/// `tstr`.
pub static TSTR: Node = Node::Text(Size::ANY);
/// `bstr`.
pub static BSTR: Node = Node::Bytes(Size::ANY);

/// A description's context (lcn.description.context): the pins a rendered file was described
/// under. A renderer reads a description only under the SDK's own.
#[derive(Debug, PartialEq, Eq)]
pub struct Context {
    /// The spec revision.
    pub spec_revision: &'static str,
    /// The commitment model.
    pub commitment_model: &'static str,
    /// The hash profile.
    pub hash_profile: &'static str,
    /// The hash suite.
    pub hash_suite: &'static str,
    /// The pinned common schema's root.
    pub common_root: [u8; 32],
    /// The C mapping revision.
    pub c_mapping_revision: u32,
}

// Scalars --------------------------------------------------------------------------------------

/// The CBOR major type of `v` (`false` and `true` are major type 7).
pub fn major_of(v: &Value) -> u8 {
    match v {
        Value::Uint(_) => 0,
        Value::Nint(_) => 1,
        Value::Bytes(_) => 2,
        Value::Text { .. } => 3,
        Value::Array(_) => 4,
        Value::Map(_) => 5,
        Value::Bool(_) => 7,
    }
}

fn is_scalar(v: &Value) -> bool {
    !matches!(v, Value::Array(_) | Value::Map(_))
}

/// Whether `v` encodes as `literal`: the kit compares the two encodings, which for these
/// scalars is the same as comparing kind and value.
pub fn matches_literal(v: &Value, literal: &Literal) -> bool {
    match (v, literal) {
        (Value::Bool(a), Literal::Bool(b)) => a == b,
        (Value::Uint(a), Literal::Uint(b)) | (Value::Nint(a), Literal::Nint(b)) => a == b,
        (Value::Text { bytes, .. }, Literal::Text(t)) => bytes.as_slice() == t.as_bytes(),
        _ => false,
    }
}

fn in_size(len: usize, s: &Size) -> bool {
    let n = len as u64;
    s.min <= n && n <= s.max
}

/// Whether the scalar `v` is a valid value of the primitive node `n` (the kit's
/// `primitiveAccepts`); false for any other node.
pub fn primitive_accepts(n: &Node, v: &Value) -> bool {
    match (n, v) {
        (Node::Bool, Value::Bool(_)) => true,
        (Node::Uint(max), Value::Uint(x)) => x <= max,
        (Node::Int(top), Value::Uint(x) | Value::Nint(x)) => x <= top,
        (Node::Text(s), Value::Text { bytes, valid }) => {
            *valid && !bytes.contains(&0) && in_size(bytes.len(), s)
        }
        (Node::Bytes(s), Value::Bytes(b)) => in_size(b.len(), s),
        _ => false,
    }
}

// Selection ------------------------------------------------------------------------------------

fn field_value<'a>(v: &'a Value, name: &str) -> Option<&'a Value> {
    match v {
        Value::Map(entries) => entries.iter().find_map(|(k, x)| match k {
            Value::Text { bytes, .. } if bytes.as_slice() == name.as_bytes() => Some(x),
            _ => None,
        }),
        _ => None,
    }
}

fn observe(test: Test, field: &str, v: &Value, o: &Outcome) -> bool {
    match test {
        Test::MajorType => matches!(o, Outcome::Major(m) if *m == major_of(v)),
        Test::ScalarLiteral => match o {
            Outcome::Literal(l) => is_scalar(v) && matches_literal(v, l),
            Outcome::NotApplicable => !is_scalar(v),
            _ => is_scalar(v),
        },
        Test::TupleLength => match (o, v) {
            (Outcome::Length(n), Value::Array(items)) => items.len() as u64 == *n,
            (Outcome::Length(_), _) => false,
            (Outcome::NotApplicable, _) => !matches!(v, Value::Array(_)),
            _ => matches!(v, Value::Array(_)),
        },
        Test::FieldLiteral => {
            let Value::Map(entries) = v else {
                return *o == Outcome::NotApplicable;
            };
            // The kit takes the last entry with the key; a decoded map has at most one.
            let value = entries.iter().rev().find_map(|(k, x)| match k {
                Value::Text { bytes, .. } if bytes.as_slice() == field.as_bytes() => Some(x),
                _ => None,
            });
            match o {
                Outcome::Absent => value.is_none(),
                Outcome::Other => value.is_some(),
                Outcome::Literal(l) => value.is_some_and(|x| matches_literal(x, l)),
                _ => false,
            }
        }
    }
}

/// [SPEC COMMITMENT §3.1] The one candidate arm `plan` leads `v` to, if any. The caller then
/// validates all of `v` against that arm.
pub fn select(plan: &Plan, v: &Value) -> Option<usize> {
    let mut node = plan;
    loop {
        let (test, field, branches) = match node {
            Plan::Leaf(arm) => return Some(*arm as usize),
            Plan::Test(test, field, branches) => (*test, *field, *branches),
        };
        // The outcomes partition all values: `other` is what no listed literal or length takes.
        let mut next = None;
        let mut found = false;
        let mut other = None;
        for b in branches {
            if b.outcome == Outcome::Other {
                other = b.next;
            } else if observe(test, field, v, &b.outcome) {
                next = b.next;
                found = true;
                break;
            }
        }
        if !found && observe(test, field, v, &Outcome::Other) {
            next = other;
        }
        node = next?;
    }
}

/// The arm a choice node selects for `v`; `None` for a value no arm takes or a node that is
/// not a choice.
pub fn select_arm(choice: &Node, v: &Value) -> Option<usize> {
    match choice {
        Node::Choice(arms, plan) => select(plan, v).filter(|i| *i < arms.len()),
        _ => None,
    }
}

// Validation -----------------------------------------------------------------------------------

/// A map, list or tuple whose members are being validated.
struct Frame<'v> {
    node: &'static Node,
    v: &'v Value,
    /// The maps and arrays above `v`.
    depth: usize,
    /// The next schema field or array element.
    next: usize,
    /// Entered as a member: its segment is the last one on the path.
    member: bool,
}

enum Entered {
    Failed,
    Valid,
    Pushed,
}

fn enter<'v>(
    stack: &mut Vec<Frame<'v>>,
    node: &'static Node,
    v: &'v Value,
    depth: usize,
    member: bool,
    marked: bool,
    path: &mut Vec<Value>,
) -> Entered {
    // Follows references and choice arms, refusing a cycle that passes no container.
    let mut n = node;
    let mut followed: Vec<*const Node> = Vec::new();
    while let Node::Choice(..) | Node::Ref(_) = n {
        let p: *const Node = n;
        if followed.contains(&p) {
            return Entered::Failed;
        }
        followed.push(p);
        n = match n {
            Node::Ref(target) => target,
            Node::Choice(arms, plan) => match select(plan, v) {
                Some(i) if i < arms.len() => arms[i],
                _ => return Entered::Failed,
            },
            _ => unreachable!("matched by the loop"),
        };
    }
    if matches!(n, Node::Map(_) | Node::List(_) | Node::Tuple(_)) && depth >= MAX_DEPTH {
        return Entered::Failed;
    }
    match n {
        Node::Bool | Node::Uint(_) | Node::Int(_) | Node::Text(_) | Node::Bytes(_) => {
            if primitive_accepts(n, v) {
                Entered::Valid
            } else {
                Entered::Failed
            }
        }
        Node::Literal(l) => {
            if is_scalar(v) && matches_literal(v, l) {
                Entered::Valid
            } else {
                Entered::Failed
            }
        }
        Node::Map(fields) => {
            let Value::Map(entries) = v else {
                return Entered::Failed;
            };
            for (k, _) in entries {
                let known = match k {
                    Value::Text { bytes, .. } => {
                        fields.iter().any(|f| f.name.as_bytes() == bytes.as_slice())
                    }
                    _ => false,
                };
                if !known {
                    // [G278] The unknown key comes from the payload: in a marked one the path
                    // stops before it.
                    if !marked {
                        path.push(k.clone());
                    }
                    return Entered::Failed;
                }
            }
            stack.push(Frame { node: n, v, depth, next: 0, member });
            Entered::Pushed
        }
        Node::List(_) => {
            if !matches!(v, Value::Array(_)) {
                return Entered::Failed;
            }
            stack.push(Frame { node: n, v, depth, next: 0, member });
            Entered::Pushed
        }
        Node::Tuple(items) => match v {
            Value::Array(xs) if xs.len() == items.len() => {
                stack.push(Frame { node: n, v, depth, next: 0, member });
                Entered::Pushed
            }
            _ => Entered::Failed,
        },
        Node::Choice(..) | Node::Ref(_) => unreachable!("followed above"),
    }
}

/// Whether `v` is a valid value of `node` [SPEC COMMITMENT §3.1; INTERFACE §4.5]. Maps are
/// closed; a choice selects its one candidate arm by its plan and validates the whole value
/// against that arm. The error is the path to the first offending item (INTERFACE §5.1
/// `invalid_params_path_segment`s): a text key for a map field, an index for an array element,
/// and an unknown key as the payload has it, unless `marked` [G278].
pub fn validate(node: &'static Node, v: &Value, marked: bool) -> Result<(), Vec<Value>> {
    let mut path = Vec::new();
    let mut stack: Vec<Frame<'_>> = Vec::new();
    if let Entered::Failed = enter(&mut stack, node, v, 0, false, marked, &mut path) {
        return Err(path);
    }
    while let Some(t) = stack.len().checked_sub(1) {
        let (n, cv, i, depth) = (stack[t].node, stack[t].v, stack[t].next, stack[t].depth);
        let mut child: Option<(&'static Node, &Value)> = None;
        match (n, cv) {
            (Node::Map(fields), _) => {
                // The next present field in schema order; a required one must be present.
                let mut j = i;
                let mut x = None;
                while j < fields.len() && x.is_none() {
                    x = field_value(cv, fields[j].name);
                    if x.is_none() && !fields[j].optional {
                        return Err(path);
                    }
                    j += 1;
                }
                stack[t].next = j;
                if let Some(x) = x {
                    child = Some((fields[j - 1].node, x));
                    path.push(Value::text(fields[j - 1].name));
                }
            }
            (Node::List(element), Value::Array(items)) => {
                if i < items.len() {
                    child = Some((element, &items[i]));
                    path.push(Value::Uint(i as u64));
                }
                stack[t].next = i + 1;
            }
            (Node::Tuple(nodes), Value::Array(items)) => {
                if i < items.len() {
                    child = Some((nodes[i], &items[i]));
                    path.push(Value::Uint(i as u64));
                }
                stack[t].next = i + 1;
            }
            _ => unreachable!("frames hold maps, lists and tuples"),
        }
        let Some((c, x)) = child else {
            // Every member is valid: the container is, and its own segment goes.
            if stack.pop().is_some_and(|f| f.member) {
                path.pop();
            }
            continue;
        };
        match enter(&mut stack, c, x, depth + 1, true, marked, &mut path) {
            Entered::Failed => return Err(path),
            Entered::Valid => {
                path.pop();
            }
            Entered::Pushed => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEXT: Node = Node::Text(Size { min: 1, max: 3 });
    static U8: Node = Node::Uint(0xff);
    static I8: Node = Node::Int(0x7f);
    static FIELDS: [Field; 2] = [
        Field { name: "a", optional: false, node: &U8 },
        Field { name: "b", optional: true, node: &TEXT },
    ];
    static MAP: Node = Node::Map(&FIELDS);
    static LIST: Node = Node::List(&MAP);
    static LIT_X: Node = Node::Literal(Literal::Text("x"));
    static ARMS: [&Node; 2] = [&U8, &LIT_X];
    static PLAN_BRANCHES: [Branch; 2] = [
        Branch { outcome: Outcome::Major(0), next: Some(&Plan::Leaf(0)) },
        Branch { outcome: Outcome::Major(3), next: Some(&Plan::Leaf(1)) },
    ];
    static PLAN: Plan = Plan::Test(Test::MajorType, "", &PLAN_BRANCHES);
    static CHOICE: Node = Node::Choice(&ARMS, &PLAN);
    // A recursive list of itself: `r = [* r]`.
    static REC: Node = Node::List(&REC);

    fn map(entries: &[(&str, Value)]) -> Value {
        Value::Map(entries.iter().map(|(k, v)| (Value::text(k), v.clone())).collect())
    }

    #[test]
    fn primitives() {
        assert!(validate(&U8, &Value::Uint(255), false).is_ok());
        assert!(validate(&U8, &Value::Uint(256), false).is_err());
        assert!(validate(&I8, &Value::Nint(127), false).is_ok());
        assert!(validate(&I8, &Value::Nint(128), false).is_err());
        assert!(validate(&TEXT, &Value::text("abc"), false).is_ok());
        assert!(validate(&TEXT, &Value::text(""), false).is_err());
        assert!(validate(&TEXT, &Value::text("a\0"), false).is_err());
        let bad = Value::Text { bytes: vec![0xff], valid: false };
        assert!(validate(&TEXT, &bad, false).is_err());
    }

    #[test]
    fn paths() {
        let ok = Value::Array(vec![map(&[("a", Value::Uint(1))])]);
        assert_eq!(validate(&LIST, &ok, false), Ok(()));
        let missing = Value::Array(vec![map(&[("b", Value::text("x"))])]);
        assert_eq!(validate(&LIST, &missing, false), Err(vec![Value::Uint(0)]));
        let wrong = Value::Array(vec![map(&[("a", Value::Uint(1)), ("b", Value::Uint(2))])]);
        assert_eq!(validate(&LIST, &wrong, false), Err(vec![Value::Uint(0), Value::text("b")]));
        let unknown = Value::Array(vec![map(&[("a", Value::Uint(1)), ("c", Value::Uint(2))])]);
        assert_eq!(validate(&LIST, &unknown, false), Err(vec![Value::Uint(0), Value::text("c")]));
        assert_eq!(validate(&LIST, &unknown, true), Err(vec![Value::Uint(0)]));
    }

    #[test]
    fn choices() {
        assert_eq!(select_arm(&CHOICE, &Value::Uint(3)), Some(0));
        assert_eq!(select_arm(&CHOICE, &Value::text("x")), Some(1));
        assert_eq!(select_arm(&CHOICE, &Value::Bool(true)), None);
        assert!(validate(&CHOICE, &Value::text("x"), false).is_ok());
        assert!(validate(&CHOICE, &Value::text("y"), false).is_err());
    }

    #[test]
    fn deep_without_recursion() {
        let mut v = Value::Array(vec![]);
        for _ in 0..MAX_DEPTH - 1 {
            v = Value::Array(vec![v]);
        }
        assert!(validate(&REC, &v, false).is_ok());
        let deeper = Value::Array(vec![v]);
        assert!(validate(&REC, &deeper, false).is_err());
    }
}
