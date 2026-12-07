//! The constraints of `minecraft:collision_box`: the bounds of one box, the area of all boxes
//! and how many boxes.

use bedrock_addon_core::diagnostic::Severity;

#[allow(unused_imports)]
use crate::common::*;

/// A 1.26.60 block with `components`: the version whose boxes are still `origin`/`size`.
fn at_1_26_60(components: &str) -> String {
    document(
        "1.26.60",
        &format!(
            r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
        ),
    )
}

/// The one area message is "Invalid box bounds" inserted before the area text.
#[test]
fn the_area_text_of_the_boxes_has_the_game_s_prefix() {
    let d = rejected(
        &at_1_26_60(r#""minecraft:collision_box": [{"origin": [8, 0, -8], "size": [16, 16, 16]}]"#),
        &context(),
    );
    let found = errors_at(&d, invalid_value, "components/minecraft:collision_box");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(
        found[0].code.to_string(),
        "Invalid box boundsThe area covered by all boxes must be within (0, 0, 0) to (16, 24, 16)"
    );
}

/// A box out of its bounds is refused at its member: `min`/`max` of a 1.26.70 box,
/// `origin`/`size` of a 1.26.60 one.
#[test]
fn a_box_out_of_its_bounds_is_refused_at_the_member() {
    let boxes = |version: &str, list: &str| {
        document(
            version,
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:collision_box": {list}}}}}"#
            ),
        )
    };
    for (version, list, path) in [
        (
            "1.26.70",
            r#"[{"min": [0, 0, 0], "max": [17, 16, 16]}]"#,
            "components/minecraft:collision_box/0/max",
        ),
        (
            "1.26.70",
            r#"[{"min": [-1, 0, 0], "max": [16, 16, 16]}]"#,
            "components/minecraft:collision_box/0/min",
        ),
        (
            "1.26.70",
            r#"[{"min": [0, 0, 0], "max": [16, 25, 16]}]"#,
            "components/minecraft:collision_box/0/max",
        ),
        (
            "1.26.60",
            r#"[{"origin": [-9, 0, -8], "size": [16, 16, 16]}]"#,
            "components/minecraft:collision_box/0/origin",
        ),
        (
            "1.26.60",
            r#"[{"origin": [-8, 0, -8], "size": [17, 16, 16]}]"#,
            "components/minecraft:collision_box/0/size",
        ),
    ] {
        let d = rejected(&boxes(version, list), &context());
        assert!(
            !errors_at(&d, invalid_value, path).is_empty(),
            "{version} {list}: {d:#?}"
        );
    }
}

/// Seventeen boxes are refused at the component.
#[test]
fn a_collision_box_holds_at_most_16_boxes() {
    let boxes = |list: &str| newest(&format!(r#""minecraft:collision_box": {list}"#));
    let seventeen = vec![r#"{"min": [0, 0, 0], "max": [1, 1, 1]}"#; 17].join(", ");
    let d = rejected(&boxes(&format!("[{seventeen}]")), &ucf());
    assert_eq!(
        errors_at(&d, invalid_value, "components/minecraft:collision_box").len(),
        1,
        "{d:#?}"
    );
}

/// Sixteen boxes, and boxes at the edges of the area, load.
#[test]
fn boxes_within_the_constraints_load() {
    let boxes = |list: &str| newest(&format!(r#""minecraft:collision_box": {list}"#));
    let sixteen = vec![r#"{"min": [0, 0, 0], "max": [1, 1, 1]}"#; 16].join(", ");
    for list in [
        format!("[{sixteen}]"),
        r#"[{"min": [0, 0, 0], "max": [16, 24, 16]}]"#.to_owned(),
    ] {
        let _ = loads(&boxes(&list), &context());
    }
    for list in [
        r#"[{"origin": [-8, 0, -8], "size": [16, 24, 16]}]"#,
        r#"[{"origin": [8, 24, 8], "size": [-16, -24, -16]}]"#,
    ] {
        let _ = loads(
            &at_1_26_60(&format!(r#""minecraft:collision_box": {list}"#)),
            &context(),
        );
    }
}

/// The range of a box and the count of boxes are the reader's constraint since 1.26.60: a
/// 1.26.20 box out of its range, or more than 16 boxes, fails the block (the game's collision
/// description overflow test: the block is not loaded).
#[test]
fn a_collision_box_out_of_its_constraint_refuses_a_1_26_20_block() {
    let boxes = vec![r#"{"origin": [-8, 0, -8], "size": [1, 1, 1]}"#; 17].join(", ");
    for components in [
        format!(r#"{{"minecraft:collision_box": [{boxes}]}}"#),
        r#"{"minecraft:collision_box": {"origin": [-9, 0, -8], "size": [8, 8, 8]}}"#.to_owned(),
    ] {
        let d = rejected(&block("", &components), &ucf());
        assert!(
            has_at(
                &d,
                invalid_value,
                Severity::Error,
                "minecraft:collision_box"
            ),
            "{components}: {d:#?}"
        );
    }
}

/// `collision_box-1` (an fmt template): the out-of-bounds box at 1.26.20 is not loaded
/// ("Modern collision box constraints should reject out-of-bounds boxes").
#[test]
fn an_out_of_bounds_1_26_20_box_fails_the_block() {
    let single = game_test_document("collision_box-1");
    let overflow = OVERFLOW;
    let d = rejected(&render(&single, "1.26.20", &overflow), &context());
    assert!(
        d.iter().any(|f| f.severity == Severity::Error
            && f.code.to_string()
                == r#""origin" + "size", must be inside the following limit: (0, 0, 0) and (16, 24, 16)"#),
        "{d:#?}"
    );
}

/// A collision box, or one of a list of boxes, beyond 16 by 24 by 16 refuses a 1.26.20 block,
/// in the game's words.
#[test]
fn a_1_26_20_collision_box_beyond_its_limit_is_refused_in_the_game_s_words() {
    let base = with_components;
    for (collision, text) in [
        (
            r#"{"origin": [-8, 0, -8], "size": [16, 25, 16]}"#,
            "\"origin\" + \"size\", must be inside the following limit: (0, 0, 0) and (16, 24, 16)",
        ),
        (
            r#"[{"origin": [-8, 0, -8], "size": [16, 8, 16]}, {"origin": [-8, 8, -8], "size": [16, 17, 16]}]"#,
            "The total of each \"origin\" + \"size\" pair, must be inside the following limit: (0, 0, 0) and (16, 24, 16)",
        ),
    ] {
        // The 1.26.20 constraint fails the block.
        let d = rejected(
            &base(
                "1.26.20",
                &format!(r#"{{"minecraft:collision_box": {collision}}}"#),
            ),
            &context(),
        );
        expect(&d, invalid_value, Severity::Error, text);
    }
}

/// A collision shape identifier follows the game's two patterns of `culling_shape`: in a user
/// pack `minecraft:empty`, `minecraft:unit_cube` or a name outside `minecraft:` that starts and
/// ends with a lower-case letter or digit; in the base game any `minecraft:` name. Both are held
/// to 256 characters, and `.` of the pattern does not match a line break.
#[test]
fn a_collision_shape_identifier_is_held_to_the_games_patterns() {
    let shape = |identifier: &str| newest(&format!(r#""minecraft:collision_box": "{identifier}""#));
    let long = |prefix: &str| format!("{prefix}{}", "a".repeat(256 - prefix.len()));
    let too_long = |prefix: &str| format!("{prefix}{}", "a".repeat(257 - prefix.len()));
    let mut base = base_game();
    base.experiments
        .insert(bedrock_addon_core::load::Experiment::VoxelShapes);
    for (cx, rows) in [
        (
            voxel_shapes(),
            vec![
                ("demo:half_slab".to_owned(), true),
                ("minecraft:empty".to_owned(), true),
                ("minecraft:unit_cube".to_owned(), true),
                ("minecraft:stone".to_owned(), false),
                ("demo:x_".to_owned(), false),
                ("-demo:x".to_owned(), false),
                ("demo:a\\nb".to_owned(), false),
                ("demo:a\\rb".to_owned(), false),
                (long("demo:"), true),
                (too_long("demo:"), false),
            ],
        ),
        (
            base,
            vec![
                ("minecraft:anything".to_owned(), true),
                ("demo:x".to_owned(), false),
                ("minecraft:a\\nb".to_owned(), false),
                (long("minecraft:"), true),
                (too_long("minecraft:"), false),
            ],
        ),
    ] {
        for (identifier, accepted) in rows {
            let text = if cx.is_base_game_pack {
                document(
                    "1.26.70",
                    &format!(
                        r#"{{"description": {{"identifier": "minecraft:x"}}, "components": {{"minecraft:collision_box": "{identifier}"}}}}"#
                    ),
                )
            } else {
                shape(&identifier)
            };
            let (block, d) = findings(&text, &cx);
            assert_eq!(block.is_some(), accepted, "{identifier}: {d:#?}");
            if !accepted {
                assert_eq!(
                    errors_at(&d, invalid_value, "components/minecraft:collision_box").len(),
                    1,
                    "{identifier}: {d:#?}"
                );
            }
        }
    }
}
