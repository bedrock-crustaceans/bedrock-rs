//! The gate on the engine and the `poi` experiment: from 1.26.70 every pack's POI files are
//! read with no experiment; below that, without the experiment they are not read, only counted
//! once.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity, codes};
use bedrock_addon_core::document::{Content, JsonDocument};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_poi::history;
use bedrock_addon_family_poi::{PoiTag, PoiType};

use super::common::{
    block_of, context, context_before_1_26_70, describe, file, fixture_group_in,
    fixture_group_with, found, group_in, group_of_packs, load_with, loads, names,
    poi_experiment_options, tag_of,
};

/// The context of a game below 1.26.70 with no experiment.
fn off() -> LoadContext {
    context_before_1_26_70(&LoadOptions::default())
}

/// A group of `files` loaded below 1.26.70 without the experiment.
fn gated_group(files: &[(&str, &str)]) -> bedrock_addon_family_poi::Poi {
    group_in(files, &LoadOptions::default(), &off())
}

/// A single-file load below 1.26.70 without the experiment: one `MissingToggles` info and no
/// value.
#[track_caller]
fn gated<T: Content + std::fmt::Debug>(text: &str) {
    let off = off();
    let rejected = load_with::<T>(text, &off).expect_err("the gate is closed");
    assert_eq!(rejected.diagnostics.iter().count(), 1);
    let finding = rejected.diagnostics.iter().next().unwrap();
    assert!(finding.is(&codes::MISSING_TOGGLES));
    assert_eq!(finding.severity, Severity::Info);
}

#[test]
fn a_1_26_70_pack_reads_its_poi_documents_without_the_experiment() {
    let poi = fixture_group_with("no_experiment", &LoadOptions::default(), false);
    assert_eq!(
        (poi.types.len(), poi.tags.len()),
        (1, 0),
        "{}",
        describe(poi.diagnostics())
    );
    assert_eq!(found(&poi, "core/missing_toggles").len(), 0);
}

#[test]
fn a_group_below_1_26_70_without_the_experiment_parses_nothing_and_says_so_once() {
    let poi = fixture_group_in("no_experiment", &LoadOptions::default(), &off());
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
fn below_1_26_70_the_gate_reports_once_per_pack_at_its_first_file() {
    let forge = block_of("test:forge", "", r#"["minecraft:anvil"]"#);
    let civic = tag_of("test:civic", "");
    let top: &[(&str, &str)] = &[
        ("poi/blocks/b.json", &forge),
        ("poi/tags/a.json", &civic),
        ("poi/blocks/sub/c.json", &forge),
    ];
    let low: &[(&str, &str)] = &[("poi/tags/z.json", &civic)];
    let bare: &[(&str, &str)] = &[("blocks/x.json", "{}")];
    let poi = group_of_packs(&[top, low, bare], &LoadOptions::default(), &off());
    let mut places: Vec<(Option<usize>, Option<&str>)> = found(&poi, "core/missing_toggles")
        .iter()
        .map(|d| {
            (
                d.location
                    .pack
                    .as_ref()
                    .and_then(bedrock_addon_core::pack_identity::PackRef::index),
                file(d),
            )
        })
        .collect();
    places.sort();
    assert_eq!(
        places,
        [
            (Some(0), Some("poi/blocks/b.json")),
            (Some(1), Some("poi/tags/z.json"))
        ],
        "one per pack with POI files, at the first in walk order"
    );
    assert_eq!(
        poi.diagnostics().count(),
        2,
        "{}",
        describe(poi.diagnostics())
    );
}

#[test]
fn below_1_26_70_without_the_experiment_a_tag_file_is_gated_too() {
    let poi = gated_group(&[("poi/tags/civic.json", &tag_of("test:civic", ""))]);
    assert_eq!(poi.tags.len(), 0);
    assert_eq!(
        names(poi.diagnostics(), Severity::Info),
        ["core/missing_toggles"]
    );
}

#[test]
fn below_1_26_70_without_the_experiment_a_broken_file_is_not_even_read() {
    let poi = gated_group(&[("poi/blocks/broken.json", "{ this is not JSON")]);
    assert_eq!(names(poi.diagnostics(), Severity::Error), [] as [&str; 0]);
    assert_eq!(
        names(poi.diagnostics(), Severity::Info),
        ["core/missing_toggles"]
    );
}

#[test]
fn below_1_26_70_with_the_experiment_the_same_broken_file_is_an_error() {
    let options = poi_experiment_options();
    let poi = group_in(
        &[("poi/blocks/broken.json", "{ this is not JSON")],
        &options,
        &context_before_1_26_70(&options),
    );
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
    let off = off();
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
    let off = off();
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
