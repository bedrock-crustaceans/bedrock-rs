//! The description: the identifier and the render parameters.

use crate::common::{BASE, CEREAL, effect, found, refusal, rejected, texts};

/// The payload of a 1.10.0 document whose members are `members`.
fn legacy_payload(members: &str) -> String {
    format!(r#"{{"format_version": "1.10.0", "particle_effect": {{{members}}}}}"#)
}

/// The legacy parser stops before it has an identifier and the game registers an effect named
/// `""`; we refuse the document, which names nothing a pack could use.
#[test]
fn a_legacy_effect_without_a_description_is_refused() {
    let line = "Error particle_effect/description particle/no_description: Particle effects file has no description block!";
    let components = format!(r#""components": {{{BASE}}}"#);
    assert_eq!(texts(&rejected(&legacy_payload(&components))), [line]);
    assert_eq!(
        refusal(&legacy_payload(&format!(
            r#""description": 1, {components}"#
        ))),
        line
    );
}

/// The game registers an effect named `""`; we refuse the document.
#[test]
fn a_legacy_effect_without_an_identifier_is_refused() {
    let components = format!(r#""components": {{{BASE}}}"#);
    for members in [
        format!(
            r#""description": {{"basic_render_parameters": {{"material": "m", "texture": "t"}}}}, {components}"#
        ),
        format!(
            r#""description": {{"identifier": 1, "basic_render_parameters": {{"material": "m", "texture": "t"}}}}, {components}"#
        ),
    ] {
        assert_eq!(
            refusal(&legacy_payload(&members)),
            "Error particle_effect/description/identifier particle/no_identifier: Particle effect description has no identifier field!",
            "{members}"
        );
    }
}

#[test]
fn the_texture_is_at_most_256_characters_from_1_20_80() {
    let with = |version: &str, length: usize| {
        effect(version, "").replace("textures/particle/particles", &"t".repeat(length))
    };
    assert_eq!(found(&with(CEREAL, 256)), [] as [&str; 0]);
    assert_eq!(
        refusal(&with(CEREAL, 257)),
        "Error particle_effect/description/basic_render_parameters/texture core/invalid_value: invalid value"
    );
}

#[test]
fn a_legacy_texture_has_no_length_limit() {
    let with =
        effect(crate::common::LEGACY, "").replace("textures/particle/particles", &"t".repeat(257));
    assert_eq!(found(&with), [] as [&str; 0]);
}

/// The 1.20.80 reader requires the material and the texture, not that they name anything.
#[test]
fn an_empty_material_and_texture_load_from_1_20_80() {
    let text = format!(
        r#"{{"format_version": "{CEREAL}", "particle_effect": {{"description": {{"identifier": "demo:x", "basic_render_parameters": {{"material": "", "texture": ""}}}}, "components": {{{BASE}}}, "curves": {{"variable.c": {{"type": "linear", "input": 0, "nodes": [0]}}}}}}}}"#
    );
    assert_eq!(found(&text), [] as [&str; 0]);
}
