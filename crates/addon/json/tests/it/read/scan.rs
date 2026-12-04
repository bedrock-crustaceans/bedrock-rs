//! The scan: where the root value ends and what follows it.

use bedrock_addon_json::{Scanned, Span, from_str_jsonc, scan, trailing_content};

fn scanned(text: &str) -> Scanned {
    scan(text.as_bytes(), true).unwrap()
}

#[test]
fn the_scan_finds_the_end_of_the_root_value() {
    let end = |text: &str| scanned(text).root_end;
    assert_eq!(end(r#"{"a": [1, {"b": "}"}]}"#), Some(22));
    assert_eq!(end("  [ ] "), Some(5));
    assert_eq!(end(r#""a\"b" x"#), Some(6));
    assert_eq!(end("-12.5e+3,"), Some(8));
    assert_eq!(end("true false"), Some(4));
    assert_eq!(end("null"), Some(4));
    assert_eq!(end("/* [ */ // {\n 7"), Some(15));
    // No whole root value: blank, cut off, or not what the parser reads.
    for text in [
        "",
        "  // only\n",
        "{",
        r#"{"a": 1"#,
        "[1, 2",
        "-",
        "tru",
        "nul l",
        "x",
        "}",
        ",",
    ] {
        assert_eq!(end(text), None, "`{text}`");
    }
    // A bracket that closes another kind is the parser's error: no end is named after it.
    assert_eq!(end("[}] 1"), None);
    assert_eq!(end("{]} 1"), None);
}

#[test]
fn the_scan_says_where_content_follows_the_root() {
    let trailing = |text: &str| scanned(text).trailing;
    assert_eq!(trailing("{} x"), Some(3));
    assert_eq!(trailing("{}{}"), Some(2));
    assert_eq!(trailing("{}é"), Some(2));
    assert_eq!(trailing("[1] ]"), Some(4));
    assert_eq!(trailing("1 2"), Some(2));
    assert_eq!(trailing("{} // done\n /* x */ \n"), None);
    assert_eq!(trailing("{}\n"), None);
    // A comment that never ends is content from its slash.
    assert_eq!(trailing("{} /* open"), Some(3));
    assert_eq!(trailing("{"), None);
    // Without comments a `/` is content.
    assert_eq!(scan(b"{} // x", false).unwrap().trailing, Some(3));
}

#[test]
fn trailing_content_is_a_span_to_the_last_byte_that_is_not_white_space() {
    assert_eq!(
        trailing_content("{\"a\": 1}\n garbage é \n"),
        Some(Span {
            offset: 10,
            len: 10
        })
    );
    assert_eq!(trailing_content("{\"a\": 1}\n"), None);
    assert_eq!(trailing_content(r#"{"a": "\q"} x"#), None);
}

/// A `/*` that never ends is refused by the parser inside the root value; after it, it is
/// content like any other: the file loads and the author is told.
#[test]
fn a_comment_that_never_ends_after_the_root_is_content() {
    assert_eq!(scanned("{} /* open").trailing, Some(3));
    assert_eq!(scanned("{} /* closed */ /* open *").trailing, Some(16));
    assert_eq!(scanned("{} /* closed */ // line").trailing, None);
    assert_eq!(scanned("{} /*/").trailing, Some(3));
    assert_eq!(scanned("{} /**/").trailing, None);
    assert_eq!(
        trailing_content("{} /* open \n"),
        Some(Span { offset: 3, len: 7 })
    );
    assert!(from_str_jsonc("{} /* open").is_ok());
    assert!(from_str_jsonc("{ /* open").is_err());
}
