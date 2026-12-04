//! The description of an item: the category an empty `menu_category` reads as.

use bedrock_addon_shared_shapes::CreativeCategory;

use crate::item::common::*;

/// An item at `version` whose description's `menu_category` is `menu`.
fn with_menu(version: &str, menu: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x", "menu_category": {menu}}}, "components": {{"minecraft:hand_equipped": true}}}}}}"#
    )
}

/// In 1.21.60 to 1.21.109 an empty `menu_category` is `Undefined`. Nothing of the game's.
/// Ours: `Undefined` has no spelling in the format the item is written in, which the upgrade
/// says, an information.
#[test]
fn an_empty_menu_category_of_1_21_60_is_undefined_and_noted() {
    let undefined = loads(&with_menu("1.21.60", "{}"), &third_party());
    assert_eq!(
        undefined.description.menu_category.category,
        Some(CreativeCategory::Undefined)
    );
    let told: Vec<&str> = undefined
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/value_rewritten")
        .map(|f| f.code.id())
        .collect();
    assert_eq!(told, ["core/value_rewritten"]);
    assert!(above_info(undefined.diagnostics()).is_empty());
}
