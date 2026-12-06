//! A member written twice: the last value stands, whole, at every level, and a doubled
//! identifier is no "duplicate field" error.

use crate::item::common::*;

// Of a member written twice the last value stands, whole, at every level: a doubled identifier is no "duplicate field" error.
#[test]
fn a_member_written_twice_keeps_its_last_value() {
    // (1.21.110: below it an item without a category is told of that, `parse::description`.)
    let text = r#"{"format_version": "1.21.110", "minecraft:item": {"description": {"identifier": "demo:first", "identifier": "demo:last"}, "components": {"minecraft:max_stack_size": 16}, "components": {"minecraft:max_stack_size": 32}}}"#;
    let item = loads(text, &third_party());
    assert_eq!(item.description.identifier.as_str(), "demo:last");
    let written = bedrock_addon_core::document::Content::to_json(item.value()).unwrap();
    assert!(
        written.contains("32") && !written.contains("16"),
        "{written}"
    );
    assert!(
        above_info(item.diagnostics()).is_empty(),
        "{:#?}",
        item.diagnostics()
    );
}
