//! `minecraft:collision_box` as each format reads it: a bool, one `origin`/`size` box, or (from
//! 1.26.60) an array of boxes by `origin`/`size` or `min`/`max`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_block_server::component::CollisionBox;

#[allow(unused_imports)]
use crate::common::*;

/// A 1.26.60 document: an array of boxes by `origin`/`size`, which the 1.26.70 step makes `min`/`max`.
#[test]
fn a_1_26_60_collision_box_is_an_array_of_origin_and_size_boxes() {
    let boxes = document(
        "1.26.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": [{"origin": [-8, 0, -8], "size": [16, 8, 16]}, {"origin": [-8, 8, -8], "size": [4, 8, 16]}]}}"#,
    );
    let block = loads(&boxes, &context());
    assert_eq!(
        collision(&block),
        CollisionBox::Boxes(vec![
            min_max([0.0, 0.0, 0.0], [16.0, 8.0, 16.0]),
            min_max([12.0, 8.0, 0.0], [16.0, 16.0, 16.0]),
        ])
    );
}

/// A 1.26.70 document: an array of boxes by `min`/`max`, read as written.
#[test]
fn a_1_26_70_collision_box_is_an_array_of_min_and_max_boxes() {
    let boxes = document(
        "1.26.70",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": [{"min": [0, 0, 0], "max": [16, 8, 16]}, {"min": [1, 8, 1], "max": [15, 16, 15]}]}}"#,
    );
    let block = loads(&boxes, &context());
    assert_eq!(
        collision(&block),
        CollisionBox::Boxes(vec![
            min_max([0.0, 0.0, 0.0], [16.0, 8.0, 16.0]),
            min_max([1.0, 8.0, 1.0], [15.0, 16.0, 15.0]),
        ])
    );
}

/// The 1.26.60 box binds `origin` and `size` alone: `min` is an unknown member, an error that
/// refuses the block (the box 1.26.60 read with the toggle, in its own build).
#[test]
fn min_and_max_are_unknown_in_a_1_26_60_box() {
    let text = document(
        "1.26.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}}"#,
    );
    let d = rejected(&text, &ucf());
    for member in ["min", "max"] {
        assert_eq!(
            errors_at(
                &d,
                unrecognized_field,
                &format!("components/minecraft:collision_box/0/{member}")
            )
            .len(),
            1,
            "{d:#?}"
        );
    }
}

/// The 1.26.70 box binds `min` and `max` alone: `origin` is an unknown member, an error that
/// refuses the block.
#[test]
fn origin_and_size_are_unknown_in_a_1_26_70_box() {
    let text = document(
        "1.26.70",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": [{"origin": [-8, 0, -8], "size": [16, 16, 16]}]}}"#,
    );
    let d = rejected(&text, &context());
    for member in ["origin", "size"] {
        assert_eq!(
            errors_at(
                &d,
                unrecognized_field,
                &format!("components/minecraft:collision_box/0/{member}")
            )
            .len(),
            1,
            "{d:#?}"
        );
    }
}

/// A 1.26.70 document may name a voxel shape instead of writing boxes (with the experiment).
#[test]
fn a_1_26_70_collision_box_may_be_a_shape_identifier() {
    let text = document(
        "1.26.70",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": "demo:half_slab"}}"#,
    );
    let block = loads(&text, &voxel_shapes());
    assert_eq!(
        collision(&block),
        CollisionBox::Shape("demo:half_slab".to_owned())
    );
    let written = block.to_json().expect("a text");
    assert_eq!(loads(&written, &voxel_shapes()).value(), block.value());
}

/// A shape identifier is no alternative of the component below 1.26.70.
#[test]
fn a_collision_box_shape_below_1_26_70_is_a_type_error() {
    for version in ["1.26.20", "1.26.60"] {
        let text = document(
            version,
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:collision_box": "demo:half_slab"}}"#,
        );
        let d = rejected(&text, &voxel_shapes());
        assert_eq!(
            found_at(&d, invalid_type, "components/minecraft:collision_box").len(),
            1,
            "{version}: {d:#?}"
        );
    }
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
