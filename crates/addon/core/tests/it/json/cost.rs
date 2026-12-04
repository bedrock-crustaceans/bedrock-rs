//! The cost of the text reader and its helpers (`bedrock_addon_json`): linear in the length of
//! the text. These tests of the JSON crate stay in core, which owns the `test-cost` measure.

use std::borrow::Cow;
use std::fmt::Write as _;

use bedrock_addon_core::schema::read_value;
use bedrock_addon_core::test_cost::{self as cost, assert_linear_at};
use bedrock_addon_json::parse::{Options, parse, parse_bytes};
use bedrock_addon_json::{JsonPath, first_wins, scan};

/// A document of `n` numbers inside 120 levels of nesting.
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

#[test]
fn parsing_a_deeply_nested_document_costs_what_its_length_costs() {
    cost::assert_linear_at(
        "parse of a document 120 levels deep",
        20_000,
        deep_document,
        |text| {
            let parsed = parse(text, Options::default()).unwrap();
            assert!(parsed.value.is_object());
            parsed.spans.at(&deepest_path()).unwrap()
        },
    );
}

#[test]
fn first_wins_is_linear() {
    let input = |n: usize| {
        // Every key twice, at two levels, with escaped keys among them.
        let mut text = String::from("{\"o\": {");
        for index in 0..n {
            let comma = if index == 0 { "" } else { ", " };
            write!(
                text,
                "{comma}\"k{index}\": [1, {{\"a\": 1, \"a\": 2}}], \"k{}\": \"k{index}\", \"e\\\\{index}\": 0",
                index / 2
            )
            .unwrap();
        }
        text.push_str("}}");
        text
    };
    assert_linear_at(
        "first_wins, 3 n members, n written twice",
        40_000,
        input,
        |text| {
            let clean = first_wins(text);
            assert!(matches!(clean, Cow::Owned(_)));
            assert_eq!(clean.len(), text.len());
        },
    );
}

/// A document of about `megabytes` MB: members with escapes, text outside ASCII, comments,
/// nesting and numbers.
fn large_document(megabytes: usize) -> String {
    let member = "  \"minecraft:entry_NNNNNNNN\": { \"text\": \"caf\\u00e9 \\\"é\\\" \\n\\t€ 😀 \
                  C:\\\\path\\/x\", \"list\": [1, 2.5, -3e2, true, null, \"a\\\\b\"] }, // note \
                  \\q \"\n";
    let mut text = String::with_capacity(megabytes * 1_050_000);
    text.push_str("{\n");
    let mut index = 0u32;
    while text.len() < megabytes * 1_000_000 {
        text.push_str(&member.replace("NNNNNNNN", &format!("{index:08}")));
        index += 1;
    }
    text.push_str("  \"last\": 0\n}\n");
    text
}

/// The scan of a 5 MB document against one of 20 MB, by the crate's one protocol: four
/// times the text takes about four times the time (a quadratic scan takes sixteen times).
#[test]
fn the_scan_of_a_five_megabyte_document_is_linear() {
    cost::assert_linear_at("the scan, megabytes", 5, large_document, |text| {
        assert!(text.len() >= 5_000_000);
        scan(text.as_bytes(), true).unwrap().root_end.unwrap()
    });
}

/// Bytes that are not UTF-8 are read in linear time too: `parse_bytes` does not validate
/// the rest of a string for each of its characters.
#[test]
fn a_long_string_in_bytes_that_are_not_utf8_is_read_in_linear_time() {
    let document = |characters: usize| {
        let mut bytes = b"/* \xff */ [\"\\n".to_vec();
        bytes.extend("é".repeat(characters).as_bytes());
        bytes.extend(b"\"]");
        (bytes, characters)
    };
    cost::assert_linear_at(
        "a string in bytes that are not UTF-8, characters",
        400_000,
        document,
        |(bytes, characters)| {
            let value = parse_bytes(bytes, Options::default()).unwrap();
            let strings: Vec<String> = read_value(&value).unwrap();
            assert_eq!(strings[0].len(), 2 * characters + 1);
        },
    );
}
