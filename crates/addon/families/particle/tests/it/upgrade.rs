//! The 1.10.0 step: a legacy document upgraded to the 1.20.80 shape, member by member, and
//! what the upgrade gives a member the legacy parser defaults.

use bedrock_addon_core::document::JsonDocument as _;
use bedrock_addon_core::versioning::testing::{Checks, Run, step_output};
use bedrock_addon_family_particle::ParticleEffect;
use bedrock_addon_family_particle::component::{DirectionMode, ParticleAppearanceBillboard};
use bedrock_addon_family_particle::history::{self, v1_10_0};
use bedrock_addon_json::Value;

use crate::common::{
    LEGACY, at, component, context, documents_of_each_era, effect, findings, fixture, json, loaded,
    loads, number, pack_context, path, texts, written,
};

/// The payload of the fixture with one of each of the 29 components, two curves and one
/// event.
fn full_payload() -> Value {
    let document = json(&fixture("upgrade_every_component.before.json"));
    at(&document, "particle_effect").cloned().unwrap()
}

/// The 1.10.0 step on `input`: the 1.20.80 payload it writes.
#[track_caller]
fn step(input: &Value) -> Value {
    step_output::<v1_10_0::ParticleEffect>(input, Run::default(), &Checks::default())
        .unwrap_or_else(|_| panic!("the step failed"))
        .payload
}

/// Every string of the legacy document that is Molang is an expression object at the load
/// context's version afterwards, and every number is the same number.
#[test]
fn the_step_turns_molang_into_expression_nodes() {
    let output = step(&full_payload());
    let version = i64::from(
        bedrock_addon_core::load::LoadContext::detached()
            .molang_version
            .0,
    );
    let expect = |pointer: &str, expected: Value| {
        assert_eq!(
            at(&output, pointer),
            Some(&expected),
            "a Molang member is not converted: {pointer}"
        );
    };
    let node = |text: &str| {
        json(&format!(
            r#"{{"expression": "{text}", "version": {version}}}"#
        ))
    };
    expect(
        "components/minecraft:emitter_rate_steady/spawn_rate",
        node("variable.rate"),
    );
    expect(
        "components/minecraft:emitter_rate_steady/max_particles",
        json("50"),
    );
    expect(
        "components/minecraft:emitter_shape_box/half_dimensions",
        json(&format!(
            r#"[1, {{"expression": "variable.height", "version": {version}}}, 1]"#
        )),
    );
    expect("curves/variable.fade/input", node("variable.particle_age"));
    expect(
        "curves/variable.fade/nodes/1",
        node("variable.particle_random_1"),
    );
    expect(
        "components/minecraft:particle_appearance_tinting/color/gradient/1.0/3",
        node("variable.fade"),
    );
}

/// The 29 components arrive under their names, in the document's order, each with the members
/// it had.
#[test]
fn the_step_moves_the_29_components_by_name() {
    let input = full_payload();
    let output = step(&input);
    let names = |payload: &Value| -> Vec<String> {
        at(payload, "components")
            .and_then(Value::as_object)
            .map_or_default(|o| o.iter().map(|(key, _)| key.as_str().to_owned()).collect())
    };
    assert_eq!(names(&input).len(), 29, "the input has the 29 components");
    assert_eq!(
        names(&output),
        names(&input),
        "a component is missing, renamed or out of order"
    );
    for component in [
        "minecraft:particle_kill_plane",
        "minecraft:emitter_lifetime_events",
        "minecraft:particle_expire_if_in_blocks",
        "minecraft:emitter_local_space",
    ] {
        let pointer = format!("components/{component}");
        assert_eq!(
            at(&output, &pointer),
            at(&input, &pointer),
            "a component without Molang changed: {component}"
        );
    }
}

/// The curves keep their names, order, kinds and nodes.
#[test]
fn the_step_keys_the_curves_by_name() {
    let input = full_payload();
    let output = step(&input);
    let names: Vec<String> = at(&output, "curves")
        .and_then(Value::as_object)
        .map_or_default(|o| o.iter().map(|(key, _)| key.as_str().to_owned()).collect());
    assert_eq!(
        names,
        ["variable.fade", "variable.swell"],
        "the curves are not keyed by their names in order"
    );
    for pointer in [
        "curves/variable.fade/type",
        "curves/variable.swell/type",
        "curves/variable.swell/nodes",
    ] {
        assert_eq!(at(&output, pointer), at(&input, pointer), "{pointer}");
    }
}

/// A document without curves has none afterwards.
#[test]
fn the_step_adds_no_curves() {
    let bare = step(&json(
        r#"{"description": {"identifier": "demo:spark", "basic_render_parameters": {"material": "particles_alpha", "texture": "textures/particle/particles"}}, "components": {"minecraft:emitter_lifetime_once": {}}}"#,
    ));
    assert!(at(&bare, "curves").is_none(), "curves were invented");
}

/// One of each of the 29 components, two curves and one event at 1.10.0 load without a
/// finding, upgraded; the event's Molang the file leaves out is 0.
#[test]
fn a_document_with_every_component_of_1_10_0_is_upgraded_without_a_finding() {
    let effect = loaded(&fixture("upgrade_every_component.before.json"));
    assert_eq!(findings(effect.diagnostics()), [] as [&str; 0]);
    assert_eq!(effect.version().parsed_as.to_string(), "1.10.0");
    assert!(effect.version().upgraded);
    assert_eq!(effect.components.len(), 29);
    assert_eq!(effect.curves.as_ref().map(indexmap::IndexMap::len), Some(2));
    let event = &effect.events.as_ref().unwrap()["demo:burst"];
    assert_eq!(event.expression, Some(number(0.0)));
    let started = event.particle_effect.as_ref().unwrap();
    assert_eq!(started.pre_effect_expression, Some(number(0.0)));
}

/// The upgraded document with every component is the 1.26.70 document of the fixture.
#[test]
fn a_document_with_every_component_of_1_10_0_upgrades_to_the_1_26_70_document() {
    let effect = loaded(&fixture("upgrade_every_component.before.json"));
    let after = json(&fixture("upgrade_every_component.after.json"));
    assert_eq!(written(&effect), after);
}

/// `history::upgrade` finishes a document parsed as written to what `parse` gives, with the
/// same findings, marked upgraded when a step ran on it.
#[test]
fn upgrading_the_document_as_written_gives_what_parse_gives() {
    let cx = context();
    for (version, _, text) in documents_of_each_era() {
        let written = ParticleEffect::parse_as_written(&path(), text.as_bytes(), &cx).unwrap();
        let upgraded = history::upgrade(written, &cx).unwrap();
        let direct = loaded(&text);
        assert_eq!(upgraded.value(), direct.value(), "{version}");
        // Every slice below the newest runs its step; the newest runs none.
        assert_eq!(
            upgraded.version().upgraded,
            version != "1.26.70",
            "{version}"
        );
        assert_eq!(
            texts(upgraded.diagnostics()),
            texts(direct.diagnostics()),
            "{version}"
        );
    }
}

/// The built-in direction of a legacy point emitter is at Molang version 13 in a pack of any
/// version, and compiles clean.
#[test]
fn the_built_in_point_direction_is_at_version_13() {
    let text = effect(LEGACY, r#""minecraft:emitter_shape_point": {}"#);
    for (minor, patch) in [(13, 0), (16, 0), (20, 0)] {
        let effect = loads(&text, &pack_context(1, minor, patch));
        let written = component(&effect, "minecraft:emitter_shape_point");
        assert_eq!(
            written,
            json(
                r#"{"direction": [{"expression": "math.random(-1, 1)", "version": 13}, {"expression": "math.random(-1, 1)", "version": 13}, {"expression": "math.random(-1, 1)", "version": 13}]}"#
            )
        );
        assert_eq!(findings(effect.diagnostics()), [] as [&str; 0]);
    }
}

/// The legacy default `min_speed_threshold` 0.01 is written out by the upgrade.
#[test]
fn the_legacy_min_speed_threshold_default_is_written_out() {
    let billboard = r#""minecraft:particle_appearance_billboard": {"size": [1, 1], "direction": {"mode": "custom", "custom_direction": [0, 1, 0]}}"#;
    let legacy = loaded(&effect(LEGACY, billboard));
    let billboard = legacy.components.get::<ParticleAppearanceBillboard>();
    let direction = billboard.unwrap().direction.clone().unwrap();
    assert_eq!(direction.mode, DirectionMode::Custom);
    assert_eq!(direction.min_speed_threshold, Some(0.01));
}

/// A legacy billboard direction without a `mode` derives it from the velocity, without a line.
#[test]
fn a_legacy_billboard_direction_without_a_mode_derives_from_the_velocity() {
    let billboard = r#""minecraft:particle_appearance_billboard": {"size": [1, 1], "direction": {"custom_direction": [0, 1, 0]}}"#;
    let legacy = loaded(&effect(LEGACY, billboard));
    assert_eq!(findings(legacy.diagnostics()), [] as [&str; 0]);
    let stored = legacy
        .components
        .get::<ParticleAppearanceBillboard>()
        .unwrap();
    assert_eq!(
        stored.direction.as_ref().unwrap().mode,
        DirectionMode::DeriveFromVelocity
    );
}

/// The legacy registry's 30th name is accepted at 1.10.0 with any value and has no 1.20.80
/// type: the upgrade drops it. The game drops it without a word; we note it with an
/// information.
#[test]
fn the_legacy_camera_distance_fade_is_dropped_with_an_info() {
    let fade = "minecraft:particle_appearance_camera_distance_fade";
    let at_fade = format!("particle_effect/components/{fade}");
    for value in [r#"{"distance": [4, 16], "alpha": [1, 0]}"#, "7", "[]"] {
        let legacy = loaded(&effect(LEGACY, &format!(r#""{fade}": {value}"#)));
        assert_eq!(
            findings(legacy.diagnostics()),
            [format!(
                "Info {at_fade} core/no_effect: member has no effect"
            )],
            "{value}"
        );
        assert_eq!(legacy.components.len(), 2, "{value}");
        assert_eq!(at(&written(&legacy), &at_fade), None, "{value}");
    }
}
