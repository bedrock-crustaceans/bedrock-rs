//! The text parser (`json::parse`): the tree it builds from the fixtures of the add-on crates
//! (every node is the text at its span, every copy of a repeated key is held as the rule for
//! repeated keys says), the numbers a `Value` cannot hold as written, the faults and where they
//! lie, and what a document of the greatest depth costs. The pins of the grammar itself are in
//! the grammar, escapes, faults and pre-parse modules beside this one.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use bedrock_addon_json::JsonPath;
use bedrock_addon_json::parse::{NumberKind, Options, SpanKind, parse, parse_slice};
use bedrock_addon_json::{JsonSlice, Value, Winner};

// ---------------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------------

/// Whether two values are the same down to the tag and the bits of every number, and the order
/// of every object's keys (`PartialEq` of a `Value` is looser: `0` equals `-0.0`).
fn identical(a: &Value, b: &Value) -> bool {
    if let (Some(a), Some(b)) = (a.as_number(), b.as_number()) {
        return a.is_float() == b.is_float()
            && a.as_i64() == b.as_i64()
            && a.as_u64() == b.as_u64()
            && a.as_f64().to_bits() == b.as_f64().to_bits();
    }
    if let (Some(a), Some(b)) = (a.as_array(), b.as_array()) {
        return a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| identical(a, b));
    }
    if let (Some(a), Some(b)) = (a.as_object(), b.as_object()) {
        return a.len() == b.len()
            && a.iter()
                .zip(b.iter())
                .all(|((ka, a), (kb, b))| ka.as_str() == kb.as_str() && identical(a, b));
    }
    a.is_number() == b.is_number()
        && a.is_array() == b.is_array()
        && a.is_object() == b.is_object()
        && a == b
}

// ---------------------------------------------------------------------------------------------
// The texts
// ---------------------------------------------------------------------------------------------

fn addon_crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_default(Path::to_path_buf)
}

/// Every file below `root` whose name `keep` takes, sorted; folders named `target` or `.git`
/// are not entered.
fn files_below(root: &Path, keep: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    let mut open = vec![root.to_path_buf()];
    while let Some(folder) = open.pop() {
        // A folder is read once, whatever links lead to it (the corpus is a folder of links).
        if !fs::canonicalize(&folder).is_ok_and(|real| seen.insert(real)) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            // `metadata` follows a link; a link that leads nowhere is neither.
            let Ok(kind) = fs::metadata(&path).map(|meta| meta.file_type()) else {
                continue;
            };
            if kind.is_dir() {
                if !matches!(
                    path.file_name().and_then(|name| name.to_str()),
                    Some("target" | ".git")
                ) {
                    open.push(path);
                }
            } else if keep(&path) {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// Every `*.json` below a `tests/fixtures` folder of the add-on crates.
fn fixture_files() -> Vec<PathBuf> {
    files_below(&addon_crates(), &|path| {
        path.extension()
            .is_some_and(|extension| extension == "json")
            && path.components().any(|part| part.as_os_str() == "fixtures")
            && path.components().any(|part| part.as_os_str() == "tests")
    })
}

fn read_text(path: &Path) -> Option<String> {
    fs::read(path)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
}

#[test]
fn nesting_to_the_limit_is_read_and_one_level_more_is_refused() {
    let at_limit = format!("{}{}", "[".repeat(128), "]".repeat(128));
    assert!(parse(&at_limit, Options::default()).is_ok());
    let past = format!("{}{}", "[".repeat(129), "]".repeat(129));
    let fault = parse(&past, Options::default()).unwrap_err();
    assert_eq!((fault.span.offset, fault.span.len), (128, 1));
}

#[test]
fn a_node_of_the_tree_is_the_text_of_the_value_it_stands_for() {
    // For each node, the text at its span reads as the value, and each member's key token reads as
    // its key: the tree mirrors the value.
    let mut checked = 0;
    for path in fixture_files() {
        let Some(text) = read_text(&path) else {
            continue;
        };
        let Ok(parsed) = parse(&text, Options::winner(Winner::Last)) else {
            continue;
        };
        let mut open = vec![(parsed.spans.root(), &parsed.value)];
        while let Some((node, value)) = open.pop() {
            let span = node.span();
            let slice = &text[span.offset as usize..(span.offset + span.len) as usize];
            let reread = parse(slice, Options::winner(Winner::Last))
                .unwrap_or_else(|fault| panic!("{}: {slice:?}: {fault}", path.display()));
            assert!(
                identical(&reread.value, value),
                "{}: {slice:?}",
                path.display()
            );
            checked += 1;
            match node.kind() {
                SpanKind::Object => {
                    let object = value.as_object().expect("an object node of an object");
                    assert_eq!(node.members().count(), object.len());
                    for (member, (key, value)) in node.members().zip(object.iter()) {
                        assert_eq!(member.key, key.as_str());
                        let at = member.key_span;
                        let token = &text[at.offset as usize..(at.offset + at.len) as usize];
                        assert!(token.starts_with('"') && token.ends_with('"'), "{token}");
                        open.push((member.value, value));
                    }
                }
                SpanKind::Array => {
                    let array = value.as_array().expect("an array node of an array");
                    assert_eq!(node.elements().count(), array.len());
                    open.extend(node.elements().zip(array.iter()));
                }
                SpanKind::Scalar => assert_eq!(node.len(), 0),
            }
        }
    }
    assert!(checked > 5_000, "{checked}");
}

#[test]
fn the_tree_holds_the_copies_the_rule_for_repeated_keys_says() {
    let text = r#"{"a":1,"b":2,"a":3,"c":{"d":1,"d":2}}"#;
    let key_spans = |winner| {
        let parsed = parse(text, Options::winner(winner)).unwrap();
        let members: Vec<_> = parsed
            .spans
            .root()
            .members()
            .map(|member| (member.key.into_owned(), member.value.span().offset))
            .collect();
        members
    };
    let at = |needle: &str| u32::try_from(text.find(needle).unwrap()).unwrap();
    assert_eq!(
        key_spans(Winner::Last),
        [
            ("b".into(), at("2,")),
            ("a".into(), at("3")),
            ("c".into(), at("{\"d"))
        ]
    );
    assert_eq!(
        key_spans(Winner::First),
        [
            ("a".into(), at("1")),
            ("b".into(), at("2,")),
            ("c".into(), at("{\"d"))
        ]
    );
    let all = key_spans(Winner::Keep);
    assert_eq!(
        all.iter().map(|(key, _)| key.as_str()).collect::<String>(),
        "abac"
    );
    // The last copy is what a member lookup finds, as `span_at` finds it.
    let kept = parse(text, Options::winner(Winner::Keep)).unwrap();
    assert_eq!(
        kept.spans.root().member("a").unwrap().span().offset,
        at("3")
    );
    assert_eq!(
        kept.spans
            .root()
            .member("c")
            .unwrap()
            .member("d")
            .unwrap()
            .span()
            .offset,
        at("2}")
    );
}

// ---------------------------------------------------------------------------------------------
// The numbers a reader is told of
// ---------------------------------------------------------------------------------------------

#[test]
fn the_numbers_the_value_does_not_hold_as_written_are_noted_with_their_token() {
    let text = r#"{"big":18446744073709551616,"inf":1e999,"neg":-1e999,"wide":[-123456789012345678901234567890,
        -0, -0.0, 0, 0.0, 1.5, 12345678901234567890], "huge":1e400, "copy":{"x":1e999}, "copy":{"y":-0}}"#;
    let parsed = parse(text, Options::winner(Winner::Last)).unwrap();
    let noted: Vec<(String, NumberKind, String)> = parsed
        .notes
        .iter()
        .map(|note| {
            let token =
                &text[note.span.offset as usize..(note.span.offset + note.span.len) as usize];
            (note.path.to_string(), note.kind, token.to_owned())
        })
        .collect();
    let wide =
        |path: &str, token: &str| (path.to_owned(), NumberKind::WideInteger, token.to_owned());
    let beyond =
        |path: &str, token: &str| (path.to_owned(), NumberKind::BeyondDouble, token.to_owned());
    let zero =
        |path: &str, token: &str| (path.to_owned(), NumberKind::NegativeZero, token.to_owned());
    assert_eq!(
        noted,
        [
            wide("big", "18446744073709551616"),
            beyond("inf", "1e999"),
            beyond("neg", "-1e999"),
            wide("wide/0", "-123456789012345678901234567890"),
            zero("wide/1", "-0"),
            zero("wide/2", "-0.0"),
            beyond("huge", "1e400"),
            zero("copy/y", "-0"),
        ]
    );
    // The value holds infinities, the double of a wide integer, `-0` as
    // the integer 0 and `-0.0` as a float.
    let wide_value = parsed
        .value
        .as_object()
        .unwrap()
        .get("wide")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(wide_value.get(1).unwrap().as_i64(), Some(0));
    assert!(
        wide_value
            .get(2)
            .unwrap()
            .as_number()
            .unwrap()
            .as_f64()
            .is_sign_negative()
    );
    let inf = parsed
        .value
        .as_object()
        .unwrap()
        .get("inf")
        .unwrap()
        .as_number()
        .unwrap();
    assert!(inf.as_f64().is_infinite());
    assert_eq!(
        parsed.spans.root().member("inf").unwrap().number(),
        Some(NumberKind::BeyondDouble)
    );
    // A text with none of them has no note.
    assert!(
        parse(r#"{"a":[1,2.5,-3,1e300]}"#, Options::default())
            .unwrap()
            .notes
            .is_empty()
    );
}

// ---------------------------------------------------------------------------------------------
// Faults
// ---------------------------------------------------------------------------------------------

#[test]
fn a_fault_is_at_file_offsets_when_the_text_is_a_slice_of_a_file() {
    let slice = JsonSlice {
        text: "[1, ?]",
        offset: 100,
    };
    let fault = parse_slice(slice, Options::default()).unwrap_err();
    assert_eq!((fault.span.offset, fault.span.len), (104, 1));
    let plain = parse(slice.text, Options::default()).unwrap_err();
    assert_eq!((plain.span.offset, plain.span.len), (4, 1));
    assert!(!fault.is_end_of_input());
    assert!(
        parse("[1,", Options::default())
            .unwrap_err()
            .is_end_of_input()
    );
}

#[test]
fn the_faults_of_parse_are_the_faults_of_the_parser() {
    use bedrock_addon_json::parse::FaultKind;
    let kind = |text: &str| parse(text, Options::default()).unwrap_err().kind;
    assert!(matches!(kind("[1 2]"), FaultKind::UnexpectedToken { .. }));
    assert!(matches!(
        kind("?"),
        FaultKind::UnexpectedChar { ch: '?', .. }
    ));
    assert!(matches!(kind("[1"), FaultKind::UnexpectedEof { .. }));
    assert!(matches!(kind("\"\\ud800\""), FaultKind::InvalidUtf8));
    assert!(matches!(
        kind("\"\\q\""),
        FaultKind::UnexpectedChar { ch: 'q', .. }
    ));
}

// ---------------------------------------------------------------------------------------------
// Cost
// ---------------------------------------------------------------------------------------------

/// A document 120 levels deep with `n` numbers in the innermost array and, at each level, a
/// sibling member: the shape on which finding a path costs the text for each level.
fn deep_document(n: usize) -> String {
    let levels = 120;
    let numbers: String = (0..n).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    let mut text = format!("[{numbers}]");
    for level in 0..levels {
        text = format!("{{\"level{level}\":{text},\"sibling\":{level}}}");
    }
    text
}

fn deepest_path() -> JsonPath {
    let mut path = JsonPath::new();
    for level in (0..120).rev() {
        path.push(&format!("level{level}"));
    }
    path.push_index(0);
    path
}

/// One pass: the parser makes no call of itself, so a text of the greatest depth is read on a
/// thread with a small stack.
#[test]
fn a_text_of_the_greatest_depth_is_read_on_a_small_stack() {
    let text = deep_document(10);
    std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(move || {
            let parsed = parse(&text, Options::winner(Winner::Last)).unwrap();
            assert_eq!(parsed.notes.len(), 0);
            parsed.spans.at(&deepest_path()).unwrap();
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn elements_of_lists_the_values_of_an_array_with_their_offsets() {
    let text = r#"[1, "two", {"three": 3} /* c */, [4], ]"#;
    let elements = bedrock_addon_json::parse::elements_of(JsonSlice::new(text)).unwrap();
    let seen: Vec<_> = elements.iter().map(|e| (e.text, e.offset)).collect();
    assert_eq!(
        seen,
        [
            ("1", 1),
            (r#""two""#, 4),
            (r#"{"three": 3}"#, 11),
            ("[4]", 33)
        ]
    );
    for text in ["{}", "1", "[1,", ""] {
        assert!(
            bedrock_addon_json::parse::elements_of(JsonSlice::new(text)).is_none(),
            "{text}"
        );
    }
}
