//! What the renderer reads of a description (lcn.description, format version 1): the type
//! graph, the plans, the encoding order, the configuration, the surface, the C declarations and
//! the symbols.

/// A description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Description {
    /// The pins it was described under.
    pub context: Context,
    /// The module binding, for a module's description.
    pub binding: Option<Binding>,
    /// Primary, interfaces, supporting schemas, then the binding's earlier contracts.
    pub documents: Vec<Document>,
    /// The binding's configuration, if any (CONFIG §2, §6, §8).
    pub configuration: Option<Configuration>,
    /// What the contract set or binding exposes.
    pub surface: Surface,
    /// The C header's declarations.
    pub c: CLayout,
}

/// lcn.description.context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    /// The spec revision.
    pub spec_revision: String,
    /// The commitment model.
    pub commitment_model: String,
    /// The hash profile.
    pub hash_profile: String,
    /// The hash suite.
    pub hash_suite: String,
    /// The pinned common schema's root.
    pub common_root: [u8; 32],
    /// The C mapping revision.
    pub c_mapping_revision: u32,
}

/// lcn.description.binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    /// The runtime module name.
    pub module: String,
    /// Whether the binding exposes a method or an event.
    pub provider: bool,
    /// The symbols the module library exports, in order.
    pub exports: Vec<Symbol>,
    /// The name of `_MODULE_async_api`, for a provider.
    pub async_api: Option<String>,
    /// The call-surface descriptor `_MODULE_call_surface` returns, for a provider.
    pub call_surface: Option<Vec<u8>>,
}

/// An exported symbol and its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    /// `name`, `init`, `destroy`, `apply_configuration`, `call_surface`, `free`, `dispatch` or
    /// `call`.
    pub kind: String,
    /// The C symbol.
    pub name: String,
}

/// lcn.description.configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    /// The supporting schema document for configuration.
    pub document: Document,
    /// The qualified root type name.
    pub root: String,
    /// Whether live reconfiguration (`_MODULE_apply_configuration`) is enabled.
    pub live: bool,
}

/// lcn.description.surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surface {
    /// Exposed methods by bare name.
    pub methods: Vec<SurfaceCall>,
    /// Exposed events by complete event id.
    pub events: Vec<SurfaceEmit>,
}

/// lcn.description.surface_call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceCall {
    /// Bare wire method name.
    pub bare: String,
    /// Qualified method name.
    pub name: String,
    /// Defining namespace.
    pub namespace: String,
    /// Qualified request declaration name.
    pub request: String,
    /// Qualified response declaration name.
    pub response: String,
    /// Defining document index in `Description::documents`.
    pub doc: u32,
    /// `_sensitive` on request.
    pub sensitive_request: bool,
    /// `_sensitive` on response.
    pub sensitive_response: bool,
}

/// lcn.description.surface_emit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceEmit {
    /// Complete event identifier / payload declaration name.
    pub id: String,
    /// Defining namespace.
    pub namespace: String,
    /// Defining document index in `Description::documents`.
    pub doc: u32,
}

/// Where a document sits in the description.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The primary contract.
    Primary,
    /// An implemented interface.
    Interface,
    /// A supporting schema.
    Supporting,
    /// One of the binding's earlier contracts: described, not rendered.
    Extends,
}

/// lcn.description.document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    /// Its place.
    pub place: Place,
    /// Its role (`module`, `interface`, `supporting`, `common`).
    pub role: String,
    /// Its namespace.
    pub namespace: String,
    /// Its schema root (COMMITMENT §9.1).
    pub root: [u8; 32],
    /// Its declarations, by qualified name.
    pub declarations: Vec<Declaration>,
}

/// A declaration: a method's, which names its halves, or one with a body. Every body is
/// rendered, whatever its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    /// The qualified name.
    pub name: String,
    /// The declaration's schema subtree root (COMMITMENT §9.1).
    pub subtree: [u8; 32],
    /// The body; `None` for a method.
    pub body: Option<Node>,
}

/// A scalar of a primitive node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scalar {
    /// `bool`.
    Bool,
    /// `uint8` to `uint64`, by width in bits.
    Uint(u8),
    /// `int8` to `int64`, by width in bits.
    Int(u8),
    /// `tstr`.
    Tstr,
    /// `bstr`.
    Bstr,
}

/// A literal node's value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Literal {
    /// `bool`.
    Bool(bool),
    /// `uint64`.
    Unsigned(u64),
    /// `int64`.
    Signed(i64),
    /// `tstr`.
    Text(String),
}

/// lcn.description.node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    /// A primitive with its `.size` bounds, for `tstr` and `bstr`.
    Primitive(Scalar, Option<(u64, u64)>),
    /// An exact value.
    Literal(Literal),
    /// A closed map: fields in canonical name order, and their indices in encoded-key order.
    Map(Vec<Field>, Vec<u32>),
    /// `[* element]`.
    List(Box<Node>),
    /// A fixed-length tuple.
    Tuple(Vec<Node>),
    /// The arms in canonical order, and the selection plan.
    Choice(Vec<Node>, Plan),
    /// A declaration of the same document, by qualified name.
    LocalRef(String),
    /// A declaration of another document (`None`: the common schema), by qualified name.
    ImportedRef(Option<u32>, String),
}

/// A map field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// The text key.
    pub name: String,
    /// `? name: ...`.
    pub optional: bool,
    /// Its value's node.
    pub node: Node,
}

/// What a plan test observes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Test {
    /// `major type`.
    MajorType,
    /// `scalar literal`.
    ScalarLiteral,
    /// `tuple length`.
    TupleLength,
    /// `map-field literal`.
    FieldLiteral,
}

/// lcn.description.plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    /// The one candidate arm.
    Leaf(u32),
    /// A test, its observed field and its branches.
    Test(Test, Option<String>, Vec<Branch>),
}

/// A plan branch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Branch {
    /// Its outcome.
    pub outcome: Outcome,
    /// The plan for the values in it; `None` when it keeps no candidate.
    pub next: Option<Plan>,
}

/// A literal a plan compares with, as CBOR.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanLiteral {
    /// `false` or `true`.
    Bool(bool),
    /// Major type 0.
    Uint(u64),
    /// Major type 1, `-1 - n`.
    Nint(u64),
    /// Major type 3.
    Tstr(String),
}

/// A test's outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A major type.
    Major(u8),
    /// A literal.
    Literal(PlanLiteral),
    /// A tuple length.
    Length(u64),
    /// No such map field.
    Absent,
    /// Every other observed value.
    Other,
    /// Nothing observed.
    NotApplicable,
}

/// lcn.description.c_layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CLayout {
    /// The header's stem.
    pub stem: String,
    /// The header files, the contract's first.
    pub headers: Vec<String>,
    /// Constraint typedefs: name and aliased C type.
    pub constraints: Vec<(String, String)>,
    /// Aggregates and typedefs, in the header's order.
    pub defs: Vec<CDef>,
    /// Map-valued method halves, flattened into parameters.
    pub halves: Vec<CHalf>,
    /// Every method of the exposed contracts, in document and declaration order.
    pub methods: Vec<CMethod>,
}

/// lcn.description.c_half: a map-valued method half flattened into C parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CHalf {
    /// Qualified declaration name.
    pub name: String,
    /// Document index.
    pub doc: u32,
    /// Members in parameter order.
    pub members: Vec<CMember>,
}

/// A method's C function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CMethod {
    /// The qualified method name.
    pub name: String,
    /// The bare wire method name.
    pub bare: String,
    /// The qualified request declaration name.
    pub request: String,
    /// The qualified response declaration name.
    pub response: String,
    /// The defining document index.
    pub doc: u32,
    /// The `_FN_t` typedef.
    pub fn_typedef: String,
    /// The `_CALL_` function, for a module binding.
    pub call: Option<String>,
    /// The parameters of both, in order (INTERFACE §2.4).
    pub params: Vec<CParam>,
}

/// A parameter of a method's C function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CParam {
    /// The C name.
    pub name: String,
    /// The C type spelled before the name; with `array_size`, `ctype (*name)[array_size]`.
    pub ctype: String,
    /// The array a pointer parameter points to.
    pub array_size: Option<u64>,
    /// `module`, `response-owner`, `request`, `response`, `request-member` or
    /// `response-member`.
    pub role: String,
    /// Member index into the corresponding `CHalf` for `request-member` / `response-member`.
    pub member: Option<u32>,
}

/// A schema path step (COMMITMENT §9.2).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Segment {
    /// A map field.
    Field(String),
    /// A list's element.
    ListElement,
    /// A tuple position.
    TuplePosition(u32),
    /// A choice arm, by canonical index.
    ChoiceArm(u32),
}

/// A C def.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CDef {
    /// `typedef aliased type_name;`.
    Alias {
        /// The typedef's name.
        type_name: String,
        /// The aliased C type.
        aliased: String,
    },
    /// A struct.
    Struct(CAggregate),
    /// A choice: a discriminant and a union of its arms.
    Choice(CAggregate, CChoice),
    /// `logos.error_code`'s status enum (INTERFACE §5.2), in the common description only: an
    /// `int`-sized C enum, one enumerator per arm.
    Enum(CEnum),
}

/// The status enum def.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CEnum {
    /// The qualified name.
    pub key: String,
    /// The document it belongs to.
    pub doc: u32,
    /// The schema node it stands for, from the owner declaration's body.
    pub path: Vec<Segment>,
    /// The typedef's name.
    pub type_name: String,
    /// One enumerator per arm, in the listing's order.
    pub cases: Vec<CCase>,
}

/// A struct's or a choice's common part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CAggregate {
    /// The qualified name, or `<owner>#<C path>` for an inline type.
    pub key: String,
    /// The document it belongs to.
    pub doc: u32,
    /// The schema node it stands for, from the owner declaration's body.
    pub path: Vec<Segment>,
    /// The typedef's name.
    pub type_name: String,
    /// Its members (a choice's: its union's arms).
    pub members: Vec<CMember>,
}

/// A choice def's own part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CChoice {
    /// The discriminant typedef.
    pub kind_name: String,
    /// One constant per arm, by value.
    pub cases: Vec<CCase>,
}

/// A choice's case constant, or an enum's enumerator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CCase {
    /// The constant's or the enumerator's name.
    pub name: String,
    /// The arm's label: a word, or the arm's index in decimal for an indexed choice; the Rust
    /// variant's name either way.
    pub label: String,
    /// The discriminant value.
    pub value: u32,
    /// The canonical arm it selects.
    pub arm: u32,
}

/// A C member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CMember {
    /// The escaped C identifier.
    pub name: String,
    /// The identifier before escaping.
    pub raw: String,
    /// `value`, `presence`, `bytes`, `len`, `list`, `count`, `array`, or `empty`.
    pub role: String,
    /// The C type spelled before the name.
    pub ctype: String,
    /// `ctype name[array_size]`.
    pub array_size: Option<u64>,
    /// Passed by pointer when flattened as a parameter.
    pub by_pointer: bool,
    /// A list's element C type.
    pub element: Option<String>,
    /// Embedded def key, if any.
    pub target: Option<String>,
    /// List element def key, if any.
    pub list_target: Option<String>,
    /// `const ctype* name`.
    pub recursive: bool,
    /// Schema path from its def's node.
    pub path: Vec<Segment>,
}

impl Scalar {
    /// A `lcn.description.scalar` text.
    pub fn parse(s: &str) -> Result<Scalar, String> {
        Ok(match s {
            "bool" => Scalar::Bool,
            "uint8" => Scalar::Uint(8),
            "uint16" => Scalar::Uint(16),
            "uint32" => Scalar::Uint(32),
            "uint64" => Scalar::Uint(64),
            "int8" => Scalar::Int(8),
            "int16" => Scalar::Int(16),
            "int32" => Scalar::Int(32),
            "int64" => Scalar::Int(64),
            "tstr" => Scalar::Tstr,
            "bstr" => Scalar::Bstr,
            _ => return Err(format!("unknown scalar {s}")),
        })
    }
}

impl Place {
    /// A document's `place` text.
    pub fn parse(s: &str) -> Result<Place, String> {
        Ok(match s {
            "primary" => Place::Primary,
            "interface" => Place::Interface,
            "supporting" => Place::Supporting,
            "extends" => Place::Extends,
            _ => return Err(format!("unknown place {s}")),
        })
    }
}

impl Test {
    /// A plan's `test` text.
    pub fn parse(s: &str) -> Result<Test, String> {
        Ok(match s {
            "major type" => Test::MajorType,
            "scalar literal" => Test::ScalarLiteral,
            "tuple length" => Test::TupleLength,
            "map-field literal" => Test::FieldLiteral,
            _ => return Err(format!("unknown test {s}")),
        })
    }
}

impl CDef {
    /// The typedef's name.
    pub fn type_name(&self) -> &str {
        match self {
            CDef::Alias { type_name, .. } => type_name,
            CDef::Struct(a) | CDef::Choice(a, _) => &a.type_name,
            CDef::Enum(e) => &e.type_name,
        }
    }
}
