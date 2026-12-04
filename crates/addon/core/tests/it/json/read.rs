//! The text readers (`json::parse` and the entry points over it): a string escape outside
//! RFC 8259, nesting past the limit and what follows the root value are refused or never read,
//! (`"\é"` must not be taken from
//! a `&str` by reading a string from the middle of a character: undefined behaviour, an abort
//! in a debug build). The tests of the unsafe classes still run their case in a child process
//! and look at how it ended.

use std::fmt::Write as _;
use std::process::{Command, Stdio};

use bedrock_addon_core::diagnostic::codes;
use bedrock_addon_core::read::probe_envelope;
use bedrock_addon_core::schema::{Schema, read_value};
use bedrock_addon_json::Span;
use bedrock_addon_json::parse::{Fault, Options, parse, parse_bytes, parse_slice};
use bedrock_addon_json::{JsonSlice, Value, from_str_jsonc, last_wins};
use indexmap::IndexMap;

/// The contents of JSON strings that a decoder could not decode safely or could decode
/// wrongly, by class.
const UNSAFE_STRINGS: &[(&str, &str)] = &[
    // A decoder that pushes the lead byte as a character starts its next read on the
    // continuation byte (`str::from_utf8_unchecked` on no UTF-8).
    ("a backslash before a two-byte character", r"\é"),
    ("a backslash before a three-byte character", r"\€"),
    ("a backslash before a four-byte character", r"\😀"),
    ("a bad escape after text", r"ab\éc"),
    // `\u` takes the next four bytes as a `str` whatever they are.
    ("a unicode escape cut by a character", r"\u00é0"),
    ("a unicode escape cut inside a character", r"\u000é"),
    ("a low half cut inside a character", r"\ud83d\u00éé"),
    // Read without a fault, wrongly: `q`, `'`, `0`, and `A` from a signed number.
    ("an escape JSON does not have", r"\q"),
    ("an escaped apostrophe", r"\'"),
    ("an escaped digit", r"\0"),
    ("an escaped upper-case letter", r"\N"),
    ("a signed unicode escape", r"\u+041"),
    ("a unicode escape of three digits", r"\u041"),
    ("a unicode escape of no digits", r"\u"),
    ("a unicode escape with a letter past f", r"\u00g0"),
];

/// The documents each case is read from: the string as a value, as a key, and nested.
fn documents(content: &str) -> [String; 3] {
    [
        format!(r#"{{"a": "{content}"}}"#),
        format!(r#"{{"{content}": 1}}"#),
        format!(r#"{{"a": {{"b": ["{content}"]}}}}"#),
    ]
}

/// A reader by name: `true` when it refused the document.
type Reader = (&'static str, fn(&str) -> bool);

/// The readers of the crate a document goes through; each is `true` when it refused the
/// document (and `last_wins` when it left the text alone).
const READERS: &[Reader] = &[
    ("probe_envelope", |text| {
        probe_envelope(JsonSlice::new(text)).is_err()
    }),
    ("read_value into a map of values", |text| {
        from_str_jsonc(text)
            .ok()
            .and_then(|json| read_value::<IndexMap<String, Value>>(&json))
            .is_none()
    }),
    ("parse_slice into a value", |text| {
        parse_slice(JsonSlice::new(text), Options::default()).is_err()
    }),
    ("last_wins", |text| {
        matches!(last_wins(text), std::borrow::Cow::Borrowed(_))
    }),
];

/// Runs `child_case` of this binary for one reader and one document in a process of its own;
/// `Ok` when the reader refused the document, else how the process ended.
fn in_a_child(reader: usize, document: &str) -> Result<(), String> {
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "json::read::child_case",
            "--ignored",
            "--test-threads=1",
        ])
        .env("JSON_READ_CASE", format!("{reader}\n{document}"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    if status.success() {
        Ok(())
    } else {
        Err(format!("{status}"))
    }
}

/// The child of [`in_a_child`]: succeeds when the reader refuses the document. Without the
/// variable it is not a child and does nothing.
#[test]
#[ignore = "not a test of its own: the child process of in_a_child, which runs it with --ignored"]
fn child_case() {
    let Ok(case) = std::env::var("JSON_READ_CASE") else {
        return;
    };
    let (reader, document) = case.split_once('\n').unwrap();
    let (_, refuses) = READERS[reader.parse::<usize>().unwrap()];
    assert!(refuses(document), "the document was read");
}

/// Every unsafe class, through every reader, in a child each: the reader refuses the document
/// and the process lives.
#[test]
fn no_reader_dies_of_or_reads_an_unsafe_string() {
    let mut failures = Vec::new();
    for (class, content) in UNSAFE_STRINGS {
        for document in documents(content) {
            for (index, (reader, _)) in READERS.iter().enumerate() {
                if let Err(ended) = in_a_child(index, &document) {
                    failures.push(format!("{reader}: {class}: `{document}`: {ended}"));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} cases were read or killed the process:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// --- the finding ---------------------------------------------------------------------------

/// The message of the `MalformedInput` a refused text is reported as.
fn malformed(fault: &Fault) -> String {
    let code = bedrock_addon_core::diagnostic::builders::fault_code(fault, false);
    match code.args_of(&codes::SYNTAX) {
        Some(message) => message[0].clone(),
        None => panic!("not core/syntax: {code:?}"),
    }
}

/// A backslash before a two-byte character, in this process: a `MalformedInput` that names the
/// escape, on the backslash and the character, at line 2.
#[test]
fn a_backslash_before_a_non_ascii_character_is_malformed_input_at_its_span() {
    let text = "{\n  \"a\": \"\\é\"}";
    let failure = probe_envelope(JsonSlice::new(text)).unwrap_err();
    let at = text.find('\\').unwrap();
    assert_eq!(
        failure.span(),
        Span {
            offset: u32::try_from(at).unwrap(),
            len: 3
        }
    );
    assert_eq!(failure.span().line_col(text), (2, 9));
    assert_eq!(&text[at..at + 3], "\\é");
    assert_eq!(
        failure.message(),
        "unexpected character 'é', expected one of `\"\\/bfnrtu` after a backslash (bad escape \
         sequence in string)"
    );
}

/// Every unsafe class is `MalformedInput` through each reader, in this process.
#[test]
fn every_unsafe_class_is_malformed_input_through_every_entry_point() {
    for (class, content) in UNSAFE_STRINGS {
        for document in documents(content) {
            let envelope = probe_envelope(JsonSlice::new(&document)).unwrap_err();
            assert!(envelope.message().contains("escape"), "{class}");
            assert!(from_str_jsonc(&document).is_err(), "{class}");
            for error in errors(&document) {
                assert!(malformed(&error).contains("escape"), "{class}: {error:?}");
                let span = error.span;
                let bad = &document[span.offset as usize..(span.offset + span.len) as usize];
                assert!(bad.starts_with('\\'), "{class}: the span is `{bad}`");
            }
        }
    }
}

// --- what is still read ----------------------------------------------------------------------

#[test]
fn escaped_keys_and_raw_slices_are_read_by_the_envelope_and_the_typed_read() {
    let text = r#"{"a\nb": {"c\"d": "\u0041"}, "\u00e9": [1]}"#;
    let envelope = probe_envelope(JsonSlice::new(text)).unwrap();
    let keys: Vec<&str> = envelope.members.keys().map(String::as_str).collect();
    assert_eq!(keys, ["a\nb", "é"]);
    let inner = envelope.payload("a\nb").unwrap();
    assert_eq!(inner.text, r#"{"c\"d": "\u0041"}"#);
    assert_eq!(inner.offset, 9);
    let inner = parse_slice(inner, Options::default()).unwrap().value;
    let map: IndexMap<String, String> = read_value(&inner).unwrap();
    assert_eq!(map["c\"d"], "A");
}

// --- the scan --------------------------------------------------------------------------------

/// What follows the root value is never given to the typed read: whatever it holds, the root reads,
/// and its errors keep their offsets.
#[test]
fn content_after_the_root_never_reaches_the_typed_read() {
    for tail in [
        "é",
        " garbage",
        r#" "\é""#,
        r#" {"\q": "\u00é0"}"#,
        " \\",
        " \"",
        " /* \"",
        " [[[[",
        " \u{0}",
    ] {
        let text = format!(r#"{{"a": "b\n"}}{tail}"#);
        let map: IndexMap<String, String> = read_value(&from_str_jsonc(&text).unwrap()).unwrap();
        assert_eq!(map["a"], "b\n", "`{tail}`");
        let envelope = probe_envelope(JsonSlice::new(&text)).unwrap();
        assert_eq!(envelope.payload("a").unwrap().text, r#""b\n""#);
        assert!(parse_bytes(text.as_bytes(), Options::default()).is_ok());
    }
}

// --- the faults through every entry point ---------------------------------------------------

/// The fault of `text` through each entry point of the parser.
fn errors(text: &str) -> [Fault; 4] {
    [
        parse(text, Options::default().without_comments()).unwrap_err(),
        parse(text, Options::default()).unwrap_err(),
        parse_slice(JsonSlice::new(text), Options::default()).unwrap_err(),
        parse_bytes(text.as_bytes(), Options::default()).unwrap_err(),
    ]
}

// --- the restore of an untagged enum --------------------------------------------------------

#[derive(Debug, PartialEq, Schema)]
#[schema(untagged)]
#[repr(u8)]
enum Untagged {
    Pair { a: u8, b: u8 },
    Named { name: String },
    List(Vec<u8>),
    Number(f64),
}

#[derive(Debug, PartialEq, Schema)]
struct Holder {
    first: Untagged,
    second: Option<Untagged>,
    last: Option<String>,
}

/// A restore must keep the scanner's comment flag. An
/// untagged enum is read by saving and restoring; a comment after one, inside one and between
/// its members must still be trivia in a text with comments.
#[test]
fn a_comment_after_an_untagged_enum_is_still_a_comment() {
    let text = "{\n  // before\n  \"first\": { /* in */ \"name\": \"n\" // after the member\n  } \
                /* after the value */,\n  // between\n  \"second\": [1, /* in a list */ 2] // \
                tail\n  , \"last\": /* before a string */ \"x\" // end\n}\n// after the root\n";
    let expected = Holder {
        first: Untagged::Named {
            name: "n".to_owned(),
        },
        second: Some(Untagged::List(vec![1, 2])),
        last: Some("x".to_owned()),
    };
    let typed = |text: &str| read_value::<Holder>(&from_str_jsonc(text).unwrap());
    assert_eq!(typed(text), Some(expected));
    // The same beside an integer beyond 64 bits (the read over the respelt copy).
    let wide = "{\"first\": /* c */ 18446744073709551616 // c\n, \"second\": {\"a\": 1, /* c */ \
                \"b\": 2} // c\n}";
    let read = typed(wide).unwrap();
    assert_eq!(read.first, Untagged::Number(18_446_744_073_709_551_616.0));
    assert_eq!(read.second, Some(Untagged::Pair { a: 1, b: 2 }));
    // Without comments a comment stays a syntax error.
    assert!(parse(text, Options::default().without_comments()).is_err());
}

/// The deserialiser reads events 512 at a time, so in a small document every event is read
/// before the first restore and the scanner is never asked again. In a long one it is: the
/// comments after the first batch must still be trivia.
#[test]
fn a_comment_far_after_an_untagged_enum_is_still_a_comment() {
    let mut text = String::from("[\n");
    let mut expected = Vec::new();
    for index in 0..3_000_u32 {
        let small = u8::try_from(index % 200).unwrap();
        match index % 3 {
            0 => {
                writeln!(
                    text,
                    "  {{\"a\": {small}, /* in */ \"b\": 2}}, // after {index}"
                )
                .unwrap();
                expected.push(Untagged::Pair { a: small, b: 2 });
            }
            1 => {
                writeln!(
                    text,
                    "  /* before */ {{\"name\": \"n{index}\"}} /* after */,"
                )
                .unwrap();
                expected.push(Untagged::Named {
                    name: format!("n{index}"),
                });
            }
            _ => {
                write!(text, "  [{small}, // in a list\n 7],\n").unwrap();
                expected.push(Untagged::List(vec![small, 7]));
            }
        }
    }
    text.push_str("  1.5 // the last\n] // after the root\n");
    expected.push(Untagged::Number(1.5));
    let read = |text: &str| -> Vec<Untagged> {
        let json = parse(text, Options::default()).unwrap_or_else(|fault| {
            let at = fault.span.offset as usize;
            panic!(
                "{fault} at byte {at}: `{}`",
                &text[at..(at + 40).min(text.len())]
            )
        });
        read_value(&json.value).expect("the list reads")
    };
    assert_eq!(read(&text), expected);
    assert_eq!(
        read_value::<Vec<Untagged>>(&parse_bytes(text.as_bytes(), Options::default()).unwrap())
            .unwrap(),
        expected
    );
    // The same over the respelt copy of a text with an integer beyond 64 bits.
    let wide = text.replacen("1.5 // the last", "18446744073709551616 // the last", 1);
    let read: Vec<Untagged> = read(&wide);
    assert_eq!(
        read.last(),
        Some(&Untagged::Number(18_446_744_073_709_551_616.0))
    );
    assert_eq!(read.len(), expected.len());
}
