//! `format_version`: the range the family reads, which struct each version selects, the
//! envelope check from 1.20.80, and a version that is missing or no version.

use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    EnvelopeCheck, Family, MissingVersion, RangeModel, Selection, VersionChain, check_chain, select,
};
use bedrock_addon_family_particle::history::{ParticleFamily, ParticleHistory};

use crate::common::{
    BASE, CEREAL, DESCRIPTION, LEGACY, effect, findings, loaded, refusal, refusals, rejected, texts,
};

fn selects(version: &str) -> Selection {
    select::<ParticleFamily>(&FormatVersionInput::parse(version).expect("a version"))
}

#[test]
fn the_chain_has_a_struct_for_1_10_0_and_one_for_1_20_80() {
    assert_eq!(
        <ParticleHistory as VersionChain<ParticleFamily>>::VERSIONS,
        [FormatVersion::new(1, 10, 0), FormatVersion::new(1, 20, 80)]
    );
}

#[test]
fn the_chain_is_well_formed_and_has_no_beta() {
    const HAS_BETA: bool = <ParticleHistory as VersionChain<ParticleFamily>>::HAS_BETA;
    check_chain::<ParticleFamily>().expect("the chain is well formed");
    let has_beta = HAS_BETA;
    assert!(!has_beta);
    assert_eq!(<ParticleFamily as Family>::SKIP_UPGRADES_KEY, None);
}

#[test]
fn the_range_runs_from_1_10_0_to_the_engine() {
    assert_eq!(
        <ParticleFamily as Family>::RANGE_MODEL,
        RangeModel::ClosedToEngine
    );
    assert_eq!(
        <ParticleFamily as Family>::FLOOR,
        FormatVersion::new(1, 10, 0)
    );
}

/// The family reads `particle_effect` documents from `particles/`.
#[test]
fn the_family_reads_particle_effect_documents_from_particles() {
    assert_eq!(<ParticleFamily as Family>::NAME, "particle");
    assert_eq!(<ParticleFamily as Family>::PAYLOAD_KEY, "particle_effect");
    assert_eq!(
        bedrock_addon_family_particle::LOADER.walk.directories,
        ["particles"]
    );
}

/// The envelope is checked from 1.20.80; a missing version is the floor; no member is kept
/// twice.
#[test]
fn the_envelope_is_checked_from_1_20_80() {
    assert!(matches!(
        <ParticleFamily as Family>::ENVELOPE.missing,
        MissingVersion::Floor { .. }
    ));
    assert_eq!(
        <ParticleFamily as Family>::ENVELOPE.check,
        EnvelopeCheck::From(FormatVersion::new(1, 20, 80))
    );
    assert!(
        <ParticleFamily as Family>::ENVELOPE
            .duplicates_kept_in
            .is_empty()
    );
}

#[test]
fn each_version_selects_the_struct_whose_range_holds_it() {
    for (version, index) in [
        ("1.10.0", 0),
        ("1.10.1", 0),
        ("1.15.0", 0),
        ("1.20.79", 0),
        ("1.20.80", 1),
        ("1.20.81", 1),
        ("1.26.10", 1),
        ("1.26.30", 1),
    ] {
        assert_eq!(selects(version), Selection::Struct(index), "{version}");
    }
    let engine = ENGINE_VERSION.to_string();
    assert_eq!(selects(&engine), Selection::Struct(1));
    assert!(!matches!(selects("1.9.99"), Selection::Struct(_)));
    assert!(!matches!(selects("1.26.61"), Selection::Struct(_)));
    assert!(!matches!(selects("beta"), Selection::Struct(_)));
}

/// No struct reads a version below 1.10.0.
#[test]
fn a_version_below_1_10_0_has_no_parser() {
    let d = rejected(&effect("1.8.0", ""));
    assert_eq!(
        texts(&d),
        [
            "Error format_version core/no_parser_for_version: unsupported version: no parser available for version 1.8.0"
        ]
    );
    for version in ["1.9.99", "1.0.0", "0.0.0"] {
        assert!(
            refusal(&effect(version, "")).contains("core/no_parser_for_version"),
            "{version}"
        );
    }
}

/// No struct reads a version above the engine's.
#[test]
fn a_version_above_the_engine_has_no_parser() {
    let engine = ENGINE_VERSION;
    let above = format!("{}.{}.{}", engine.major, engine.minor, engine.patch + 10);
    let d = rejected(&effect(&above, ""));
    assert_eq!(
        texts(&d),
        [format!(
            "Error format_version core/no_parser_for_version: unsupported version: no parser available for version {above}"
        )]
    );
    assert!(refusal(&effect("1.26.61", "")).contains("core/no_parser_for_version"));
}

#[test]
fn every_version_from_1_10_0_to_the_engine_loads() {
    for version in [
        "1.10.0", "1.10.1", "1.19.0", "1.20.79", "1.20.80", "1.21.0", "1.26.50", "1.26.60",
    ] {
        loaded(&effect(version, ""));
    }
    // The engine's own version is the last one read.
    let engine = ENGINE_VERSION;
    let at_engine = format!("{}.{}.{}", engine.major, engine.minor, engine.patch);
    loaded(&effect(&at_engine, ""));
}

#[test]
fn up_to_1_20_79_the_legacy_struct_reads_the_document_and_from_1_20_80_the_newest() {
    assert_eq!(
        loaded(&effect("1.20.79", ""))
            .version()
            .parsed_as
            .to_string(),
        "1.10.0"
    );
    assert_eq!(
        loaded(&effect("1.20.80", ""))
            .version()
            .parsed_as
            .to_string(),
        "1.20.80"
    );
}

/// The game refuses a document without a version ("no valid version passed by the caller or
/// found in the input"); we read it at the floor and note it with an information.
#[test]
fn a_missing_format_version_is_read_at_the_floor_with_an_info() {
    let text = effect(LEGACY, "").replace(r#""format_version": "1.10.0", "#, "");
    let effect = loaded(&text);
    assert_eq!(
        findings(effect.diagnostics()),
        ["Info  core/missing_format_version: no format_version"]
    );
    assert_eq!(effect.version().parsed_as.to_string(), "1.10.0");
    assert_eq!(effect.version().written, None);
}

/// `initAsJson` reads a number as its text: `1` is 1.0.0, below the floor, which has no
/// parser.
#[test]
fn a_format_version_that_is_a_number_is_read_as_its_text() {
    let text = effect(LEGACY, "").replace(r#""1.10.0""#, "1");
    assert!(
        refusal(&text).contains("no parser available for version 1.0.0"),
        "{}",
        refusal(&text)
    );
}

#[test]
fn a_format_version_that_is_no_version_is_malformed() {
    for version in [r#""x""#, "true", "{}", "null", "[1, 2]", r#"[1, 2, "3"]"#] {
        let text = effect(LEGACY, "").replace(r#""1.10.0""#, version);
        assert!(
            refusal(&text).contains("core/malformed_format_version"),
            "{version}: {}",
            refusal(&text)
        );
    }
}

#[test]
fn a_format_version_of_three_integers_is_a_version() {
    let text = effect(LEGACY, "").replace(r#""1.10.0""#, "[1, 26, 10]");
    assert_eq!(loaded(&text).version().parsed_as.to_string(), "1.20.80");
}

/// The version is the first textual `"format_version"` of the file, read before any member
/// written twice is blanked (`initAsJson`): a first copy below the floor has no parser.
#[test]
fn the_first_of_two_format_versions_is_the_one_read() {
    let twice = |version: &str| {
        format!(
            r#"{{"format_version": "1.0.0", "format_version": "{version}", "particle_effect": {{{DESCRIPTION}, "components": {{{BASE}}}}}}}"#
        )
    };
    for version in [LEGACY, CEREAL] {
        assert!(
            refusal(&twice(version)).contains("no parser available for version 1.0.0"),
            "{version}: {}",
            refusal(&twice(version))
        );
    }
}

/// Below 1.20.80 the game hands the legacy parser the raw text; from 1.20.80 the envelope is
/// checked and has exactly two members.
#[test]
fn the_envelope_has_two_members_from_1_20_80() {
    let with_extra = |version: &str| {
        let text = effect(version, "");
        format!(r#"{{"x": 1, {}"#, &text[1..])
    };
    loaded(&with_extra("1.20.79"));
    assert_eq!(
        refusals(&with_extra("1.20.80")),
        [(String::new(), "core/document_member_count")]
    );
}
