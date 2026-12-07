//! What the atomic client entity tests need: resource-pack contexts, loading one file, finding
//! diagnostics by code and vanilla text, round trips and the fixture files. `bedrock_addon`'s
//! atomic client entity tests include this file; their in-memory resource stacks are its
//! `tests/common/min_engine_stacks.rs`.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::id::EntityClientAtomicId;
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_entity_client_atomic::EntityClientAtomic;
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{clean, line, lines, loaded, rejected, round_trip};

/// A resource pack at `min_engine_version` `a.b.c`. The family compiles no Molang, so the
/// context has no compile check.
pub fn rp(a: u16, b: u16, c: u16) -> LoadContext {
    let mut cx = LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        PackType::Resource,
        Some(MinEngineVersion::new(a, b, c)),
        false,
    );
    cx.molang_version =
        bedrock_addon_core::molang::pack_molang_version(cx.min_engine_version.as_ref());
    cx
}

/// The fixtures' context: `min_engine_version` 1.21.0.
pub fn cx() -> LoadContext {
    rp(1, 21, 0)
}

/// Loads `text` as an atomic client entity file.
pub fn atomic(text: &str, cx: &LoadContext) -> Result<Document<EntityClientAtomic>, Rejected> {
    EntityClientAtomic::parse(
        &PackPath::from_static("atomic_client_entities/wisp.json"),
        text.as_bytes(),
        cx,
    )
}

/// The finding with code `name` and severity, if any.
pub fn find<'d>(d: &'d Diagnostics, name: &str, severity: Severity) -> Option<&'d Diagnostic> {
    d.iter()
        .find(|f| f.code.id() == name && f.severity == severity)
}

/// Requires a finding with code `name`, `severity` and vanilla's `text` exactly.
#[track_caller]
pub fn expect(d: &Diagnostics, name: &str, severity: Severity, text: &str) {
    assert!(
        d.iter()
            .any(|f| f.code.id() == name && f.severity == severity && f.code.to_string() == text),
        "no {severity:?} {name} \"{text}\" in\n{}",
        lines(d).join("\n")
    );
}

/// Requires a finding with code `name` and `severity` at the JSON path `path`.
#[track_caller]
pub fn expect_at(d: &Diagnostics, name: &str, severity: Severity, path: &str) {
    assert!(
        d.iter().any(|f| f.code.id() == name
            && f.severity == severity
            && f.location.json_path.to_string() == path),
        "no {severity:?} {name} at {path} in\n{}",
        lines(d).join("\n")
    );
}

/// Requires a finding with code `name` and `severity` whose text starts with `prefix`.
#[track_caller]
pub fn expect_prefix(d: &Diagnostics, name: &str, severity: Severity, prefix: &str) {
    assert!(
        d.iter().any(|f| f.code.id() == name
            && f.severity == severity
            && f.code.to_string().starts_with(prefix)),
        "no {severity:?} {name} \"{prefix}…\" in\n{}",
        lines(d).join("\n")
    );
}

/// Requires no finding with code `name`.
#[track_caller]
pub fn none(d: &Diagnostics, name: &str) {
    assert!(
        d.iter().all(|f| f.code.id() != name),
        "{}",
        lines(d).join("\n")
    );
}

/// Requires exactly one finding at warning level or above: the warning with code `name` at
/// `path`.
#[track_caller]
pub fn only_warning_at(d: &Diagnostics, name: &str, path: &str) {
    expect_at(d, name, Severity::Warning, path);
    let told = d.at_least(Severity::Warning).count();
    assert_eq!(told, 1, "{}", lines(d).join("\n"));
}

/// Requires `name` at information at `path` and nothing at warning level or above.
#[track_caller]
pub fn only_info_at(d: &Diagnostics, name: &str, path: &str) {
    expect_at(d, name, Severity::Info, path);
    let told = d.at_least(Severity::Warning).count();
    assert_eq!(told, 0, "{}", lines(d).join("\n"));
}

/// Requires no finding at all.
#[track_caller]
pub fn silent(d: &Diagnostics) {
    assert!(d.is_empty(), "{}", lines(d).join("\n"));
}

/// The fixture directory of the atomic client entity family. `bedrock_addon`'s tests include
/// this file too, so the folder is named by the family's crate, not by the package that
/// compiles it.
pub fn fixtures() -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/entity_client_atomic")
}

/// A fixture file's text.
pub fn fixture(name: &str) -> String {
    std::fs::read_to_string(fixtures().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The findings of a load, loaded or not.
pub fn findings<T>(result: Result<Document<T>, Rejected>) -> Diagnostics {
    match result {
        Ok(document) => document.diagnostics().clone(),
        Err(rejected) => rejected.diagnostics,
    }
}

/// One finding as a line with its span and the text the span covers in `text`.
pub fn spanned(f: &Diagnostic, text: &str) -> String {
    let covered = f.location.span.map(|span| {
        let start = span.offset as usize;
        let end = start + span.len as usize;
        (
            span.offset,
            span.len,
            text.get(start..end)
                .unwrap_or("<outside the text>")
                .to_owned(),
        )
    });
    format!("{} @ {covered:?}", line(f))
}

/// Requires the findings of `text`, which holds the numbers `beyond` (each beyond `f32`), to
/// be the findings of the same text with each of them replaced by `within` (in range, and as
/// long), code, path, message and span alike, beside one `InvalidValue` information for each
/// number, whose span is the number's token. `load` gives a text's findings.
#[track_caller]
pub fn clamp_changes_no_other_finding(
    text: &str,
    beyond: &[(&str, &str, &str)],
    load: impl Fn(&str) -> Diagnostics,
) {
    let mut in_range = text.to_owned();
    for (token, within, _) in beyond {
        assert_eq!(token.len(), within.len(), "{token} {within}");
        assert_eq!(text.matches(token).count(), 1, "{token} in {text}");
        in_range = in_range.replace(token, within);
    }
    // The clamp's information is ours and carries no vanilla text.
    let is_clamp = |f: &Diagnostic| {
        f.code.id() == "core/invalid_value"
            && f.severity == Severity::Info
            && f.code.to_string() == "invalid value"
            && beyond
                .iter()
                .any(|(_, _, path)| f.location.json_path.to_string() == *path)
    };
    let found = load(text);
    let others: Vec<String> = found
        .iter()
        .filter(|f| !is_clamp(f))
        .map(|f| spanned(f, text))
        .collect();
    // A finding that spans a value holding a number (a missing member spans its object) covers
    // that number in the one text and its in-range stand-in in the other.
    let expected: Vec<String> = load(&in_range)
        .iter()
        .map(|f| {
            beyond
                .iter()
                .fold(spanned(f, &in_range), |line, (token, within, _)| {
                    line.replace(within, token)
                })
        })
        .collect();
    assert_eq!(others, expected, "the findings beside the clamp's");
    for (token, _, path) in beyond {
        let warning = found
            .iter()
            .find(|f| is_clamp(f) && f.location.json_path.to_string() == *path)
            .unwrap_or_else(|| {
                panic!(
                    "no clamp warning at {path} in\n{}",
                    lines(&found).join("\n")
                )
            });
        let span = warning.location.span.expect("the clamp warning has a span");
        let start = span.offset as usize;
        assert_eq!(&text[start..start + span.len as usize], *token, "{path}");
    }
}

/// The `InvalidValue` warning of a clamped number at `path`: its span must be exactly the
/// bytes `at..at + len` of the file, the number's own token.
#[track_caller]
pub fn clamp_warning_is_at(d: &Diagnostics, path: &str, at: usize, len: usize) {
    let warning = d
        .iter()
        .find(|f| {
            f.code.id() == "core/invalid_value"
                && f.severity == Severity::Info
                && f.code.to_string() == "invalid value"
                && f.location.json_path.to_string() == path
        })
        .unwrap_or_else(|| panic!("no clamp warning at {path} in\n{}", lines(d).join("\n")));
    let span = warning.location.span.expect("the clamp warning has a span");
    assert_eq!(
        (span.offset as usize, span.len as usize),
        (at, len),
        "{path}"
    );
}

/// A beta document whose payload is `payload` (a JSON object).
pub fn beta(payload: &str) -> String {
    format!(r#"{{"format_version": "beta", "minecraft:atomic_client_entity": {payload}}}"#)
}

/// A beta `demo:wisp` with `members` after the identifier and `rest` after the description.
pub fn wisp(members: &str, rest: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    let rest_comma = if rest.is_empty() { "" } else { ", " };
    beta(&format!(
        r#"{{"description": {{"identifier": "demo:wisp"{comma}{members}}}{rest_comma}{rest}}}"#
    ))
}

/// A `demo:wisp` whose box is `width` by `height`.
pub fn boxed(width: &str, height: &str) -> String {
    wisp(
        "",
        &format!(
            r#""components": {{"minecraft:aabb_dimensions": {{"width": {width}, "height": {height}}}}}"#
        ),
    )
}

/// A `demo:wisp` whose `components` are `components` (the members of the JSON object).
pub fn with_components(components: &str) -> String {
    wisp("", &format!(r#""components": {{{components}}}"#))
}

/// The description's path.
pub const DESCRIPTION: &str = "minecraft:atomic_client_entity/description";

/// The path of the components.
pub const COMPONENTS: &str = "minecraft:atomic_client_entity/components";

/// The path of the box's width.
pub const WIDTH_AT: &str =
    "minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/width";

/// The path of the box's height.
pub const HEIGHT_AT: &str =
    "minecraft:atomic_client_entity/components/minecraft:aabb_dimensions/height";

/// The text of a version no struct reads, before the version.
pub const NO_PARSER: &str = "unsupported version: no parser available for version ";

/// The constraint's text of a number below zero.
pub const NOT_NEGATIVE: &str = "the input must be a number >= 0";

/// The identifier `text`.
pub fn id(text: &str) -> EntityClientAtomicId {
    EntityClientAtomicId::parse(text)
}

/// Requires no finding with one of the codes `ids`.
#[track_caller]
pub fn none_of_ids(d: &Diagnostics, ids: &[&str]) {
    assert!(
        d.iter().all(|f| !ids.contains(&f.code.id())),
        "{}",
        lines(d).join("\n")
    );
}

/// The findings of `text` read in the fixtures' context, loaded or not.
pub fn atomic_findings(text: &str) -> Diagnostics {
    findings(atomic(text, &cx()))
}

/// The description members of `text`, as JSON.
pub fn description_of(text: &str) -> bedrock_addon_json::Value {
    let json: bedrock_addon_json::Value = bedrock_addon_json::from_str_jsonc(text).unwrap();
    json.as_object().unwrap()["minecraft:atomic_client_entity"]
        .as_object()
        .unwrap()["description"]
        .clone()
}

/// A `scripts` with `animate` alone, naming the one animation.
pub fn partial_scripts() -> String {
    wisp(
        r#""animations": {"idle": "animation.wisp.idle"}, "scripts": {"animate": ["idle"]}"#,
        "",
    )
}

/// A box of 1 by 2 under the 1.26.60 key.
pub fn box_of_1_by_2() -> String {
    with_components(r#""minecraft:aabb_dimensions": {"width": 1, "height": 2}"#)
}

/// A `minecraft:companion_block_avoidance` with its offsets and nothing else.
pub fn avoidance_with_defaults() -> String {
    with_components(
        r#""minecraft:companion_block_avoidance": {"backup_anchor_offsets": [[0, 0.6, -0.8], [1, 2, 3]]}"#,
    )
}

/// A `minecraft:companion_block_avoidance` that writes every member.
pub fn avoidance_with_every_member() -> String {
    with_components(
        r#""minecraft:companion_block_avoidance": {"backup_anchor_offsets": [], "require_hidden_before_fallback": true, "anchor_switch_cooldown": 65535}"#,
    )
}

/// An empty `minecraft:companion_block_clipping`.
pub fn empty_clipping() -> String {
    with_components(r#""minecraft:companion_block_clipping": {}"#)
}

/// A `minecraft:companion_block_clipping` whose hide boundary writes one member.
pub fn clipping_with_one_boundary_member() -> String {
    with_components(
        r#""minecraft:companion_block_clipping": {"hide_boundary": {"margin": 2}, "min_hidden_seconds": 0}"#,
    )
}

/// A document whose two sides are `token`, which stands before them in a comment, in string
/// values and in a key.
pub fn sides_after_their_own_text(token: &str) -> String {
    format!(
        r#"{{"format_version": "beta", "minecraft:atomic_client_entity": {{
  "description": {{
    "identifier": "demo:wisp", // "width": {token}
    "materials": {{"{token}": "{token}"}},
    "textures": {{"default": "textures/{token}"}},
    "scripts": {{"initialize": ["variable.width = {token};"]}}
  }},
  /* "height": {token} */
  "components": {{"minecraft:aabb_dimensions": {{"height": {token}, "width": {token}}}}}
}}}}"#
    )
}
