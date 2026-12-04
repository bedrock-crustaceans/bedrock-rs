//! Writing a dimension back: round trips, the shape the newest format writes, the older
//! struct's own document, and the default path.

use bedrock_addon_core::document::{JsonDocument, Placed};
use bedrock_addon_core::id::DimensionId;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::versioning::VersionStruct;
use bedrock_addon_family_dimension::Dimension;
use bedrock_addon_family_dimension::history::DimensionHistory;

use crate::common::*;

/// The text `document` writes, its white space folded to single spaces.
fn written_folded(text: &str) -> String {
    let written = loads(text).to_json().expect("the dimension writes");
    written.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn every_document_round_trips() {
    for text in [
        overworld_height(-64, 384)
            .replace("minecraft:overworld", "demo:sky")
            .replace(
                VOID,
                &format!(
                    r#"{VOID}, "minecraft:default_biome": {{"biome": "minecraft:plains", "x": 1}}"#
                ),
            ),
        dimension("1.26.50", "minecraft:nether", VOID).replacen('{', r#"{"note": "kept", "#, 1),
        dimension("1.21.60", "minecraft:overworld", &bounds(-64, 320)),
    ] {
        let first = loads(&text);
        let written = first.to_json().unwrap();
        let second = loads(&written);
        let (mut a, b) = (first.value().clone(), second.value().clone());
        a.source_format_version = b.source_format_version;
        assert_eq!(a, b, "{written}");
        assert_eq!(second.to_json().unwrap(), written);
    }
}

#[test]
fn a_1_21_60_document_is_written_in_the_1_26_50_shape() {
    let written = loads(&dimension(
        "1.21.60",
        "minecraft:overworld",
        &bounds(-64, 320),
    ))
    .to_json()
    .unwrap();
    assert!(
        written.contains(r#""format_version": "1.26.50""#),
        "{written}"
    );
    assert!(written.contains("minecraft:dimension_height"), "{written}");
    assert!(!written.contains("dimension_bounds"), "{written}");
}

/// The game's loader performance input for dimensions of 1.26.60, verbatim.
#[test]
fn the_loader_performance_dimension_round_trips() {
    let document = loads(&fixture("loader_perf/LoaderPerfTests-2.json"));
    let written = document.to_json().unwrap();
    let again = loads(&written);
    assert_eq!(again.value().components, document.value().components);
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn the_as_written_document_writes_its_own_version_and_bounds() {
    let text = dimension("1.21.60", "minecraft:overworld", &bounds(-64, 320));
    let written = Dimension::parse_as_written(
        &PackPath::from_static("dimensions/overworld.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap();
    let json = written.to_json().unwrap();
    assert!(json.contains(r#""format_version": "1.21.60""#), "{json}");
    assert!(json.contains("minecraft:dimension_bounds"), "{json}");
}

/// A 1.18.0 document written as the older struct holds it, in its own format version, bounds
/// and all.
#[test]
fn the_older_struct_writes_its_own_document() {
    let text = r#"{"format_version":"1.18.0","minecraft:dimension":{"description":{"identifier":"minecraft:overworld"},"components":{"minecraft:dimension_bounds":{"min":-64,"max":320},"minecraft:generation":{"generator_type":"void"}}}}"#;
    let document = <Dimension as JsonDocument>::parse_as_written(
        &PackPath::from_static("dimensions/test.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .expect("the document reads");
    let DimensionHistory::V1_18_0(older) = document.value() else {
        panic!("1.18.0 reads as the older struct");
    };
    let written = bedrock_addon_json::compact_text(&older.write().unwrap()).unwrap();
    assert_eq!(written.trim_end(), text);
}

/// A `minecraft:dimension_height` of a document below 1.26.50 is not written beside or over
/// the height the step makes of the bounds, whatever it holds.
#[test]
fn the_height_of_the_bounds_is_written_not_the_file_s_dimension_height() {
    for height in [
        r#"{"min_y": -48, "height_range": 320}"#,
        r#"{"min_y": [7], "height_range": 320}"#,
        "[7]",
    ] {
        let text = format!(
            r#"{{"format_version": "1.21.60", "minecraft:dimension": {{"description": {{"identifier": "minecraft:overworld"}}, "components": {{"minecraft:dimension_bounds": {{"min": -64, "max": 320}}, "minecraft:dimension_height": {height}, "minecraft:generation": {{"generator_type": "void"}}}}}}}}"#
        );
        let written = written_folded(&text);
        assert!(written.contains(r#""min_y": -64"#), "{height}: {written}");
        assert!(
            !written.contains("-48") && !written.contains("[ 7 ]"),
            "{written}"
        );
    }
}

/// The height `{0, 0}` the step makes of zero bounds is written as nothing, neither bounds nor
/// height: the newest format cannot spell it. So are bounds that become a height, and no bounds.
#[test]
fn no_bounds_are_written_whatever_height_they_become() {
    for (identifier, version, bounds) in [
        (
            "minecraft:nether",
            "1.18.0",
            r#""minecraft:dimension_bounds": {"min": 0, "max": 0}, "#,
        ),
        (
            "minecraft:the_end",
            "1.21.60",
            r#""minecraft:dimension_bounds": {"min": 0, "max": 0}, "#,
        ),
        (
            "minecraft:overworld",
            "1.18.0",
            r#""minecraft:dimension_bounds": {"min": -64, "max": 320}, "#,
        ),
        ("minecraft:nether", "1.18.0", ""),
    ] {
        let text = format!(
            r#"{{"format_version": "{version}", "minecraft:dimension": {{"description": {{"identifier": "{identifier}"}}, "components": {{{bounds}"minecraft:generation": {{"generator_type": "void"}}}}}}}}"#
        );
        let written = written_folded(&text);
        assert!(!written.contains("dimension_bounds"), "{written}");
    }
}

#[test]
fn the_default_path_of_a_namespaced_dimension_joins_namespace_and_name() {
    // The walk reads `dimensions/*.json` only, so a dimension is written without a namespace
    // folder: `<namespace>_<name>.json` for a namespace other than `minecraft:`.
    let mut moon = loads(&dimension("1.26.50", "demo:sky", VOID))
        .value()
        .clone();
    moon.description.identifier = DimensionId::new("demo:moon/dark").unwrap();
    assert_eq!(
        moon.default_path().as_str(),
        "dimensions/demo_moon_dark.json"
    );
}
