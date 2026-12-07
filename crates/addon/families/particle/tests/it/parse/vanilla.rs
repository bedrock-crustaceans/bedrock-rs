//! The game's own documents.

use bedrock_addon_core::molang::Molang;
use bedrock_addon_family_particle::component::{
    EmitterLocalSpace, EmitterShapeCustom, ParticleAppearanceLighting, ParticleInitialSpeed,
    ParticleMotionCollision, ParticleMotionParametric,
};

use crate::common::{assert_lacks, findings, fixture, loaded, loads, object, pack_context, texts};

/// The machine-written vanilla file of 1.26.10 parses as the 1.20.80 struct without a finding.
#[test]
fn the_vanilla_arrow_spell_emitter_reads_without_a_finding() {
    let text = fixture("vanilla/arrowspell.json");
    let effect = loads(&text, &pack_context(1, 13, 0));
    assert_eq!(findings(effect.diagnostics()), [] as [&str; 0]);
    assert_eq!(
        effect.description.identifier.as_str(),
        "minecraft:arrow_spell_emitter"
    );
    let custom = effect.components.get::<EmitterShapeCustom>().unwrap();
    let direction = custom.direction.as_ref().unwrap();
    assert_eq!(direction[0], object("Math.random(-1, 1)", 0));
}

/// A hand-written vanilla file at 1.26.30 is read by the 1.20.80 struct and upgraded, and its
/// local space is held as the game holds it. The one finding is ours: the file's `velocity: true` beside
/// `position: true` counts for nothing.
#[test]
fn the_vanilla_geyser_reads_with_a_note_on_its_velocity() {
    let text = fixture("vanilla/geyser_plume.particle.json");
    let effect = loads(&text, &pack_context(1, 26, 30));
    assert_eq!(effect.version().parsed_as.to_string(), "1.20.80");
    assert!(effect.version().upgraded);
    assert_eq!(
        findings(effect.diagnostics()),
        [
            "Info particle_effect/components/minecraft:emitter_local_space/velocity core/invalid_value: invalid value"
        ]
    );
    let space = effect.components.get::<EmitterLocalSpace>().unwrap();
    assert_eq!(
        (space.position, space.rotation, space.velocity),
        (Some(true), Some(false), Some(false))
    );
}

/// The first vanilla file of the 1.26.70 slice loads as that slice, without a finding: the
/// lighting marker, the scalar initial speed, an empty collision event list and a rotation in
/// Molang.
#[test]
fn the_vanilla_freezing_ambient_reads_as_the_1_26_70_slice() {
    let text = fixture("vanilla/freezing_ambient.json");
    let effect = loads(&text, &pack_context(1, 26, 70));
    assert_eq!(effect.version().parsed_as.to_string(), "1.26.70");
    assert!(!effect.version().upgraded);
    assert_eq!(findings(effect.diagnostics()), [] as [&str; 0]);
    assert!(
        effect
            .components
            .get::<ParticleAppearanceLighting>()
            .is_some()
    );
    let speed = effect.components.get::<ParticleInitialSpeed>().unwrap();
    assert!(matches!(speed, ParticleInitialSpeed::Uniform(_)));
    let collision = effect.components.get::<ParticleMotionCollision>().unwrap();
    assert_eq!(
        collision
            .events
            .as_ref()
            .map(|events| events.as_slice().len()),
        Some(0)
    );
    let parametric = effect.components.get::<ParticleMotionParametric>().unwrap();
    assert!(matches!(parametric.rotation, Some(Molang::Expr(_))));
}

/// The engine's embedded 1.10.0 documents and the vanilla 1.26.50 poplar leaves (a box with
/// `half_dimensions`, a billboard with a direction) load without an error, and without the
/// legacy parser's lines for a box or a direction it cannot read.
#[test]
fn the_game_s_own_documents_load_without_an_error() {
    for file in [
        "embedded/atomic_entity-1.json",
        "embedded/atomic_entity-2.json",
        "embedded/emitter-1.json",
        "vanilla/red_poplar_leaves_particle.json",
        "vanilla/orange_poplar_leaves_particle.json",
        "vanilla/yellow_poplar_leaves_particle.json",
    ] {
        let document = loaded(&fixture(file));
        assert_lacks(document.diagnostics(), "offset field required!");
        assert_lacks(
            document.diagnostics(),
            "The direction sub section is not properly defined!",
        );
        assert!(
            document
                .diagnostics()
                .iter()
                .all(|d| d.severity < bedrock_addon_core::diagnostic::Severity::Error),
            "{file}: {:#?}",
            texts(document.diagnostics())
        );
    }
}
