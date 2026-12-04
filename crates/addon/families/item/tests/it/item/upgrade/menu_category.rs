//! The menu category an older item is upgraded with: what each format gives an absent or a
//! written category, and what the load says where the newest format cannot spell it.

use bedrock_addon_core::document::Content;
use bedrock_addon_family_item::Item;
use bedrock_addon_shared_shapes::CreativeCategory;

use super::super::common::*;

#[test]
fn an_absent_menu_category_of_1_21_50_becomes_items() {
    let absent = loads(
        &item("1.21.50", "demo:x", r#""minecraft:hand_equipped": true"#),
        &third_party(),
    );
    assert_eq!(
        absent.description.menu_category.category,
        Some(CreativeCategory::Items)
    );
}

#[test]
fn a_namespaced_group_of_1_21_50_is_prefixed_and_its_category_becomes_items() {
    let json = r#"{"format_version": "1.21.50", "minecraft:item": {"description": {"identifier": "demo:x", "menu_category": {"group": "demo:group"}}, "components": {"minecraft:hand_equipped": true}}}"#;
    let namespaced = loads(json, &third_party());
    assert_eq!(
        namespaced.description.menu_category.category,
        Some(CreativeCategory::Items)
    );
    assert_eq!(
        namespaced.description.menu_category.group.as_deref(),
        Some("minecraft:demo:group")
    );
}

/// A component-based item of `version` with the `menu_category` object `menu`.
fn with_menu(version: &str, menu: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x", "menu_category": {menu}}}, "components": {{"minecraft:hand_equipped": true}}}}}}"#
    )
}

#[test]
fn an_absent_or_none_category_of_1_21_90_stays_undefined() {
    for menu in ["{}", r#"{"category": "none"}"#] {
        let document = loads(&with_menu("1.21.90", menu), &third_party());
        assert_eq!(
            document.description.menu_category.category,
            Some(CreativeCategory::Undefined),
            "{menu}"
        );
    }
    let absent = loads(
        &item("1.21.90", "demo:x", r#""minecraft:hand_equipped": true"#),
        &third_party(),
    );
    assert_eq!(
        absent.description.menu_category.category,
        Some(CreativeCategory::Undefined)
    );
}

#[test]
fn an_absent_or_none_category_of_1_21_110_is_command_only() {
    for menu in ["{}", r#"{"category": "none"}"#] {
        let document = loads(&with_menu("1.21.110", menu), &third_party());
        assert_eq!(
            document.description.menu_category.category,
            Some(CreativeCategory::ItemCommandOnly),
            "{menu} at 1.21.110"
        );
    }
}

#[test]
fn a_written_category_of_1_21_90_is_kept() {
    let items = with_menu("1.21.90", r#"{"category": "items"}"#);
    assert_eq!(
        loads(&items, &third_party())
            .description
            .menu_category
            .category,
        Some(CreativeCategory::Items)
    );
}

/// The findings of a 1.21.60 copper spear of `version` with `description` members after the
/// identifier, each as `code Severity Phase at path`, and the item.
fn copper_spear(version: &str, description: &str) -> (Vec<String>, Item) {
    let text = format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:copper_spear"{description}}}, "components": {{"minecraft:icon": {{"textures": {{"default": "copper_spear"}}}}, "minecraft:max_stack_size": 1}}}}}}"#
    );
    let document = loads(&text, &third_party());
    let told = document
        .diagnostics()
        .iter()
        .map(|f| {
            format!(
                "{} {:?} {:?} at {}",
                f.code.id(),
                f.severity,
                f.phase,
                f.location.json_path
            )
        })
        .collect();
    (told, document.into_value())
}

/// An item read at 1.21.60 to 1.21.109 without a category, or with `none`, has the category
/// `Undefined`, which the game keeps through its upgrade and which has no spelling in the
/// newest format: the item is written with `none`, and that reads back as the command-only
/// category, another value. The load says so, an information of the upgrade at
/// `description/menu_category` (the library changes what the game keeps).
#[test]
fn an_undefined_category_the_newest_format_cannot_spell_is_told_at_the_load() {
    // Ours: an information.
    let expected =
        ["core/value_rewritten Info Upgrade at minecraft:item/description/menu_category"];
    for version in ["1.21.60", "1.21.100"] {
        for description in ["", r#", "menu_category": {"category": "none"}"#] {
            let (found, item) = copper_spear(version, description);
            assert_eq!(found, expected, "{version} {description}");
            assert_eq!(
                item.description.menu_category.category,
                Some(CreativeCategory::Undefined)
            );
            // What is told: the written text is `none`, which reads back as another value.
            let written = item.to_json().unwrap();
            let again = loads(&written, &third_party());
            assert_eq!(
                again.description.menu_category.category,
                Some(CreativeCategory::ItemCommandOnly),
                "{written}"
            );
            assert!(again.diagnostics().is_empty(), "{:?}", again.diagnostics());
        }
    }
}

/// An item of 1.21.60 to 1.21.109 with a category that has a spelling, and an item outside
/// the band (`items` below it, `none` itself from 1.21.110), say nothing.
#[test]
fn a_category_the_newest_format_can_spell_is_not_told() {
    for version in ["1.21.60", "1.21.100"] {
        let (found, _) = copper_spear(version, r#", "menu_category": {"category": "items"}"#);
        assert_eq!(found, [] as [&str; 0], "{version}");
    }
    for version in ["1.21.50", "1.21.110", "1.26.30"] {
        let (found, _) = copper_spear(version, "");
        assert_eq!(found, [] as [&str; 0], "{version}");
    }
}
