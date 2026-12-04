//! `format_version`: the chain `v1_16_100 → v1_21_30`, the exact-match selection, what a file
//! of each version is read as, and the versions that are refused.

use bedrock_addon_core::diagnostic::Severity::Warning;
use bedrock_addon_core::document::{Content, JsonDocument};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    Family, MissingVersion, RangeModel, Selection, VersionChain, Versioned, check_chain, select,
};
use bedrock_addon_family_texture_set::history::{TextureSetFamily, TextureSetHistory, v1_16_100};
use bedrock_addon_family_texture_set::{LayerValue, Rgb, TextureSet};

use crate::common::{
    A, B, PAYLOAD, Rendered, STONE, STONE_SET, UNKNOWN, doc, error, layer, load_fixture, rendered,
    schema_failed, stone_path as path, unknown_option, warning,
};

const V1_16_100: FormatVersion = FormatVersion::new(1, 16, 100);
const V1_21_30: FormatVersion = FormatVersion::new(1, 21, 30);

#[test]
fn the_chain_is_v1_16_100_then_v1_21_30_with_no_beta() {
    const HAS_BETA: bool = <TextureSetHistory as VersionChain<TextureSetFamily>>::HAS_BETA;
    check_chain::<TextureSetFamily>().expect("the chain is well formed");
    assert_eq!(
        <TextureSetHistory as VersionChain<TextureSetFamily>>::VERSIONS,
        [V1_16_100, V1_21_30]
    );
    let has_beta = HAS_BETA;
    assert!(!has_beta, "Beta = Infallible");
    assert_eq!(<v1_16_100::TextureSet as Versioned>::VERSION, V1_16_100);
    assert_eq!(<TextureSet as Versioned>::VERSION, V1_21_30);
}

#[test]
fn the_family_parameters_are_the_client_s() {
    assert_eq!(TextureSetFamily::NAME, "texture_set");
    assert_eq!(TextureSetFamily::PAYLOAD_KEY, PAYLOAD);
    assert_eq!(TextureSetFamily::FLOOR, V1_16_100);
    assert_eq!(TextureSetFamily::RANGE_MODEL, RangeModel::ExactOnly);
    // A missing version is an error, not a warning.
    assert!(matches!(
        TextureSetFamily::ENVELOPE.missing,
        MissingVersion::Reject { .. }
    ));
}

/// What `version` selects.
fn selects(version: &str) -> Selection {
    select::<TextureSetFamily>(&FormatVersionInput::parse(version).expect("a version"))
}

#[test]
fn only_the_two_exact_versions_select_a_struct() {
    assert_eq!(selects("1.16.100"), Selection::Struct(0));
    assert_eq!(selects("1.21.30"), Selection::Struct(1));
    assert_eq!(selects("1.16.99"), Selection::BelowFloor);
    for other in [
        "1.16.101", "1.21.0", "1.21.29", "1.21.31", "1.21.40", "1.26.0",
    ] {
        assert_eq!(selects(other), Selection::Unsupported, "{other}");
    }
}

// The client logs each at the warning level and replaces the texture by the missing texture.
#[test]
fn the_version_and_parse_failures_are_the_loader_s_warnings_and_reject_the_set() {
    // `loadOrCreateTextureSetDefinition` logs each with `_contentLog(true, 2, 32)`
    // and goes on with the image alone.
    let rejects = |text: &str| {
        let rejected = TextureSet::parse(&path(), text.as_bytes(), &LoadContext::detached())
            .expect_err("rejected");
        let found = rendered(rejected.diagnostics.iter());
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].1, Warning);
        found[0].0
    };
    assert_eq!(rejects("{"), "texture_set/set_no_json");
    assert_eq!(rejects(&doc("x", "")), "texture_set/set_bad_version");
    assert_eq!(
        rejects(r#"{ "format_version": 1 }"#),
        "texture_set/set_bad_version"
    );
    assert_eq!(rejects("[]"), "texture_set/set_bad_version");
    assert_eq!(
        rejects(&doc("1.21.31", "")),
        "texture_set/set_unsupported_version"
    );
    assert_eq!(
        rejects(&doc("1.16.99", "")),
        "texture_set/set_unsupported_version"
    );
    // A partial version is a version: 1.21 is 1.21.0, which has no schema.
    assert_eq!(
        rejects(&doc("1.21", "")),
        "texture_set/set_unsupported_version"
    );
    assert_eq!(
        rejects(&doc("*", "")),
        "texture_set/set_unsupported_version"
    );
}

#[test]
fn a_1_16_100_file_is_read_as_1_16_100_and_upgraded() {
    let loaded = load_fixture("mer_at_1_16_100");
    let version = loaded.set(STONE).version();
    assert_eq!(version.written, Some(V1_16_100));
    assert_eq!(version.parsed_as, V1_16_100);
    assert!(version.upgraded);
}

#[test]
fn a_1_21_30_file_is_read_as_1_21_30_and_not_upgraded() {
    let loaded = load_fixture("mer_at_1_21_30");
    let version = loaded.set(STONE).version();
    assert_eq!(version.parsed_as, V1_21_30);
    assert!(!version.upgraded);
}

#[test]
fn mers_in_a_1_16_100_file_is_an_unknown_member() {
    let loaded = load_fixture("mers_at_1_16_100");
    assert_eq!(
        loaded.rejected(STONE),
        [
            error(
                "core/unrecognized_field",
                &layer("metalness_emissive_roughness_subsurface"),
                UNKNOWN
            ),
            schema_failed()
        ]
    );
}

/// The warning of a version that is no version, with the client's text for the file.
fn invalid_version() -> Rendered {
    warning(
        "texture_set/set_bad_version",
        "format_version",
        &format!("Invalid 'format_version' in JSON file ({STONE_SET})"),
    )
}

#[test]
fn a_version_that_is_no_version_is_invalid() {
    let loaded = load_fixture("invalid_version");
    assert_eq!(loaded.rejected(STONE), [invalid_version()]);
}

#[test]
fn a_missing_version_is_invalid() {
    let loaded = load_fixture("missing_version");
    assert_eq!(loaded.rejected(STONE), [invalid_version()]);
}

#[test]
fn the_array_form_of_the_version_fails_the_schema() {
    let loaded = load_fixture("version_array");
    assert_eq!(
        loaded.rejected(STONE),
        [
            unknown_option("format_version", " 'version'"),
            schema_failed()
        ]
    );
}

/// The warning of an unsupported version for the file of texture `texture` and the version as
/// the client prints it.
fn unsupported(texture: &str, version: &str) -> Rendered {
    warning(
        "texture_set/set_unsupported_version",
        "format_version",
        &format!(
            "Unsupported version value in \"format_version\" field: {version} ({texture}.texture_set.json)"
        ),
    )
}

#[test]
fn a_version_between_the_two_is_unsupported() {
    let loaded = load_fixture("between_the_versions");
    assert_eq!(loaded.rejected(A), [unsupported(A, "1.16.200")]);
    assert_eq!(loaded.rejected(B), [unsupported(B, "1.21.0")]);
}

#[test]
fn a_version_above_1_21_30_is_unsupported() {
    let loaded = load_fixture("above_the_ceiling");
    assert_eq!(loaded.rejected(A), [unsupported(A, "1.21.40")]);
    assert_eq!(loaded.rejected(B), [unsupported(B, "1.26.0")]);
}

#[test]
fn a_version_below_the_floor_is_unsupported() {
    let loaded = load_fixture("below_the_floor");
    assert_eq!(loaded.rejected(STONE), [unsupported(STONE, "1.16.0")]);
}

#[test]
fn a_prerelease_tag_and_beta_are_unsupported() {
    let loaded = load_fixture("prerelease");
    assert_eq!(loaded.rejected(A), [unsupported(A, "1.21.30-beta.1")]);
    // `"beta"` is a version to the client's parser, and no schema's.
    assert_eq!(loaded.rejected(B), [unsupported(B, "9999.9999.9999-beta")]);
}

#[test]
fn build_metadata_takes_no_part_in_the_match() {
    let loaded = load_fixture("build_metadata");
    assert_eq!(loaded.set(STONE).version().parsed_as, V1_21_30);
    assert_eq!(loaded.findings(), []);
}

#[test]
fn parse_as_written_reads_a_1_16_100_file_as_the_1_16_100_struct() {
    let old = doc(
        "1.16.100",
        r##""color": "stone", "metalness_emissive_roughness": "#102030""##,
    );
    let written =
        TextureSet::parse_as_written(&path(), old.as_bytes(), &LoadContext::detached()).unwrap();
    let TextureSetHistory::V1_16_100(set) = written.value() else {
        panic!("{:?}", written.value());
    };
    assert_eq!(
        set.metalness_emissive_roughness,
        Some(LayerValue::Hex(Rgb {
            r: 16.0,
            g: 32.0,
            b: 48.0
        }))
    );
    assert_eq!(written.version().parsed_as, V1_16_100);
    assert!(!written.version().upgraded);
}

#[test]
fn parse_as_written_reads_a_1_21_30_file_as_the_newest_struct() {
    let new = doc("1.21.30", r#""color": "stone""#);
    let written =
        TextureSet::parse_as_written(&path(), new.as_bytes(), &LoadContext::detached()).unwrap();
    assert!(matches!(written.value(), TextureSetHistory::V1_21_30(_)));
}

#[test]
fn parse_as_written_refuses_a_file_that_is_no_json_at_the_file_s_path() {
    let rejected =
        TextureSet::parse_as_written(&path(), b"{", &LoadContext::detached()).expect_err("no JSON");
    assert_eq!(rejected.origin.path.as_str(), STONE_SET);
    let codes: Vec<&str> = rejected.diagnostics.iter().map(|f| f.code.id()).collect();
    assert_eq!(codes, ["texture_set/set_no_json"]);
}
