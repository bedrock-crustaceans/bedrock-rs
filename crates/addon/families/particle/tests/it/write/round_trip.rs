//! Round trips: what is written loads back to the value it was written from.

use bedrock_addon_core::document::{Content, JsonDocument as _};
use bedrock_addon_core::versioning::VersionStruct;
use bedrock_addon_family_particle::ParticleEffect;
use bedrock_addon_family_particle::history::ParticleHistory;
use bedrock_addon_json::Number;

use crate::common::{
    BASE, CEREAL, LEGACY, at, beyond_f32, built_effect, context, effect, findings, fixture, json,
    loaded, loads, pack_context, path, written,
};

#[test]
fn a_built_effect_writes_text_that_loads_back_equal() {
    let effect = built_effect();
    let text = effect.to_json().unwrap();
    let again = loaded(&text);
    assert_eq!(again.value(), &effect);
    assert_eq!(findings(again.diagnostics()), [] as [&str; 0]);
    assert!(text.contains(r#""format_version": "1.20.80""#), "{text}");
}

/// The same value read from both eras writes the same 1.20.80 members where the upgrade adds
/// none.
#[test]
fn a_legacy_document_is_written_as_a_1_20_80_document() {
    let legacy = loaded(&effect(LEGACY, ""));
    let text = legacy.to_json().unwrap();
    assert!(text.contains(r#""format_version": "1.20.80""#));
    let again = loaded(&text);
    assert_eq!(again.value(), legacy.value());
    assert!(!again.version().upgraded);
}

/// The upgraded text of the document with every component is a 1.20.80 document of the same
/// value.
#[test]
fn a_document_with_every_component_of_1_10_0_writes_text_that_loads_back_equal() {
    let effect = loaded(&fixture("upgrade_every_component.before.json"));
    let again = loaded(&effect.to_json().unwrap());
    assert_eq!(again.value(), effect.value());
    assert_eq!(findings(again.diagnostics()), [] as [&str; 0]);
}

/// Written back and read again, the vanilla arrow spell emitter is the same document; the text
/// names every member the file has.
#[test]
fn the_vanilla_arrow_spell_emitter_writes_back_as_it_was_read() {
    let text = fixture("vanilla/arrowspell.json");
    let effect = loads(&text, &pack_context(1, 13, 0));
    let rewritten = effect.to_json().unwrap();
    let again = loads(&rewritten, &pack_context(1, 13, 0));
    assert_eq!(again.value(), effect.value());
    assert_eq!(again.to_json().unwrap(), rewritten);
    let source = json(&text);
    let payload = |value: &bedrock_addon_json::Value| at(value, "particle_effect").cloned();
    assert_eq!(payload(&written(&effect)), payload(&source));
}

#[test]
fn the_vanilla_geyser_writes_text_that_loads_back_equal() {
    let text = fixture("vanilla/geyser_plume.particle.json");
    let effect = loads(&text, &pack_context(1, 26, 30));
    let again = loads(&effect.to_json().unwrap(), &pack_context(1, 26, 30));
    assert_eq!(again.value(), effect.value());
}

/// A number read as the largest finite float is written as it: read again it is the same
/// value, without the information.
#[test]
fn a_number_beyond_f32_writes_text_that_loads_without_a_finding() {
    for version in [LEGACY, CEREAL] {
        let effect = loaded(&beyond_f32(version));
        let again =
            loaded(&bedrock_addon_core::document::Content::to_json(effect.value()).unwrap());
        assert_eq!(again.value(), effect.value(), "{version}");
        assert_eq!(findings(again.diagnostics()), [] as [&str; 0], "{version}");
    }
}

/// What is written back for an integer literal too long for 64 bits: the author's digits are
/// not kept. A typed member holds the nearest `f32` and writes its shortest decimal, and the
/// text is stable from there.
#[test]
fn a_wide_integer_is_written_back_as_the_shortest_decimal_of_the_float_it_was_read_as() {
    const DIGITS: &str = "123456789012345678901";
    for version in [LEGACY, CEREAL] {
        let effect = loaded(&effect(
            version,
            &format!(
                r#""minecraft:particle_motion_collision": {{"collision_radius": 0.1, "collision_drag": {DIGITS}, "enabled": {DIGITS}}}"#
            ),
        ));
        let text = effect.to_json().unwrap();
        assert!(!text.contains(DIGITS), "{version}: {text}");
        let written = json(&text);
        let number = |member: &str| {
            let pointer =
                format!("particle_effect/components/minecraft:particle_motion_collision/{member}");
            at(&written, &pointer)
                .and_then(|value| value.as_number())
                .map(Number::as_f64)
        };
        // The nearest `f32` is 1.2345679e20; its shortest decimal, read as a JSON number.
        assert_eq!(number("collision_drag"), Some(1.234_567_9e20), "{version}");
        assert_eq!(number("enabled"), Some(1.234_567_9e20), "{version}");
        let again = loaded(&text);
        assert_eq!(again.value(), effect.value(), "{version}");
        assert_eq!(again.to_json().unwrap(), text, "{version}");
    }
}

/// The 1.10.0 struct writes the document it read, at its own version.
#[test]
fn the_1_10_0_struct_writes_its_own_document() {
    let text = effect(
        "1.16.0",
        r#""minecraft:emitter_shape_sphere": {"radius": "variable.r"}"#,
    );
    let written = ParticleEffect::parse_as_written(&path(), text.as_bytes(), &context()).unwrap();
    let ParticleHistory::V1_10_0(effect) = written.value() else {
        panic!();
    };
    assert_eq!(effect.write().unwrap(), json(&text));
}

/// A 1.10.0 file the legacy parser stops in is written whole: what the game registered, in the
/// newest format. The writer adds the members the 1.20.80 reader requires and the author did
/// not write (an empty `material` / `texture`, an empty `components`), leaves out what the
/// parser never reached, and the text it writes has no line left to give on reload: one case
/// per place the parser stops at.
#[test]
fn a_legacy_effect_the_parser_stopped_in_is_written_whole_at_its_defaults() {
    let payload = |members: &str| {
        format!(r#"{{"format_version": "1.10.0", "particle_effect": {{{members}}}}}"#)
    };
    let rest = format!(
        r#""components": {{{BASE}}}, "curves": {{"variable.c": {{"type": "linear", "input": 0, "nodes": [0]}}}}, "events": {{"e": {{"log": "x"}}}}"#
    );
    let described = r#""description": {"identifier": "demo:x", "basic_render_parameters": {"material": "m", "texture": "t"}}"#;
    let with = |parameters: &str| {
        payload(&format!(
            r#""description": {{"identifier": "demo:x", "basic_render_parameters": {parameters}}}, {rest}"#
        ))
    };
    let brp = "particle_effect/description/basic_render_parameters";
    let not_found = format!(
        "Error {brp} particle/no_render_parameters: basic_render_parameters not found when reading in particle effect"
    );
    let no_components = "Error particle_effect/components particle/no_components: no components found when reading in particle effect".to_owned();
    // The written document of an effect that has only its description.
    let bare = |material: &str, texture: &str| {
        format!(
            r#"{{"format_version": "1.20.80", "particle_effect": {{"description": {{"identifier": "demo:x", "basic_render_parameters": {{"material": "{material}", "texture": "{texture}"}}}}, "components": {{}}}}}}"#
        )
    };
    // The curves and the event as the upgrade writes them (`expression: 0`).
    let read_before_components = r#"{"format_version": "1.20.80", "particle_effect": {"description": {"identifier": "demo:x", "basic_render_parameters": {"material": "m", "texture": "t"}}, "components": {}, "curves": {"variable.c": {"type": "linear", "input": 0, "nodes": [0]}}, "events": {"e": {"expression": 0, "log": "x"}}}}"#;
    for (stop, text, line, expected) in [
        (
            "no basic_render_parameters",
            payload(&format!(
                r#""description": {{"identifier": "demo:x"}}, {rest}"#
            )),
            not_found.clone(),
            bare("", ""),
        ),
        (
            "basic_render_parameters that is no object",
            with("[]"),
            not_found,
            bare("", ""),
        ),
        (
            "no material",
            with(r#"{"texture": "t"}"#),
            format!("Error {brp}/material particle/no_material: particle has no material!"),
            bare("", "t"),
        ),
        (
            "a material that is no string",
            with(r#"{"material": 1, "texture": "t"}"#),
            format!(
                "Error {brp}/material particle/material_not_string: particle material field isn't a string"
            ),
            bare("", "t"),
        ),
        (
            "no texture",
            with(r#"{"material": "m"}"#),
            format!("Error {brp}/texture particle/no_texture: particle has no texture!"),
            bare("m", ""),
        ),
        (
            "no components",
            payload(&format!(
                r#"{described}, "curves": {{"variable.c": {{"type": "linear", "input": 0, "nodes": [0]}}}}, "events": {{"e": {{"log": "x"}}}}"#
            )),
            no_components.clone(),
            read_before_components.to_owned(),
        ),
        (
            "components that is no object",
            payload(&format!(
                r#"{described}, "components": [], "curves": {{"variable.c": {{"type": "linear", "input": 0, "nodes": [0]}}}}, "events": {{"e": {{"log": "x"}}}}"#
            )),
            no_components,
            read_before_components.to_owned(),
        ),
    ] {
        let effect = loaded(&text);
        // Read: the parser's one line, where it stopped, and the note of each member it did
        // not get to.
        let (lines, notes): (Vec<String>, Vec<String>) = findings(effect.diagnostics())
            .into_iter()
            .partition(|found| found.starts_with("Error"));
        assert_eq!(lines, [line], "{stop}");
        assert!(
            notes
                .iter()
                .all(|note| note.starts_with("Info particle_effect/")
                    && note.ends_with(" core/dropped_field: field dropped")),
            "{stop}: {notes:#?}"
        );
        // Written: exactly this document.
        let text = effect.to_json().unwrap();
        assert_eq!(json(&text), json(&expected), "{stop}\n{text}");
        // Read again: the same effect, and nothing left to say, because the file now has
        // the members whose absence the line was about.
        let again = loaded(&text);
        assert_eq!(again.value(), effect.value(), "{stop}");
        assert_eq!(findings(again.diagnostics()), [] as [&str; 0], "{stop}");
        assert!(!again.version().upgraded, "{stop}");
    }
}
