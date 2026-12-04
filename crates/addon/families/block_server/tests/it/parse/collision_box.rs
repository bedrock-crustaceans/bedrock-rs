//! `minecraft:collision_box` as each format reads it: a bool, one `origin`/`size` box, or (from
//! 1.26.60) an array of boxes by `origin`/`size` or `min`/`max`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_block_server::component::CollisionBoundingBox;
use bedrock_addon_family_block_server::component::CollisionBox;
use bedrock_addon_family_block_server::component::vec3;

#[allow(unused_imports)]
use crate::common::*;

/// A 1.26.60 document: an array of boxes by `min`/`max` (with Upcoming Creator Features) or by
/// `origin`/`size` loads.
#[test]
fn a_1_26_60_collision_box_may_be_an_array_of_boxes() {
    let boxes = document(
        "1.26.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": [{"min": [0, 0, 0], "max": [16, 8, 16]}, {"origin": [-8, 8, -8], "size": [16, 8, 16]}]}}"#,
    );
    let block = loads(&boxes, &ucf());
    assert_eq!(
        collision(&block),
        CollisionBox::Boxes(vec![
            min_max([0.0, 0.0, 0.0], [16.0, 8.0, 16.0]),
            CollisionBoundingBox {
                origin: Some(vec3(-8.0, 8.0, -8.0)),
                size: Some(vec3(16.0, 8.0, 16.0)),
                ..CollisionBoundingBox::default()
            },
        ])
    );
}

/// The single object of 1.26.20 is no alternative of the 1.26.60 component.
#[test]
fn a_1_26_60_collision_box_of_one_object_refuses_the_block() {
    let single = document(
        "1.26.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": {"origin": [-8, 0, -8], "size": [16, 8, 16]}}}"#,
    );
    let d = rejected(&single, &ucf());
    assert_eq!(
        found_at(&d, invalid_type, "components/minecraft:collision_box").len(),
        1,
        "{d:#?}"
    );
}

#[test]
fn a_1_26_60_collision_box_may_be_a_bool() {
    let flag = document(
        "1.26.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": true}}"#,
    );
    assert_eq!(
        collision(&loads(&flag, &context())),
        CollisionBox::Enabled(true)
    );
}

/// A 1.26.20 box has no `min`/`max` (the 1.26.20 `BoundingBoxData` binds `origin` and `size`
/// alone): an unknown member, which the strict slice makes an error.
#[test]
fn min_and_max_are_unknown_in_a_1_26_20_box() {
    let text = document(
        "1.26.20",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": {"min": [0, 0, 0], "max": [16, 16, 16]}}}"#,
    );
    let d = rejected(&text, &context());
    assert_eq!(
        found_at(
            &d,
            unrecognized_field,
            "components/minecraft:collision_box/min"
        )
        .len(),
        1,
        "{d:#?}"
    );
}

/// Below 1.26.20 the game's collision box description binds origin and size
/// alone, and an unknown member is silent in the lenient mask: `min` is kept as unknown JSON and told
/// as an information of ours.
#[test]
fn min_in_a_legacy_box_is_an_information() {
    let text = document(
        "1.21.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": {"origin": [-8, 0, -8], "size": [16, 16, 16], "min": [0, 0, 0]}}}"#,
    );
    let block = loads(&text, &context());
    let found = found_at(
        block.diagnostics(),
        unrecognized_field,
        "components/minecraft:collision_box/min",
    );
    assert_eq!(found.len(), 1, "{:#?}", block.diagnostics());
    assert_eq!(found[0].severity, Severity::Info);
}

/// The same box at 1.19.10 loads (the game's test world; `collision_box` is released at 1.19.50
/// behind the legacy creator features in the crate's registry row, so an allow-listed pack's).
#[test]
fn an_out_of_bounds_1_19_10_box_loads() {
    let single = game_test_document("collision_box-1");
    let overflow = OVERFLOW;
    let _ = loads(&render(&single, "1.19.10", &overflow), &allow_listed());
}

/// A box that reaches up to 24 pixels loads at 1.26.20.
#[test]
fn a_1_26_20_box_up_to_24_pixels_high_loads() {
    let single = game_test_document("collision_box-1");
    let extended = [-8.0, 5.0, -8.0, 16.0, 19.0, 16.0];
    let tall = loads(&render(&single, "1.26.20", &extended), &context());
    assert_eq!(
        collision(&tall),
        CollisionBox::Boxes(vec![min_max([0.0, 5.0, 0.0], [16.0, 24.0, 16.0])])
    );
}

/// `collision_box-2`: an array of two boxes loads at 1.26.20.
#[test]
fn a_1_26_20_array_of_boxes_loads() {
    let array = game_test_document("collision_box-2");
    let block = loads(
        &render(&array, "1.26.20", &[-8.0, 5.0, -8.0, 16.0, 1.0, 16.0]),
        &context(),
    );
    assert!(matches!(collision(&block), CollisionBox::Boxes(b) if b.len() == 2));
}

/// The other collision fixtures of 1.26.20 load: non-symmetric boxes, boxes in permutations,
/// the piston template with either flag.
#[test]
fn the_game_s_1_26_20_collision_boxes_load() {
    for name in [
        "collision_box-3",
        "collision_box-4",
        "collision_box-5",
        "collision_box-6",
    ] {
        let _ = loads(&game_test_document(name), &context());
    }
    let piston = game_test_document("collision_box-7");
    for flag in ["true", "false"] {
        let _ = loads(&render(&piston, flag, &[]), &context());
    }
}
