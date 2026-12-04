//! The legacy component readers' lines for a component that is no object or a block list it
//! cannot read; each component keeps its defaults.

use bedrock_addon_family_particle::component::ParticleExpireIfInBlocks;

use crate::common::{COMPONENTS, LEGACY, component, effect, findings, found, json, loaded};

/// A component whose value is no object: one line, every member at its default.
#[test]
fn a_legacy_component_that_is_no_object_is_told_and_keeps_its_defaults() {
    let effect = loaded(&effect(
        LEGACY,
        r#""minecraft:emitter_shape_sphere": 1, "minecraft:emitter_rate_manual": []"#,
    ));
    assert_eq!(
        findings(effect.diagnostics()),
        [
            format!(
                "Error {COMPONENTS}/minecraft:emitter_shape_sphere particle/no_data_fields: Component has no data fields!"
            ),
            format!(
                "Error {COMPONENTS}/minecraft:emitter_rate_manual particle/no_data_fields: Component has no data fields!"
            ),
        ]
    );
    assert_eq!(
        component(&effect, "minecraft:emitter_shape_sphere"),
        json("{}")
    );
    assert_eq!(
        component(&effect, "minecraft:emitter_rate_manual"),
        json(r#"{"max_particles": 0}"#)
    );
}

/// Local space and lighting say nothing in the game: a value that is no object is our own
/// note, an information, and the component keeps its defaults.
#[test]
fn a_legacy_local_space_or_lighting_that_is_no_object_is_noted() {
    let quiet = loaded(&effect(
        LEGACY,
        r#""minecraft:emitter_local_space": 1, "minecraft:particle_appearance_lighting": "x""#,
    ));
    assert_eq!(
        findings(quiet.diagnostics()),
        [
            format!(
                "Info {COMPONENTS}/minecraft:emitter_local_space core/invalid_type: wrong JSON type"
            ),
            format!(
                "Info {COMPONENTS}/minecraft:particle_appearance_lighting core/invalid_type: wrong JSON type"
            ),
        ]
    );
    assert_eq!(
        component(&quiet, "minecraft:emitter_local_space"),
        json("{}")
    );
}

/// An object says nothing.
#[test]
fn a_legacy_local_space_and_lighting_that_are_objects_say_nothing() {
    let quiet = effect(
        LEGACY,
        r#""minecraft:emitter_local_space": {}, "minecraft:particle_appearance_lighting": {}"#,
    );
    assert_eq!(found(&quiet), [] as [&str; 0]);
}

/// A block list keeps the names it can read; an element that is no string and a list that is
/// no array are told.
#[test]
fn a_legacy_block_list_tells_what_is_no_block_name() {
    let blocks = loaded(&effect(
        LEGACY,
        r#""minecraft:particle_expire_if_in_blocks": ["a", 1, "b"], "minecraft:particle_expire_if_not_in_blocks": 1"#,
    ));
    assert_eq!(
        findings(blocks.diagnostics()),
        [
            format!(
                "Error {COMPONENTS}/minecraft:particle_expire_if_in_blocks/1 particle/block_not_string: Block name is not a string!"
            ),
            format!(
                "Error {COMPONENTS}/minecraft:particle_expire_if_not_in_blocks particle/no_block_list: Component has no block list!"
            ),
        ]
    );
    assert_eq!(
        blocks
            .components
            .get::<ParticleExpireIfInBlocks>()
            .unwrap()
            .0,
        ["a", "b"]
    );
}
