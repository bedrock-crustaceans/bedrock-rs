//! What a client entity, an attachable and an atomic client entity share
//! (`src/pack/link/visual/user.rs`): a description whose maps name what other families define.
//! The definitions the tests of the `user_*` modules resolve against, the members no rule
//! reads, and what is said without the family a rule needs.

use super::common::*;

/// The files that define one name of each of the maps of a description: the geometry
/// `geometry.<name>`, the animation `animation.<name>.float`, the animation controller
/// `controller.animation.<name>.move`, the render controller `controller.render.<name>`, the
/// material `entity_alphatest` (with the list that names its file), the particle `demo:smoke`
/// and the sound event `<name>.hum` (with the audio it plays).
#[cfg(all(
    feature = "geometry",
    feature = "animation",
    feature = "render_controller",
    feature = "material"
))]
fn definitions(name: &str) -> Vec<(&'static str, String)> {
    vec![
        (
            "models/entity/x.geo.json",
            geometry(&format!("geometry.{name}")),
        ),
        (
            "animations/x.animation.json",
            animation(&format!("animation.{name}.float"), ""),
        ),
        (
            "animation_controllers/x.animation_controllers.json",
            animation_controller(&format!("controller.animation.{name}.move"), ""),
        ),
        (
            "render_controllers/x.render_controllers.json",
            render_controller(&format!("controller.render.{name}"), ""),
        ),
        (FANCY.0, FANCY.1.to_owned()),
        ("materials/entity.material", materials(ENTITY_MATERIAL)),
        ("particles/smoke.particle.json", particle("demo:smoke")),
        (
            "sounds/sound_definitions.json",
            sound_definitions(&format!("{name}.hum")),
        ),
        (SOUND_FILE.0, SOUND_FILE.1.to_owned()),
    ]
}

/// The description members that name what [`definitions`] of `name` define.
#[cfg(all(
    feature = "entity_client_atomic",
    feature = "geometry",
    feature = "animation",
    feature = "render_controller",
    feature = "material",
    feature = "particle",
    feature = "sound_definitions_client"
))]
fn defined(name: &str) -> String {
    format!(
        r#""geometry": {{"default": "geometry.{name}"}}, "animations": {{"float": "animation.{name}.float", "move": "controller.animation.{name}.move"}}, "render_controllers": ["controller.render.{name}"], "materials": {{"default": "entity_alphatest"}}, "particle_effects": {{"smoke": "demo:smoke"}}, "sound_effects": {{"hum": "{name}.hum"}}"#
    )
}

/// The definitions the reference tests resolve against are definitions to their own
/// families: each loads, alone under its identifier and without a warning. (An ignored test
/// stops at the link pass and could not tell.)
#[cfg(all(
    feature = "attachable",
    feature = "geometry",
    feature = "animation",
    feature = "render_controller",
    feature = "material"
))]
/// A client entity that names the definitions the tests resolve against loads without a
/// finding, its entries as written.
#[cfg(all(
    feature = "entity_client",
    feature = "geometry",
    feature = "animation",
    feature = "render_controller",
    feature = "material"
))]
#[test]
fn a_client_entity_naming_the_definitions_loads_silently_as_written() {
    use bedrock_addon::families::entity_client::AnimationKind;
    use bedrock_addon::id::EntityId;

    let text = entity_client(
        "demo:ghost",
        r#""geometry": {"default": "Geometry.Ghost"}, "animations": {"float": "Animation.Ghost.Float", "move": "Controller.Animation.Ghost.Move"}, "render_controllers": ["Controller.Render.Ghost"]"#,
    );
    let mut files = definitions("ghost");
    files.push((GHOST, text));
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let set = stack(&[pack(&files)]);
    let entities = set.resource.entities_client();
    let entity = entities.get(&EntityId::parse("demo:ghost")).unwrap();
    silent(entity.diagnostics());
    assert_eq!(
        entity.description.slots.geometry["default"].as_str(),
        "Geometry.Ghost"
    );
    assert_eq!(
        entity.animation_kind("move"),
        Some(AnimationKind::Controller)
    );
}

/// The definitions the cross-reference tests resolve against are definitions to their own
/// families: each loads, alone under its name and without a warning; and the document that
/// names them all loads and says nothing.
#[cfg(all(
    feature = "entity_client_atomic",
    feature = "geometry",
    feature = "animation",
    feature = "render_controller",
    feature = "material",
    feature = "particle",
    feature = "sound_definitions_client"
))]
#[test]
fn the_definitions_the_tests_resolve_against_load() {
    use bedrock_addon::id::EntityClientAtomicId;

    let mut files = definitions("wisp");
    files.push((WISP, atomic("demo:wisp", &defined("wisp"))));
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let set = stack(&[pack(&files)]);
    let rp = &set.resource;
    assert_eq!(rp.geometries().len(), 1);
    assert!(rp.geometries().diagnostics().all(|f| f.severity < WARNING));
    assert_eq!(rp.animations().len(), 1);
    assert!(rp.animations().diagnostics().all(|f| f.severity < WARNING));
    assert_eq!(rp.animation_controllers().len(), 1);
    assert!(
        rp.animation_controllers()
            .diagnostics()
            .all(|f| f.severity < WARNING)
    );
    assert_eq!(rp.particles().len(), 1);
    assert!(rp.particles().diagnostics().all(|f| f.severity < WARNING));
    assert!(rp.materials().get("entity_alphatest").is_some());
    assert!(
        rp.materials().diagnostics().all(|f| f.severity < WARNING),
        "{:?}",
        rp.materials()
            .diagnostics()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    );
    assert!(
        rp.sound_definitions_client()
            .value()
            .sound_definitions
            .keys()
            .any(|name| name.as_str() == "wisp.hum")
    );
    assert!(
        rp.sound_definitions_client()
            .diagnostics()
            .all(|f| f.severity < WARNING),
        "{:?}",
        rp.sound_definitions_client()
            .diagnostics()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    );
    let entities = rp.entities_client_atomic();
    let entity = entities
        .get(&EntityClientAtomicId::parse("demo:wisp"))
        .unwrap();
    silent(entity.diagnostics());
    assert!(entities.diagnostics().next().is_none());
}

/// Every name of an atomic client entity defined: nothing is said.
#[cfg(all(
    feature = "entity_client_atomic",
    feature = "geometry",
    feature = "animation",
    feature = "render_controller",
    feature = "material",
    feature = "particle",
    feature = "sound_definitions_client"
))]
#[test]
fn with_every_name_of_an_atomic_client_entity_defined_no_reference_is_noted() {
    let mut files = definitions("wisp");
    files.push((WISP, atomic("demo:wisp", &defined("wisp"))));
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let d = linked_in(&stack(&[pack(&files)]), WISP);
    assert!(unresolved_names(&d).is_empty(), "{}", lines(&d).join("\n"));
}

/// `queryable_geometry` and `spawn_egg.texture` name a geometry slot and a texture
/// that neither the load nor the link pass resolves.
#[cfg(feature = "entity_client")]
#[test]
fn the_queryable_geometry_and_the_spawn_egg_texture_of_a_client_entity_are_not_checked() {
    use bedrock_addon::diagnostic::{Diagnostic, DiagnosticDetail};
    use bedrock_addon::id::EntityId;
    use bedrock_addon::load::LoadOptions;

    let behavior = entity("demo:ghost");
    let text = entity_client(
        "demo:ghost",
        r#""queryable_geometry": "nope", "spawn_egg": {"texture": "nope", "texture_index": 0}"#,
    );
    let set = super::super::common::stacks(
        &[("entities/ghost.json", &behavior)],
        &[(GHOST, &text)],
        LoadOptions::default(),
    );
    let entities = set.resource.entities_client();
    let document = entities
        .get(&EntityId::parse("demo:ghost"))
        .expect("the client entity loads");
    let reference = |finding: &Diagnostic| {
        matches!(
            finding.detail.as_deref(),
            Some(DiagnosticDetail::Reference { .. })
        )
    };
    assert!(!document.diagnostics().iter().any(reference));
    assert!(!entities.diagnostics().any(reference));
    assert_eq!(told(&set.link(), "rp 2", GHOST), []);
}

#[cfg(all(
    feature = "entity_client",
    not(all(feature = "render_controller", feature = "material"))
))]
#[test]
fn without_the_render_controller_and_material_features_no_material_or_render_controller_is_judged()
{
    let found = ghost(
        r#""materials": {"default": "nope"}, "render_controllers": ["controller.render.nope"]"#,
        &[],
    );
    assert_eq!(found, []);
}

#[cfg(all(feature = "entity_client", not(feature = "particle")))]
#[test]
fn without_the_particle_feature_no_particle_is_judged() {
    assert_eq!(ghost(r#""particle_effects": {"x": "demo:nope"}"#, &[]), []);
}

#[cfg(all(feature = "entity_client", not(feature = "geometry")))]
#[test]
fn without_the_geometry_feature_no_geometry_is_judged() {
    assert_eq!(
        ghost(r#""geometry": {"default": "geometry.nope"}"#, &[]),
        []
    );
}

#[cfg(all(
    feature = "entity_client",
    not(all(feature = "animation", feature = "animation_controller"))
))]
#[test]
fn without_the_animation_features_no_animation_is_judged() {
    assert_eq!(
        ghost(r#""animations": {"a": "animation.ghost.nope"}"#, &[]),
        []
    );
}

#[cfg(all(
    feature = "entity_client",
    not(all(
        feature = "texture_atlas",
        feature = "texture_file",
        feature = "texture_set"
    ))
))]
#[test]
fn without_the_texture_features_no_texture_is_judged() {
    assert_eq!(
        ghost(r#""textures": {"default": "textures/entity/nope"}"#, &[]),
        []
    );
}

#[cfg(all(feature = "entity_client", not(feature = "sound_definitions_client")))]
#[test]
fn without_the_sound_feature_no_sound_event_is_judged() {
    assert_eq!(ghost(r#""sound_effects": {"s": "ghost.nope"}"#, &[]), []);
}
