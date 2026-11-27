//! Rust names for schema names and arm labels [IMPL]: formatting only. A schema identifier is
//! lowercase letters, digits and underscores, begins with a letter, ends with a letter or digit
//! and has no double underscore (COMMITMENT §2), so these rules need no escaping beyond Rust's
//! keywords, and every name the renderer makes up has a double underscore no schema name can
//! have. An arm label (INTERFACE §2.3) is a word or, for an indexed choice, decimal digits; a
//! word's part with no lower-case letter is one word in Rust's case, as Rust spells an acronym:
//! `lcn_NS_description_Text_literal` is `LcnNsDescriptionTextLiteral`, `MODULE_ERROR` is
//! `ModuleError`, and the label `0` is `Arm0`. Two names that format alike are refused where
//! they would meet: two arms of one choice, two types of one namespace.

/// Strict and reserved keywords of editions 2021 and 2024 (`gen` is reserved in 2024).
const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "try", "type",
    "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// A value, field or module identifier: raw for a keyword, with a trailing `_` for the four a
/// raw identifier cannot spell (a schema name never ends with `_`).
pub fn ident(s: &str) -> String {
    match s {
        "self" | "Self" | "super" | "crate" => format!("{s}_"),
        _ if KEYWORDS.contains(&s) => format!("r#{s}"),
        _ => s.to_owned(),
    }
}

/// A type or variant name: each `_`-separated part with its first letter in upper case and the
/// rest as it is, except that a part with no lower-case letter is one word, its rest in lower
/// case (an arm label such as `MODULE_ERROR` or `lcn_NS_description_Text_literal`: Rust's
/// convention spells an acronym as a word); `Arm` before one that would begin with a digit (an
/// indexed choice's labels); `Self` as `Self_`.
pub fn camel(s: &str) -> String {
    let mut out = String::new();
    for part in s.split('_') {
        let capitals = !part.chars().any(|c| c.is_ascii_lowercase());
        let mut cs = part.chars();
        if let Some(c) = cs.next() {
            out.push(c.to_ascii_uppercase());
            if capitals {
                out.extend(cs.map(|c| c.to_ascii_lowercase()));
            } else {
                out.extend(cs);
            }
        }
    }
    if out.is_empty() || out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert_str(0, "Arm");
    }
    if out == "Self" {
        out.push('_');
    }
    out
}

/// A qualified name's namespace and local name: the local name has no dot.
pub fn split(qualified: &str) -> Result<(&str, &str), String> {
    qualified.rsplit_once('.').ok_or_else(|| format!("{qualified}: not a qualified name"))
}

/// A namespace's module path.
pub fn modules(namespace: &str) -> Vec<String> {
    namespace.split('.').map(ident).collect()
}

/// `s` as a Rust string literal.
pub fn lit(s: &str) -> String {
    format!("{s:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(ident("type"), "r#type");
        assert_eq!(ident("self"), "self_");
        assert_eq!(ident("gen"), "r#gen");
        assert_eq!(ident("value"), "value");
        assert_eq!(camel("reflect_request"), "ReflectRequest");
        assert_eq!(camel("Method_request"), "MethodRequest");
        assert_eq!(camel("0"), "Arm0");
        assert_eq!(camel("MODULE_ERROR"), "ModuleError");
        assert_eq!(camel("OK"), "Ok");
        assert_eq!(camel("lcn_NS_description_Text_literal"), "LcnNsDescriptionTextLiteral");
        assert_eq!(camel("demo_V"), "DemoV");
        assert_eq!(camel("Uint64"), "Uint64");
        assert_eq!(camel("self"), "Self_");
        assert_eq!(split("lcn.description.node"), Ok(("lcn.description", "node")));
        assert_eq!(lit("a\"b\\"), "\"a\\\"b\\\\\"");
    }
}
