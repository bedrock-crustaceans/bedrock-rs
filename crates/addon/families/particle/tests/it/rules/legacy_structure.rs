//! The legacy parser's structure: where it stops (no render parameters, no material or
//! texture, no components) the game registers the effect as far as it was read, with the
//! parser's line; the components every legacy effect needs; a component without a name.

use crate::common::{
    BASE, CEREAL, COMPONENTS, DESCRIPTION, LEGACY, document, effect, findings, found, loaded,
    notes_of_what_is_left_out, written,
};

/// The curves and the events of the legacy documents of this module.
const CURVES_AND_EVENTS: &str = r#""curves": {"variable.c": {"type": "linear", "input": 0, "nodes": [0]}}, "events": {"e": {"log": "x"}}"#;

/// A 1.10.0 document whose payload is `members`, then the curves and the events.
fn with_curves_and_events(members: &str) -> String {
    format!(
        r#"{{"format_version": "1.10.0", "particle_effect": {{{members}, {CURVES_AND_EVENTS}}}}}"#
    )
}

/// Without `basic_render_parameters` the legacy parser stops with the identifier read: nothing
/// after the description is read, and what it does not get to is noted where the file has it.
#[test]
fn a_legacy_effect_without_render_parameters_is_kept_as_far_as_it_was_read() {
    let components = format!(r#""components": {{{BASE}}}"#);
    for description in [
        r#"{"identifier": "demo:x"}"#,
        r#"{"identifier": "demo:x", "basic_render_parameters": 1}"#,
    ] {
        let effect = loaded(&with_curves_and_events(&format!(
            r#""description": {description}, {components}"#
        )));
        assert_eq!(
            findings(effect.diagnostics()),
            [
                "Error particle_effect/description/basic_render_parameters particle/no_render_parameters: basic_render_parameters not found when reading in particle effect",
                "Info particle_effect/curves core/dropped_field: field dropped",
                "Info particle_effect/events core/dropped_field: field dropped",
                "Info particle_effect/components core/dropped_field: field dropped",
            ],
            "{description}"
        );
        assert_eq!(effect.description.identifier.as_str(), "demo:x");
        assert_eq!(effect.description.basic_render_parameters.material, "");
        assert_eq!(effect.description.basic_render_parameters.texture, "");
        assert_eq!(effect.components.len(), 0, "{description}");
        assert_eq!(effect.curves, None, "{description}");
        assert_eq!(effect.events, None, "{description}");
    }
}

/// Without `components`, or with components that are no object, the legacy parser stops after
/// the curves and the events; what is registered is a 1.20.80 effect whose text loads again.
#[test]
fn a_legacy_effect_without_components_keeps_its_curves_and_events() {
    for members in [
        DESCRIPTION.to_owned(),
        format!(r#"{DESCRIPTION}, "components": []"#),
    ] {
        let effect = loaded(&with_curves_and_events(&members));
        assert_eq!(
            findings(effect.diagnostics()),
            [
                "Error particle_effect/components particle/no_components: no components found when reading in particle effect"
            ],
            "{members}"
        );
        assert_eq!(effect.components.len(), 0, "{members}");
        assert_eq!(effect.curves.as_ref().map(indexmap::IndexMap::len), Some(1));
        assert_eq!(effect.events.as_ref().map(indexmap::IndexMap::len), Some(1));
        let again =
            loaded(&bedrock_addon_core::document::Content::to_json(effect.value()).unwrap());
        assert_eq!(again.value(), effect.value(), "{members}");
    }
}

/// A legacy document whose render parameters are `parameters`, with components and a curve.
fn with_render_parameters(parameters: &str) -> String {
    format!(
        r#"{{"format_version": "1.10.0", "particle_effect": {{"description": {{"identifier": "demo:x", "basic_render_parameters": {parameters}}}, "components": {{{BASE}}}, "curves": {{"variable.c": {{"type": "linear", "input": 0, "nodes": [0]}}}}}}}}"#
    )
}

/// A legacy effect without a material or a texture is registered as far as the parser got: no
/// component, no curve. Each line is the game's.
#[test]
fn a_legacy_effect_without_a_material_or_a_texture_is_kept_without_its_components() {
    let brp = "particle_effect/description/basic_render_parameters";
    for (parameters, expected) in [
        (
            r#"{"texture": "t"}"#,
            format!("Error {brp}/material particle/no_material: particle has no material!"),
        ),
        (
            r#"{"material": 1, "texture": "t"}"#,
            format!(
                "Error {brp}/material particle/material_not_string: particle material field isn't a string"
            ),
        ),
        (
            r#"{"material": "m"}"#,
            format!("Error {brp}/texture particle/no_texture: particle has no texture!"),
        ),
    ] {
        let effect = loaded(&with_render_parameters(parameters));
        assert_eq!(
            findings(effect.diagnostics()),
            [
                expected,
                "Info particle_effect/curves core/dropped_field: field dropped".to_owned(),
                "Info particle_effect/components core/dropped_field: field dropped".to_owned(),
            ],
            "{parameters}"
        );
        assert_eq!(effect.components.len(), 0, "{parameters}");
        assert_eq!(effect.curves, None, "{parameters}");
    }
}

/// A texture that is no string does not stop the parser; the effect then has no texture.
#[test]
fn a_legacy_texture_that_is_no_string_does_not_stop_the_parser() {
    let brp = "particle_effect/description/basic_render_parameters";
    let effect = loaded(&with_render_parameters(
        r#"{"material": "m", "texture": 1}"#,
    ));
    assert_eq!(
        findings(effect.diagnostics()),
        [
            format!(
                "Error {brp}/texture particle/texture_not_string: particle texture field isn't a string"
            ),
            format!(
                "Error {brp}/texture particle/texture_not_found: Unable to find a texture when reading in particle effect .json!"
            ),
        ]
    );
    assert_eq!(effect.components.len(), 2);
    assert!(effect.curves.is_some());
}

/// An empty material is found missing after the components.
#[test]
fn an_empty_legacy_material_is_told_after_the_components() {
    let brp = "particle_effect/description/basic_render_parameters";
    let effect = loaded(&with_render_parameters(
        r#"{"material": "", "texture": "t"}"#,
    ));
    assert_eq!(
        findings(effect.diagnostics()),
        [format!(
            "Error {brp}/material particle/material_not_found: Unable to find a material when reading in particle effect .json!"
        )]
    );
}

/// Where the parser stops at the material, the curves, events and components it does not get
/// to are noted where the file has them.
#[test]
fn what_the_legacy_parser_stops_before_is_noted_where_it_is() {
    let stopped = format!(
        r#"{{"format_version": "1.10.0", "particle_effect": {{"description": {{"identifier": "demo:x", "basic_render_parameters": {{"material": 1, "texture": "t"}}}}, "components": {{{BASE}}}, "curves": {{"variable.c": {{"type": "linear", "input": 0, "nodes": [0]}}}}, "events": {{"e": {{"log": "x"}}}}}}}}"#
    );
    assert_eq!(
        notes_of_what_is_left_out(&stopped),
        [
            "core/dropped_field particle_effect/curves",
            "core/dropped_field particle_effect/events",
            "core/dropped_field particle_effect/components",
        ]
    );
}

/// An unknown member of the payload is no part of what the legacy parser stopped before
/// (render parameters that stop it; a `components` that is missing or no object): it is told
/// as in an effect the parser reads to the end, and not kept.
#[test]
fn an_unknown_payload_member_of_an_effect_the_legacy_parser_stopped_in_is_told() {
    for (what, rest) in [
        (
            "no components",
            r#""description": {"identifier": "demo:x", "basic_render_parameters": {"material": "m", "texture": "t"}}, "zz": 3"#,
        ),
        (
            "components of another type",
            r#""description": {"identifier": "demo:x", "basic_render_parameters": {"material": "m", "texture": "t"}}, "components": 7, "zz": 3"#,
        ),
        (
            "render parameters that stop the parser",
            r#""description": {"identifier": "demo:x", "basic_render_parameters": {"material": 7, "texture": "t"}}, "components": {}, "zz": 3"#,
        ),
    ] {
        let text = format!(r#"{{"format_version": "1.10.0", "particle_effect": {{{rest}}}}}"#);
        let document = loaded(&text);
        let unknown: Vec<String> = document
            .diagnostics()
            .iter()
            .filter(|f| f.code.id() == "core/unrecognized_field")
            .map(|f| f.location.json_path.to_string())
            .collect();
        assert_eq!(
            unknown,
            ["particle_effect/zz"],
            "the unknown member is not told: {what}"
        );
        let written = written(&document);
        assert_eq!(
            crate::common::at(&written, "particle_effect/zz"),
            None,
            "the unknown member is written: {what}: {written:?}"
        );
    }
}

/// A legacy effect needs a lifetime and a rate component: the game's line for each it lacks.
/// Each of the four lifetime components, and each of the three rate components, is one.
#[test]
fn a_legacy_effect_needs_a_lifetime_and_a_rate_component() {
    let lifetime = "Error particle_effect/components particle/needs_lifetime: Particle effect needs an emitter lifetime component!";
    let rate = "Error particle_effect/components particle/needs_rate: Particle effect needs an emitter rate component!";
    let with = |components: &str| document(LEGACY, &format!(r#""components": {{{components}}}"#));
    assert_eq!(found(&with("")), [lifetime, rate]);
    for name in ["once", "looping", "expression", "events"] {
        let components = format!(r#""minecraft:emitter_lifetime_{name}": {{}}"#);
        assert_eq!(found(&with(&components)), [rate], "{name}");
        // The effect loads with the one component it has.
        assert_eq!(loaded(&with(&components)).components.len(), 1, "{name}");
    }
    for (name, member) in [("instant", "num_particles"), ("manual", "max_particles")] {
        let components = format!(r#""minecraft:emitter_rate_{name}": {{"{member}": 1}}"#);
        assert_eq!(found(&with(&components)), [lifetime], "{name}");
    }
    let steady = r#""minecraft:emitter_rate_steady": {"spawn_rate": 1, "max_particles": 1}"#;
    assert_eq!(found(&with(steady)), [lifetime]);
}

/// The lifetime and rate lines are the legacy parser's.
#[test]
fn a_1_20_80_effect_needs_no_lifetime_or_rate_component() {
    let empty = document(CEREAL, r#""components": {}"#);
    assert_eq!(found(&empty), [] as [&str; 0]);
}

/// A legacy component without a name is the game's line and is skipped.
#[test]
fn a_legacy_component_without_a_name_is_told_and_skipped() {
    let effect = loaded(&effect(LEGACY, r#""": {}"#));
    assert_eq!(
        findings(effect.diagnostics()),
        [format!(
            "Error {COMPONENTS}/ particle/component_without_name: Attempting to extract a particle effect component that has no name"
        )]
    );
    assert_eq!(effect.components.len(), 2);
}
