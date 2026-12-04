//! The range of a priority.

use crate::common::*;

#[test]
fn a_priority_above_100_rejects_the_file() {
    const RANGE: &str = "the input is outside of the accepted range [0, 100]";
    for (priorities, path) in [
        (
            r#""entities": {"minecraft:pig": 200}"#,
            "entities/minecraft:pig",
        ),
        (
            r#""blocks": {"minecraft:stone": 101}"#,
            "blocks/minecraft:stone",
        ),
        (r#""block_tags": {"wood": 101}"#, "block_tags/wood"),
        (
            r#""entity_type_families": {"monster": 101}"#,
            "entity_type_families/monster",
        ),
        (r#""entity_default": 101"#, "entity_default"),
        (r#""block_default": 101"#, "block_default"),
    ] {
        let d = rejects(categories(&categories_json(
            "1.21.50",
            &format!(
                "{}, {}",
                category("test:ok", ""),
                category("test:c", priorities)
            ),
        )));
        assert_eq!(
            errors(&d),
            [finding(
                "core/outside_accepted_range",
                &at_category(&format!("1/priorities/{path}")),
                RANGE
            )],
            "{priorities}"
        );
    }
}

#[test]
fn priorities_of_0_and_100_load() {
    loads(categories(&categories_json(
        "1.21.50",
        &category(
            "test:c",
            r#""entities": {"a": 0, "b": 100}, "blocks": {"a": 100}, "block_tags": {"a": 100},
            "entity_type_families": {"a": 100}, "entity_default": 100, "block_default": 0"#,
        ),
    )));
}

#[test]
fn a_negative_priority_rejects_the_file() {
    for (priorities, path) in [
        (
            r#""entities": {"minecraft:pig": -1}"#,
            "entities/minecraft:pig",
        ),
        (
            r#""blocks": {"minecraft:stone": -1}"#,
            "blocks/minecraft:stone",
        ),
        (r#""block_tags": {"wood": -1}"#, "block_tags/wood"),
        (
            r#""entity_type_families": {"monster": -1}"#,
            "entity_type_families/monster",
        ),
        (r#""entity_default": -1"#, "entity_default"),
        (r#""block_default": -1"#, "block_default"),
    ] {
        let d = rejects(categories(&categories_json(
            "1.21.50",
            &category("test:c", priorities),
        )));
        assert_eq!(
            errors(&d),
            [finding(
                "core/invalid_value_worded",
                &at_category(&format!("0/priorities/{path}")),
                "invalid numeric value"
            )],
            "{priorities}"
        );
    }
}
