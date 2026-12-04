//! Helpers of the feature tests. `bedrock_addon`'s feature tests build this file too.

#![allow(dead_code)]

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_feature::{Feature, ScatterFeature, SingleBlockFeature};
use bedrock_addon_shared_scatter::CoordinateRange;

/// A third-party behaviour pack at the engine version.
pub fn cx() -> LoadContext {
    LoadContext::detached()
}

/// A third-party behaviour pack on an engine of `version`.
pub fn engine(major: u16, minor: u16, patch: u16) -> LoadContext {
    let mut cx = LoadContext::detached();
    cx.engine_version = FormatVersion::new(major, minor, patch);
    cx
}

/// A base-game behaviour pack.
pub fn base_game() -> LoadContext {
    let mut cx = LoadContext::detached();
    cx.is_base_game_pack = true;
    cx
}

/// A fixture file under the family's `tests/fixtures/`. This file is built into the family
/// crate's tests and into `bedrock_addon`'s, so it names the family's folder.
pub fn fixture(name: &str) -> String {
    let path = bedrock_addon_test_support::fixture::of("families/feature").join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Loads `json` as a feature file.
pub fn load(json: &str, cx: &LoadContext) -> Result<Document<Feature>, Rejected> {
    Feature::parse(
        &PackPath::from_static("features/test.json"),
        json.as_bytes(),
        cx,
    )
}

/// Loads `json`, which must load.
#[track_caller]
pub fn loads(json: &str, cx: &LoadContext) -> Document<Feature> {
    match load(json, cx) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// Loads `json`, which must be rejected; its findings.
#[track_caller]
pub fn rejects(json: &str, cx: &LoadContext) -> Diagnostics {
    match load(json, cx) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The findings of loading `json`, whether it loads or is refused.
pub fn findings(json: &str, cx: &LoadContext) -> Diagnostics {
    match load(json, cx) {
        Ok(document) => document.diagnostics().clone(),
        Err(rejected) => rejected.diagnostics,
    }
}

/// A document of `version` with the payload `key` holding `members` (a JSON object's members
/// after the description of `demo:x`).
pub fn doc(version: &str, key: &str, members: &str) -> String {
    let sep = if members.trim().is_empty() { "" } else { ", " };
    format!(
        r#"{{"format_version": "{version}", "minecraft:{key}": {{"description": {{"identifier": "demo:x"}}{sep}{members}}}}}"#
    )
}

/// The findings whose code is `name` at `severity`.
pub fn with<'a>(d: &'a Diagnostics, name: &str, severity: Severity) -> Vec<&'a Diagnostic> {
    d.iter()
        .filter(|f| f.code.id() == name && f.severity == severity)
        .collect()
}

/// The single error of `d` with code `name`, at a path ending in `tail`.
#[track_caller]
pub fn error_at(d: &Diagnostics, name: &str, tail: &str) {
    let found = with(d, name, Severity::Error);
    assert!(
        found
            .iter()
            .any(|f| f.location.json_path.to_string().ends_with(tail)),
        "no {name} error at …{tail}: {d:#?}"
    );
}

/// A kept error of code `name` at a path ending in `tail`: a level-3 line of the game after
/// which the feature loads.
#[track_caller]
pub fn kept_at(d: &Diagnostics, name: &str, tail: &str) {
    let found = with(d, name, Severity::Error);
    assert!(
        found
            .iter()
            .any(|f| f.kept && f.location.json_path.to_string().ends_with(tail)),
        "no {name} kept error at …{tail}: {d:#?}"
    );
}

/// Whether some finding's message is exactly `text`.
pub fn has_text(d: &Diagnostics, text: &str) -> bool {
    d.iter().any(|f| f.code.to_string() == text)
}

/// The findings above info.
pub fn above_info(d: &Diagnostics) -> Vec<&Diagnostic> {
    d.iter().filter(|f| f.severity > Severity::Info).collect()
}

/// The findings at warning level or above: `(code name, severity, path)`.
pub fn warnings_and_errors(d: &Diagnostics) -> Vec<(String, Severity, String)> {
    d.iter()
        .filter(|f| f.severity >= Severity::Warning)
        .map(|f| {
            let name = f.code.id().to_owned();
            (name, f.severity, f.location.json_path.to_string())
        })
        .collect()
}

/// The scatter feature of `feature`.
#[track_caller]
pub fn scatter_of(feature: Feature) -> ScatterFeature {
    match feature {
        Feature::Scatter(scatter) => scatter,
        other => panic!("not a scatter feature: {other:?}"),
    }
}

/// The scatter feature of a document that loads in a third-party pack.
#[track_caller]
pub fn scatter(json: &str) -> ScatterFeature {
    scatter_of(loads(json, &cx()).into_value())
}

/// The single block feature of a document that loads in a third-party pack.
#[track_caller]
pub fn single_block(json: &str) -> SingleBlockFeature {
    match loads(json, &cx()).into_value() {
        Feature::SingleBlock(feature) => feature,
        other => panic!("not a single block feature: {other:?}"),
    }
}

/// The members every 1.21.40 `single_block_feature` needs.
pub const ENFORCE: &str =
    r#""enforce_placement_rules": true, "enforce_survivability_rules": false"#;

/// Parses `json`, writes it, parses the text again: the same feature, and the rewrite of the
/// rewrite is identical. Returns the written text.
#[track_caller]
pub fn round_trip(json: &str, cx: &LoadContext) -> String {
    let first = loads(json, cx);
    let written = first.to_json().expect("written");
    let second = loads(&written, cx);
    assert_eq!(first.value(), second.value(), "{written}");
    assert_eq!(second.to_json().expect("written again"), written);
    written
}

/// The feature of `json` written in the vanilla captures' style: one line, no spaces, no
/// trailing newline.
pub fn compact(json: &str, cx: &LoadContext) -> String {
    let style = bedrock_addon_json::WriteStyle {
        indent: bedrock_addon_json::Indent::Compact,
        trailing_newline: false,
    };
    let mut out = Vec::new();
    loads(json, cx)
        .value()
        .write_json(&mut out, style)
        .expect("written compact");
    String::from_utf8(out).expect("UTF-8")
}

/// The 13 `minecraft:conditional_list` "hosted ore" features of the vanilla pack
/// `experimental_y_2026_drop_4` of 1.26.60, under the fixtures' `experimental_y_2026_drop_4/`.
pub const DROP_4_CONDITIONAL_LISTS: &[&str] = &[
    "hosted_coal_ore_feature.json",
    "hosted_coal_ore_upper_feature.json",
    "hosted_copper_ore_feature.json",
    "hosted_diamond_ore_buried_feature.json",
    "hosted_diamond_ore_feature.json",
    "hosted_diamond_ore_large_feature.json",
    "hosted_gold_ore_feature.json",
    "hosted_gold_ore_lower_feature.json",
    "hosted_iron_ore_feature.json",
    "hosted_iron_ore_small_feature.json",
    "hosted_lapis_ore_buried_feature.json",
    "hosted_lapis_ore_feature.json",
    "hosted_redstone_ore_feature.json",
];

/// A drop-4 capture by file name.
pub fn drop_4(name: &str) -> String {
    fixture(&format!("experimental_y_2026_drop_4/{name}"))
}

/// An input of the engine's own unit and server tests of 1.26.60 by file name (copied under
/// the fixtures' `engine/`; the library it came from is stripped, so no file names its test).
pub fn engine_input(name: &str) -> String {
    fixture(&format!("engine/{name}"))
}

/// The engine's payload body `name` as the feature of type `key` (`minecraft:…`) at `version`,
/// named `test:engine`.
pub fn engine_body(name: &str, key: &str, version: &str) -> String {
    let text = engine_input(name);
    let inner = text
        .trim()
        .strip_prefix('{')
        .and_then(|b| b.strip_suffix('}'))
        .expect("an object");
    format!(
        r#"{{"format_version": "{version}", "{key}": {{"description": {{"identifier": "test:engine"}}, {inner}}}}}"#
    )
}

pub const SEARCH: &str = "minecraft:search_feature";
pub const SCATTER: &str = "minecraft:scatter_feature";
pub const SNAP: &str = "minecraft:snap_to_surface_feature";
pub const HEIGHT_DIFFERENCE: &str = "minecraft:height_difference_filter_feature";

/// The engine's features that load for any pack: `(file, document)`.
pub fn engine_features() -> Vec<(&'static str, String)> {
    let mut out = vec![
        ("case-7.json", engine_input("case-7.json")),
        ("case-14.json", engine_input("case-14.json")),
        ("case-49.json", engine_input("case-49.json")),
        ("case-9.json", engine_body("case-9.json", SEARCH, "1.21.40")),
        (
            "case-33.json",
            engine_body("case-33.json", SEARCH, "1.21.40"),
        ),
        (
            "case-29.json",
            engine_body("case-29.json", SCATTER, "1.13.0"),
        ),
        (
            "case-48.json",
            engine_body("case-48.json", SCATTER, "1.13.0"),
        ),
    ];
    for name in ["case-28.json", "case-42.json"] {
        out.push((
            name,
            engine_body(
                name,
                "minecraft:surface_relative_threshold_feature",
                "1.21.40",
            ),
        ));
    }
    out.push((
        "case-31.json",
        engine_body(
            "case-31.json",
            "minecraft:vegetation_patch_feature",
            "1.21.40",
        ),
    ));
    for name in [
        "case-36.json",
        "case-37.json",
        "case-38.json",
        "case-46.json",
        "case-51.json",
    ] {
        out.push((name, engine_body(name, HEIGHT_DIFFERENCE, "1.21.40")));
    }
    out
}

/// The engine's internal-type bodies: `(file, payload key, document)`.
pub fn engine_internal_features() -> Vec<(&'static str, &'static str, String)> {
    [
        ("beard_shaver-1.json", "minecraft:beards_and_shavers"),
        ("case-32.json", "minecraft:scan_surface"),
    ]
    .into_iter()
    .map(|(name, key)| (name, key, engine_body(name, key, "1.21.40")))
    .collect()
}

/// The two engine inputs that are only the start of a document whose identifier the engine's
/// test fills in at run time (`block_break-1` at 1.13.0, `case-20` at 1.21.40).
pub const ENGINE_DOCUMENT_STARTS: [&str; 2] = ["block_break-1.json", "case-20.json"];

/// An engine document start completed with an identifier and the three members every
/// `single_block_feature` needs.
pub fn completed_engine_start(name: &str) -> String {
    let start = engine_input(name);
    format!(
        r#"{start}test:engine"}}, "places_block": "minecraft:stone", "enforce_placement_rules": false, "enforce_survivability_rules": false}}}}"#
    )
}

/// A scatter document of `version` with the scatter parameters `members` (after `iterations`),
/// in the shape of its era: below 1.21.10 at the root, from it in `distribution`.
pub fn scatter_doc(version: &str, members: &str) -> String {
    if version == "1.21.10" {
        doc(
            version,
            "scatter_feature",
            &format!(
                r#""places_feature": "demo:y", "distribution": {{"iterations": 1, {members}}}"#
            ),
        )
    } else {
        doc(
            version,
            "scatter_feature",
            &format!(r#""places_feature": "demo:y", "iterations": 1, {members}"#),
        )
    }
}

/// The two eras of a scatter document, each with the path of its scatter parameters.
pub const ERAS: [(&str, &str); 2] = [
    ("1.21.10", "minecraft:scatter_feature/distribution"),
    ("1.13.0", "minecraft:scatter_feature"),
];

/// Members holding one coordinate number beyond a float: the members, the path of the number
/// below the parameters, its token and the value it is read as.
pub const BEYOND_F32: [(&str, &str, &str, f32); 4] = [
    (r#""x": 1e39, "y": 0, "z": 0"#, "x", "1e39", f32::MAX),
    (r#""x": 0, "y": -1e999, "z": 0"#, "y", "-1e999", f32::MIN),
    (
        r#""x": 0, "y": 0, "z": {"distribution": "uniform", "extent": [0, 1e39]}"#,
        "z/extent/1",
        "1e39",
        f32::MAX,
    ),
    (
        r#""x": {"distribution": "uniform", "extent": [-4e38, 4]}, "y": 0, "z": 0"#,
        "x/extent/0",
        "-4e38",
        f32::MIN,
    ),
];

/// The coordinate number at `tail` of a scatter feature.
pub fn coordinate_at(feature: &Feature, tail: &str) -> Molang {
    let Feature::Scatter(scatter) = feature else {
        panic!("not a scatter feature");
    };
    let coordinate = match tail.as_bytes()[0] {
        b'x' => &scatter.distribution.x,
        b'y' => &scatter.distribution.y,
        _ => &scatter.distribution.z,
    };
    match coordinate.as_ref().unwrap() {
        CoordinateRange::Single(value) => value.clone(),
        CoordinateRange::Object(range) => range.extent[usize::from(tail.ends_with('1'))].clone(),
    }
}

/// A 1.13.0 single block feature placing cocoa whose `age` state is `number`.
pub fn cocoa_aged(number: &str) -> String {
    doc(
        "1.13.0",
        "single_block_feature",
        &format!(
            r#""places_block": {{"name": "minecraft:cocoa", "states": {{"age": {number}}}}}, {ENFORCE}"#
        ),
    )
}

/// The scatter parameters at the payload's root.
pub const ROOT_LAYOUT: &str =
    r#""places_feature": "demo:y", "iterations": 1, "x": 0, "y": 0, "z": 0"#;
/// The scatter parameters in `distribution`.
pub const NESTED_LAYOUT: &str =
    r#""places_feature": "demo:y", "distribution": {"iterations": 1, "x": 0, "y": 0, "z": 0}"#;
