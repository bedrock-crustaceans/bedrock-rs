//! The fault a text is refused with: the first one in the text, at its byte, in the parser's
//! words, through every entry point of the parser.

use bedrock_addon_json::parse::{Fault, FaultKind, Options, parse, parse_bytes, parse_slice};
use bedrock_addon_json::{JsonSlice, MAX_JSON_DEPTH, Span, UnsafeText, from_str_jsonc, scan};

/// The words a fault is reported in: what the content log prints of it.
fn words(fault: &Fault) -> String {
    fault.kind.to_string()
}

/// The fault of `text` as JSON with comments.
fn fault(text: &str) -> Fault {
    parse(text, Options::default()).unwrap_err()
}

/// The fault of `text` through each entry point of the parser.
fn errors(text: &str) -> [Fault; 4] {
    [
        parse(text, Options::default().without_comments()).unwrap_err(),
        parse(text, Options::default()).unwrap_err(),
        parse_slice(JsonSlice::new(text), Options::default()).unwrap_err(),
        parse_bytes(text.as_bytes(), Options::default()).unwrap_err(),
    ]
}

fn nested(levels: usize) -> String {
    format!("{}{}", "[".repeat(levels), "]".repeat(levels))
}

#[test]
fn nesting_past_the_limit_is_refused_by_the_scan_at_its_bracket() {
    assert!(from_str_jsonc(&nested(MAX_JSON_DEPTH)).is_ok());
    let deep = nested(MAX_JSON_DEPTH + 1);
    assert_eq!(
        scan(deep.as_bytes(), true),
        Err(UnsafeText::TooDeep {
            offset: MAX_JSON_DEPTH
        })
    );
    let error = fault(&deep);
    assert_eq!(
        words(&error),
        "unexpected character '[', expected at most 128 levels of nested arrays and objects"
    );
}

/// Far past any stack: refused by the scan, in a mix of both brackets, never parsed.
#[test]
fn a_text_nested_far_past_any_stack_is_refused() {
    let abyss = "[{\"a\":".repeat(200_000);
    assert!(parse_slice(JsonSlice::new(&abyss), Options::default()).is_err());
    assert!(parse_bytes(abyss.as_bytes(), Options::default()).is_err());
}

#[test]
fn brackets_in_strings_and_comments_are_no_nesting() {
    let flat = format!("[\"{}\" /* {} */]", "[".repeat(500), "{".repeat(500));
    assert!(from_str_jsonc(&flat).is_ok());
}

/// A file has one syntax error, its first: a missing colon, a stray byte or a bracket that
/// closes another kind before a bad escape is reported where it stands, in the words the text
/// gets without the escape.
#[test]
fn an_earlier_syntax_fault_is_reported_before_a_later_bad_escape() {
    for (text, fault) in [
        (r#"{"a" 1, "b": "\q"}"#, 5),
        (r#"[1 x, "\q"]"#, 3),
        (r#"[1, 2} "\é""#, 5),
        (r#"{"a": tru, "b": "\u00g0"}"#, 9),
        (r#"{"a": 1 "\q": 2}"#, 8),
    ] {
        let repaired = text
            .replace("\\q", "q")
            .replace("\\é", "é")
            .replace("\\u00g0", "g");
        let expected = parse(&repaired, Options::default()).unwrap_err();
        for error in errors(text) {
            let message = words(&error);
            assert!(!message.contains("escape"), "`{text}`: {message}");
            // A fault on the string that holds the escape names the string as written.
            let expected_message = words(&expected).replace(r#"String("q")"#, r#"String("\q")"#);
            assert_eq!(message, expected_message, "`{text}`");
            let span = error.span;
            assert_eq!(span.offset, expected.span.offset, "`{text}`");
            assert!(
                span.offset as usize <= fault && fault < (span.offset + span.len.max(1)) as usize,
                "`{text}`: {span:?} is not on byte {fault}"
            );
        }
    }
    // The escape comes first: it is the fault.
    for text in [r#"["\q" 1 x]"#, r#"{"\q" 1}"#, r#"["a", "\q"} x"#] {
        for error in errors(text) {
            assert!(words(&error).contains("escape"), "`{text}`");
            let span = error.span;
            assert_eq!(&text[span.offset as usize..][..2], "\\q", "`{text}`");
        }
    }
}

#[test]
fn an_earlier_syntax_fault_is_reported_before_nesting_past_the_limit() {
    // Brackets that close another kind: the first one is the fault, however many follow.
    let mismatched = "[}".repeat(MAX_JSON_DEPTH + 10);
    // A missing comma before the pit.
    let pit = format!("[1 {}", "[".repeat(MAX_JSON_DEPTH + 10));
    for (text, fault) in [(&mismatched, 1), (&pit, 3)] {
        for error in errors(text) {
            let message = words(&error);
            assert!(!message.contains("levels"), "{message}");
            assert_eq!(error.span.offset as usize, fault, "{message}");
        }
    }
    // Nothing wrong before the bracket past the limit: that is the fault.
    let deep = format!("[1, {}", "[".repeat(MAX_JSON_DEPTH + 10));
    for error in errors(&deep) {
        assert!(words(&error).contains("128 levels"));
        assert_eq!(error.span.offset as usize, 4 + MAX_JSON_DEPTH - 1);
    }
}

#[test]
fn nesting_past_the_limit_names_the_bracket_it_stops_on() {
    let objects = "{\"a\":".repeat(MAX_JSON_DEPTH + 1);
    for error in errors(&objects) {
        assert_eq!(
            words(&error),
            "unexpected character '{', expected at most 128 levels of nested arrays and objects"
        );
        assert_eq!(error.span.offset as usize, 5 * MAX_JSON_DEPTH);
    }
    let arrays = "[".repeat(MAX_JSON_DEPTH + 1);
    for error in errors(&arrays) {
        assert_eq!(
            words(&error),
            "unexpected character '[', expected at most 128 levels of nested arrays and objects"
        );
    }
}

/// A `/*` that never ends inside the root value is the parser's to report, in the parser's own
/// words, at the comment, even after an untagged enum was restored and 512 events were read on.
/// Near or far, every entry point says the same.
#[test]
fn a_comment_that_never_ends_inside_the_root_is_reported_the_same_near_and_far() {
    let end_of_input = "unexpected end of input, expected in block comment";
    let near = "{\"first\": {\"name\": \"n\"}, /* open";
    let error = fault(near);
    assert_eq!(words(&error), end_of_input);
    assert_eq!(error.span, Span { offset: 25, len: 7 });
    assert_eq!(
        scan(near.as_bytes(), true),
        Err(UnsafeText::UnterminatedComment { offset: 25, len: 7 })
    );
    // Without comments a slash is a stray byte, the parser's to name.
    assert_eq!(scan(near.as_bytes(), false).unwrap().root_end, None);

    // Far: an untagged enum, then more events than the deserialiser reads ahead.
    let mut far = String::from("[{\"a\": 1, \"b\": 2}");
    for _ in 0..600 {
        far.push_str(", 1");
    }
    let comment = far.len() + 2;
    far.push_str(", /* open *");
    let span = Span {
        offset: u32::try_from(comment).unwrap(),
        len: 9,
    };
    for error in [
        fault(&far),
        parse_bytes(far.as_bytes(), Options::default()).unwrap_err(),
    ] {
        assert_eq!((words(&error), error.span), (end_of_input.to_owned(), span));
    }

    // Before the root value there is no value at all: the same report.
    let error = fault("  /* open");
    assert_eq!(words(&error), end_of_input);
    assert_eq!(error.span, Span { offset: 2, len: 7 });
}

/// A syntax fault before a `/*` that never ends is the file's first fault, in the parser's
/// words; past a bracket that closes another kind the parser has stopped, and its report
/// stands.
#[test]
fn a_fault_before_a_comment_that_never_ends_is_the_one_reported() {
    let end_of_input = "unexpected end of input, expected in block comment";
    let error = fault("{\"a\" 1, /* open");
    assert_ne!(words(&error), end_of_input);
    assert!((error.span.offset as usize) < 9);
    // Past a bracket that closes another kind the parser has stopped: its report stands.
    let error = fault("[1} /* open");
    assert_ne!(words(&error), end_of_input);
}

/// A byte that is not UTF-8 outside a string and a comment is a character the parser does not
/// expect, at its byte.
#[test]
fn a_stray_byte_that_is_not_utf8_is_an_unexpected_character() {
    let stray = parse_bytes(b"/* \xff */ [1, \xff]", Options::default()).unwrap_err();
    assert!(matches!(
        stray.kind,
        FaultKind::UnexpectedChar { ch: 'ÿ', .. }
    ));
    assert_eq!(stray.span.offset, 12);
}

#[test]
fn a_backslash_before_a_byte_that_is_not_utf8_is_refused() {
    let error = parse_bytes(b"/* \xff */ [\"\\\xc3\"]", Options::default()).unwrap_err();
    // A bad escape, on the backslash and the byte after it.
    assert!(
        matches!(error.kind, FaultKind::UnexpectedChar { .. }),
        "{error:?}"
    );
    assert_eq!(error.span, Span { offset: 10, len: 2 });
}
