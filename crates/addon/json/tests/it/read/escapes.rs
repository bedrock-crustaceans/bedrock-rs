//! String escapes: every escape of RFC 8259 decodes, any other is refused on its backslash,
//! and a comment is no string.

use bedrock_addon_json::parse::{Fault, FaultKind, Options, parse, parse_bytes, parse_slice};
use bedrock_addon_json::{JsonSlice, Span, UnsafeText, Value, from_str_jsonc, scan};

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The words a fault is reported in: what the content log prints of it.
fn words(fault: &Fault) -> String {
    fault.kind.to_string()
}

/// The fault of `text` as JSON with comments.
fn fault(text: &str) -> Fault {
    parse(text, Options::default()).unwrap_err()
}

/// The strings of an array, as the value holds them.
fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("an array")
        .iter()
        .map(|string| string.as_str().expect("a string").to_owned())
        .collect()
}

/// The span is a file offset: the slice's own offset is added.
#[test]
fn the_span_of_a_bad_escape_is_rebased_to_the_file() {
    let file = r#"    {"a": "\q"}"#;
    let failure = parse_slice(
        JsonSlice {
            text: &file[4..],
            offset: 4,
        },
        Options::default(),
    )
    .unwrap_err();
    assert_eq!(failure.span, Span { offset: 11, len: 2 });
}

#[test]
fn a_cut_unicode_escape_names_what_stands_in_its_place() {
    let message = |text: &str| words(&fault(text));
    assert_eq!(
        message(r#""\u00g0""#),
        "unexpected character 'g', expected four hexadecimal digits after `\\u` (bad unicode \
         escape sequence in string)"
    );
    assert_eq!(
        message(r#""\u00"#),
        "unexpected end of input, expected four hexadecimal digits after `\\u` (bad unicode \
         escape sequence in string)"
    );
    assert_eq!(
        scan(r#""\u00é0""#.as_bytes(), true),
        Err(UnsafeText::BadUnicodeEscape {
            offset: 1,
            len: 6,
            found: Some('é')
        })
    );
    assert_eq!(
        scan(br#"["\q"]"#, true),
        Err(UnsafeText::BadEscape {
            offset: 2,
            len: 2,
            found: 'q'
        })
    );
}

/// What the scan leaves to the parser it reports: a string or a text that ends early, a
/// backslash that ends the text.
#[test]
fn a_string_cut_short_passes_the_scan_and_ends_the_input_early() {
    let kind = |text: &str| fault(text).kind;
    for text in [
        r#"{"a": "b"#,
        r#"{"a": "b\"#,
        r#""\"#,
        r#"{"a\": 1}"#,
        r#"["a", "b"#,
    ] {
        assert_eq!(scan(text.as_bytes(), true).map(|s| s.root_end), Ok(None));
        assert!(
            matches!(kind(text), FaultKind::UnexpectedEof { .. }),
            "`{text}`"
        );
    }
}

/// A surrogate escape without its pair passes the scan and is the parser's to refuse.
#[test]
fn a_surrogate_without_its_pair_passes_the_scan_and_is_invalid_utf8() {
    let kind = |text: &str| fault(text).kind;
    for text in [
        r#""\ud800""#,
        r#""\udc00""#,
        r#""\ud800\u0041""#,
        r#""\ud800x""#,
        r#"{"\ud83d": 1}"#,
    ] {
        assert!(scan(text.as_bytes(), true).is_ok(), "`{text}`");
        assert!(matches!(kind(text), FaultKind::InvalidUtf8), "`{text}`");
    }
}

#[test]
fn an_escape_json_does_not_have_is_refused_by_its_letter() {
    let text = String::from_utf8(fixture("escapes.json")).unwrap();
    assert!(words(&fault(&text)).contains("'q'"));
}

#[test]
fn raw_control_characters_in_a_string_are_kept() {
    let kept = strings(&from_str_jsonc("[\"line\nbreak\", \"tab\there\", \"\u{1}\"]").unwrap());
    assert_eq!(kept, ["line\nbreak", "tab\there", "\u{1}"]);
}

#[test]
fn every_escape_of_rfc_8259_decodes_through_every_entry_point() {
    let text = r#"["\"", "\\", "\/", "\b", "\f", "\n", "\r", "\t", "é", "\u00e9", "\u00E9",
        "\ud83d\ude00", "😀", "a\\\"b", "\u0000", "\\u0041", "\\é", "x\\"]"#;
    let expected = [
        "\"", "\\", "/", "\u{8}", "\u{c}", "\n", "\r", "\t", "é", "é", "é", "😀", "😀", "a\\\"b",
        "\0", "\\u0041", "\\é", "x\\",
    ];
    assert_eq!(strings(&from_str_jsonc(text).unwrap()), expected);
    let plain = parse(text, Options::default().without_comments()).unwrap();
    assert_eq!(strings(&plain.value), expected);
    assert_eq!(
        strings(&parse_bytes(text.as_bytes(), Options::default()).unwrap()),
        expected
    );
    let sliced = parse_slice(JsonSlice::new(text), Options::default()).unwrap();
    assert_eq!(strings(&sliced.value), expected);
}

/// A backslash in a comment is no escape; a quote in a comment opens no string.
#[test]
fn a_comment_holds_no_escape_and_opens_no_string() {
    let text = "// C:\\path \"\\q\n{ /* \"\\é */ \"a\": 1 } // \\";
    let value = from_str_jsonc(text).unwrap();
    assert_eq!(
        value.as_object().unwrap().get("a").and_then(Value::as_i64),
        Some(1)
    );
}
