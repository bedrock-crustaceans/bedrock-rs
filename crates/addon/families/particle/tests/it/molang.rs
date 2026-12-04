//! Molang in particle effects: the forms a member takes and the version each compiles at in
//! both builds, and, with the `molang` feature, the compile check and what a member that does
//! not compile becomes.

#![allow(
    unused_imports,
    dead_code,
    reason = "part of the tests needs the `molang` feature, part its absence"
)]

use bedrock_addon_core::diagnostic::{Code, Diagnostics, Severity};
use bedrock_addon_core::document::JsonDocument as _;
use bedrock_addon_core::molang::{Molang, MolangSource, RawVersion};
use bedrock_addon_family_particle::ParticleEffect;
use bedrock_addon_family_particle::component::{
    EmitterInitialization, EmitterLifetimeExpression, EmitterRateInstant, EmitterShapeBox,
    EmitterShapeCustom, EmitterShapeSphere, ParticleInitialization,
};

use crate::common::{
    BASE, CEREAL, COMPONENTS, LEGACY, at, component, context, document, effect, effect_with,
    findings, fixture, json, legacy_loaded_and_written, loaded, loads, number, object,
    pack_context, path, refusal, rejected, texts, written,
};

/// A document whose rate component has `num_particles`.
fn rate(version: &str, num_particles: &str) -> String {
    document(
        version,
        &format!(
            r#""components": {{"minecraft:emitter_lifetime_once": {{}}, "minecraft:emitter_rate_instant": {{"num_particles": {num_particles}}}}}"#
        ),
    )
}

fn num_particles(effect: &ParticleEffect) -> Molang {
    let rate = effect.components.get::<EmitterRateInstant>().unwrap();
    rate.num_particles.clone()
}

/// The member `member` of the rate component as written back.
fn rate_member(
    effect: &bedrock_addon_core::document::Document<ParticleEffect>,
    member: &str,
) -> bedrock_addon_json::Value {
    let written = component(effect, "minecraft:emitter_rate_instant");
    written.as_object().unwrap().get(member).cloned().unwrap()
}

/// The Molang findings: `InvalidMolang` and `MolangLint`, as `Severity path code-name`.
fn molang_findings(d: &Diagnostics) -> Vec<String> {
    d.iter()
        .filter(|f| matches!(f.code.id(), "core/invalid_molang" | "core/molang_lint"))
        .map(|f| format!("{:?} {} {}", f.severity, f.location.json_path, f.code.id()))
        .collect()
}

/// A sphere emitter of `version` whose radius is `radius`.
fn sphere(version: &str, radius: &str) -> String {
    effect(
        version,
        &format!(r#""minecraft:emitter_shape_sphere": {{"radius": {radius}}}"#),
    )
}

fn radius(effect: &ParticleEffect) -> Option<Molang> {
    let sphere = effect.components.get::<EmitterShapeSphere>().unwrap();
    sphere.radius.clone()
}

/// A number is a constant, in a pack at 1.21.80.
#[test]
fn a_number_is_a_constant() {
    let constant = loads(&rate(LEGACY, "5"), &pack_context(1, 21, 80));
    assert_eq!(num_particles(&constant), number(5.0));
    assert_eq!(findings(constant.diagnostics()), [] as [&str; 0]);
}

/// A legacy string compiles at the pack's version (12 for a pack at 1.21.80), which the
/// upgrade makes the version of an expression object.
#[test]
fn a_legacy_string_is_an_expression_object_at_the_pack_s_version() {
    let string = loads(&rate(LEGACY, r#""variable.n""#), &pack_context(1, 21, 80));
    assert_eq!(num_particles(&string), object("variable.n", 12));
    assert_eq!(findings(string.diagnostics()), [] as [&str; 0]);
}

/// As written, before the upgrade, a legacy string is the string form at the pack's version.
#[test]
fn a_legacy_string_as_written_holds_the_pack_s_version() {
    let written = ParticleEffect::parse_as_written(
        &crate::common::path(),
        rate(LEGACY, r#""variable.n""#).as_bytes(),
        &pack_context(1, 21, 80),
    )
    .unwrap();
    let bedrock_addon_family_particle::history::ParticleHistory::V1_10_0(legacy) =
        written.into_value()
    else {
        panic!();
    };
    let bedrock_addon_family_particle::history::v1_10_0::Component::Typed(component) =
        &legacy.components["minecraft:emitter_rate_instant"]
    else {
        panic!();
    };
    assert!(
        format!("{component:?}").contains("context_version: Some(RawVersion(12))"),
        "{component:?}"
    );
}

/// A legacy string compiles at the pack's Molang version, never the file's; the upgrade
/// writes that version out.
#[test]
fn a_legacy_string_is_written_with_the_pack_s_version() {
    let text = effect(
        LEGACY,
        r#""minecraft:emitter_rate_manual": {"max_particles": "variable.count"}"#,
    );
    for ((major, minor, patch), version) in [((1, 16, 0), 0), ((1, 21, 100), 13)] {
        let effect = loads(&text, &pack_context(major, minor, patch));
        assert_eq!(
            at(
                &written(&effect),
                "particle_effect/components/minecraft:emitter_rate_manual/max_particles"
            ),
            Some(&json(&format!(
                r#"{{"expression": "variable.count", "version": {version}}}"#
            )))
        );
    }
}

/// The object form keeps its version and is written back as the same object.
#[test]
fn an_expression_object_keeps_its_version_and_is_written_back_as_read() {
    let form = r#"{"expression": "variable.n", "version": 12}"#;
    let cereal = loads(&rate(CEREAL, form), &pack_context(1, 21, 80));
    assert_eq!(num_particles(&cereal), object("variable.n", 12));
    assert_eq!(findings(cereal.diagnostics()), [] as [&str; 0]);
    assert_eq!(rate_member(&cereal, "num_particles"), json(form));
}

/// Each expression object keeps its own version, whatever the pack's: the vanilla file read
/// in a pack at 1.13.0 and at 1.21.100 is the same value.
#[test]
fn an_expression_object_keeps_its_version_in_a_pack_of_another() {
    let text = fixture("vanilla/arrowspell.json");
    let effect = loads(&text, &pack_context(1, 13, 0));
    let custom = effect.components.get::<EmitterShapeCustom>().unwrap();
    assert_eq!(
        custom.direction.as_ref().unwrap()[0],
        object("Math.random(-1, 1)", 0)
    );
    let newer = loads(&text, &pack_context(1, 21, 100));
    assert_eq!(newer.value(), effect.value());
}

/// A bare string from 1.20.80 takes the pack's version and stays a string.
#[test]
fn a_1_20_80_string_takes_the_pack_s_version_and_stays_a_string() {
    let bare = loads(&rate(CEREAL, r#""variable.n""#), &pack_context(1, 21, 80));
    assert_eq!(
        num_particles(&bare),
        Molang::Expr(MolangSource::string("variable.n", RawVersion(12)))
    );
    assert_eq!(rate_member(&bare, "num_particles"), json(r#""variable.n""#));
}

/// The vanilla geyser of 1.26.30 has its strings at the Molang version of its pack.
#[test]
fn the_strings_of_the_vanilla_geyser_take_the_pack_s_version() {
    let text = fixture("vanilla/geyser_plume.particle.json");
    let effect = loads(&text, &pack_context(1, 26, 30));
    let shape = effect.components.get::<EmitterShapeBox>().unwrap();
    let offset = shape.offset.as_ref().unwrap();
    let Molang::Expr(source) = &offset[0] else {
        panic!("{offset:?}");
    };
    assert_eq!(source.as_str(), "Math.random(-0.4, 0.4)");
    assert_eq!(
        source.raw_version(),
        pack_context(1, 26, 30).molang_version.into()
    );
}

/// The strict reader takes no bool.
#[test]
fn the_1_20_80_reader_refuses_a_bool() {
    assert_eq!(
        texts(&rejected(&rate(CEREAL, "true"))),
        [
            "Error particle_effect/components/minecraft:emitter_rate_instant/num_particles core/invalid_type: wrong JSON type"
        ]
    );
}

/// An empty expression is no expression: not compiled, nothing said.
#[test]
fn an_empty_expression_is_not_compiled() {
    let empty = loads(
        &rate(CEREAL, r#"{"expression": "", "version": 12}"#),
        &pack_context(1, 21, 80),
    );
    assert_eq!(num_particles(&empty), object("", 12));
    assert_eq!(findings(empty.diagnostics()), [] as [&str; 0]);
}

/// The legacy parser has no object form: it says so and the member is its default.
#[test]
fn the_legacy_reader_takes_no_expression_object() {
    let components = r#"{"minecraft:emitter_lifetime_once": {}, "minecraft:emitter_rate_instant": {"num_particles": {"expression": "5", "version": 12}}}"#;
    let legacy = loaded(&document(LEGACY, &format!(r#""components": {components}"#)));
    assert_eq!(
        findings(legacy.diagnostics()),
        [
            "Error particle_effect/components/minecraft:emitter_rate_instant/num_particles particle/not_molang: field is not a number or a Molang expression"
        ]
    );
    let rate = legacy.components.get::<EmitterRateInstant>().unwrap();
    assert_eq!(rate.num_particles, number(0.0));
}

/// The 1.20.80 reader keeps an expression object with its version.
#[test]
fn the_1_20_80_reader_keeps_an_expression_object_with_its_version() {
    let components = r#"{"minecraft:emitter_lifetime_once": {}, "minecraft:emitter_rate_instant": {"num_particles": {"expression": "5", "version": 12}}}"#;
    let cereal = loaded(&document(CEREAL, &format!(r#""components": {components}"#)));
    assert_eq!(findings(cereal.diagnostics()), [] as [&str; 0]);
    let rate = cereal.components.get::<EmitterRateInstant>().unwrap();
    assert_eq!(rate.num_particles, object("5", 12));
}

/// The legacy Molang reader takes a number or a string: anything else is its line and the
/// field's default (the helper's default for the field, not 0).
#[test]
fn the_legacy_reader_tells_what_is_no_number_or_string_and_takes_the_default() {
    let at_radius = format!("{COMPONENTS}/minecraft:emitter_shape_sphere/radius");
    for bad in ["[1]", "null", "{}", r#"{"expression": "1", "version": 1}"#] {
        let effect = loaded(&sphere(LEGACY, bad));
        assert_eq!(
            findings(effect.diagnostics()),
            [format!(
                "Error {at_radius} particle/not_molang: field is not a number or a Molang expression"
            )],
            "{bad}"
        );
        assert_eq!(radius(&effect), Some(number(1.0)), "{bad}");
    }
}

/// The 1.20.80 reader takes a number, a string or an expression object: anything else is
/// refused.
#[test]
fn the_1_20_80_reader_refuses_what_is_no_number_string_or_object() {
    let at_radius = format!("{COMPONENTS}/minecraft:emitter_shape_sphere/radius");
    for bad in ["[1]", "null", "{}"] {
        let refused = refusal(&sphere(CEREAL, bad));
        assert!(
            refused.starts_with(&format!("Error {at_radius} core/invalid_type")),
            "{bad}"
        );
    }
    // The object form is the 1.20.80 reader's own.
    let cereal = loaded(&sphere(CEREAL, r#"{"expression": "1", "version": 1}"#));
    assert_eq!(radius(&cereal), Some(object("1", 1)));
    assert!(refusal(&sphere(CEREAL, "true")).contains("core/invalid_type"));
}

/// A bool passes the legacy reader as its number, which the 1.20.80 reader can hold; the
/// value is written as that number, noted at the member.
#[test]
fn a_legacy_bool_is_read_as_its_number() {
    let at_radius = format!("{COMPONENTS}/minecraft:emitter_shape_sphere/radius");
    let effect = loaded(&sphere(LEGACY, "true"));
    assert_eq!(
        findings(effect.diagnostics()),
        [format!(
            "Info {at_radius} core/value_rewritten: value held in another form than it is written in"
        )]
    );
    assert_eq!(radius(&effect), Some(number(1.0)));
    assert_eq!(radius(&loaded(&sphere(LEGACY, "false"))), Some(number(0.0)));
}

/// A legacy bool is the number the 1.20.80 reader can hold, and is written as it.
#[test]
fn a_legacy_bool_is_upgraded_to_its_number() {
    let effect = loaded(&rate(LEGACY, "true"));
    assert_eq!(num_particles(&effect), number(1.0));
    assert_eq!(rate_member(&effect, "num_particles"), json("1"));
}

/// The legacy reader takes a boolean at a Molang member, and the effect is written with the
/// number it stands for: noted at the member.
#[test]
fn a_boolean_at_a_legacy_particle_molang_member_is_written_as_its_number_and_noted() {
    let (found, written) = legacy_loaded_and_written(
        r#""minecraft:emitter_rate_instant":{"num_particles":true},"minecraft:emitter_lifetime_once":{"active_time":1},"minecraft:particle_initial_speed":false"#,
        "",
    );
    assert_eq!(
        found,
        [
            format!(
                "core/value_rewritten Info at {COMPONENTS}/minecraft:emitter_rate_instant/num_particles"
            ),
            format!("core/value_rewritten Info at {COMPONENTS}/minecraft:particle_initial_speed"),
        ]
    );
    assert!(
        written.contains(r#""num_particles": 1"#) && !written.contains("true"),
        "{written}"
    );
    let (found, _) = legacy_loaded_and_written(
        r#""minecraft:emitter_rate_instant":{"num_particles":1},"minecraft:emitter_lifetime_once":{"active_time":1},"minecraft:particle_initial_speed":0"#,
        "",
    );
    assert_eq!(found, [] as [&str; 0]);
}

/// Read as it was written, the legacy effect holds its booleans: nothing is rewritten or
/// noted, the 1.10.0 text spells the boolean, and it reads back as the document it was.
#[test]
fn a_legacy_particle_read_as_written_keeps_a_boolean_at_a_molang_member() {
    let text = r#"{"format_version":"1.10.0","particle_effect":{"description":{"identifier":"demo:spark","basic_render_parameters":{"material":"particles_alpha","texture":"textures/particle/particles"}},"components":{"minecraft:emitter_rate_instant":{"num_particles":true},"minecraft:emitter_lifetime_once":{"active_time":1}}}}"#;
    let as_read = ParticleEffect::parse_as_written(&path(), text.as_bytes(), &context())
        .expect("loads as it was written");
    assert!(
        as_read
            .diagnostics()
            .iter()
            .all(|f| f.code.kind() != bedrock_addon_core::diagnostic::Kind::Rewritten),
        "{:?}",
        as_read.diagnostics()
    );
    let written = as_read.to_json().expect("written as it was read");
    assert!(written.contains(r#""num_particles": true"#), "{written}");
    let again = ParticleEffect::parse_as_written(&path(), written.as_bytes(), &context())
        .expect("the written text loads");
    assert_eq!(again.value(), as_read.value(), "{written}");
    assert_eq!(again.to_json().expect("written again"), written);
}

/// A present but unusable `creation_expression` is 1, an absent one 0.
#[test]
fn an_unusable_legacy_creation_expression_is_1_and_an_absent_one_0() {
    let init = loaded(&effect(
        LEGACY,
        r#""minecraft:emitter_initialization": {"creation_expression": []}"#,
    ));
    let init = init.components.get::<EmitterInitialization>().unwrap();
    assert_eq!(init.creation_expression, Some(number(1.0)));
    assert_eq!(init.per_update_expression, None);
    assert_eq!(init.per_update_expression(), number(0.0));
}

/// A legacy sphere whose radius would not compile and whose offset has two strings.
#[cfg(not(feature = "molang"))]
fn sphere_with_three_expressions() -> String {
    effect(
        LEGACY,
        r#""minecraft:emitter_shape_sphere": {"radius": "1 +", "offset": ["variable.x", 0, "variable.z"]}"#,
    )
}

/// Without the `molang` feature nothing is compiled: one info says how many expressions the
/// document holds.
#[cfg(not(feature = "molang"))]
#[test]
fn without_the_molang_feature_the_expressions_are_counted() {
    let effect = loaded(&sphere_with_three_expressions());
    assert_eq!(
        texts(effect.diagnostics()),
        [
            "Info particle_effect core/molang_not_checked: 3 Molang field(s) not checked: the `molang` feature is off"
        ]
    );
}

/// Without the `molang` feature a legacy source that would not compile is kept.
#[cfg(not(feature = "molang"))]
#[test]
fn without_the_molang_feature_a_source_that_would_not_compile_is_kept() {
    let effect = loaded(&sphere_with_three_expressions());
    let sphere = effect.components.get::<EmitterShapeSphere>().unwrap();
    assert_eq!(sphere.radius, Some(object("1 +", 13)));
}

/// Without the `molang` feature a document without an expression gets no info.
#[cfg(not(feature = "molang"))]
#[test]
fn without_the_molang_feature_a_document_without_an_expression_gets_no_info() {
    assert_eq!(
        texts(loaded(&effect(CEREAL, "")).diagnostics()),
        [] as [&str; 0]
    );
}

/// An object's version is unconstrained: one no query table knows resolves no query, the
/// parser's line is a kept error, and the document loads with the node kept.
#[cfg(feature = "molang")]
#[test]
fn an_expression_of_an_unknown_version_resolves_no_query_and_loads() {
    let at = "particle_effect/components/minecraft:emitter_rate_instant/num_particles";
    let future = loaded(&rate(
        CEREAL,
        r#"{"expression": "query.is_baby", "version": 99}"#,
    ));
    assert_eq!(num_particles(&future), object("query.is_baby", 99));
    let found = molang_findings(future.diagnostics());
    assert!(
        found.contains(&format!("Error {at} core/invalid_molang")),
        "{found:#?}"
    );
    let messages: Vec<String> = future
        .diagnostics()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(
        messages.iter().any(|m| m.contains(
            "Failed to resolve query query.is_baby.  Either the query does not exist or it is not supported in this context."
        )),
        "{messages:#?}"
    );
    assert!(!future.diagnostics().has_errors());
}

/// Version −1 is compiled (the game has a development assert only), with an info.
#[cfg(feature = "molang")]
#[test]
fn an_expression_of_version_minus_1_is_compiled_with_an_info() {
    let minus = loaded(&rate(CEREAL, r#"{"expression": "1", "version": -1}"#));
    assert_eq!(num_particles(&minus), object("1", -1));
    let found: Vec<_> = minus
        .diagnostics()
        .iter()
        .map(|d| (d.severity, d.location.json_path.to_string(), d.code.id()))
        .collect();
    assert_eq!(
        found,
        [(
            Severity::Info,
            format!("{COMPONENTS}/minecraft:emitter_rate_instant/num_particles"),
            "core/molang_lint"
        )]
    );
}

/// A version the tables know has nothing to say.
#[cfg(feature = "molang")]
#[test]
fn an_expression_of_a_known_version_has_nothing_to_say() {
    let known = loaded(&rate(
        CEREAL,
        r#"{"expression": "query.is_baby", "version": 13}"#,
    ));
    assert_eq!(texts(known.diagnostics()), [] as [&str; 0]);
}

/// Particle Molang compiles against the client's queries.
#[cfg(feature = "molang")]
#[test]
fn particle_molang_compiles_against_the_client_s_queries() {
    let effect = loaded(&effect(
        CEREAL,
        r#""minecraft:particle_initialization": {"per_update_expression": "variable.d = query.distance_from_camera; variable.n = query.effect_particle_count;"}, "minecraft:emitter_lifetime_expression": {"activation_expression": "query.is_on_screen"}"#,
    ));
    assert_eq!(texts(effect.diagnostics()), [] as [&str; 0]);
    assert!(effect.components.get::<ParticleInitialization>().is_some());
    assert!(
        effect
            .components
            .get::<EmitterLifetimeExpression>()
            .is_some()
    );
}

/// A legacy member that does not compile becomes its default constant. The Molang parser's
/// line is a content-log error after which the effect loads: a kept error.
#[cfg(feature = "molang")]
#[test]
fn a_legacy_member_that_does_not_compile_becomes_its_default_constant() {
    let at = "particle_effect/components/minecraft:emitter_shape_sphere/radius";
    let legacy = loaded(&sphere(LEGACY, r#""1 +""#));
    assert_eq!(radius(&legacy), Some(number(1.0)));
    assert_eq!(
        molang_findings(legacy.diagnostics()),
        [format!("Error {at} core/invalid_molang")]
    );
    assert!(
        !legacy.diagnostics().has_errors(),
        "a legacy Molang line rejects"
    );
}

/// A 1.20.80 member that does not compile keeps its text; its line is a kept error.
#[cfg(feature = "molang")]
#[test]
fn a_1_20_80_member_that_does_not_compile_keeps_its_text() {
    let at = "particle_effect/components/minecraft:emitter_shape_sphere/radius";
    let cereal = loaded(&sphere(CEREAL, r#""1 +""#));
    assert_eq!(
        radius(&cereal),
        Some(Molang::Expr(MolangSource::string("1 +", RawVersion(13))))
    );
    assert_eq!(
        molang_findings(cereal.diagnostics()),
        [format!("Error {at} core/invalid_molang")]
    );
    assert!(
        !cereal.diagnostics().has_errors(),
        "a 1.20.80 Molang line rejects"
    );
}

/// A legacy event's expression that does not compile keeps its text; its line is a kept
/// error.
#[cfg(feature = "molang")]
#[test]
fn a_legacy_event_expression_that_does_not_compile_keeps_its_text() {
    let event = loaded(&effect_with(
        LEGACY,
        r#""events": {"e": {"expression": "1 +"}}"#,
    ));
    assert_eq!(
        event.events.as_ref().unwrap()["e"].expression,
        Some(object("1 +", 13))
    );
    assert_eq!(
        molang_findings(event.diagnostics()),
        ["Error particle_effect/events/e/expression core/invalid_molang"]
    );
    assert!(
        !event.diagnostics().has_errors(),
        "a legacy event's Molang line rejects"
    );
}

/// An expression of an event node behind a node the legacy reader leaves out (one that is no
/// object, a random option without a weight) is told at the index the file has it at.
#[cfg(feature = "molang")]
#[test]
fn an_expression_behind_a_node_left_out_is_told_at_the_index_of_the_file() {
    let event = loaded(&effect_with(
        LEGACY,
        r#""events": {"e": {"sequence": [7, {"expression": "1 +"}], "randomize": [{}, {"weight": 1, "expression": "1 +", "sequence": [7, 7, {"expression": "1 +"}]}]}}"#,
    ));
    let at = "Error particle_effect/events/e";
    assert_eq!(
        molang_findings(event.diagnostics()),
        [
            format!("{at}/sequence/1/expression core/invalid_molang"),
            format!("{at}/randomize/1/sequence/2/expression core/invalid_molang"),
            format!("{at}/randomize/1/expression core/invalid_molang"),
        ]
    );
}

/// A legacy effect with seven members that do not compile (a creation expression, the first
/// element of a billboard's size, a lifetime and an activation expression, and a curve's
/// input, range and first node) beside two that do.
#[cfg(feature = "molang")]
fn seven_members_that_do_not_compile() -> bedrock_addon_core::document::Document<ParticleEffect> {
    loaded(&document(
        LEGACY,
        &format!(
            r#""components": {{{BASE}, "minecraft:emitter_initialization": {{"creation_expression": "(", "per_update_expression": "variable.ok = 1;"}}, "minecraft:particle_appearance_billboard": {{"size": ["(", "variable.s"]}}, "minecraft:particle_lifetime_expression": {{"max_lifetime": "("}}, "minecraft:emitter_lifetime_expression": {{"activation_expression": "("}}}}, "curves": {{"variable.c": {{"type": "linear", "input": "(", "horizontal_range": "(", "nodes": ["(", "variable.n"]}}}}"#
        ),
    ))
}

/// The legacy default is the member's own: each element of an array, a curve node, a required
/// member; a member that compiles is kept. Each member that does not is reported once, where
/// it is.
#[cfg(feature = "molang")]
#[test]
fn a_legacy_member_that_does_not_compile_becomes_its_own_default() {
    let effect = seven_members_that_do_not_compile();
    let written = written(&effect);
    let at = |pointer: &str| at(&written, &format!("particle_effect/{pointer}")).cloned();
    assert_eq!(
        at("components/minecraft:emitter_initialization/creation_expression"),
        Some(json("1"))
    );
    assert_eq!(
        at("components/minecraft:emitter_initialization/per_update_expression"),
        Some(json(r#"{"expression": "variable.ok = 1;", "version": 13}"#))
    );
    assert_eq!(
        at("components/minecraft:particle_appearance_billboard/size"),
        Some(json(r#"[1, {"expression": "variable.s", "version": 13}]"#))
    );
    assert_eq!(
        at("components/minecraft:particle_lifetime_expression/max_lifetime"),
        Some(json("1"))
    );
    assert_eq!(
        at("components/minecraft:emitter_lifetime_expression/activation_expression"),
        Some(json("1"))
    );
    assert_eq!(at("curves/variable.c/input"), Some(json("0")));
    assert_eq!(at("curves/variable.c/horizontal_range"), Some(json("1")));
    assert_eq!(
        at("curves/variable.c/nodes"),
        Some(json(r#"[0, {"expression": "variable.n", "version": 13}]"#))
    );
    // Seven rejected members, each reported once, where it is.
    let mut found = molang_findings(effect.diagnostics());
    found.dedup();
    assert_eq!(found.len(), 7, "{found:#?}");
    assert!(found.contains(
        &"Error particle_effect/curves/variable.c/nodes/0 core/invalid_molang".to_owned()
    ));
}

/// The upgraded document, read again, has nothing left to report.
#[cfg(feature = "molang")]
#[test]
fn a_legacy_effect_whose_members_did_not_compile_writes_text_that_loads_clean() {
    let effect = seven_members_that_do_not_compile();
    let again = loaded(&bedrock_addon_core::document::Content::to_json(effect.value()).unwrap());
    assert_eq!(texts(again.diagnostics()), [] as [&str; 0]);
}
