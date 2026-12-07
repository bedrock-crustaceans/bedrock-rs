//! What the particle tests share: loading one document, contexts, document builders and fixture
//! files.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::molang::{Molang, MolangSource, RawVersion};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::pack_identity::PackType;
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_particle::ParticleEffect;
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::json;

/// The file every single-file test loads from.
pub const PATH: &str = "particles/demo.particle.json";

/// The Molang version of the default context's pack (`min_engine_version` 1.21.100).
pub const PACK: RawVersion = RawVersion(13);

/// A resource-pack context with `min_engine_version` `major.minor.patch`.
pub fn pack_context(major: u16, minor: u16, patch: u16) -> LoadContext {
    LoadContext::for_pack(
        &options(),
        Uuid::from_u128(7),
        PackType::Resource,
        Some(MinEngineVersion::new(major, minor, patch)),
        false,
    )
}

/// The load options: with the `molang` feature, the compile check is on.
pub fn options() -> LoadOptions {
    #[allow(unused_mut, reason = "changed with the `molang` feature")]
    let mut options = LoadOptions::default();
    #[cfg(feature = "molang")]
    {
        options.molang = Some(std::sync::Arc::new(
            bedrock_addon_core::molang::MolangCheck::new(),
        ));
    }
    options
}

/// A resource-pack context of a pack at 1.21.100 (Molang version 13).
pub fn context() -> LoadContext {
    pack_context(1, 21, 100)
}

/// The path every single-file test loads from.
pub fn path() -> PackPath {
    PackPath::from_static(PATH)
}

/// Loads `text` as a particle effect.
pub fn load(text: &str, cx: &LoadContext) -> Result<Document<ParticleEffect>, Rejected> {
    ParticleEffect::parse(&path(), text.as_bytes(), cx)
}

/// Loads `text` and requires it to load.
#[track_caller]
pub fn loads(text: &str, cx: &LoadContext) -> Document<ParticleEffect> {
    match load(text, cx) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", texts(&rejected.diagnostics)),
    }
}

/// Loads `text` in the default context and requires it to load.
#[track_caller]
pub fn loaded(text: &str) -> Document<ParticleEffect> {
    loads(text, &context())
}

/// Loads `text` and requires it to be rejected.
#[track_caller]
pub fn rejected(text: &str) -> Diagnostics {
    match load(text, &context()) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The description every test effect has.
pub const DESCRIPTION: &str = r#""description": {"identifier": "demo:spark", "basic_render_parameters": {"material": "particles_alpha", "texture": "textures/particle/particles"}}"#;

/// A lifetime and a rate component: what keeps the legacy parser's two lines away.
pub const BASE: &str = r#""minecraft:emitter_lifetime_once": {}, "minecraft:emitter_rate_instant": {"num_particles": 1}"#;

/// A document of `version` whose payload has `members` after the description.
pub fn document(version: &str, members: &str) -> String {
    format!(r#"{{"format_version": "{version}", "particle_effect": {{{DESCRIPTION}, {members}}}}}"#)
}

/// A document of `version` with the base components and `components` (a JSON object's
/// members; may be empty).
pub fn effect(version: &str, components: &str) -> String {
    let separator = if components.is_empty() { "" } else { ", " };
    document(
        version,
        &format!(r#""components": {{{BASE}{separator}{components}}}"#),
    )
}

/// A document of `version` with the base components and `members` beside them.
pub fn effect_with(version: &str, members: &str) -> String {
    document(version, &format!(r#""components": {{{BASE}}}, {members}"#))
}

/// The two eras the tests name: a legacy version and a cereal one.
pub const LEGACY: &str = "1.10.0";
pub const CEREAL: &str = "1.26.10";

/// The document written back, as JSON.
#[track_caller]
pub fn written(document: &Document<ParticleEffect>) -> bedrock_addon_json::Value {
    json(&document.to_json().expect("the document writes"))
}

/// The value at `pointer` (`/`-separated members and indices) of `value`.
pub fn at<'v>(
    value: &'v bedrock_addon_json::Value,
    pointer: &str,
) -> Option<&'v bedrock_addon_json::Value> {
    let mut value = value;
    for step in pointer.split('/').filter(|step| !step.is_empty()) {
        value = match value.as_array() {
            Some(array) => array.get(step.parse::<usize>().ok()?)?,
            None => value.as_object()?.get(step)?,
        };
    }
    Some(value)
}

/// The component `name` a document writes back.
#[track_caller]
pub fn component(document: &Document<ParticleEffect>, name: &str) -> bedrock_addon_json::Value {
    let written = written(document);
    at(&written, &format!("particle_effect/components/{name}"))
        .cloned()
        .unwrap_or_else(|| panic!("no {name} in {written:?}"))
}

/// The findings that refuse: a kept error refuses nothing.
pub fn errors(diagnostics: &Diagnostics) -> Vec<&Diagnostic> {
    diagnostics.iter().filter(|d| d.rejects()).collect()
}

/// The path of the components of the payload.
pub const COMPONENTS: &str = "particle_effect/components";

/// The findings of a document that loads, as `Severity path code-name: text`.
#[track_caller]
pub fn found(text: &str) -> Vec<String> {
    findings(loaded(text).diagnostics())
}

/// The one finding that refuses a rejected document, as `Severity path code-name: text`.
#[track_caller]
pub fn refusal(text: &str) -> String {
    let d = rejected(text);
    let all = texts(&d);
    assert_eq!(errors(&d).len(), 1, "{all:#?}");
    self::text(errors(&d)[0])
}

/// The `(path, code)` of every finding that refuses `text`, which must be rejected.
#[track_caller]
pub fn refusals(text: &str) -> Vec<(String, &'static str)> {
    errors(&rejected(text))
        .into_iter()
        .map(|d| (d.location.json_path.to_string(), d.code.id()))
        .collect()
}

/// Every error of `found` is a kept error (a content-log error after which the document
/// loads), and there are `count` of them.
#[track_caller]
pub fn assert_kept_errors(found: &Diagnostics, count: usize) {
    let errors: Vec<_> = found
        .iter()
        .filter(|d| d.severity == bedrock_addon_core::diagnostic::Severity::Error)
        .collect();
    assert_eq!(errors.len(), count, "{found:?}");
    assert!(errors.iter().all(|d| d.kept), "{found:?}");
}

/// The findings as `Severity path code-name: text`, for assertions.
pub fn texts(diagnostics: &Diagnostics) -> Vec<String> {
    diagnostics.iter().map(text).collect()
}

/// One finding as `Severity path code-name: text`.
pub fn text(d: &Diagnostic) -> String {
    format!(
        "{:?} {} {}: {}",
        d.severity,
        d.location.json_path,
        d.code.id(),
        d.code
    )
}

/// The findings other than the info that Molang was not checked (a build without `molang`).
pub fn findings(diagnostics: &Diagnostics) -> Vec<String> {
    diagnostics
        .iter()
        .filter(|d| !matches!(d.code.id(), "core/molang_not_checked"))
        .map(text)
        .collect()
}

/// Whether a finding is exactly `expected` (`Severity path code-name: text`).
#[track_caller]
pub fn assert_has(diagnostics: &Diagnostics, expected: &str) {
    let all = texts(diagnostics);
    assert!(
        all.iter().any(|text| text == expected),
        "no {expected:?} in {all:#?}"
    );
}

/// Whether no finding has the text `text` at the end.
#[track_caller]
pub fn assert_lacks(diagnostics: &Diagnostics, text: &str) {
    let all = texts(diagnostics);
    assert!(
        !all.iter().any(|found| found.ends_with(text)),
        "{text:?} in {all:#?}"
    );
}

/// A Molang string as the 1.20.80 reader holds it in the default context.
pub fn expr(text: &str) -> Molang {
    Molang::Expr(MolangSource::string(text, PACK))
}

/// A Molang object form.
pub fn object(text: &str, version: i16) -> Molang {
    Molang::Expr(MolangSource::object(text, RawVersion(version)))
}

/// A Molang constant.
pub fn number(x: f32) -> Molang {
    Molang::Const(x)
}

/// The fixture `<rest>` of the particle family.
pub fn fixture_dir(rest: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR")).join(rest)
}

/// A fixture file's text.
pub fn fixture(rest: &str) -> String {
    let path = fixture_dir(rest);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A document of each era with a point and a sphere emitter, as `(version, whether the legacy
/// struct reads it, text)`.
pub fn documents_of_each_era() -> Vec<(&'static str, bool, String)> {
    [
        (LEGACY, true),
        ("1.20.79", true),
        ("1.20.80", false),
        (CEREAL, false),
        ("1.26.70", false),
    ]
    .into_iter()
    .map(|(version, legacy)| {
        let text = effect(
            version,
            r#""minecraft:emitter_shape_point": {}, "minecraft:emitter_shape_sphere": {"radius": "variable.r"}"#,
        );
        (version, legacy, text)
    })
    .collect()
}

/// A sphere radius, a kill plane and a collision drag beyond `f32`.
pub fn beyond_f32(version: &str) -> String {
    effect(
        version,
        r#""minecraft:emitter_shape_sphere": {"radius": 1e39}, "minecraft:particle_kill_plane": [0, -1e39, 0, 1e39], "minecraft:particle_motion_collision": {"collision_radius": 0.1, "collision_drag": -1e300}"#,
    )
}

/// The `core/dropped_field` notes of `text`, which must load, as `Severity path`.
#[track_caller]
pub fn dropped(text: &str) -> Vec<String> {
    loaded(text)
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/dropped_field")
        .map(|f| format!("{:?} {}", f.severity, f.location.json_path))
        .collect()
}

/// The information notes of `text`, which must load, about what the legacy parser leaves out
/// (`core/dropped_field`) or reads as nothing (`core/invalid_type`), as `code path`.
#[track_caller]
pub fn notes_of_what_is_left_out(text: &str) -> Vec<String> {
    loaded(text)
        .diagnostics()
        .iter()
        .filter(|f| f.severity == bedrock_addon_core::diagnostic::Severity::Info)
        .filter(|f| matches!(f.code.id(), "core/dropped_field" | "core/invalid_type"))
        .map(|f| format!("{} {}", f.code.id(), f.location.json_path))
        .collect()
}

/// The members a 1.20.80 document has at every level, each with one member it does not know:
/// the render parameters, the description, a component, a curve, an event, a random option
/// and the payload.
pub const UNKNOWN_AT_EVERY_LEVEL: &str = r#"{"description": {"identifier": "demo:spark", "basic_render_parameters": {"material": "m", "texture": "t", "a": 1}, "b": 2}, "components": {"minecraft:emitter_rate_instant": {"num_particles": 1, "c": 3}}, "curves": {"variable.c": {"type": "linear", "input": 0, "nodes": [0], "d": 4}}, "events": {"e": {"log": "x", "f": 5, "randomize": [{"weight": 1, "g": 6}]}}, "extra": {"h": 7}}"#;

/// A 1.10.0 effect of the `components` (a JSON object's members) with `members` after them (a
/// leading comma each): what its load in the default context says (`code Severity at path`,
/// the Molang note aside), and the text it is written as, on one line. The written text has
/// to load.
#[track_caller]
pub fn legacy_loaded_and_written(components: &str, members: &str) -> (Vec<String>, String) {
    let document = loaded(&document(
        LEGACY,
        &format!(r#""components": {{{components}}}{members}"#),
    ));
    let told = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() != "core/molang_not_checked")
        .map(|f| {
            format!(
                "{} {:?} at {}",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    let written = document.to_json().expect("written");
    loaded(&written);
    (
        told,
        written.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

/// A valid effect built in code: `demo:spark` with a rate component.
pub fn built_effect() -> ParticleEffect {
    let mut effect = ParticleEffect::new(
        bedrock_addon_core::id::ParticleId::parse("demo:spark"),
        "particles_alpha",
        "textures/particle/particles",
    );
    effect.components.insert(
        bedrock_addon_family_particle::component::EmitterRateInstant {
            num_particles: number(1.0),
            ..bedrock_addon_family_particle::component::EmitterRateInstant::default()
        },
    );
    effect
}
