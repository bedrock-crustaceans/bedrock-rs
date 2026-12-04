//! A document written with its unknown members: the JSON layer's writer
//! ([`write_text`]) keeps the layout, the escapes and the spelling of every number; a document
//! adds its unknown members (its `Unknown` table) after the known members of each object, by
//! the object's path ([`merge_unknown`]), and tells the member it cannot place.

use bedrock_addon_json::{
    EncodeError, JsonPath, Precedence, ToJson, Unknown, Value, WriteStyle, Writing, to_value,
    write_text,
};

use crate::diagnostic::codes as core_codes;
use crate::diagnostic::{Diagnostic, Location, Phase, Severity};

/// [`write_text`] by [`Writing::REAL`], with the unknown members of `unknown` (a document's table, its paths from
/// the root of `value`) after the known members of the object at each path: the document is written
/// to a `Value`, given the unknown members ([`merge_unknown`]) and written as text; with an
/// empty table it is written as text at once. The findings are the same.
///
/// # Errors
///
/// As [`write_text`]: the refusals of the value's own `ToJson`, nesting past `MAX_JSON_DEPTH`
/// ([`Unrepresentable::TooDeep`](bedrock_addon_json::Unrepresentable::TooDeep)) and a
/// non-finite number.
pub fn write_json_with<T: ToJson + ?Sized>(
    value: &T,
    unknown: &Unknown,
    out: &mut Vec<u8>,
    style: WriteStyle,
) -> Result<Vec<Diagnostic>, EncodeError> {
    write_json_with_precedence(value, unknown, Precedence::UnknownWins, out, style)
}

/// [`write_json_with`], with `precedence` deciding a key the object already holds
/// ([`merge_unknown_with`]).
///
/// # Errors
///
/// As [`write_json_with`].
pub fn write_json_with_precedence<T: ToJson + ?Sized>(
    value: &T,
    unknown: &Unknown,
    precedence: Precedence,
    out: &mut Vec<u8>,
    style: WriteStyle,
) -> Result<Vec<Diagnostic>, EncodeError> {
    if unknown.is_empty() {
        return write_text(value, out, style, Writing::REAL).map(|()| Vec::new());
    }
    let mut root = to_value(value, Writing::REAL)?;
    let told = merge_unknown_with(&mut root, unknown, precedence);
    write_text(&root, out, style, Writing::REAL)?;
    Ok(told)
}

/// Puts the unknown members of `unknown` into `root`, each object's after its members in
/// document order, by the paths of their objects from `root`: what a written document has of
/// them ([`write_json_with`]), and what a writer that looks at the whole document before it
/// writes it uses (block decides its format by the members the document has).
///
/// A member of a key the object already holds replaces that member's value in place, without
/// a word: the member as the file had it, which the read kept beside a typed default (item's
/// `start_using` of a format that does not bind it); the text the writer wrote before the
/// table had both, and its reader took the second. Returns the findings: a member whose object
/// `root` does not hold (an edit removed or moved it) is left out and told as a
/// `DroppedField` warning of the write at the member's path.
#[must_use]
pub fn merge_unknown(root: &mut Value, unknown: &Unknown) -> Vec<Diagnostic> {
    merge_unknown_with(root, unknown, Precedence::UnknownWins)
}

/// [`merge_unknown`] with `precedence` deciding a key the object already holds; a member whose
/// object `root` does not hold is told as there under either.
#[must_use]
pub fn merge_unknown_with(
    root: &mut Value,
    unknown: &Unknown,
    precedence: Precedence,
) -> Vec<Diagnostic> {
    unknown
        .merge_into(root, precedence)
        .into_iter()
        .map(dropped)
        .collect()
}

/// The finding of an unknown member the writer leaves out, at its path.
fn dropped(at: JsonPath) -> Diagnostic {
    Diagnostic::new(
        core_codes::DROPPED_FIELD_WORDED.with([UNKNOWN_MEMBER_NOT_WRITTEN]),
        Severity::Warning,
        Phase::Write,
        Location::new(None, None, at, None),
    )
}

/// The text of the finding of an unknown member that is not written: its object is no longer
/// in the value.
pub const UNKNOWN_MEMBER_NOT_WRITTEN: &str =
    "an unknown member of the document is not written: the value no longer holds its object";

#[cfg(test)]
mod tests {
    use indexmap::IndexMap;

    use bedrock_addon_json::Unrepresentable;

    use super::*;
    use crate::schema::Json;

    #[derive(Debug, Default, Json)]
    struct Leaf {
        #[schema(rename = "minecraft:scale")]
        scale: f32,
    }

    #[derive(Debug, Default, Json)]
    struct Tree {
        #[schema(default)]
        leaves: Vec<Leaf>,
        #[schema(default)]
        named: IndexMap<String, Leaf>,
        #[schema(default)]
        raw: Option<Value>,
    }

    /// The path and kind of the first value `tree` cannot write.
    fn failure(tree: &Tree) -> (String, Unrepresentable) {
        match write_text(tree, &mut Vec::new(), WriteStyle::default(), Writing::REAL) {
            Err(EncodeError::NotRepresentable { at, what }) => (at.to_string(), what),
            other => panic!("written: {other:?}"),
        }
    }

    #[test]
    fn not_representable_names_the_array_element_and_member() {
        let tree = Tree {
            leaves: vec![Leaf { scale: 1.0 }, Leaf { scale: f32::NAN }],
            ..Tree::default()
        };
        assert_eq!(
            failure(&tree),
            ("leaves/1/minecraft:scale".into(), Unrepresentable::NaN)
        );
    }

    #[test]
    fn not_representable_names_the_map_key() {
        let mut tree = Tree::default();
        tree.named.insert("a".into(), Leaf { scale: 0.5 });
        tree.named.insert(
            "b".into(),
            Leaf {
                scale: f32::NEG_INFINITY,
            },
        );
        assert_eq!(
            failure(&tree),
            (
                "named/b/minecraft:scale".into(),
                Unrepresentable::NegativeInfinity
            )
        );
    }

    #[test]
    fn not_representable_names_a_member_inside_a_value() {
        let array = vec![Value::from(1i64), Value::from(f64::INFINITY)];
        let tree = Tree {
            raw: Some(Value::from(array)),
            ..Tree::default()
        };
        assert_eq!(failure(&tree), ("raw/1".into(), Unrepresentable::Infinity));
    }

    #[test]
    fn a_failed_write_appends_nothing() {
        let mut out = b"kept".to_vec();
        let tree = Tree {
            leaves: vec![Leaf { scale: f32::NAN }],
            ..Tree::default()
        };
        assert!(write_text(&tree, &mut out, WriteStyle::default(), Writing::REAL).is_err());
        assert_eq!(out, b"kept");
    }
}
