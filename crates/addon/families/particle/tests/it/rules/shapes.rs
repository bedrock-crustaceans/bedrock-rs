//! The emitter shapes: the legacy parser's lines for a box without `half_dimensions` and for a
//! direction or plane normal outside its set.

use crate::common::{COMPONENTS, LEGACY, assert_kept_errors, effect, findings, found, loaded};

const BOX: &str = "particle_effect/components/minecraft:emitter_shape_box";

/// The box component reads `offset`, then the missing `half_dimensions` logs "offset field
/// required!" and the parse returns, leaving `direction` and `surface_only` unread. The text is
/// a content-log error after which the effect loads: a kept error; the members the game leaves
/// unread are our own notes, informations.
#[test]
fn a_legacy_box_without_half_dimensions_is_told_and_leaves_its_later_members_unread() {
    let text = effect(
        LEGACY,
        r#""minecraft:emitter_shape_box": {"offset": [1, 2, 3], "surface_only": true, "direction": "inwards"}"#,
    );
    let document = loaded(&text);
    assert_kept_errors(document.diagnostics(), 1);
    assert_eq!(
        findings(document.diagnostics()),
        [
            format!("Error {BOX}/half_dimensions particle/offset_required: offset field required!"),
            format!("Info {BOX}/surface_only core/invalid_value: invalid value"),
            format!("Info {BOX}/direction core/invalid_value: invalid value"),
        ]
    );
}

/// An empty box is the same line, and nothing else.
#[test]
fn an_empty_legacy_box_is_told_offset_field_required() {
    assert_eq!(
        findings(loaded(&effect(LEGACY, r#""minecraft:emitter_shape_box": {}"#)).diagnostics()),
        [format!(
            "Error {BOX}/half_dimensions particle/offset_required: offset field required!"
        )]
    );
}

/// With `half_dimensions` the box reads on, without a line.
#[test]
fn a_legacy_box_with_half_dimensions_reads_on_without_a_line() {
    let whole = effect(
        LEGACY,
        r#""minecraft:emitter_shape_box": {"half_dimensions": [1, 1, 1], "surface_only": true, "direction": "inwards"}"#,
    );
    assert_eq!(findings(loaded(&whole).diagnostics()), Vec::<String>::new());
}

/// A sphere's direction and a disc's plane normal outside their sets are the game's lines.
#[test]
fn a_legacy_shape_direction_or_plane_normal_outside_its_set_is_told() {
    let shapes = effect(
        LEGACY,
        r#""minecraft:emitter_shape_sphere": {"direction": "up"}, "minecraft:emitter_shape_disc": {"plane_normal": "w"}"#,
    );
    assert_eq!(
        found(&shapes),
        [
            format!(
                "Error {COMPONENTS}/minecraft:emitter_shape_sphere/direction particle/direction_invalid: direction has invalid value"
            ),
            format!(
                "Error {COMPONENTS}/minecraft:emitter_shape_disc/plane_normal particle/plane_normal_invalid: plane_normal has invalid value"
            ),
        ]
    );
}
