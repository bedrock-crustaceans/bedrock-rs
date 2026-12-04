//! The written shape: the default path, the members written, and what is not written.

use bedrock_addon_core::document::Placed;
use bedrock_addon_core::id::ParticleId;
use bedrock_addon_family_particle::ParticleEffect;

use crate::common::{
    CEREAL, LEGACY, UNKNOWN_AT_EVERY_LEVEL, at, built_effect, component, document, effect,
    effect_with, findings, json, loaded, written,
};

/// The default path of a Free key: the identifier with `:` as `_`, directly in `particles/`.
#[test]
fn the_default_path_is_the_identifier_in_particles() {
    let effect = ParticleEffect::new(
        ParticleId::parse("minecraft:basic_flame_particle"),
        "m",
        "t",
    );
    assert_eq!(
        effect.default_path().as_str(),
        "particles/minecraft_basic_flame_particle.json"
    );
    assert_eq!(
        built_effect().default_path().as_str(),
        "particles/demo_spark.json"
    );
}

/// Write-back writes no member the author did not write: neither `curves` nor `events`, nor a
/// member a component defaults.
#[test]
fn a_member_the_author_did_not_write_is_not_written() {
    let text = effect(
        CEREAL,
        r#""minecraft:emitter_shape_sphere": {}, "minecraft:particle_appearance_billboard": {"size": [1, 1], "uv": {"flipbook": {"base_UV": [0, 0], "max_frame": 1}}}, "minecraft:particle_motion_collision": {"collision_radius": 0.5, "events": {"event": "e"}}, "minecraft:emitter_lifetime_events": {"timeline": {}, "looping_travel_distance_events": []}"#,
    );
    let effect = loaded(&text);
    let source = json(&text);
    assert_eq!(
        at(&written(&effect), "particle_effect"),
        at(&source, "particle_effect")
    );
    assert!(at(&written(&effect), "particle_effect/curves").is_none());
}

/// Present but empty `curves` and `events` stay.
#[test]
fn empty_curves_and_events_are_written() {
    let empty = loaded(&effect_with(CEREAL, r#""curves": {}, "events": {}"#));
    assert_eq!(
        at(&written(&empty), "particle_effect/curves"),
        Some(&json("{}"))
    );
    assert_eq!(
        at(&written(&empty), "particle_effect/events"),
        Some(&json("{}"))
    );
}

/// A scalar initial speed is written as a scalar, an array as an array, in both eras.
#[test]
fn an_initial_speed_is_written_in_the_shape_it_was_read_in() {
    for version in [LEGACY, CEREAL] {
        let uniform = loaded(&effect(version, r#""minecraft:particle_initial_speed": 2"#));
        assert_eq!(
            component(&uniform, "minecraft:particle_initial_speed"),
            json("2"),
            "{version}"
        );
        let vector = loaded(&effect(
            version,
            r#""minecraft:particle_initial_speed": [1, 2, 3]"#,
        ));
        assert_eq!(
            component(&vector, "minecraft:particle_initial_speed"),
            json("[1, 2, 3]"),
            "{version}"
        );
    }
}

/// A legacy document with an unknown member at every level writes without them, and its text
/// reads back to the same value.
#[test]
fn the_unknown_members_of_a_legacy_document_are_not_written() {
    let text =
        format!(r#"{{"format_version": "1.10.0", "particle_effect": {UNKNOWN_AT_EVERY_LEVEL}}}"#);
    let effect = loaded(&text);
    let written = written(&effect);
    assert_eq!(at(&written, "particle_effect/extra"), None);
    assert_eq!(
        at(
            &written,
            "particle_effect/description/basic_render_parameters/a"
        ),
        None
    );
    assert_eq!(loaded(&effect.to_json().unwrap()).value(), effect.value());
}

/// The game never stores an unknown key: a 1.10.0 document with an unknown member and an
/// unknown component writes at 1.20.80 without them, and reads back equal without a finding.
#[test]
fn a_legacy_document_with_unknown_keys_writes_without_them_and_reads_back_equal() {
    let text = document(
        LEGACY,
        r#""zz": 1, "components": {"minecraft:emitter_lifetime_once": {}, "minecraft:emitter_rate_instant": {"num_particles": 1, "c": 3}, "x:y": {"a": 1}}"#,
    );
    let document = loaded(&text);
    let written = document.to_json().expect("the upgraded value writes");
    assert!(
        !written.contains("zz") && !written.contains("x:y") && !written.contains(r#""c""#),
        "{written}"
    );
    let again = loaded(&written);
    assert_eq!(again.value(), document.value());
    assert!(
        findings(again.diagnostics()).is_empty(),
        "{:?}",
        findings(again.diagnostics())
    );
}

/// An unknown member of a legacy component holding a wide integer is told and not written.
#[test]
fn an_unknown_component_member_holding_a_wide_integer_is_not_written() {
    const DIGITS: &str = "123456789012345678901";
    let legacy = loaded(&effect(
        LEGACY,
        &format!(
            r#""minecraft:particle_motion_collision": {{"collision_radius": 0.1, "unknown": {DIGITS}}}"#
        ),
    ));
    assert_eq!(
        at(
            &written(&legacy),
            "particle_effect/components/minecraft:particle_motion_collision/unknown"
        ),
        None
    );
}
