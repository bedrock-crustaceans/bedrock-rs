//! The numbers of an `attribs`: what a double holds is read, what no double holds refuses the
//! file as the game's JSON parser does.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_json::Value;

use crate::common::*;

/// A number in `attribs` that no double holds refuses the document: the game's JSON parser
/// stops at it (a number-too-big parse error) and the game does not load the file (a JSON
/// reader that clamped would not match it).
#[test]
fn a_number_beyond_a_double_in_attribs_refuses_the_file() {
    for token in ["1e999", "-1e999", "1.8e308", "-1.8e308", "0.5e400"] {
        let text = slider(token);
        let refused = rejects(root(&text));
        assert_eq!(
            found(&refused),
            [error("core/document_json", "", TOO_BIG), failed_to_load()],
            "{token}"
        );
        assert_eq!(spanned(&text, refused.iter().next().unwrap()), token);
    }
}

/// The largest double itself is a number a double holds.
#[test]
fn the_largest_double_in_attribs_is_no_finding() {
    for token in ["1.7976931348623157e308", "-1.7976931348623157e308", "1e39"] {
        let document = loads(root(&slider(token)));
        assert_eq!(found(document.diagnostics()), [], "{token}");
    }
}

/// An integer in `attribs` beyond 64 bits is the double it spells (core's rule): held as the
/// nearest double without a finding, never as a string of its digits.
#[test]
fn an_integer_beyond_64_bits_in_attribs_is_held_as_the_nearest_double_without_a_finding() {
    for (token, held, _) in BEYOND_64_BITS {
        let document = loads(root(&slider(token)));
        assert_eq!(found(document.diagnostics()), [], "{token}");
        let attribs = document.value().layout.markup[0].children()[0]
            .attribs
            .as_ref()
            .expect("attribs");
        let object = attribs.as_object().expect("an object");
        let deep = object
            .get("deep")
            .and_then(Value::as_object)
            .and_then(|deep| deep.get("list"))
            .and_then(Value::as_array)
            .and_then(|list| list.get(1));
        for value in [object.get("value"), deep] {
            let number = value.and_then(Value::as_number).expect("a number");
            assert!(number.is_float(), "{token}");
            assert_eq!(number.as_f64().to_bits(), f64::to_bits(held), "{token}");
        }
    }
}

/// A zero whose exponent alone is past the double range (`0e999`) is not seen by the document
/// text scan of core (it takes `0.5e400`); `attribs` tells it at the member with the game's
/// text, each occurrence an error, and the file is refused (the scan of core takes the
/// spellings that evaluate to an infinity first, with the same text at the document).
#[test]
fn an_exponent_beyond_a_double_in_attribs_refuses_the_file_at_the_member() {
    let token = "0e999";
    let text = slider(token);
    let refused = rejects(root(&text));
    let at = "minecraft:ui-root/layout/markup/0/children/0/attribs";
    assert_eq!(
        found(&refused),
        [
            error("ddui/number_too_big", at, TOO_BIG),
            error("ddui/number_too_big", at, TOO_BIG),
            failed_to_load()
        ],
        "{token}"
    );
}

/// An integer no double holds is what `1e999` is: it refuses the document.
#[test]
fn an_integer_beyond_a_double_in_attribs_refuses_the_file() {
    for sign in ["", "-"] {
        let token = format!("{sign}{}", "9".repeat(400));
        let text = slider(&token);
        let refused = rejects(root(&text));
        assert_eq!(
            found(&refused),
            [error("core/document_json", "", TOO_BIG), failed_to_load()],
            "{sign}"
        );
        assert_eq!(spanned(&text, refused.iter().next().unwrap()), token);
    }
}

/// A slider whose `attribs` is `1e999` inside `levels` arrays.
fn nested_number(levels: usize) -> String {
    panel(&format!(
        r#"{{ "component": "Form.Slider", "attribs": {}1e999{} }}"#,
        "[".repeat(levels),
        "]".repeat(levels)
    ))
}

/// A number no double holds as deep inside `attribs` as the reader's limit lets a file nest is
/// refused like any other. Seven levels stand above the slider's `attribs` value; 128 are
/// read.
#[test]
fn a_number_beyond_a_double_at_the_deepest_level_the_reader_takes_refuses_the_file() {
    let refused = rejects(root(&nested_number(121)));
    assert_eq!(
        found(&refused),
        [error("core/document_json", "", TOO_BIG), failed_to_load()]
    );
}

/// One level more is past the limit: the reader turns the text away before any number is
/// read, so the file is a missing object with the reader's note.
#[test]
fn attribs_nested_one_level_past_the_reader_s_limit_refuse_the_file() {
    let got = found(&rejects(root(&nested_number(122))));
    assert_eq!(got.len(), 2, "{got:#?}");
    assert_eq!(
        (got[0].0, got[0].1, got[0].2.as_str()),
        (Severity::Info, "core/document_json", "")
    );
    assert_eq!(got[1], missing_object(ROOT_KEY));
}
