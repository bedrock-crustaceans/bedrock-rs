//! The span of a value by its path (`Spans::at`).

use bedrock_addon_json::{JsonPath, JsonSlice, Span};

fn path(steps: &[&str]) -> JsonPath {
    let mut path = JsonPath::new();
    for step in steps {
        match step.parse::<usize>() {
            Ok(index) if !step.starts_with('k') => path.push_index(index),
            _ => path.push(step),
        }
    }
    path
}

/// The text a span covers.
fn covered(text: &str, span: Span) -> &str {
    &text[span.offset as usize..(span.offset + span.len) as usize]
}

#[test]
fn span_at_is_the_span_of_the_value_a_path_names() {
    let span_at = |slice: JsonSlice<'_>, path: &JsonPath| {
        bedrock_addon_json::parse::parse_slice(slice, bedrock_addon_json::parse::Options::default())
            .ok()?
            .spans
            .at(path)
    };
    let text = "{\"a\": [1, {\"b\\n\": \"x y\" /* c */ }, [ ] ], \"a2\": 1e999, \"\": null}";
    let file = format!("\u{feff}{text}");
    let slice = JsonSlice {
        text: &file[3..],
        offset: 3,
    };
    let at = |steps: &[&str]| span_at(slice, &path(steps)).map(|span| covered(&file, span));
    assert_eq!(at(&[]), Some(text));
    assert_eq!(at(&["a", "0"]), Some("1"));
    assert_eq!(at(&["a", "1", "b\n"]), Some("\"x y\""));
    assert_eq!(at(&["a", "2"]), Some("[ ]"));
    assert_eq!(at(&["a2"]), Some("1e999"));
    assert_eq!(at(&[""]), Some("null"));
    // A step that is not there.
    assert_eq!(at(&["a", "3"]), None);
    assert_eq!(at(&["b"]), None);
    assert_eq!(at(&["a", "0", "x"]), None);
    assert_eq!(at(&["a2", "0"]), None);
    assert_eq!(span_at(slice, &path(&["a", "0"])).unwrap().offset, 3 + 7);
    // A key written twice: the last, the one the readers keep.
    let twice = r#"{"k": 1, "k": [2, 3]}"#;
    let span = span_at(JsonSlice::new(twice), &path(&["k"])).unwrap();
    assert_eq!(covered(twice, span), "[2, 3]");
    let span = span_at(JsonSlice::new(twice), &path(&["k", "1"])).unwrap();
    assert_eq!(covered(twice, span), "3");
}
