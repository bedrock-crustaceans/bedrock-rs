//! The legacy parser's arrays and required Molang members: each has its length and its
//! default, and the parser says when it takes the default.

use bedrock_addon_family_particle::ParticleEffect;
use bedrock_addon_family_particle::component::{EmitterShapeBox, ParticleAppearanceBillboard};

use crate::common::{COMPONENTS, LEGACY, component, effect, findings, json, loaded, number};

/// A legacy billboard whose `size` is `size`.
fn billboard(size: &str) -> String {
    effect(
        LEGACY,
        &format!(r#""minecraft:particle_appearance_billboard": {{"size": {size}}}"#),
    )
}

fn size(effect: &ParticleEffect) -> [bedrock_addon_core::molang::Molang; 2] {
    effect
        .components
        .get::<ParticleAppearanceBillboard>()
        .unwrap()
        .size
        .clone()
}

/// The legacy parser takes an array of the exact length or none of it: one of another length
/// or no array is its line, and the member keeps its default.
#[test]
fn a_legacy_array_of_another_length_is_told_and_takes_its_default() {
    let at_size = format!("{COMPONENTS}/minecraft:particle_appearance_billboard/size");
    for bad in ["[1]", "[1, 2, 3]", "1", r#""x""#, "{}"] {
        let effect = loaded(&billboard(bad));
        assert_eq!(
            findings(effect.diagnostics()),
            [format!(
                "Error {at_size} particle/array_error: error reading array"
            )],
            "{bad}"
        );
        assert_eq!(size(&effect), [number(1.0), number(1.0)], "{bad}");
    }
}

#[test]
fn a_legacy_array_of_the_exact_length_is_read() {
    let effect = loaded(&billboard("[2, 3]"));
    assert_eq!(size(&effect), [number(2.0), number(3.0)]);
}

/// An element that is missing or no Molang is told at its index, and the array keeps its
/// default.
#[test]
fn a_legacy_array_element_that_is_missing_or_no_molang_is_told() {
    let at_size = format!("{COMPONENTS}/minecraft:particle_appearance_billboard/size");
    let effect = loaded(&billboard("[null, {}]"));
    assert_eq!(
        findings(effect.diagnostics()),
        [
            format!("Error {at_size}/0 particle/array_element_missing: field does not exist"),
            format!(
                "Error {at_size}/1 particle/array_element_not_molang: array field is not a number or a Molang expression"
            ),
        ]
    );
    assert_eq!(size(&effect), [number(1.0), number(1.0)]);
}

/// A legacy box whose `half_dimensions` has two elements, or four, is told and its default is
/// zero on every axis.
#[test]
fn a_legacy_box_whose_half_dimensions_are_not_three_is_told() {
    let shape = r#""minecraft:emitter_shape_box": {"half_dimensions": [1, 2]}"#;
    let at_member = "particle_effect/components/minecraft:emitter_shape_box/half_dimensions";
    let legacy = loaded(&effect(LEGACY, shape));
    assert_eq!(
        findings(legacy.diagnostics()),
        [format!(
            "Error {at_member} particle/array_error: error reading array"
        )]
    );
    assert_eq!(
        legacy
            .components
            .get::<EmitterShapeBox>()
            .unwrap()
            .half_dimensions,
        [number(0.0), number(0.0), number(0.0)]
    );
    // One too many is as wrong as one too few.
    let four = r#""minecraft:emitter_shape_box": {"half_dimensions": [1, 2, 3, 4]}"#;
    assert_eq!(
        findings(loaded(&effect(LEGACY, four)).diagnostics()),
        [format!(
            "Error {at_member} particle/array_error: error reading array"
        )]
    );
}

/// A Molang member the legacy parser requires is its line when it is missing, and its default
/// is written. (The box's own line is in `shapes`.)
#[test]
fn a_missing_required_legacy_molang_member_is_told_and_takes_its_default() {
    for (components, at, default) in [
        (
            r#""minecraft:emitter_rate_steady": {"max_particles": 1}"#,
            "minecraft:emitter_rate_steady/spawn_rate",
            "0",
        ),
        (
            r#""minecraft:emitter_rate_steady": {"spawn_rate": 1}"#,
            "minecraft:emitter_rate_steady/max_particles",
            "0",
        ),
        (
            r#""minecraft:emitter_rate_manual": {}"#,
            "minecraft:emitter_rate_manual/max_particles",
            "0",
        ),
        (
            r#""minecraft:particle_appearance_billboard": {}"#,
            "minecraft:particle_appearance_billboard/size",
            "[1, 1]",
        ),
    ] {
        let effect = loaded(&effect(LEGACY, components));
        assert_eq!(
            findings(effect.diagnostics()),
            [format!(
                "Error {COMPONENTS}/{at} particle/required_missing: required field does not exist"
            )],
            "{components}"
        );
        let (name, member) = at.split_once('/').unwrap();
        let written = component(&effect, name);
        assert_eq!(
            written.as_object().unwrap().get(member),
            Some(&json(default)),
            "{at}"
        );
    }
}
