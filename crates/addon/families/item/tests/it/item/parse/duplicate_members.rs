//! A member written twice: the last value stands, whole, at every level, and a doubled
//! identifier is no "duplicate field" error.

use crate::item::common::*;

/// The same document in the band 1.21.60 to 1.21.109, where an item without a category is
/// told of it: the doubled members say nothing of their own, and the category is told once.
#[test]
fn a_member_written_twice_in_the_undefined_category_band_is_told_of_the_category_alone() {
    let text = r#"{"format_version": "1.21.60", "minecraft:item": {"description": {"identifier": "demo:first", "identifier": "demo:last"}, "components": {"minecraft:max_stack_size": 16}, "components": {"minecraft:max_stack_size": 32}}}"#;
    let item = loads(text, &third_party());
    assert_eq!(item.description.identifier.as_str(), "demo:last");
    let told: Vec<String> = above_info(item.diagnostics())
        .iter()
        .map(|f| {
            format!(
                "{} {:?} at {}",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    // The category's finding is an information: nothing above it.
    assert_eq!(told, Vec::<String>::new());
}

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
