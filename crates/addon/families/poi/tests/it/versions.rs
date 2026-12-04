//! `format_version` handling: the floor, the engine ceiling, the missing and malformed
//! versions, and the version chains of the two documents.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity, codes};
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    EnvelopeCheck, Family, MissingVersion, RangeModel, Selection, VersionChain, Versioned,
    check_chain, select,
};
use bedrock_addon_family_poi::history::{
    PoiTagFamily, PoiTagHistory, PoiTypeFamily, PoiTypeHistory,
};
use bedrock_addon_family_poi::{PoiTag, PoiType};

use super::common::{
    FORGE, block_document, context_with, describe, fixture, fixture_group, is_closing, load_with,
    loads, names, poi_options, rejected, tag_of,
};

/// The version one patch above the engine's.
fn above_the_engine() -> String {
    format!(
        "{}.{}.{}",
        ENGINE_VERSION.major,
        ENGINE_VERSION.minor,
        ENGINE_VERSION.patch + 1
    )
}

/// The one error of a rejected document, closing line left out.
#[track_caller]
fn only_error(findings: &bedrock_addon_core::diagnostic::Diagnostics) -> &Diagnostic {
    let errors: Vec<&Diagnostic> = findings
        .iter()
        .filter(|f| f.severity == Severity::Error && !is_closing(f))
        .collect();
    assert_eq!(errors.len(), 1, "one error: {}", describe(findings.iter()));
    errors[0]
}

#[test]
fn a_type_below_1_26_40_has_no_parser() {
    for version in ["1.26.39", "1.26.0", "1.0.0", "1.26.40-beta.1"] {
        let d = rejected::<PoiType>(&block_document(version, FORGE));
        let error = only_error(&d);
        assert!(
            error.code == codes::NO_PARSER_FOR_VERSION.with([version]),
            "{version}: {:?}",
            error.code
        );
    }
}

#[test]
fn a_tag_below_1_26_40_has_no_parser() {
    let old_tag = tag_of("test:civic", "").replace("1.26.40", "1.26.39");
    let d = rejected::<PoiTag>(&old_tag);
    assert_eq!(
        only_error(&d).code,
        codes::NO_PARSER_FOR_VERSION.with(["1.26.39"])
    );
}

#[test]
fn both_documents_load_cleanly_at_1_26_40() {
    let loaded = loads::<PoiType>(&block_document("1.26.40", FORGE));
    assert!(loaded.diagnostics().is_empty());
    let civic = loads::<PoiTag>(&tag_of("test:civic", ""));
    assert!(civic.diagnostics().is_empty());
}

#[test]
fn a_type_at_the_engine_version_loads_without_an_upgrade() {
    let engine = ENGINE_VERSION.to_string();
    let loaded = loads::<PoiType>(&block_document(&engine, FORGE));
    assert!(loaded.diagnostics().is_empty());
    assert_eq!(loaded.version().written, Some(ENGINE_VERSION));
    assert!(!loaded.version().upgraded, "one struct, no upgrade");
}

#[test]
fn a_type_above_the_engine_version_has_no_parser() {
    let above = above_the_engine();
    let d = rejected::<PoiType>(&block_document(&above, FORGE));
    assert!(
        d.iter()
            .any(|f| f.code == codes::NO_PARSER_FOR_VERSION.with([above.clone()])),
        "{}",
        describe(d.iter())
    );
}

#[test]
fn a_tag_above_the_engine_version_has_no_parser() {
    let above_tag = tag_of("test:civic", "").replace("1.26.40", &above_the_engine());
    assert_eq!(
        names(rejected::<PoiTag>(&above_tag).iter(), Severity::Error),
        ["core/no_parser_for_version"]
    );
}

#[test]
fn a_tag_without_a_format_version_is_rejected() {
    let d = rejected::<PoiTag>(
        r#"{"minecraft:poi_tag": {"description": {"identifier": "test:civic"}}}"#,
    );
    assert!(only_error(&d).code.is(&codes::NO_VALID_VERSION));
}

#[test]
fn a_type_without_a_format_version_is_rejected() {
    let d = rejected::<PoiType>(&fixture("missing_version/poi/blocks/forge.json"));
    assert!(only_error(&d).code.is(&codes::NO_VALID_VERSION));
}

#[test]
fn a_malformed_format_version_is_rejected() {
    for version in [r#""abc""#, "true", "{}", "null", "[1, 26]", r#""""#] {
        let text = format!(r#"{{"format_version": {version}, "minecraft:poi_block": {FORGE}}}"#);
        let d = rejected::<PoiType>(&text);
        let error = only_error(&d);
        assert_eq!(
            error.code.id(),
            "core/malformed_format_version",
            "{version}"
        );
    }
}

#[test]
fn a_format_version_array_is_a_version() {
    loads::<PoiType>(&format!(
        r#"{{"format_version": [1, 26, 40], "minecraft:poi_block": {FORGE}}}"#
    ));
}

/// The game's document input reads a number as its text: `5` is 5.0.0, above the engine, and
/// `1.26` is 1.26.0, below the floor; both are versions without a parser, not malformed ones.
/// The finding names the version as parsed.
#[test]
fn a_number_as_the_format_version_is_read_as_its_text() {
    for (version, text) in [("5", "5.0.0"), ("1.26", "1.26.0")] {
        let json = format!(r#"{{"format_version": {version}, "minecraft:poi_block": {FORGE}}}"#);
        let d = rejected::<PoiType>(&json);
        let error = only_error(&d);
        assert!(
            error.code == codes::NO_PARSER_FOR_VERSION.with([text]),
            "{version}: {:?}",
            error.code
        );
        assert_eq!(error.location.json_path.to_string(), "format_version");
    }
}

#[test]
fn the_beta_literal_has_no_struct() {
    // No beta struct: no parser for `beta`, with or without the toggle.
    let d = rejected::<PoiType>(&block_document("beta", FORGE));
    assert_eq!(
        names(d.iter(), Severity::Error),
        ["core/no_parser_for_version"]
    );
    let mut options = poi_options();
    options.beta_apis = true;
    let text = block_document("beta", FORGE);
    let d = load_with::<PoiType>(&text, &context_with(&options, false))
        .expect_err("no beta struct")
        .diagnostics;
    assert_eq!(
        names(d.iter(), Severity::Error),
        ["core/no_parser_for_version"]
    );
}

#[test]
fn the_group_rejects_a_file_below_the_floor() {
    let poi = fixture_group("below_floor");
    assert_eq!(poi.types.len(), 0);
    assert_eq!(poi.types.rejected().len(), 1);
}

// ---- the version chains ---------------------------------------------------------------------

/// A version input.
fn version(text: &str) -> FormatVersionInput {
    FormatVersionInput::parse(text).expect("a version")
}

/// One struct from 1.26.40 to the engine, nothing below, nothing above.
fn one_struct_from_1_26_40_to_the_engine<F: Family>() {
    assert_eq!(F::RANGE_MODEL, RangeModel::ClosedToEngine);
    assert_eq!(F::FLOOR, FormatVersion::new(1, 26, 40));
    assert_eq!(
        <F::History as VersionChain<F>>::VERSIONS,
        [FormatVersion::new(1, 26, 40)]
    );
    assert!(
        !<F::History as VersionChain<F>>::HAS_BETA,
        "Latest = Beta in vanilla: no beta struct"
    );
    assert_eq!(select::<F>(&version("1.26.40")), Selection::Struct(0));
    assert_eq!(select::<F>(&version("1.26.45")), Selection::Struct(0));
    assert_eq!(
        select::<F>(&version(&ENGINE_VERSION.to_string())),
        Selection::Struct(0)
    );
    assert_eq!(select::<F>(&version("1.26.39")), Selection::BelowFloor);
    assert_eq!(select::<F>(&version("1.21.130")), Selection::BelowFloor);
    assert_eq!(
        select::<F>(&version("1.26.40-beta.1")),
        Selection::BelowFloor
    );
    let above = format!(
        "{}.{}.{}",
        ENGINE_VERSION.major,
        ENGINE_VERSION.minor,
        ENGINE_VERSION.patch + 1
    );
    assert_eq!(select::<F>(&version(&above)), Selection::Unsupported);
}

#[test]
fn both_chains_are_contiguous() {
    check_chain::<PoiTypeFamily>().unwrap();
    check_chain::<PoiTagFamily>().unwrap();
}

#[test]
fn both_families_select_their_one_struct_from_1_26_40_to_the_engine() {
    one_struct_from_1_26_40_to_the_engine::<PoiTypeFamily>();
    one_struct_from_1_26_40_to_the_engine::<PoiTagFamily>();
    assert_eq!(
        <PoiType as Versioned>::VERSION,
        FormatVersion::new(1, 26, 40)
    );
    assert_eq!(
        <PoiTag as Versioned>::VERSION,
        FormatVersion::new(1, 26, 40)
    );
}

#[test]
fn the_payload_keys_and_the_envelope_are_the_modern_documents() {
    assert_eq!(PoiTypeFamily::PAYLOAD_KEY, "minecraft:poi_block");
    assert_eq!(PoiTagFamily::PAYLOAD_KEY, "minecraft:poi_tag");
    for (envelope, missing) in [
        (
            PoiTypeFamily::ENVELOPE.check,
            PoiTypeFamily::ENVELOPE.missing,
        ),
        (PoiTagFamily::ENVELOPE.check, PoiTagFamily::ENVELOPE.missing),
    ] {
        assert_eq!(envelope, EnvelopeCheck::Always, "exactly two root members");
        assert!(
            matches!(missing, MissingVersion::Reject { .. }),
            "no version, no load"
        );
    }
    assert!(PoiTypeFamily::components().0.is_empty());
    assert!(PoiTagFamily::components().0.is_empty());
}

#[test]
fn the_chain_enums_hold_the_newest_struct() {
    use bedrock_addon_core::id::{PoiTagId, PoiTypeId};
    use bedrock_addon_core::versioning::Single;
    let forge = PoiType::new(PoiTypeId::from_static("test:forge"), Vec::new());
    let chain: PoiTypeHistory = Single(forge.clone());
    let Single(inner) = chain;
    assert_eq!(inner, forge);
    let civic = PoiTag::new(PoiTagId::from_static("test:civic"));
    let chain: PoiTagHistory = Single(civic.clone());
    let Single(inner) = chain;
    assert_eq!(inner, civic);
}
