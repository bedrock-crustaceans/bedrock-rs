//! The spans of findings: offsets into the file as written, also when the document is a slice of
//! a larger text or starts with a byte-order mark.

use bedrock_addon_core::diagnostic::codes;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::versioning::load;
use bedrock_addon_json::JsonSlice;

use crate::versioning::common::TOY_1_2_0;
use crate::versioning::toy::Toy;

/// The span is a file offset when the document is a slice of a larger text.
#[test]
fn the_span_of_content_after_a_sliced_document_is_rebased_to_the_file() {
    let file = format!("    {TOY_1_2_0} tail");
    let outcome = load::<Toy>(
        JsonSlice {
            text: &file[4..],
            offset: 4,
        },
        &LoadContext::detached(),
    );
    let [finding] = outcome.diagnostics.iter().collect::<Vec<_>>()[..] else {
        panic!("one finding: {:?}", outcome.diagnostics);
    };
    assert_eq!(
        finding.code,
        codes::SYNTAX.with(["content after the JSON value is ignored"])
    );
    let span = finding.location.span;
    assert_eq!(span.map(|s| s.offset as usize), file.find("tail"));
}

/// A file that starts with a byte-order mark: read as `json::blank_bom` gives it, every span
/// is an offset into the file as written.
#[test]
fn the_spans_of_a_file_with_a_byte_order_mark_are_of_the_file_as_written() {
    let text = r#"{"format_version": "1.2.0", "minecraft:toy": {"description": {"identifier": "demo:x"}, "components": {"toy:speed": {"value": -1e39}}}}"#;
    let file = [&b"\xEF\xBB\xBF"[..], text.as_bytes(), b" tail"].concat();
    let read = bedrock_addon_json::blank_bom(&file);
    let read = std::str::from_utf8(&read).expect("UTF-8");
    let parsed = bedrock_addon_core::versioning::parse_as_written::<Toy>(
        JsonSlice::new(read),
        &LoadContext::detached(),
    );
    assert!(parsed.value.is_some(), "{:?}", parsed.diagnostics);
    let under: Vec<(&str, &[u8])> = parsed
        .diagnostics
        .iter()
        .filter_map(|finding| {
            let span = finding.location.span?;
            let start = span.offset as usize;
            Some((finding.code.id(), &file[start..start + span.len as usize]))
        })
        .collect();
    assert!(
        under.contains(&("core/invalid_value", &b"-1e39"[..])),
        "{under:?}"
    );
    assert!(under.contains(&("core/syntax", &b"tail"[..])), "{under:?}");
}
