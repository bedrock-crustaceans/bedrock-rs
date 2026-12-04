//! `format_version`: what parses as which struct, the floor and the ceiling, a version that is
//! missing, short, a prerelease or no version at all, and the chain itself.

use bedrock_addon_core::diagnostic::{Diagnostics, Kind, Severity};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{RangeModel, Selection, VersionChain, check_chain, select};
use bedrock_addon_family_attachable::Attachable;
use bedrock_addon_family_attachable::history::{AttachableFamily, AttachableHistory};

use crate::common::*;

const NOT_VALID: &str = "core/child_not_valid";
const VERSION_NOT_GIVEN: &str = "Warning: The \"format_version\" field was not given. Fields from format version 1.8.0 and older will be loaded. Update your targeted \"format_version\" to use fields from newer versions.";

fn child(name: &str) -> String {
    format!("child '{name}' not valid here.")
}

/// Requires no finding of `kind`.
#[track_caller]
fn none_of_kind(d: &Diagnostics, kind: Kind) {
    assert!(
        d.iter().all(|f| f.kind() != kind),
        "{}",
        lines(d).join("\n")
    );
}

/// A 1.8.0 file is read by the 1.8 struct and upgraded, stamped 1.26.0.
#[test]
fn a_1_8_0_file_is_read_by_the_floor_struct_and_upgraded() {
    let text = fixture("vanilla/diamond_helmet.json");
    let document = loaded(attachable(&text, &cx()));
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 8, 0));
    assert!(document.version().upgraded);
    assert_eq!(document.format_version, FormatVersion::new(1, 26, 0));
}

#[test]
fn a_short_format_version_reads_as_its_full_version() {
    let text = fixture("vanilla/trident.entity.json");
    assert!(text.contains(r#""format_version": "1.10","#));
    let document = loaded(attachable(&text, &cx()));
    clean(document.diagnostics());
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 10, 0));
    assert_eq!(document.identifier().as_str(), "minecraft:trident");
}

#[test]
fn a_1_26_0_document_is_read_by_the_newest_struct_without_a_step() {
    let text = fixture("wand_at_1_26_0.json");
    let document = loaded(attachable(&text, &cx()));
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 26, 0));
    assert!(!document.version().upgraded);
}

/// `text` without its `format_version` member.
fn without_version(text: &str) -> String {
    let line = text
        .lines()
        .find(|line| line.contains("\"format_version\""))
        .unwrap();
    text.replacen(line, "", 1)
}

#[test]
fn a_file_without_a_version_is_read_at_the_floor_with_a_warning() {
    // Vanilla: `absent format_version: 1.0.0, legacy root-key
    // path, becomes client entity minecraft:minecraft:attachable with no fields"`: read as
    // 1.8.0, as the attachable it names.
    let text = without_version(&fixture("vanilla/diamond_helmet.json"));
    let document = loaded(attachable(&text, &cx()));
    expect(
        document.diagnostics(),
        "core/version_not_given_legacy_fields",
        Severity::Warning,
        VERSION_NOT_GIVEN,
    );
    assert_eq!(document.version().written, None);
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 8, 0));
    assert_eq!(document.identifier().as_str(), "minecraft:diamond_helmet");
    assert_eq!(document.binding(), None);
    // The warning is the only finding at warning level.
    assert_eq!(
        document.diagnostics().at_least(Severity::Warning).count(),
        1
    );
}

#[test]
fn a_file_without_a_version_holding_item_is_refused_as_any_1_8_0_document() {
    let text = without_version(&fixture("vanilla/diamond_helmet.player.json"));
    let d = rejected(attachable(&text, &cx()));
    expect(
        &d,
        "core/version_not_given_legacy_fields",
        Severity::Warning,
        VERSION_NOT_GIVEN,
    );
    expect(&d, NOT_VALID, Severity::Error, &child("item"));
    // The warning comes first.
    let position = |name: &str| d.iter().position(|f| f.code.id() == name).unwrap();
    assert!(position("core/version_not_given_legacy_fields") < position(NOT_VALID));
}

#[test]
fn a_version_below_the_floor_is_refused() {
    let text = fixture("vanilla/diamond_helmet.json").replace("1.8.0", "1.7.0");
    let d = rejected(attachable(&text, &cx()));
    expect(
        &d,
        "core/version_below_min",
        Severity::Error,
        "Version 1.7.0 below min required version (1.10.0)",
    );
    assert_eq!(d.len(), 1);
}

#[test]
fn a_version_of_major_zero_is_refused_as_unknown() {
    let text = ghost("0.9.0", "");
    let outcome = Attachable::parse(
        &bedrock_addon_core::pack_identity::PackPath::from_static("attachables/zero.json"),
        text.as_bytes(),
        &cx(),
    );
    let d = rejected(outcome);
    expect(
        &d,
        "visual/unknown_version",
        Severity::Error,
        "Unknown/unsupported version value specified in format_version field in attachables/zero.json",
    );
}

#[test]
fn a_version_above_the_engine_is_refused() {
    let d = rejected(attachable(&ghost("99.0.0", ""), &cx()));
    assert_eq!(ENGINE_VERSION, FormatVersion::new(1, 26, 60));
    expect(
        &d,
        "visual/actor_above_engine",
        Severity::Error,
        "Error: actor resource file has format version: 99.0.0 exceeds game version: 1.26.60. Skipping.",
    );
}

#[test]
fn the_beta_literal_is_no_version_with_or_without_the_beta_apis() {
    // `Beta = Infallible`: the literal is no version, with or without the Beta APIs.
    let mut beta = cx();
    beta.beta_apis = true;
    beta.is_base_game_pack = true;
    for cx in [cx(), beta] {
        let d = rejected(attachable(&ghost("beta", ""), &cx));
        expect(
            &d,
            "visual/unknown_version",
            Severity::Error,
            "Unknown/unsupported version value specified in format_version field in attachables/x.json",
        );
        none_of_kind(&d, Kind::Toggle);
    }
}

#[test]
fn a_prerelease_version_is_noted_and_read_as_its_release() {
    let members = r#""animations": {"walk": "animation.ghost.walk"}"#;
    let document = loaded(attachable(&ghost("1.10.0-beta.1", members), &cx()));
    assert!(
        find(
            document.diagnostics(),
            "core/prerelease_format_version",
            Severity::Info
        )
        .is_some()
    );
    // Below 1.10.0, so the 1.8 struct and its step.
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 8, 0));
    assert!(document.version().upgraded);
}

/// Of a `format_version` written twice the loader's gate reads the last, whichever way round.
#[test]
fn of_a_format_version_written_twice_the_gate_reads_the_last() {
    let text = r#"{"format_version": "0.1.0", "format_version": "1.26.0", "minecraft:attachable": {"description": {"identifier": "demo:ghost"}}}"#;
    loaded(attachable(text, &cx()));
    let text = r#"{"format_version": "1.26.0", "format_version": "0.1.0", "minecraft:attachable": {"description": {"identifier": "demo:ghost"}}}"#;
    let d = rejected(attachable(text, &cx()));
    assert!(find(&d, "visual/unknown_version", Severity::Error).is_some());
}

#[test]
fn the_chain_is_contiguous_and_ends_at_1_26_0() {
    use bedrock_addon_core::versioning::Family;

    const HAS_BETA: bool = <AttachableHistory as VersionChain<AttachableFamily>>::HAS_BETA;

    check_chain::<AttachableFamily>().expect("the chain is well formed");
    assert_eq!(
        <AttachableHistory as VersionChain<AttachableFamily>>::VERSIONS,
        [
            FormatVersion::new(1, 8, 0),
            FormatVersion::new(1, 10, 0),
            FormatVersion::new(1, 26, 0)
        ]
    );
    let has_beta = HAS_BETA;
    assert!(!has_beta, "Beta = Infallible");
    assert_eq!(AttachableFamily::RANGE_MODEL, RangeModel::ClosedToEngine);
    assert_eq!(AttachableFamily::FLOOR, FormatVersion::new(1, 8, 0));
}

#[test]
fn each_range_selects_its_struct() {
    let pick = |a, b, c| {
        select::<AttachableFamily>(&FormatVersionInput {
            version: Some(FormatVersion::new(a, b, c)),
            beta_literal: false,
            prerelease: false,
        })
    };
    assert_eq!(pick(1, 7, 9), Selection::BelowFloor);
    assert_eq!(pick(1, 8, 0), Selection::Struct(0));
    assert_eq!(pick(1, 9, 9), Selection::Struct(0));
    assert_eq!(pick(1, 10, 0), Selection::Struct(1));
    assert_eq!(pick(1, 25, 9), Selection::Struct(1));
    assert_eq!(pick(1, 26, 0), Selection::Struct(2));
    let e = ENGINE_VERSION;
    assert_eq!(pick(e.major, e.minor, e.patch), Selection::Struct(2));
    assert_eq!(pick(e.major, e.minor, e.patch + 1), Selection::Unsupported);
}

/// `demo:ghost` with no `format_version` member and `description` as its description.
fn without_a_version(description: &str) -> String {
    format!(r#"{{"{PAYLOAD}": {{"description": {description}}}}}"#)
}

/// A document without a `format_version` is read by the floor's struct, with the game's
/// warning, and upgraded from there.
#[test]
fn a_document_without_a_format_version_is_read_as_1_8_0_with_a_warning_and_upgraded() {
    let text = without_a_version(r#"{"identifier": "demo:ghost"}"#);
    let document = loaded(attachable(&text, &cx()));
    expect(
        document.diagnostics(),
        "core/version_not_given_legacy_fields",
        Severity::Warning,
        "Warning: The \"format_version\" field was not given. Fields from format version 1.8.0 and older will be loaded. Update your targeted \"format_version\" to use fields from newer versions.",
    );
    assert_eq!(document.version().written, None);
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 8, 0));
    assert!(document.version().upgraded);
}

/// The game's legacy path for a document without a version reads geometry and textures only;
/// we read it by the 1.8.0 struct, which refuses a member its schema lacks.
#[test]
fn a_document_without_a_format_version_is_as_strict_as_the_1_8_0_schema() {
    let text =
        without_a_version(r#"{"identifier": "demo:ghost", "queryable_geometry": "default"}"#);
    let d = rejected(attachable(&text, &cx()));
    expect(&d, NOT_VALID, Severity::Error, &child("queryable_geometry"));
}

/// The game's "Missing identifier field in description" belongs to its legacy path, which we
/// never take: the 1.8.0 struct requires the member, with the schema's text.
#[test]
fn a_document_without_a_format_version_lacking_an_identifier_is_refused_by_the_schema() {
    let d = rejected(attachable(&without_a_version("{}"), &cx()));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child identifier not found",
    );
}

#[test]
fn a_format_version_written_as_a_number_is_unknown() {
    let text = format!(
        r#"{{"format_version": 1.10, "{PAYLOAD}": {{"description": {{"identifier": "demo:ghost"}}}}}}"#
    );
    let d = rejected(attachable(&text, &cx()));
    expect(
        &d,
        "visual/unknown_version",
        Severity::Error,
        &format!("Unknown/unsupported version value specified in format_version field in {PATH}"),
    );
}

#[test]
fn a_format_version_written_as_an_array_is_read_as_its_version() {
    let text = format!(
        r#"{{"format_version": [1, 10, 0], "{PAYLOAD}": {{"description": {{"identifier": "demo:ghost"}}}}}}"#
    );
    let document = loaded(attachable(&text, &cx()));
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 10, 0));
    silent(document.diagnostics());
}

/// Below the floor the schema's text names the version, down to 1.0.0.
#[test]
fn a_format_version_of_1_0_0_is_below_the_floor() {
    let d = rejected(attachable(&ghost("1.0.0", ""), &cx()));
    expect(
        &d,
        "core/version_below_min",
        Severity::Error,
        "Version 1.0.0 below min required version (1.10.0)",
    );
}

#[test]
fn a_prerelease_of_the_floor_sorts_below_it() {
    let d = rejected(attachable(&ghost("1.8.0-beta.1", ""), &cx()));
    expect(
        &d,
        "core/version_below_min",
        Severity::Error,
        "Version 1.8.0-beta.1 below min required version (1.10.0)",
    );
}

#[test]
fn a_format_version_one_patch_above_the_engine_is_refused() {
    let e = ENGINE_VERSION;
    let above = format!("{}.{}.{}", e.major, e.minor, e.patch + 1);
    let d = rejected(attachable(&ghost(&above, ""), &cx()));
    expect(
        &d,
        "visual/actor_above_engine",
        Severity::Error,
        &format!(
            "Error: actor resource file has format version: {above} exceeds game version: {e}. Skipping."
        ),
    );
}

#[test]
fn the_engine_s_own_version_loads_as_the_newest_struct() {
    let e = ENGINE_VERSION;
    let document = loaded(attachable(&ghost(&e.to_string(), ""), &cx()));
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 26, 0));
    assert_eq!(document.format_version, e);
}

#[test]
fn the_any_version_is_no_version() {
    let d = rejected(attachable(&ghost("*", ""), &cx()));
    expect(
        &d,
        "visual/unknown_version",
        Severity::Error,
        &format!("Unknown/unsupported version value specified in format_version field in {PATH}"),
    );
}
