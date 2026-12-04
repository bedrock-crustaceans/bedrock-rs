//! The format version of a trade table: the chain, what each version selects, the floor and
//! ceiling, and what a malformed version is.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    EnvelopeCheck, Family, MissingVersion, RangeModel, Selection, VersionChain, check_chain, select,
};
use bedrock_addon_family_trade::history::{TradeFamily, TradeHistory};

use crate::common::*;

/// One tier a document of either side accepts.
const TIERS: &str = r#"[{"total_exp_required": 0, "groups": [{"num_to_select": 1, "trades": [
    {"wants": [{"item": "minecraft:wheat"}], "gives": [{"item": "minecraft:emerald"}]}
]}]}]"#;

/// What `version` selects.
fn selects(version: &str) -> Selection {
    select::<TradeFamily>(&FormatVersionInput::parse(version).expect("a version"))
}

/// The first version above the engine's.
fn above_the_engine() -> FormatVersion {
    FormatVersion::new(
        ENGINE_VERSION.major,
        ENGINE_VERSION.minor,
        ENGINE_VERSION.patch + 1,
    )
}

#[test]
fn the_chain_is_the_legacy_struct_then_1_21_30_with_no_beta() {
    check_chain::<TradeFamily>().expect("the chain is well formed");
    assert_eq!(
        <TradeHistory as VersionChain<TradeFamily>>::VERSIONS,
        [FormatVersion::new(0, 0, 0), FormatVersion::new(1, 21, 30)]
    );
    let has_beta = <TradeHistory as VersionChain<TradeFamily>>::HAS_BETA;
    assert!(!has_beta, "Beta = Infallible");
}

#[test]
fn the_floor_is_0_0_0_and_the_range_closes_at_the_engine() {
    assert_eq!(TradeFamily::FLOOR, FormatVersion::new(0, 0, 0));
    assert_eq!(TradeFamily::RANGE_MODEL, RangeModel::ClosedToEngine);
}

#[test]
fn the_documents_are_read_from_trading_below_the_tiers_key() {
    assert_eq!(TradeFamily::PAYLOAD_KEY, "tiers");
    assert_eq!(
        bedrock_addon_family_trade::LOADER.walk.directories,
        ["trading"]
    );
}

#[test]
fn a_missing_version_is_read_at_the_floor_without_a_message() {
    assert!(matches!(
        TradeFamily::ENVELOPE.missing,
        MissingVersion::Floor { severity: None, .. }
    ));
}

#[test]
fn the_envelope_is_checked_from_1_21_30() {
    assert_eq!(
        TradeFamily::ENVELOPE.check,
        EnvelopeCheck::From(FormatVersion::new(1, 21, 30))
    );
}

#[test]
fn the_versions_below_1_21_30_select_the_legacy_struct() {
    assert_eq!(selects("0.0.0"), Selection::Struct(0));
    assert_eq!(selects("1.8.0"), Selection::Struct(0));
    assert_eq!(selects("1.21.20"), Selection::Struct(0));
    // A pre-release sorts below its release.
    assert_eq!(selects("1.21.30-beta.1"), Selection::Struct(0));
}

#[test]
fn the_versions_from_1_21_30_to_the_engine_select_the_newest_struct() {
    assert_eq!(selects("1.21.30"), Selection::Struct(1));
    // Vanilla's 1.26.10 stamp is a version of the newest struct's range, as every one up to
    // the engine's.
    assert_eq!(selects("1.26.10"), Selection::Struct(1));
    assert_eq!(selects(&ENGINE_VERSION.to_string()), Selection::Struct(1));
}

#[test]
fn a_version_above_the_engine_selects_no_struct() {
    assert_eq!(
        selects(&above_the_engine().to_string()),
        Selection::Unsupported
    );
}

#[test]
fn the_document_records_which_struct_read_it_and_whether_it_was_upgraded() {
    for (version, parsed_as, upgraded) in [
        ("0.0.0", (0, 0, 0), true),
        ("1.18.10", (0, 0, 0), true),
        ("1.21.20", (0, 0, 0), true),
        ("1.21.30", (1, 21, 30), false),
        ("1.26.10", (1, 21, 30), false),
    ] {
        let document = loads(&doc(Some(version), TIERS));
        assert!(above_info(document.diagnostics()).is_empty(), "{version}");
        let info = document.version();
        let (a, b, c) = parsed_as;
        assert_eq!(info.parsed_as, FormatVersion::new(a, b, c), "{version}");
        assert_eq!(info.upgraded, upgraded, "{version}");
        assert_eq!(
            info.written,
            FormatVersionInput::parse(version).unwrap().version
        );
        assert_eq!(info.effective, info.written.unwrap());
    }
}

#[test]
fn the_engine_version_is_read_by_the_newest_struct() {
    let engine = loads(&doc(Some(&ENGINE_VERSION.to_string()), TIERS));
    assert_eq!(engine.version().parsed_as, FormatVersion::new(1, 21, 30));
}

#[test]
fn a_missing_format_version_reads_as_0_0_0_without_a_finding() {
    let document = loads(&doc(None, TIERS));
    assert!(document.diagnostics().is_empty());
    let info = document.version();
    assert_eq!(info.written, None);
    assert_eq!(info.effective, FormatVersion::new(0, 0, 0));
    assert_eq!(info.parsed_as, FormatVersion::new(0, 0, 0));
}

#[test]
fn a_version_above_the_engine_has_no_parser() {
    let d = rejects(&doc(Some(&above_the_engine().to_string()), TIERS));
    let found = with(&d, "core/no_parser_for_version", Severity::Error);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].location.json_path.to_string(), "format_version");
    assert_eq!(above_info(&d).len(), 1);
}

#[test]
fn a_prerelease_of_1_21_30_is_read_by_the_legacy_parser_and_told_as_information() {
    let document = loads(&doc(Some("1.21.30-beta.1"), TIERS));
    assert_eq!(document.version().parsed_as, FormatVersion::new(0, 0, 0));
    assert!(
        document
            .diagnostics()
            .iter()
            .any(|f| matches!(f.code.id(), "core/prerelease_format_version")
                && f.severity == Severity::Info)
    );
}

#[test]
fn a_prerelease_of_a_later_version_is_read_by_the_newest_struct() {
    let later = loads(&doc(Some("1.26.10-beta.1"), TIERS));
    assert_eq!(later.version().parsed_as, FormatVersion::new(1, 21, 30));
}

#[test]
fn a_prerelease_of_an_earlier_version_is_read_by_the_legacy_parser() {
    let earlier = loads(&doc(Some("1.21.20-beta.1"), TIERS));
    assert_eq!(earlier.version().parsed_as, FormatVersion::new(0, 0, 0));
    assert_eq!(earlier.version().effective, FormatVersion::new(1, 21, 20));
}

#[test]
fn the_release_1_21_30_is_read_strictly_but_its_prerelease_is_not() {
    // A flat tier is an unknown member of the strict struct.
    let flat = r#"[{"trades": []}]"#;
    assert!(rejects(&doc(Some("1.21.30"), flat)).has_errors());
    let prerelease = loads(&doc(Some("1.21.30-beta.1"), flat));
    assert_eq!(
        prerelease.version().written,
        Some(FormatVersion::new(1, 21, 30))
    );
    assert_eq!(
        prerelease.version().effective,
        FormatVersion::new(1, 21, 30)
    );
    assert!(prerelease.version().upgraded);
}

#[test]
fn the_beta_literal_has_no_parser() {
    let d = rejects(&doc(Some("beta"), TIERS));
    assert_eq!(
        with(&d, "core/no_parser_for_version", Severity::Error).len(),
        1
    );
}

#[test]
fn the_beta_literal_has_no_parser_with_the_beta_apis_either() {
    use bedrock_addon_core::document::Content;
    let mut cx = cx();
    cx.beta_apis = true;
    let rejected = bedrock_addon_family_trade::TradeTable::parse(
        &bedrock_addon_core::pack_identity::PackPath::from_static("trading/test_trades.json"),
        doc(Some("beta"), TIERS).as_bytes(),
        &cx,
    )
    .unwrap_err();
    assert_eq!(
        with(
            &rejected.diagnostics,
            "core/no_parser_for_version",
            Severity::Error
        )
        .len(),
        1
    );
}

#[test]
fn a_version_string_that_is_no_version_is_malformed() {
    let d = rejects(&doc(Some("latest"), TIERS));
    assert_eq!(
        with(&d, "core/malformed_format_version", Severity::Error).len(),
        1
    );
}

#[test]
fn a_format_version_that_gives_no_version_is_malformed_and_never_read_as_0_0_0() {
    // The game finds the key with a value that gives no version: "Malformed format version",
    // no fallback, and the legacy parser never runs.
    for version in ["null", "true", "{}", r#""abc""#, "[1, 21]"] {
        let d = rejects(&with_version(version));
        let errors: Vec<_> = d
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .map(|f| (f.code.id(), f.location.json_path.to_string()))
            .collect();
        assert_eq!(
            errors,
            [("core/malformed_format_version", "format_version".to_owned())],
            "{version}: {d:#?}"
        );
    }
}

#[test]
fn a_number_or_an_array_version_from_1_21_30_selects_the_newest_struct() {
    for (version, written) in [
        ("1.22", FormatVersion::new(1, 22, 0)),
        ("[1, 21, 30]", FormatVersion::new(1, 21, 30)),
    ] {
        let document = loads(&with_version(version));
        assert_eq!(document.version().written, Some(written), "{version}");
        assert_eq!(
            document.version().parsed_as,
            FormatVersion::new(1, 21, 30),
            "{version}"
        );
    }
}

#[test]
fn a_number_or_an_array_version_below_1_21_30_reads_as_0_0_0_in_the_legacy_parser() {
    // The tight lower side of the strict struct: 1.21.29 and [1, 21, 29] are legacy.
    for version in ["1.18", "[1, 18, 10]", "[1, 21, 29]"] {
        let document = loads(&with_version(version));
        assert_eq!(
            document.version().effective,
            FormatVersion::new(0, 0, 0),
            "{version}"
        );
    }
}

#[test]
fn a_number_version_reads_as_0_0_0_in_the_legacy_parser_and_is_told_at_the_member() {
    // The game reads it so without a message; this crate says at the member that the version
    // is not read.
    let document =
        loads(&doc(None, TIERS).replace(r#"{"tiers""#, r#"{"format_version": 1.18, "tiers""#));
    let told: Vec<_> = document
        .diagnostics()
        .iter()
        .map(|f| (f.code.id(), f.severity, f.location.json_path.to_string()))
        .collect();
    assert_eq!(
        told,
        [(
            "core/invalid_type",
            Severity::Info,
            "format_version".to_owned()
        )],
        "{:#?}",
        document.diagnostics()
    );
    let info = document.version();
    assert_eq!(info.written, None);
    assert_eq!(info.effective, FormatVersion::new(0, 0, 0));
    assert_eq!(info.parsed_as, FormatVersion::new(0, 0, 0));
}

#[test]
fn an_array_version_below_1_21_30_is_told_at_the_member_and_read_as_0_0_0() {
    // `initAsJson` reads an array of three integers as the version, but the legacy parser
    // reads its own version only from a string.
    let text = format!(r#"{{"format_version": [1, 18, 10], "tiers": {TIERS}}}"#);
    let document = loads(&text);
    let told: Vec<_> = document
        .diagnostics()
        .iter()
        .map(|f| (f.code.id(), f.severity, f.location.json_path.to_string()))
        .collect();
    assert_eq!(
        told,
        [(
            "core/invalid_type",
            Severity::Info,
            "format_version".to_owned()
        )]
    );
    let info = document.version();
    assert_eq!(info.written, None);
    assert_eq!(info.effective, FormatVersion::new(0, 0, 0));
    assert_eq!(info.parsed_as, FormatVersion::new(0, 0, 0));
}

#[test]
fn an_array_version_above_the_engine_has_no_parser() {
    let text = format!(r#"{{"format_version": [1, 99, 0], "tiers": {TIERS}}}"#);
    let d = rejects(&text);
    assert_eq!(
        with(&d, "core/no_parser_for_version", Severity::Error).len(),
        1
    );
}
