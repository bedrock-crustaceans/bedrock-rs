//! The kit's own rules, and four real readers written in its terms: each a translation of a
//! family's private reader, held to the findings that reader tells on the same fixtures
//! (captured from the family's reader as it is on main, before any family moves onto the kit).

mod crafting_catalog;
mod ddui;
mod pack_settings;
mod particle;

use super::*;
use crate::diagnostic::Severity;
use crate::diagnostic::codes as core_codes;
use crate::versioning::MemberFailure;
use bedrock_addon_json::{IsIntRule, WideInt};

/// A finding as the oracle captures were written: severity, path, code, span, kept. The code
/// is the code's `Debug` name, as the captures hold it.
fn rendered(found: &Diagnostics) -> Vec<String> {
    found
        .iter()
        .map(|f| {
            format!(
                "{:?}|{}|{}|{:?}|{}",
                f.severity,
                f.location.json_path,
                crate::diagnostic::testing::shown(f),
                f.location.span.map(|s| (s.offset, s.len)),
                f.kept
            )
        })
        .collect()
}

/// The untyped value of `text`.
fn value(text: &str) -> Value {
    bedrock_addon_json::from_str_jsonc(text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// Runs `read` on each fixture and requires what the family's reader gave: whether the value
/// was read, and every finding in order.
#[track_caller]
fn assert_reads_as(
    fixtures: &[&str],
    expected: &[(bool, &[&str])],
    read: impl Fn(&str, &mut Diagnostics) -> bool,
) {
    assert_eq!(
        fixtures.len(),
        expected.len(),
        "one expectation per fixture"
    );
    for (text, (loaded, findings)) in fixtures.iter().zip(expected) {
        let mut found = Diagnostics::default();
        let read = read(text, &mut found);
        assert_eq!(rendered(&found), *findings, "{text}");
        assert_eq!(read, *loaded, "{text}");
    }
}

const TOKEN: Coercing = Coercing::new(IsIntRule::Token, WideInt::LowWord);
const INTEGRAL: Coercing = Coercing::new(IsIntRule::Integral, WideInt::LowWord);

fn at(keys: &[&str]) -> JsonPath {
    JsonPath::of_keys(keys)
}

#[test]
fn a_member_written_null_is_absent_only_under_the_absent_null_rule() {
    let json = value(r#"{"a": null}"#);
    let root = Node::new(&json, JsonPath::new());
    for (reading, absent) in [
        (Reading::NULL_ABSENT, true),
        (Reading::DOCUMENT, false),
        (Reading::OWN, false),
    ] {
        let mut found = Diagnostics::default();
        let mut read = Read::new(reading, &mut found);
        let members = read.object(&root).expect("an object");
        assert_eq!(read.opt(&members, "a").is_none(), absent, "{reading:?}");
        assert_eq!(
            read.required(&members, "a").is_none(),
            absent,
            "{reading:?}"
        );
        assert!(read.opt(&members, "b").is_none());
        // NULL_ABSENT refuses a failed member: the missing member is an error.
        let expected: &[&str] = if absent {
            &["Error|a|core/missing_required_field|None|false"]
        } else {
            &[]
        };
        assert_eq!(rendered(&found), expected, "{reading:?}");
    }
}

#[test]
fn a_failed_read_is_an_error_that_fails_the_owner_unless_the_member_takes_its_default() {
    let json = value(r#"{"a": 1}"#);
    let root = Node::new(&json, at(&["p"]));
    for (failure, severity) in [
        (MemberFailure::Refuse, "Error"),
        (MemberFailure::DefaultAndTell, "Info"),
    ] {
        let mut found = Diagnostics::default();
        let mut read = Read::new(
            Reading::DOCUMENT.with_on_member_failure(failure),
            &mut found,
        );
        let members = read.object(&root).expect("an object");
        let a = read.required(&members, "a").expect("written");
        assert_eq!(read.string(&a), None);
        assert!(read.required(&members, "b").is_none());
        assert_eq!(read.failed(), severity == "Error");
        assert_eq!(
            rendered(&found),
            [
                format!("{severity}|p/a|core/invalid_type|None|false"),
                format!("{severity}|p/b|core/missing_required_field|None|false"),
            ]
        );
    }
}

#[test]
fn an_unknown_member_is_told_under_its_disposition_at_the_mask_s_severity() {
    let json = value(r#"{"known": 1, "x": 2, "y": [3]}"#);
    let root = Node::new(&json, JsonPath::new());
    for (disposition, code) in [
        (UnknownRule::Keep, "core/unrecognized_field"),
        (UnknownRule::NotKept, "core/member_not_kept"),
        (UnknownRule::Reject, "core/dropped_field"),
        (UnknownRule::Ignore, "core/ignored_member"),
        (UnknownRule::Component, "core/unrecognized_component"),
    ] {
        for (mask, severity) in [(Severity::Error, "Error"), (Severity::Warning, "Warning")] {
            let mut found = Diagnostics::default();
            let mut read = Read::new(Reading::DOCUMENT.with_unknown(mask), &mut found);
            let members = read.object(&root).expect("an object");
            let kept = read.unknown(&members, &["known"], disposition);
            let names: Vec<&str> = kept.iter().map(|(key, _)| *key).collect();
            let expected: &[&str] = if disposition == UnknownRule::Keep {
                &["x", "y"]
            } else {
                &[]
            };
            assert_eq!(names, expected);
            assert_eq!(
                rendered(&found),
                [
                    format!("{severity}|x|{code}|None|false"),
                    format!("{severity}|y|{code}|None|false"),
                ]
            );
        }
    }
    // A reader the game runs in silence tells them as information.
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::OWN, &mut found).unknown_severity(Severity::Info);
    let members = read.object(&root).expect("an object");
    read.unknown(&members, &["known", "y"], UnknownRule::Keep);
    assert_eq!(
        rendered(&found),
        ["Info|x|core/unrecognized_field|None|false"]
    );
}

#[test]
fn texts_word_the_kit_s_findings_as_a_family_s_game_does() {
    let json = value(r#"{"a": 1, "z": 0}"#);
    let root = Node::new(&json, JsonPath::new());
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found).texts(Texts {
        missing: Some(crate::diagnostic::cereal::MISSING_REQUIRED_FIELD_TEXT),
        unknown: Some(crate::diagnostic::cereal::MEMBER_NOT_IN_SCHEMA_TEXT),
        unknown_code: None,
        wrong_kind: None,
        ..Texts::CODES
    });
    let members = read.object(&root).expect("an object");
    read.unknown(&members, &["a"], UnknownRule::Keep);
    read.required(&members, "b");
    assert_eq!(
        rendered(&found),
        [
            r#"Error|z|core/unrecognized_field_worded ["this member was found in the input, but is not present in the Schema"]|None|false"#,
            r#"Error|b|core/missing_required_field_worded ["missing required field"]|None|false"#,
        ]
    );
}

/// The wording of a wrong type by the path it is told at.
fn by_place(path: &JsonPath) -> crate::diagnostic::Code {
    let allowed = if path.len() == 1 { "object" } else { "string" };
    crate::diagnostic::cereal::unknown_child_option(allowed)
}

#[test]
fn a_wrong_type_is_worded_by_where_it_is_told() {
    let json = value(r#"{"a": 1, "b": null}"#);
    let root = Node::new(&json, JsonPath::new());
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found).texts(Texts {
        wrong_at: Some(WrongAt(by_place)),
        ..Texts::CODES
    });
    let members = read.object(&root).expect("an object");
    let a = read.required(&members, "a").expect("written");
    assert!(read.string(&a).is_none());
    let nested = value("[1]");
    assert!(read.object(&Node::new(&nested, at(&["a", "b"]))).is_none());
    assert!(read.object(&Node::new(&nested, at(&["c"]))).is_none());
    assert_eq!(
        rendered(&found),
        [
            r#"Error|a|core/unknown_child_option ["object"]|None|false"#,
            r#"Error|a/b|core/unknown_child_option ["string"]|None|false"#,
            r#"Error|c|core/unknown_child_option ["object"]|None|false"#,
        ]
    );
}

#[test]
fn a_missing_member_is_told_at_the_object_where_the_texts_say() {
    let json = value(r#"{"a": 1}"#);
    let root = Node::new(&json, at(&["root"]));
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found);
    let members = read.object(&root).expect("an object");
    read.required(&members, "b");
    let mut read = Read::new(Reading::DOCUMENT, &mut found).texts(Texts {
        missing_named: Some(&core_codes::REQUIRED_CHILD),
        missing_in_object: true,
        ..Texts::CODES
    });
    read.required(&members, "c");
    assert_eq!(
        rendered(&found),
        [
            "Error|root/b|core/missing_required_field|None|false",
            "Error|root|core/required_child [\"c\"]|None|false",
        ]
    );
}

#[test]
fn an_unknown_member_is_told_under_the_code_the_texts_name() {
    let json = value(r#"{"a": 1, "z": 0}"#);
    let root = Node::new(&json, JsonPath::new());
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found).texts(Texts {
        unknown_code: Some(&core_codes::MEMBER_NOT_IN_SCHEMA),
        ..Texts::CODES
    });
    let members = read.object(&root).expect("an object");
    read.unknown(&members, &["a"], UnknownRule::Keep);
    // Only the member the struct keeps or reports is cereal's line; a rejected one is its own.
    read.unknown_by_rule(
        &members.get("a").expect("written"),
        crate::schema::UnknownRule::Reject,
    );
    read.finish();
    assert_eq!(
        rendered(&found),
        [
            "Error|z|core/member_not_in_schema|None|false",
            "Error|a|core/dropped_field|None|false",
        ]
    );
}

#[test]
fn findings_span_the_text_of_their_value_when_the_node_has_it() {
    let text = r#"{"list": [1, {"deep": "x"}], "flag": 0}"#;
    let json = value(text);
    let parsed = bedrock_addon_json::parse::parse_slice(
        JsonSlice { text, offset: 100 },
        bedrock_addon_json::parse::Options::default(),
    )
    .unwrap();
    let root = Node::parsed(&parsed, at(&["root"]));
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found);
    let members = read.object(&root).expect("an object");
    let list = read.required(&members, "list").expect("written");
    let elements = read.array(&list).expect("an array");
    assert_eq!(elements.len(), 2);
    let inner = elements.element(1).expect("two elements");
    let inner = read.object(&inner).expect("an object");
    let deep = read.required(&inner, "deep").expect("written");
    assert_eq!(read.bool(&deep), None);
    read.required(&inner, "missing");
    let flag = read.required(&members, "flag").expect("written");
    assert_eq!(read.bool(&flag), None);
    assert_eq!(
        rendered(&found),
        [
            "Error|root/list/1/deep|core/invalid_type|Some((122, 3))|false",
            "Error|root/list/1/missing|core/missing_required_field|Some((113, 13))|false",
            "Error|root/flag|core/invalid_type|Some((137, 1))|false",
        ]
    );
    // Without the text, the same findings carry no span.
    let bare = Node::new(&json, at(&["root"]));
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found);
    let members = read.object(&bare).expect("an object");
    let flag = read.required(&members, "flag").expect("written");
    assert_eq!(flag.span(), None);
    read.bool(&flag);
    assert_eq!(
        rendered(&found),
        ["Error|root/flag|core/invalid_type|None|false"]
    );
}

#[test]
fn a_parsed_node_spans_the_text_of_its_value_as_a_node_with_the_text_does() {
    let text = r#"{"list": [1, {"deep": "x"}], "flag": 0}"#;
    let parsed = bedrock_addon_json::parse::parse_slice(
        JsonSlice { text, offset: 100 },
        bedrock_addon_json::parse::Options::default(),
    )
    .expect("a document");
    let root = Node::parsed(&parsed, at(&["root"]));
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found);
    let members = read.object(&root).expect("an object");
    let list = read.required(&members, "list").expect("written");
    let inner = read
        .array(&list)
        .expect("an array")
        .element(1)
        .expect("two");
    let inner = read.object(&inner).expect("an object");
    let deep = read.required(&inner, "deep").expect("written");
    assert_eq!(read.bool(&deep), None);
    read.required(&inner, "missing");
    let flag = read.required(&members, "flag").expect("written");
    assert_eq!(read.bool(&flag), None);
    assert_eq!(
        rendered(&found),
        [
            "Error|root/list/1/deep|core/invalid_type|Some((122, 3))|false",
            "Error|root/list/1/missing|core/missing_required_field|Some((113, 13))|false",
            "Error|root/flag|core/invalid_type|Some((137, 1))|false",
        ]
    );
}

/// Every node below `a`, by the member and the element lookups and by the iterations, must span
/// the text of its value at its file offset: the text read again is the node's value, and the
/// lookup by key gives the node the iteration gives.
/// `values`: the document repeats no key whose copies merge, so a node's text holds its value.
fn assert_spans_are_texts(a: &Node<'_>, file: &str, offset: usize, values: bool) {
    // A member that a repeated key merged into its first copy has no text of its own.
    let (Some(slice), Some(span)) = (a.text(), a.span()) else {
        assert!(
            !values && a.span().is_none(),
            "{} has no text in {file}",
            a.path()
        );
        return;
    };
    assert_eq!(
        slice.offset,
        span.offset as usize,
        "offset of {} in {file}",
        a.path()
    );
    let start = slice.offset - offset;
    assert_eq!(
        &file[start..start + span.len as usize],
        slice.text,
        "text of {}",
        a.path()
    );
    let again = bedrock_addon_json::parse::parse_slice(
        slice,
        bedrock_addon_json::parse::Options::default(),
    )
    .expect("its text");
    if values {
        assert_eq!(&again.value, a.value(), "value of {} in {file}", a.path());
    }
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found);
    if a.value().is_object() {
        let members = read.object(a).expect("object");
        for (key, node) in members.iter() {
            assert_spans_are_texts(&node, file, offset, values);
            let got = members.get(key).expect("written");
            assert_eq!(got.span(), node.span(), "{file}");
        }
    } else if a.value().is_array() {
        for node in read.array(a).expect("array").iter() {
            assert_spans_are_texts(&node, file, offset, values);
        }
    }
}

#[test]
fn every_node_of_a_parse_spans_the_text_of_its_value() {
    let many = format!(
        "{{{}}}",
        (0..70)
            .map(|i| format!("\"k{i}\": [{i}, \"v\"]"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let texts = [
        r#"{"a": 1}"#.to_string(),
        "  \n// a comment\n{ \"a\" : [1 , 2,\t{\"b\":null,} ] /* c */ , \"z\": \"s\\u00e9\" }  "
            .to_string(),
        r#"{"esc\"aped": 1, "uni\u00e9": [[], {}], "": {"": 0}}"#.to_string(),
        // A key written twice: the last copy's text.
        r#"{"a": 1, "b": {"x": 1}, "a": [2, 3], "b": {"y": 2}}"#.to_string(),
        "[1, 2.5e3, -0, \"s\", true, null, [[]], {\"k\": {}}]".to_string(),
        "5".to_string(),
        many,
    ];
    for text in &texts {
        let json = value(text);
        let parsed = bedrock_addon_json::parse::parse_slice(
            JsonSlice { text, offset: 40 },
            bedrock_addon_json::parse::Options::default(),
        )
        .expect("a document");
        assert_eq!(parsed.value, json, "{text}");
        let root = Node::parsed(&parsed, at(&["r"]));
        let last = bedrock_addon_json::Winner::LastInPlace;
        let values = bedrock_addon_json::parse::parse(
            text,
            bedrock_addon_json::parse::Options::winner(last),
        )
        .is_ok_and(|unmerged| unmerged.value == json);
        assert_spans_are_texts(&root, text, 40, values);
    }
}

#[test]
fn the_members_of_a_wide_parsed_object_are_found_for_the_cost_of_their_keys() {
    crate::test_cost::assert_linear_at(
        "every member of a parsed object, by iteration and by key",
        4_000,
        |n| {
            let text = format!(
                "{{{}}}",
                (0..n)
                    .map(|i| format!("\"key_{i}\": {i}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            (n, text)
        },
        |(n, text)| {
            let parsed = bedrock_addon_json::parse::parse(
                text,
                bedrock_addon_json::parse::Options::default(),
            )
            .expect("a document");
            let root = Node::parsed(&parsed, JsonPath::new());
            let mut found = Diagnostics::default();
            let mut read = Read::new(Reading::DOCUMENT, &mut found);
            let members = read.object(&root).expect("an object");
            let by_iteration: u32 = members
                .iter()
                .filter_map(|(_, node)| node.span())
                .map(|s| s.len)
                .sum();
            let by_key: u32 = (0..*n)
                .filter_map(|i| members.get(&format!("key_{i}")))
                .filter_map(|node| node.span())
                .map(|s| s.len)
                .sum();
            assert_eq!(by_iteration, by_key);
        },
    );
}

#[test]
fn a_strict_reading_takes_a_scalar_of_its_own_kind_alone() {
    let json = value(r#"[true, "s", 2, 2.0, 2.5, 4294967296, null]"#);
    let root = Node::new(&json, JsonPath::new());
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found);
    let elements = read.array(&root).expect("an array");
    let nodes: Vec<Node<'_>> = elements.iter().collect();
    let bools: Vec<_> = nodes.iter().map(|n| read.bool(n)).collect();
    let strings: Vec<_> = nodes.iter().map(|n| read.string(n)).collect();
    let numbers: Vec<_> = nodes.iter().map(|n| read.number(n)).collect();
    let token: Vec<_> = nodes.iter().map(|n| read.int(n, TOKEN)).collect();
    let integral: Vec<_> = nodes.iter().map(|n| read.int(n, INTEGRAL)).collect();
    assert_eq!(bools, [Some(true), None, None, None, None, None, None]);
    assert_eq!(strings, [None, Some("s"), None, None, None, None, None]);
    assert_eq!(
        numbers,
        [
            None,
            None,
            Some(2.0),
            Some(2.0),
            Some(2.5),
            Some(4_294_967_296.0),
            None
        ]
    );
    assert_eq!(token, [None, None, Some(2), None, None, None, None]);
    assert_eq!(integral, [None, None, Some(2), Some(2), None, None, None]);
    // Every refusal is a wrong type at the element: 6 + 6 + 3 + 6 + 5.
    assert_eq!(found.len(), 26);
    assert!(found.iter().all(|f| f.is(&core_codes::INVALID_TYPE)));
}

#[test]
fn a_non_strict_read_tells_each_scalar_it_takes_as_the_other_json_type() {
    use crate::read::Declared;
    let text = r#"[2, 0, true, false, 2.5, 1, "x"]"#;
    let parsed = bedrock_addon_json::parse::parse_slice(
        JsonSlice::new(text),
        bedrock_addon_json::parse::Options::default(),
    )
    .unwrap();
    let root = Node::parsed(&parsed, JsonPath::new());
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found).non_strict("read as the bound type");
    let elements = read.array(&root).expect("an array");
    let nodes: Vec<Node<'_>> = elements.iter().collect();
    // Bool members: a number is `!= 0`; a bool is itself and says nothing.
    let bools: Vec<_> = nodes
        .iter()
        .take(4)
        .map(|n| read.scalar(n, Declared::Bool))
        .collect();
    // Number members: a bool is 1 or 0, a number is itself and says nothing.
    let number = Declared::Float { bits: 32 };
    let numbers: Vec<_> = nodes[2..]
        .iter()
        .map(|n| read.scalar(n, number).and_then(|scalar| scalar.real()))
        .collect();
    assert_eq!(
        bools,
        [
            Some(Scalar::Bool(true)),
            Some(Scalar::Bool(false)),
            Some(Scalar::Bool(true)),
            Some(Scalar::Bool(false))
        ]
    );
    assert_eq!(numbers, [Some(1.0), Some(0.0), Some(2.5), Some(1.0), None]);
    // Told at the two numbers read as bools, the two bools read as numbers, spanning each.
    assert_eq!(
        rendered(&found),
        [
            "Info|0|core/value_rewritten|Some((1, 1))|false",
            "Info|1|core/value_rewritten|Some((4, 1))|false",
            "Info|2|core/value_rewritten|Some((7, 4))|false",
            "Info|3|core/value_rewritten|Some((13, 5))|false",
            "Error|6|core/invalid_type|Some((28, 3))|false",
        ]
    );
    // Without it the same read tells nothing of a respelling.
    let mut quiet = Diagnostics::default();
    let mut read = Read::new(Reading::OWN.with_scalars(Scalars::NonStrict), &mut quiet);
    assert_eq!(
        read.scalar(&nodes[0], Declared::Bool),
        Some(Scalar::Bool(true))
    );
    assert!(quiet.is_empty());
}

#[test]
fn a_value_of_another_shape_is_a_wrong_type_at_it() {
    let json = value(r#"{"o": [], "a": {}}"#);
    let root = Node::new(&json, JsonPath::new());
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found);
    let members = read.object(&root).expect("an object");
    let o = read.required(&members, "o").expect("written");
    let a = read.required(&members, "a").expect("written");
    assert!(read.object(&o).is_none());
    assert!(read.array(&a).is_none());
    assert_eq!(
        rendered(&found),
        [
            "Error|o|core/invalid_type|None|false",
            "Error|a|core/invalid_type|None|false",
        ]
    );
}

#[test]
fn members_are_walked_in_file_order_and_got_without_a_word() {
    let json = value(r#"{"b": 1, "a": null, "c": 3}"#);
    let root = Node::new(&json, at(&["r"]));
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::NULL_ABSENT, &mut found);
    let members = read.object(&root).expect("an object");
    let walked: Vec<(&str, String)> = members
        .iter()
        .map(|(key, node)| (key, node.path().to_string()))
        .collect();
    assert_eq!(
        walked,
        [
            ("b", "r/b".to_owned()),
            ("a", "r/a".to_owned()),
            ("c", "r/c".to_owned())
        ]
    );
    // `get` is the member as written, `null` included; `opt` applies the null rule.
    assert!(members.get("a").is_some_and(|a| a.value().is_null()));
    assert!(read.opt(&members, "a").is_none());
    assert!(members.contains("a") && !members.contains("z"));
    assert_eq!((members.len(), members.is_empty()), (3, false));
    read.unknown_member(&members.get("c").expect("written"), UnknownRule::NotKept);
    assert_eq!(
        rendered(&found),
        ["Warning|r/c|core/member_not_kept|None|false"]
    );
}

#[test]
fn a_finding_pushed_as_it_is_counts_toward_the_failure_only_when_it_rejects() {
    let mut found = Diagnostics::default();
    let mut read = Read::new(Reading::DOCUMENT, &mut found);
    read.push(Diagnostic::of(&core_codes::INVALID_VALUE).severity(Severity::Info));
    assert!(!read.failed());
    read.push(Diagnostic::of(&core_codes::INVALID_VALUE).into_kept());
    assert!(!read.failed());
    read.push(Diagnostic::of(&core_codes::INVALID_VALUE));
    assert!(read.failed());
    assert_eq!(read.reading(), Reading::DOCUMENT);
    assert_eq!(found.len(), 3);
}

#[test]
fn a_read_that_withholds_spans_tells_every_finding_without_one() {
    let text = r#"{"a": 1, "b": null, "c": [true]}"#;
    let parsed =
        bedrock_addon_json::parse::parse(text, bedrock_addon_json::parse::Options::default())
            .unwrap();
    let root = Node::parsed(&parsed, JsonPath::new());
    let read_all = |spans: SpanRule, found: &mut Diagnostics| {
        let profile = Profile::EVERY_FAILURE
            .with_passes(Passes::AfterRead)
            .with_spans(spans);
        let mut read = Read::new(Reading::NULL_ABSENT, found).profile(profile);
        let members = read.object(&root).expect("an object");
        let a = read.required(&members, "a").expect("written");
        assert_eq!(read.string(&a), None);
        // An unknown member: a finding of the pass after the read.
        let b = members.get("b").expect("written");
        read.unknown_by_rule(&b, UnknownRule::Report);
        // A finding of a fork, taken into the read.
        let c = read.required(&members, "c").expect("written");
        let mut attempt = read.fork();
        assert_eq!(attempt.string(&c), None);
        read.commit(attempt);
        read.finish();
    };
    let mut spanned = Diagnostics::default();
    read_all(SpanRule::Told, &mut spanned);
    assert_eq!(spanned.len(), 3);
    assert!(
        spanned.iter().all(|f| f.location.span.is_some()),
        "{spanned:?}"
    );
    let mut withheld = Diagnostics::default();
    read_all(SpanRule::Withheld, &mut withheld);
    // The same findings, in the same order, none of them spanned.
    let unspanned: Vec<String> = spanned
        .iter()
        .map(|f| format!("{:?}|{}|{}", f.severity, f.location.json_path, f.code.id()))
        .collect();
    let told: Vec<String> = withheld
        .iter()
        .map(|f| format!("{:?}|{}|{}", f.severity, f.location.json_path, f.code.id()))
        .collect();
    assert_eq!(told, unspanned);
    assert!(
        withheld.iter().all(|f| f.location.span.is_none()),
        "a withheld read spans no finding: {withheld:?}"
    );
}

#[test]
fn a_read_its_reader_stops_reads_and_tells_nothing_more() {
    let json = value(r#"{"a": "x", "b": "y"}"#);
    let mut found = Diagnostics::default();
    // Every failure told: the profile never stops by itself.
    let mut read = Read::new(Reading::DOCUMENT, &mut found);
    let members = read
        .object(&Node::new(&json, JsonPath::new()))
        .expect("an object");
    let a = members.get("a").expect("written");
    read.error(&a, Code::from(&core_codes::INVALID_VALUE));
    assert!(!read.stopped());
    read.stop();
    assert!(read.stopped(), "stop ends the read");
    let b = members.get("b").expect("written");
    assert_eq!(read.bool(&b), None);
    read.refuse(&b, Code::from(&core_codes::INVALID_VALUE));
    assert_eq!(rendered(&found).len(), 1, "{:?}", rendered(&found));
}
