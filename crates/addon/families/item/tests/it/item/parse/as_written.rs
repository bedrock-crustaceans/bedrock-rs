//! `Item::parse_as_written`, the read of a document into the struct its version selects: the
//! input it accepts and refuses as `Item::parse` does.

use bedrock_addon_core::document::{Content, JsonDocument};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_item::Item;

use super::super::common::*;

/// `Item::parse_as_written` of `bytes`.
fn as_written(
    bytes: &[u8],
) -> Result<
    bedrock_addon_core::document::Document<bedrock_addon_family_item::history::ItemHistory>,
    bedrock_addon_core::document::Rejected,
> {
    Item::parse_as_written(
        &PackPath::from_static("items/x.json"),
        bytes,
        &third_party(),
    )
}

#[test]
fn parse_as_written_strips_a_bom() {
    let json = item("1.21.0", "demo:x", r#""minecraft:max_stack_size": 2"#);
    let mut bom = b"\xEF\xBB\xBF".to_vec();
    bom.extend_from_slice(json.as_bytes());
    assert!(as_written(&bom).is_ok());
}

/// Not UTF-8: malformed input, for `parse_as_written` as for `Item::parse`.
#[test]
fn parse_as_written_refuses_a_text_that_is_no_utf_8_as_parse_does() {
    let json = item("1.21.0", "demo:x", r#""minecraft:max_stack_size": 2"#);
    let mut broken = json.into_bytes();
    broken.insert(10, 0xFF);
    for result in [
        as_written(&broken).map(|_| ()),
        Item::parse(
            &PackPath::from_static("items/x.json"),
            &broken,
            &third_party(),
        )
        .map(|_| ()),
    ] {
        let d = result.unwrap_err().diagnostics;
        assert!(has(&d, |c| c.id() == "core/syntax"), "{d:#?}");
    }
}

/// Nested past the depth limit: malformed input before any parse.
#[test]
fn parse_as_written_refuses_a_text_nested_past_the_depth_limit() {
    let deep = format!(
        r#"{{"format_version": "1.21.0", "minecraft:item": {{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:max_stack_size": 2}}, "events": {}{}}}}}"#,
        "[".repeat(200),
        "]".repeat(200)
    );
    let d = as_written(deep.as_bytes()).unwrap_err().diagnostics;
    assert!(has(&d, |c| c.id() == "core/syntax"), "{d:#?}");
}
