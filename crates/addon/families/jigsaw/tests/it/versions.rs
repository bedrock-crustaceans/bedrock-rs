//! `format_version` of the jigsaw documents: the five chains, which struct each version selects,
//! the floor, the engine ceiling, a missing or malformed version and the beta struct.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{Family, RangeModel, Selection, check_chain, select};
use bedrock_addon_family_jigsaw::history::{
    MetadataFamily, PoolFamily, ProcessorListFamily, StructureFamily, StructureSetFamily,
};
use bedrock_addon_family_jigsaw::{JigsawStructure, ProcessorList, StructureSet, TemplatePool};

use crate::common::{document, load_fixture, loads, located_errors, names, rejected};

/// A version input.
fn version(text: &str) -> FormatVersionInput {
    FormatVersionInput::parse(text).expect("a version")
}

/// The version one minor above the engine's.
fn above_engine() -> String {
    format!("{}.{}.0", ENGINE_VERSION.major, ENGINE_VERSION.minor + 10)
}

/// A structure payload with `extra` members added after the required ones.
fn structure_payload(extra: &str) -> String {
    format!(
        r#"{{"description": {{"identifier": "demo:a"}}, "step": "lakes", "start_pool": "demo:p", "max_depth": 1, "start_height": {{"type": "constant", "value": {{"absolute": 0}}}}{extra}}}"#
    )
}

/// The path every structure here is loaded at.
const PATH: &str = "worldgen/structures/a.json";

/// The code names of the errors.
fn errors(d: &Diagnostics) -> Vec<&'static str> {
    names(d, Severity::Error)
}

#[test]
fn every_chain_is_contiguous() {
    check_chain::<StructureFamily>().unwrap();
    check_chain::<PoolFamily>().unwrap();
    check_chain::<StructureSetFamily>().unwrap();
    check_chain::<ProcessorListFamily>().unwrap();
    check_chain::<MetadataFamily>().unwrap();
}

/// The four JSON families: one struct from 1.21.20 to the engine, nothing below.
fn json_family_selection<F: Family>() {
    assert_eq!(F::RANGE_MODEL, RangeModel::ClosedToEngine);
    assert_eq!(F::FLOOR, FormatVersion::new(1, 21, 20));
    assert_eq!(select::<F>(&version("1.21.20")), Selection::Struct(0));
    assert_eq!(select::<F>(&version("1.26.20")), Selection::Struct(0));
    assert_eq!(
        select::<F>(&version(&ENGINE_VERSION.to_string())),
        Selection::Struct(0)
    );
    assert_eq!(select::<F>(&version("1.21.19")), Selection::BelowFloor);
    assert_eq!(
        select::<F>(&version("1.21.20-beta.1")),
        Selection::BelowFloor
    );
    assert_eq!(
        select::<F>(&version(&above_engine())),
        Selection::Unsupported
    );
}

#[test]
fn json_families_select_their_one_struct_from_1_21_20_to_the_engine() {
    json_family_selection::<StructureFamily>();
    json_family_selection::<PoolFamily>();
    json_family_selection::<StructureSetFamily>();
    json_family_selection::<ProcessorListFamily>();
}

#[test]
fn metadata_selects_v1_21_50_then_v1_21_80() {
    assert_eq!(
        MetadataFamily::FLOOR,
        FormatVersion::new(1, 21, 50),
        "SCHEMA_VERSION_1"
    );
    assert_eq!(
        select::<MetadataFamily>(&version("1.21.49")),
        Selection::BelowFloor
    );
    assert_eq!(
        select::<MetadataFamily>(&version("1.21.50")),
        Selection::Struct(0)
    );
    assert_eq!(
        select::<MetadataFamily>(&version("1.21.79")),
        Selection::Struct(0)
    );
    assert_eq!(
        select::<MetadataFamily>(&version("1.21.80")),
        Selection::Struct(1)
    );
    assert_eq!(
        select::<MetadataFamily>(&version(&ENGINE_VERSION.to_string())),
        Selection::Struct(1)
    );
    assert_eq!(
        select::<MetadataFamily>(&version(&above_engine())),
        Selection::Unsupported
    );
}

/// A structure payload under a `beta` version.
fn beta_structure() -> String {
    document("beta", "minecraft:jigsaw", &structure_payload(""))
}

#[test]
fn a_beta_document_has_no_struct() {
    let d = rejected::<JigsawStructure>(PATH, &beta_structure());
    assert_eq!(
        located_errors(&d),
        [("core/no_parser_for_version", "format_version".to_owned())]
    );
}

#[test]
fn a_beta_document_has_no_parser_with_the_beta_apis_toggle_on() {
    // With the Beta APIs toggle on, vanilla still has no beta slice: no parser.
    let options = LoadOptions {
        beta_apis: true,
        ..LoadOptions::default()
    };
    let cx = LoadContext::for_pack(
        &options,
        uuid::Uuid::from_u128(7),
        PackType::Behavior,
        None,
        false,
    );
    let outcome = JigsawStructure::parse(
        &PackPath::new(PATH).unwrap(),
        beta_structure().as_bytes(),
        &cx,
    );
    let d = outcome.expect_err("no beta struct").diagnostics;
    assert!(
        d.iter()
            .any(|f| f.code.id() == "core/no_parser_for_version"),
        "{d:?}"
    );
}

#[test]
fn every_document_below_1_21_20_has_no_parser() {
    let jigsaw = load_fixture("below_1_21_20");
    assert_eq!(jigsaw.structures.rejected().len(), 1);
    assert_eq!(jigsaw.pools.rejected().len(), 1);
    assert_eq!(jigsaw.structure_sets.rejected().len(), 1);
    assert_eq!(jigsaw.processors.rejected().len(), 1);
}

#[test]
fn a_1_21_40_metadata_file_has_no_parser() {
    let jigsaw = load_fixture("metadata_1_21_40");
    assert_eq!(jigsaw.metadata.rejected().len(), 1);
}

#[test]
fn a_structure_above_the_engine_has_no_parser() {
    let jigsaw = load_fixture("above_the_engine");
    assert_eq!(jigsaw.structures.rejected().len(), 1);
}

#[test]
fn a_version_that_is_no_version_is_malformed() {
    // A number is a version on the document input: `1` is 1.0.0, below the floor.
    for version in [r#""invalid""#, "true", "null", "[1, 21]", r#"{"a": 1}"#] {
        let text = format!(
            r#"{{"format_version": {version}, "minecraft:jigsaw": {}}}"#,
            structure_payload("")
        );
        let d = rejected::<JigsawStructure>(PATH, &text);
        assert_eq!(
            errors(&d),
            ["core/malformed_format_version", "jigsaw/structure_failed"],
            "{version}"
        );
    }
}

#[test]
fn an_array_of_three_integers_is_a_version() {
    let text = format!(
        r#"{{"format_version": [1, 21, 20], "minecraft:jigsaw": {}}}"#,
        structure_payload("")
    );
    let loaded = loads::<JigsawStructure>(PATH, &text);
    assert!(loaded.diagnostics().is_empty());
}

#[test]
fn a_number_format_version_is_read_as_its_text() {
    let text = format!(
        r#"{{"format_version": 1.22, "minecraft:jigsaw": {}}}"#,
        structure_payload("")
    );
    let loaded = loads::<JigsawStructure>(PATH, &text);
    assert_eq!(loaded.version().written, Some(FormatVersion::new(1, 22, 0)));
}

#[test]
fn the_number_1_is_version_1_0_0_below_the_floor() {
    // `1` is 1.0.0, below the one slice: no parser, not malformed.
    let text = format!(
        r#"{{"format_version": 1, "minecraft:jigsaw": {}}}"#,
        structure_payload("")
    );
    let d = rejected::<JigsawStructure>(PATH, &text);
    assert_eq!(
        located_errors(&d),
        [("core/no_parser_for_version", "format_version".to_owned())]
    );
}

/// A minimal structure payload with `identifier`.
fn structure(identifier: &str) -> String {
    format!(
        r#"{{"description": {{"identifier": "{identifier}"}}, "step": "surface_structures", "start_pool": "demo:start", "max_depth": 1, "start_height": {{"type": "constant", "value": {{"absolute": 0}}}}}}"#
    )
}

/// A minimal pool payload with `identifier`.
fn pool(identifier: &str) -> String {
    format!(r#"{{"description": {{"identifier": "{identifier}"}}, "elements": []}}"#)
}

/// A minimal set payload with `identifier`.
fn set(identifier: &str) -> String {
    format!(
        r#"{{"description": {{"identifier": "{identifier}"}}, "placement": {{"type": "minecraft:random_spread", "salt": 1, "separation": 1, "spacing": 4}}, "structures": []}}"#
    )
}

/// A minimal processor list payload with `identifier`.
fn processors(identifier: &str) -> String {
    format!(r#"{{"description": {{"identifier": "{identifier}"}}, "processors": []}}"#)
}

/// A missing `format_version` parses at 1.21.20 with only a `MissingFormatVersion` information
/// (the game says nothing).
fn missing_format_version<T: Content + std::fmt::Debug>(path: &str, key: &str, payload: &str) {
    let text = format!(r#"{{"{key}": {payload}}}"#);
    let loaded = loads::<T>(path, &text);
    assert_eq!(
        names(loaded.diagnostics(), Severity::Info),
        ["core/missing_format_version"]
    );
    assert_eq!(loaded.version().written, None);
    assert_eq!(loaded.version().effective, FormatVersion::new(1, 21, 20));
}

#[test]
fn a_structure_without_a_format_version_parses_at_1_21_20() {
    missing_format_version::<JigsawStructure>(
        "worldgen/structures/a.json",
        "minecraft:jigsaw",
        &structure("demo:a"),
    );
}

#[test]
fn a_pool_without_a_format_version_parses_at_1_21_20() {
    missing_format_version::<TemplatePool>(
        "worldgen/template_pools/a.json",
        "minecraft:template_pool",
        &pool("demo:a"),
    );
}

#[test]
fn a_set_without_a_format_version_parses_at_1_21_20() {
    missing_format_version::<StructureSet>(
        "worldgen/structure_sets/a.json",
        "minecraft:structure_set",
        &set("demo:a"),
    );
}

#[test]
fn a_processor_list_without_a_format_version_parses_at_1_21_20() {
    missing_format_version::<ProcessorList>(
        "worldgen/processors/a.json",
        "minecraft:processor_list",
        &processors("demo:a"),
    );
}

#[test]
fn a_feature_pool_element_loads_at_every_version() {
    let payload = r#"{"description": {"identifier": "demo:f"}, "elements": [{"element": {"element_type": "minecraft:feature_pool_element", "feature": "minecraft:oak_tree_feature"}}]}"#;
    for version in ["1.21.20", "1.26.20", "1.26.50"] {
        let loaded = loads::<TemplatePool>(
            "worldgen/template_pools/f.json",
            &document(version, "minecraft:template_pool", payload),
        );
        assert!(loaded.diagnostics().is_empty(), "{version}");
    }
}

/// `…BlockRulesJsonInvalidVersion_ValidateBlockRules_ValidationFails` (-6, a whole document):
/// `"format_version": "invalid"` is refused at the version.
#[test]
fn the_parser_test_s_processor_list_with_an_invalid_version_is_refused() {
    let text = crate::common::fixture_text("engine/parser-6.json");
    let refused =
        crate::common::load::<ProcessorList>("worldgen/processors/block_rules_parsing.json", &text)
            .expect_err("refused");
    let errors: Vec<(&'static str, Severity, String)> = refused
        .diagnostics
        .iter()
        .filter(|f| f.severity >= Severity::Warning)
        .map(|f| (f.code.id(), f.severity, f.location.json_path.to_string()))
        .collect();
    assert!(!errors.is_empty());
    assert_eq!(
        (errors[0].0, errors[0].1, errors[0].2.as_str()),
        (
            "core/malformed_format_version",
            Severity::Error,
            "format_version"
        ),
        "{errors:?}"
    );
    assert!(errors.iter().all(|e| e.1 == Severity::Error), "{errors:?}");
}
