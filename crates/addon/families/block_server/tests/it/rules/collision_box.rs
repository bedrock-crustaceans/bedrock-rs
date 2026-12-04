//! The constraints of `minecraft:collision_box`: the bounds of one box, the area of all boxes,
//! how many boxes, and `origin`/`size` beside `min`/`max`.

use bedrock_addon_core::diagnostic::Severity;

#[allow(unused_imports)]
use crate::common::*;

/// The one area message is "Invalid box bounds" inserted before the area text.
#[test]
fn the_area_text_of_the_boxes_has_the_game_s_prefix() {
    let d = rejected(
        &newest(r#""minecraft:collision_box": [{"origin": [8, 0, -8], "size": [16, 16, 16]}]"#),
        &ucf(),
    );
    let found = errors_at(&d, invalid_value, "components/minecraft:collision_box");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(
        found[0].code.to_string(),
        "Invalid box boundsThe area covered by all boxes must be within (0, 0, 0) to (16, 24, 16)"
    );
}

/// A box that combines `origin` with `max` is refused at itself, left out of the union, and
/// the union of the others is still checked.
#[test]
fn a_combined_box_is_left_out_of_the_area_of_the_boxes() {
    let d = rejected(
        &newest(
            r#""minecraft:collision_box": [{"origin": [-8, 0, -8], "max": [16, 16, 16]}, {"origin": [8, 0, -8], "size": [16, 16, 16]}]"#,
        ),
        &ucf(),
    );
    assert_eq!(
        errors_at(&d, invalid_value, "components/minecraft:collision_box/0").len(),
        1,
        "{d:#?}"
    );
    assert_eq!(
        errors_at(&d, invalid_value, "components/minecraft:collision_box").len(),
        1,
        "{d:#?}"
    );
}

/// A 1.26.60 box may not combine `origin`/`size` with `min`/`max`.
#[test]
fn a_box_may_not_combine_origin_and_size_with_min_and_max() {
    let boxes = |list: &str| newest(&format!(r#""minecraft:collision_box": {list}"#));
    let d = rejected(
        &boxes(r#"[{"origin": [-8, 0, -8], "max": [16, 16, 16]}]"#),
        &ucf(),
    );
    let found = errors_at(&d, invalid_value, "components/minecraft:collision_box/0");
    assert_eq!(found.len(), 1, "{d:#?}");
    assert_eq!(
        found[0].code.to_string(),
        r#""origin"/"size" cannot be combined with "min"/"max""#
    );
}

/// A box out of its bounds is refused at its corner or member.
#[test]
fn a_box_out_of_its_bounds_is_refused_at_the_member() {
    let boxes = |list: &str| newest(&format!(r#""minecraft:collision_box": {list}"#));
    for (list, path) in [
        (
            r#"[{"min": [0, 0, 0], "max": [17, 16, 16]}]"#,
            "components/minecraft:collision_box/0/max",
        ),
        (
            r#"[{"min": [-1, 0, 0], "max": [16, 16, 16]}]"#,
            "components/minecraft:collision_box/0/min",
        ),
        (
            r#"[{"min": [0, 0, 0], "max": [16, 25, 16]}]"#,
            "components/minecraft:collision_box/0/max",
        ),
        (
            r#"[{"origin": [-9, 0, -8], "size": [16, 16, 16]}]"#,
            "components/minecraft:collision_box/0/origin",
        ),
        (
            r#"[{"origin": [-8, 0, -8], "size": [17, 16, 16]}]"#,
            "components/minecraft:collision_box/0/size",
        ),
    ] {
        let d = rejected(&boxes(list), &ucf());
        assert!(
            !errors_at(&d, invalid_value, path).is_empty(),
            "{list}: {d:#?}"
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
        r#"[{"origin": [-8, 0, -8], "size": [16, 24, 16]}]"#.to_owned(),
        r#"[{"origin": [8, 24, 8], "size": [-16, -24, -16]}]"#.to_owned(),
    ] {
        let _ = loads(&boxes(&list), &ucf());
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
