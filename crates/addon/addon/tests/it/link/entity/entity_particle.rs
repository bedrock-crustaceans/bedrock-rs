//! The particles an entity's components and events name.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with};
use super::{FILE, kept_unresolved_plain, particle_pet as pet, said_of, unresolved};

const SPARK: &str = r#"{"format_version": "1.10.0", "particle_effect": {"description": {"identifier": "demo:spark", "basic_render_parameters": {"material": "particles_alpha", "texture": "textures/particle/particles"}}, "components": {"minecraft:emitter_lifetime_once": {}, "minecraft:emitter_rate_instant": {"num_particles": 1}}}}"#;

/// A particle effect name (`explode.particle_effect`, `emit_particle.particle`) the client
/// cannot find is "Particle emitter has invalid effect name" when the emitter is spawned
/// (`ParticleEmitterActual` constructor), and the
/// entity goes on: a kept error. A `particle_type` member is an enumeration the game maps
/// without a line: an information.
#[test]
fn a_particle_effect_nothing_defines_is_a_kept_error_and_an_unknown_particle_type_an_information() {
    let text = pet(
        "demo:none1",
        "demo:none2",
        "demo:none3",
        "demo:none4",
        "demo:none5",
    );
    let found = link(&[(FILE, &text)], &[]);
    let c = "components/minecraft:";
    assert_eq!(
        said_of(&found, "particle"),
        [
            kept_unresolved_plain(
                &format!("{c}explode/particle_effect"),
                "particle",
                "demo:none1"
            ),
            unresolved(
                &format!("{c}projectile/on_hit/particle_on_hit/particle_type"),
                "particle",
                "demo:none3"
            ),
            unresolved(&format!("{c}projectile/particle"), "particle", "demo:none2"),
            unresolved(
                &format!("{c}interact/interactions/0/particle_on_start/particle_type"),
                "particle",
                "demo:none4"
            ),
            kept_unresolved_plain(
                "events/demo:puff/sequence/0/emit_particle/particle",
                "particle",
                "demo:none5"
            ),
        ]
    );
    assert!(
        found
            .iter()
            .filter(|finding| finding.severity == Severity::Error)
            .all(|finding| finding.kept),
        "{found:?}"
    );
}

/// A particle type of the game's own list resolves, in any case; so does a particle effect a
/// resource pack defines, by its identifier as written.
#[test]
fn a_built_in_particle_type_and_a_pack_s_particle_effect_resolve() {
    let text = pet("largeexplode", "Smoke", "demo:spark", "food", "demo:Spark");
    let found = link(&[(FILE, &text)], &[("particles/spark.json", SPARK)]);
    assert_eq!(
        said_of(&found, "particle"),
        [kept_unresolved_plain(
            "events/demo:puff/sequence/0/emit_particle/particle",
            "particle",
            "demo:Spark"
        )]
    );
}

/// With a host, a name that is no particle type and no pack's effect is the host's to
/// answer for.
#[test]
fn a_host_answers_for_the_game_s_particle_effects() {
    let text = pet(
        "heart",
        "heart",
        "heart",
        "heart",
        "minecraft:basic_flame_particle",
    );
    let files = [(FILE, &*text)];
    assert_eq!(
        said_of(&link(&files, &[]), "particle"),
        [kept_unresolved_plain(
            "events/demo:puff/sequence/0/emit_particle/particle",
            "particle",
            "minecraft:basic_flame_particle"
        )]
    );
    let found = link_with(
        &files,
        &[],
        hosted(&[("particle", "minecraft:basic_flame_particle")]),
        LinkOptions::default(),
    );
    assert!(said_of(&found, "particle").is_empty(), "{found:?}");
}
