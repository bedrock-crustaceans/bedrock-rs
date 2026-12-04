//! The `poi` experiment gate: without the experiment a pack's POI files are not read, only
//! counted once.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity, codes};
use bedrock_addon_core::document::{Content, JsonDocument};
use bedrock_addon_core::load::LoadOptions;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_poi::history;
use bedrock_addon_family_poi::{PoiTag, PoiType};

use super::common::{
    block_of, context, context_with, describe, file, fixture_group_with, found, group_with,
    load_with, loads, names, tag_of,
};

/// A single-file load without the experiment: one `MissingToggles` info and no value.
#[track_caller]
fn gated<T: Content + std::fmt::Debug>(text: &str) {
    let off = context_with(&LoadOptions::default(), false);
    let rejected = load_with::<T>(text, &off).expect_err("the gate is closed");
    assert_eq!(rejected.diagnostics.iter().count(), 1);
    let finding = rejected.diagnostics.iter().next().unwrap();
    assert!(finding.is(&codes::MISSING_TOGGLES));
    assert_eq!(finding.severity, Severity::Info);
}

#[test]
fn a_group_without_the_experiment_parses_nothing_and_says_so_once() {
    let poi = fixture_group_with("no_experiment", &LoadOptions::default(), false);
    assert_eq!(
        (poi.types.len(), poi.tags.len()),
        (0, 0),
        "nothing is loaded"
    );
    assert_eq!(poi.rejected().count(), 0, "nothing is parsed");
    let all: Vec<&Diagnostic> = poi.diagnostics().collect();
    assert_eq!(all.len(), 1, "{}", describe(poi.diagnostics()));
    assert!(
        matches!(all[0].code.id(), "core/missing_toggles"),
        "{:?}",
        all[0].code
    );
    assert_eq!(all[0].severity, Severity::Info);
    assert_eq!(file(all[0]), Some("poi/blocks/forge.json"));
    assert_eq!(
        all[0]
            .location
            .pack
            .as_ref()
            .and_then(bedrock_addon_core::pack_identity::PackRef::index),
        Some(0)
    );
}

#[test]
fn without_the_experiment_a_tag_file_is_gated_too() {
    let poi = group_with(
        &[("poi/tags/civic.json", &tag_of("test:civic", ""))],
        &LoadOptions::default(),
        false,
    );
    assert_eq!(poi.tags.len(), 0);
    assert_eq!(
        names(poi.diagnostics(), Severity::Info),
        ["core/missing_toggles"]
    );
}

#[test]
fn without_the_experiment_a_broken_file_is_not_even_read() {
    let poi = group_with(
        &[("poi/blocks/broken.json", "{ this is not JSON")],
        &LoadOptions::default(),
        false,
    );
    assert_eq!(names(poi.diagnostics(), Severity::Error), [] as [&str; 0]);
    assert_eq!(
        names(poi.diagnostics(), Severity::Info),
        ["core/missing_toggles"]
    );
}

#[test]
fn with_the_experiment_the_same_broken_file_is_an_error() {
    let poi = super::common::group(&[("poi/blocks/broken.json", "{ this is not JSON")]);
    assert_eq!(
        names(poi.diagnostics(), Severity::Error),
        ["core/document_json"]
    );
    assert_eq!(found(&poi, "core/missing_toggles").len(), 0);
}

#[test]
fn a_type_loaded_on_its_own_without_the_experiment_is_rejected_unparsed() {
    let valid = block_of("test:forge", "", r#"["minecraft:anvil"]"#);
    gated::<PoiType>(&valid);
    gated::<PoiType>("{ this is not JSON");
    loads::<PoiType>(&valid);
}

#[test]
fn a_tag_loaded_on_its_own_without_the_experiment_is_rejected_unparsed() {
    let valid = tag_of("test:civic", "");
    gated::<PoiTag>(&valid);
    loads::<PoiTag>(&valid);
}

#[test]
fn parsing_as_written_is_gated_like_the_whole_load() {
    let off = context_with(&LoadOptions::default(), false);
    let path = PackPath::new("poi/document.json").unwrap();
    let forge = block_of("test:forge", "", r#"["minecraft:anvil"]"#);
    let civic = tag_of("test:civic", "");
    let closed = PoiType::parse_as_written(&path, forge.as_bytes(), &off).expect_err("gated");
    assert_eq!(
        names(closed.diagnostics.iter(), Severity::Info),
        ["core/missing_toggles"]
    );
    assert_eq!(closed.diagnostics.len(), 1);
    let closed = PoiTag::parse_as_written(&path, civic.as_bytes(), &off).expect_err("gated");
    assert_eq!(
        names(closed.diagnostics.iter(), Severity::Info),
        ["core/missing_toggles"]
    );
}

#[test]
fn the_upgrade_is_gated_like_the_whole_load() {
    let on = context();
    let off = context_with(&LoadOptions::default(), false);
    let path = PackPath::new("poi/document.json").unwrap();
    let forge = block_of("test:forge", "", r#"["minecraft:anvil"]"#);
    let civic = tag_of("test:civic", "");
    let written = PoiType::parse_as_written(&path, forge.as_bytes(), &on).expect("parses");
    let closed = history::upgrade_type(written, &off).expect_err("gated");
    assert_eq!(
        names(closed.diagnostics.iter(), Severity::Info),
        ["core/missing_toggles"]
    );
    assert_eq!(closed.diagnostics.len(), 1);
    let written = PoiTag::parse_as_written(&path, civic.as_bytes(), &on).expect("parses");
    let closed = history::upgrade_tag(written, &off).expect_err("gated");
    assert_eq!(
        names(closed.diagnostics.iter(), Severity::Info),
        ["core/missing_toggles"]
    );
}
