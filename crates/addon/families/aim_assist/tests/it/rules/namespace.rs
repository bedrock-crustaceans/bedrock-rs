//! The namespace every identifier and reference needs: one, before the colon.

use crate::common::*;

#[test]
fn a_category_without_a_namespace_drops_the_whole_file() {
    let d = rejects(categories(&categories_json(
        "1.21.50",
        &format!(
            "{}, {}",
            category("test:melee", ""),
            category("default", "")
        ),
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "aim_assist/category_namespace",
            &at_category("1/name"),
            "Namespace required for category: default"
        )]
    );
}

#[test]
fn a_category_name_needs_exactly_one_namespace() {
    for (name, code, text) in [
        (
            ":melee",
            "aim_assist/category_namespace",
            "Namespace required for category: :melee",
        ),
        (
            "",
            "aim_assist/category_namespace",
            "Namespace required for category: ",
        ),
        (
            "a:b:c",
            "aim_assist/category_format",
            "Invalid namespace format for category: a:b:c",
        ),
        // The namespace is the text before the last colon: not empty here.
        (
            ":a:b",
            "aim_assist/category_format",
            "Invalid namespace format for category: :a:b",
        ),
        (
            "test:",
            "aim_assist/category_format",
            "Invalid namespace format for category: test:",
        ),
    ] {
        let d = rejects(categories(&categories_json("1.21.50", &category(name, ""))));
        assert_eq!(
            errors(&d),
            [finding(code, &at_category("0/name"), text)],
            "{name}"
        );
    }
}

#[test]
fn a_category_name_has_no_pattern_beyond_the_namespace() {
    loads(categories(&categories_json(
        "1.21.50",
        &category("Test-1:Melee.2", ""),
    )));
}

#[test]
fn a_preset_identifier_needs_exactly_one_namespace() {
    for (identifier, code, text) in [
        (
            "nonamespace",
            "aim_assist/preset_namespace",
            "Namespace required for preset Id: nonamespace",
        ),
        (
            ":p",
            "aim_assist/preset_namespace",
            "Namespace required for preset Id: :p",
        ),
        // The namespace is the text before the last colon: not empty here.
        (
            ":a:b",
            "aim_assist/preset_format",
            "Failed to add aim assist preset with invalid namespace Id: :a:b",
        ),
        (
            "a:b:c",
            "aim_assist/preset_format",
            "Failed to add aim assist preset with invalid namespace Id: a:b:c",
        ),
        (
            "test:",
            "aim_assist/preset_format",
            "Failed to add aim assist preset with invalid namespace Id: test:",
        ),
    ] {
        for version in ["1.21.50", "1.21.120"] {
            let d = rejects(preset(&preset_json(
                version,
                &format!(r#""identifier": "{identifier}""#),
            )));
            assert_eq!(
                errors(&d),
                [finding(code, &at_preset("identifier"), text)],
                "{identifier} at {version}"
            );
        }
    }
}

#[test]
fn a_preset_identifier_has_no_pattern_beyond_the_namespace() {
    loads(preset(&preset_json(
        "1.21.120",
        r#""identifier": "Test-1:P.2""#,
    )));
}

#[test]
fn a_category_reference_needs_exactly_one_namespace() {
    for (members, path, code, text) in [
        (
            r#""hand_settings": "empty_hand""#,
            "hand_settings",
            "aim_assist/category_id_namespace",
            "Namespace required for category Id: empty_hand",
        ),
        (
            r#""item_settings": {"minecraft:stick": "a:b:c"}"#,
            "item_settings/minecraft:stick",
            "aim_assist/category_id_format",
            "Invalid namespace format for category Id: a:b:c",
        ),
        (
            r#""default_item_settings": "default""#,
            "default_item_settings",
            "aim_assist/category_id_namespace",
            "Namespace required for category Id: default",
        ),
        (
            r#""default_item_settings": "a:b:c""#,
            "default_item_settings",
            "aim_assist/category_id_format",
            "Invalid namespace format for category Id: a:b:c",
        ),
        (
            r#""hand_settings": "test:""#,
            "hand_settings",
            "aim_assist/category_id_format",
            "Invalid namespace format for category Id: test:",
        ),
        (
            r#""item_settings": {"minecraft:stick": "test:c", "minecraft:bow": "bow"}"#,
            "item_settings/minecraft:bow",
            "aim_assist/category_id_namespace",
            "Namespace required for category Id: bow",
        ),
    ] {
        let d = rejects(preset(&preset_json(
            "1.21.120",
            &format!(r#""identifier": "test:p", {members}"#),
        )));
        assert_eq!(
            errors(&d),
            [finding(code, &at_preset(path), text)],
            "{members}"
        );
    }
}

#[test]
fn the_default_item_settings_are_checked_before_the_hand_and_item_settings() {
    // The preset is skipped at the first failure: default, then hand, then the item settings.
    let d = rejects(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p", "item_settings": {"minecraft:stick": "stick"},
        "hand_settings": "hand", "default_item_settings": "default""#,
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "aim_assist/category_id_namespace",
            &at_preset("default_item_settings"),
            "Namespace required for category Id: default"
        )]
    );
}

#[test]
fn the_hand_settings_are_checked_before_the_item_settings() {
    let d = rejects(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p", "item_settings": {"minecraft:stick": "stick"}, "hand_settings": "hand""#,
    )));
    assert_eq!(errors(&d)[0].1, at_preset("hand_settings"));
}

#[test]
fn the_identifier_is_checked_before_the_references() {
    let d = rejects(preset(&preset_json(
        "1.21.120",
        r#""identifier": "p", "hand_settings": "hand""#,
    )));
    assert_eq!(errors(&d).len(), 1);
    assert_eq!(errors(&d)[0].1, at_preset("identifier"));
}
