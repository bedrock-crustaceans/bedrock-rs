//! The cost of the text parser (`bedrock_addon_json::parse`) over a deeply nested document:
//! linear in the length of the text. It stays in core, which owns the `test-cost` measure.

use bedrock_addon_core::test_cost;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::parse::{Options, parse};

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
    test_cost::assert_linear_at(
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
