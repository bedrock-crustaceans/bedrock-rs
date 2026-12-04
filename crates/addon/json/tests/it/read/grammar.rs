//! How the game's jsoncpp reader and the crate's text reader (`json::parse`) differ, one test a
//! difference, each over its fixture in `tests/fixtures/`. A test asserts what the crate does
//! with the input and, where the crate differs from the game on purpose, what vanilla does
//! instead (in the test's comment).

use bedrock_addon_json::parse::{Fault, FaultKind, Options, parse, parse_bytes};
use bedrock_addon_json::{MAX_JSON_DEPTH, TooDeep, Value, check_depth, strip_bom};

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn text(name: &str) -> String {
    String::from_utf8(fixture(name)).unwrap()
}

fn value(text: &str) -> Result<Value, Fault> {
    parse(text, Options::default()).map(|parsed| parsed.value)
}

/// `text` as plain JSON (no comments).
fn plain(text: &str) -> Result<Value, Fault> {
    parse(text, Options::default().without_comments()).map(|parsed| parsed.value)
}

fn number(v: &Value) -> &bedrock_addon_json::Number {
    v.as_number().unwrap()
}

fn array(v: &Value) -> &[Value] {
    v.as_array().unwrap().as_slice()
}

fn keys(v: &Value) -> Vec<&str> {
    v.as_object()
        .unwrap()
        .iter()
        .map(|(k, _)| k.as_str())
        .collect()
}

#[test]
fn comments_are_accepted_by_the_jsonc_entry_points() {
    let text = text("comments.json");
    let v = value(&text).unwrap();
    assert_eq!(keys(&v), ["format_version", "header"]);
    assert!(parse_bytes(text.as_bytes(), Options::default()).is_ok());
}

#[test]
fn comments_are_rejected_by_the_plain_entry_points() {
    let text = text("comments.json");
    // The parser stops on the `/` that opens the first comment.
    for error in [
        plain(&text).unwrap_err(),
        parse_bytes(text.as_bytes(), Options::default().without_comments()).unwrap_err(),
        plain("// x\n1").unwrap_err(),
    ] {
        assert!(
            matches!(error.kind, FaultKind::UnexpectedChar { ch: '/', .. }),
            "{error:?}"
        );
        assert_eq!(error.span.offset, 0, "{error:?}");
    }
}

#[test]
fn a_bom_is_rejected_at_offset_0() {
    let bytes = fixture("bom.json");
    let error = parse_bytes(&bytes, Options::default()).unwrap_err();
    assert!(matches!(
        error.kind,
        FaultKind::UnexpectedChar { ch: 'ï', .. }
    ));
    assert_eq!(error.span.offset, 0);
}

#[test]
fn a_bom_is_skipped_through_strip_bom_as_vanilla_does() {
    let bytes = fixture("bom.json");
    let v = parse_bytes(strip_bom(&bytes), Options::default()).unwrap();
    assert_eq!(keys(&v), ["a"]);
}

/// The game's jsoncpp rejects a trailing comma and keeps the partial value; we accept it
/// silently at every entry point.
#[test]
fn trailing_commas_are_accepted_silently() {
    let text = text("trailing_comma.json");
    let v = value(&text).unwrap();
    assert_eq!(keys(&v), ["a", "b"]);
    assert_eq!(array(v.as_object().unwrap().get("a").unwrap()).len(), 2);
    assert!(plain(&text).is_ok());
}

#[test]
fn a_doubled_or_leading_comma_is_rejected() {
    for (input, at) in [("[1,,2]", 3), ("[,1]", 1)] {
        let error = value(input).unwrap_err();
        assert!(
            matches!(&error.kind, FaultKind::UnexpectedToken { got, .. } if got == "Comma"),
            "{input}: {error:?}"
        );
        assert_eq!(error.span.offset, at, "{input}: {error:?}");
    }
}

#[test]
fn a_duplicate_key_in_a_value_keeps_the_last_value_at_the_first_position() {
    let v = value(&text("duplicate_key.json")).unwrap();
    assert_eq!(keys(&v), ["a", "b"]);
    assert_eq!(
        number(v.as_object().unwrap().get("a").unwrap()).as_i64(),
        Some(3)
    );
}

#[test]
fn a_scalar_root_is_accepted() {
    let v = value(&text("scalar_root.json")).unwrap();
    assert_eq!(number(&v).as_i64(), Some(42));
}

#[test]
fn a_nul_first_byte_is_a_syntax_error() {
    let error = parse_bytes(&fixture("nul_first_byte.json"), Options::default()).unwrap_err();
    assert!(matches!(
        error.kind,
        FaultKind::UnexpectedChar { ch: '\0', .. }
    ));
}

#[test]
fn nan_and_infinity_literals_are_rejected() {
    for (input, letter) in [
        (text("nan_literal.json"), 'N'),
        (r#"{ "a": Infinity }"#.to_owned(), 'I'),
        (r#"{ "a": -Infinity }"#.to_owned(), 'I'),
    ] {
        let error = value(&input).unwrap_err();
        assert!(
            matches!(error.kind, FaultKind::UnexpectedChar { ch, .. } if ch == letter),
            "{input}: {error:?}"
        );
        assert_eq!(error.span.offset, 7, "{input}: {error:?}");
    }
}

#[test]
fn an_integer_token_is_tagged_integer_and_a_real_token_float() {
    let v = value(&text("number_tag.json")).unwrap();
    let items = array(&v);
    assert!(number(&items[0]).is_integer());
    for real in &items[1..] {
        assert!(number(real).is_float(), "{real:?}");
    }
    assert_eq!(number(&items[3]).as_f64().to_bits(), 1000.0_f64.to_bits());
}

#[test]
fn negative_zero_integer_is_zero_and_negative_zero_real_keeps_its_sign() {
    let v = value(&text("negative_zero.json")).unwrap();
    let items = array(&v);
    assert!(number(&items[0]).is_integer());
    assert_eq!(number(&items[0]).as_i64(), Some(0));
    assert!(number(&items[1]).is_float());
    assert!(number(&items[1]).as_f64().is_sign_negative());
}

#[test]
fn invalid_utf8_in_a_string_is_an_error_with_a_span() {
    let string = fixture("invalid_utf8_string.json");
    let error = parse_bytes(&string, Options::default()).unwrap_err();
    assert!(matches!(error.kind, FaultKind::InvalidUtf8));
    assert!(error.span.len > 0);
    // On the string: from its opening quote to its closing one.
    let (start, end) = (
        error.span.offset as usize,
        (error.span.offset + error.span.len) as usize,
    );
    assert_eq!((string[start], string[end - 1]), (b'"', b'"'));
}

#[test]
fn invalid_utf8_in_a_comment_is_accepted() {
    let comment = fixture("invalid_utf8_comment.json");
    assert!(std::str::from_utf8(&comment).is_err());
    let v = parse_bytes(&comment, Options::default()).unwrap();
    assert_eq!(keys(&v), ["a"]);
}

#[test]
fn a_lone_surrogate_escape_is_invalid_utf8() {
    let error = value(r#"["\ud800"]"#).unwrap_err();
    assert!(matches!(error.kind, FaultKind::InvalidUtf8), "{error:?}");
}

#[test]
fn a_leading_zero_reads_as_the_number() {
    let v = value(&text("number_forms.json")).unwrap();
    assert_eq!(number(&array(&v)[0]).as_i64(), Some(1));
}

#[test]
fn json5_number_forms_quotes_and_bare_keys_are_rejected() {
    for (input, at, found) in [
        ("[+1]", 1, '+'),
        ("[.5]", 1, '.'),
        ("[0x10]", 2, 'x'),
        ("['a']", 1, '\''),
        ("{a:1}", 1, 'a'),
    ] {
        let error = value(input).unwrap_err();
        assert!(
            matches!(error.kind, FaultKind::UnexpectedChar { ch, .. } if ch == found),
            "{input}: {error:?}"
        );
        assert_eq!(error.span.offset, at, "{input}: {error:?}");
    }
}

#[test]
fn a_root_hex_number_reads_zero_and_ignores_the_rest() {
    assert_eq!(number(&value("0x10").unwrap()).as_i64(), Some(0));
}

#[test]
fn a_document_deeper_than_the_limit_is_rejected_by_check_depth() {
    assert_eq!(
        check_depth(&fixture("deep_129.json"), MAX_JSON_DEPTH),
        Err(TooDeep { offset: 128 })
    );
}

/// Accepted loss: jsoncpp keeps the partial value before a syntax error; the crate returns
/// only the fault, an `UnexpectedToken` with a span.
#[test]
fn a_syntax_error_mid_document_yields_its_fault_and_no_partial_value() {
    let text = text("syntax_error.json");
    let error = value(&text).unwrap_err();
    assert!(
        matches!(error.kind, FaultKind::UnexpectedToken { .. }),
        "{error:?}"
    );
    assert_eq!(Some(error.span.offset as usize), text.rfind('}'));
}

#[test]
fn content_after_the_root_is_ignored_silently() {
    let v = value(&text("trailing_content.json")).unwrap();
    assert_eq!(keys(&v), ["a"]);
}

#[test]
fn object_members_keep_document_order() {
    let text = text("member_order.json");
    assert_eq!(keys(&value(&text).unwrap()), ["b", "a", "c"]);
}
