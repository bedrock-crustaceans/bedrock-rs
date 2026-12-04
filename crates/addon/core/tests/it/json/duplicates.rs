//! Of a member written twice the last value stands, whole, at every level: the typed read of a
//! text `json::last_wins` cleaned.

use bedrock_addon_core::schema::{Schema, read_value};
use bedrock_addon_json::{Value, from_str_jsonc, last_wins};

/// `text` with its earlier copies blanked, and the check that only blanks changed.
fn cleaned(text: &str) -> String {
    let out = last_wins(text).into_owned();
    assert_eq!(out.len(), text.len(), "offsets are kept");
    for (a, b) in text.bytes().zip(out.bytes()) {
        assert!(
            a == b || (b == b' ' && a != b'\n'),
            "only blanks: {text:?} → {out:?}"
        );
    }
    out
}

fn value(text: &str) -> Value {
    from_str_jsonc(text).unwrap()
}

#[test]
fn a_typed_struct_reads_the_last_copy_of_a_repeated_member() {
    #[derive(Debug, PartialEq, Schema)]
    struct Description {
        identifier: String,
    }
    #[derive(Debug, PartialEq, Schema)]
    struct Item {
        description: Description,
    }
    let text = r#"{"description": {"identifier": "a:first", "identifier": "a:last"}}"#;
    let text = cleaned(text);
    let item: Item = read_value(&value(&text)).unwrap();
    assert_eq!(item.description.identifier, "a:last");
}
