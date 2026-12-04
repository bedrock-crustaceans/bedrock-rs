//! `format_version` of a client entity: the chain of its structs, which version each range
//! reads as, the floor and the ceiling, a version that is missing, short, a pre-release or no
//! version at all, and a version written twice.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::document::JsonDocument as _;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{RangeModel, Selection, VersionChain, check_chain, select};
use bedrock_addon_family_entity_client::EntityClient;
use bedrock_addon_family_entity_client::history::{EntityClientFamily, EntityClientHistory};
use bedrock_addon_test_support::none_of_kind;

use crate::common::*;

#[test]
fn the_chain_is_contiguous_and_ends_at_1_26_0() {
    use bedrock_addon_core::versioning::Family;

    const HAS_BETA: bool = <EntityClientHistory as VersionChain<EntityClientFamily>>::HAS_BETA;

    check_chain::<EntityClientFamily>().expect("the chain is well formed");
    assert_eq!(
        <EntityClientHistory as VersionChain<EntityClientFamily>>::VERSIONS,
        [
            FormatVersion::new(1, 8, 0),
            FormatVersion::new(1, 10, 0),
            FormatVersion::new(1, 26, 0)
        ]
    );
    let has_beta = HAS_BETA;
    assert!(!has_beta, "Beta = Infallible");
    assert_eq!(EntityClientFamily::RANGE_MODEL, RangeModel::ClosedToEngine);
    assert_eq!(EntityClientFamily::FLOOR, FormatVersion::new(1, 8, 0));
}

#[test]
fn each_range_selects_its_struct() {
    let pick = |a, b, c| {
        select::<EntityClientFamily>(&FormatVersionInput {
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

/// A 1.10.0 pre-release with a 1.8 controller list.
fn prerelease_with_controllers() -> String {
    let members = r#""animations": {"walk": "animation.ghost.walk"}, "animation_controllers": [{"move": "controller.animation.ghost.move"}]"#;
    ghost("1.10.0-beta.1", members)
}

#[test]
fn a_prerelease_format_version_is_noted() {
    let document = loaded(entity(&prerelease_with_controllers(), &cx()));
    assert!(
        find(
            document.diagnostics(),
            "core/prerelease_format_version",
            Severity::Info
        )
        .is_some()
    );
}

/// A pre-release of 1.10.0 sorts below 1.10.0, so the 1.8 struct and its step read it.
#[test]
fn a_prerelease_of_1_10_0_is_read_by_the_1_8_struct_and_its_step() {
    let document = loaded(entity(&prerelease_with_controllers(), &cx()));
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 8, 0));
    assert!(
        document
            .description
            .slots
            .animations
            .as_ref()
            .unwrap()
            .contains_key("controller__move")
    );
}

/// The gate reads the last of two `format_version` members, as the document reads any member
/// written twice: the later one loads, the other way round it refuses.
#[test]
fn of_a_format_version_written_twice_the_last_is_read() {
    let text = r#"{"format_version": "0.1.0", "format_version": "1.26.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost"}}}"#;
    loaded(entity(text, &cx()));
    let text = r#"{"format_version": "1.26.0", "format_version": "0.1.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost"}}}"#;
    let d = rejected(entity(text, &cx()));
    assert!(find(&d, "visual/unknown_version", Severity::Error).is_some());
}

/// A render controller in object form is refused by the 1.8.0 schema; the same list is the
/// object form of 1.10.0.
#[test]
fn a_render_controller_object_is_refused_below_1_10_0() {
    let members = r#""render_controllers": [{"controller.render.x": "q.is_baby"}]"#;
    let d = rejected(entity(&ghost("1.8.0", members), &cx()));
    expect_prefix(
        &d,
        "core/unknown_child_option",
        Severity::Error,
        "unknown child schema option type.  Allowed types: ",
    );
    expect_at(
        &d,
        "core/unknown_child_option",
        Severity::Error,
        "minecraft:client_entity/description/render_controllers/0",
    );
    loaded(entity(&ghost("1.10.0", members), &cx()));
}

#[test]
fn a_1_8_0_document_parses_as_written_into_the_1_8_0_struct() {
    let before = fixture("controllers_to_animate_from_1_8_0.before.json");
    let written = loaded(EntityClient::parse_as_written(
        &PackPath::from_static(PATH),
        before.as_bytes(),
        &cx(),
    ));
    assert!(matches!(written.value(), EntityClientHistory::V1_8_0(_)));
    assert_eq!(written.parsed_version(), FormatVersion::new(1, 8, 0));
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
    let document = loaded(entity(&text, &cx()));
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
    let d = rejected(entity(&text, &cx()));
    expect(&d, NOT_VALID, Severity::Error, &child("queryable_geometry"));
}

/// The game's "Missing identifier field in description" belongs to its legacy path, which we
/// never take: the 1.8.0 struct requires the member, with the schema's text.
#[test]
fn a_document_without_a_format_version_lacking_an_identifier_is_refused_by_the_schema() {
    let d = rejected(entity(&without_a_version("{}"), &cx()));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child identifier not found",
    );
}

#[test]
fn a_format_version_of_major_zero_is_unknown() {
    let d = rejected(entity(&ghost("0.9.0", ""), &cx()));
    expect(
        &d,
        "visual/unknown_version",
        Severity::Error,
        &format!("Unknown/unsupported version value specified in format_version field in {PATH}"),
    );
}

#[test]
fn a_format_version_written_as_a_number_is_unknown() {
    let text = format!(
        r#"{{"format_version": 1.10, "{PAYLOAD}": {{"description": {{"identifier": "demo:ghost"}}}}}}"#
    );
    let d = rejected(entity(&text, &cx()));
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
    let document = loaded(entity(&text, &cx()));
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 10, 0));
    silent(document.diagnostics());
}

#[test]
fn a_short_format_version_reads_as_its_full_version() {
    let document = loaded(entity(&ghost("1.10", ""), &cx()));
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 10, 0));
}

/// Below the floor the schema's text names the version, down to 1.0.0.
#[test]
fn a_format_version_below_the_floor_is_refused() {
    for version in ["1.7.0", "1.0.0"] {
        let d = rejected(entity(&ghost(version, ""), &cx()));
        expect(
            &d,
            "core/version_below_min",
            Severity::Error,
            &format!("Version {version} below min required version (1.10.0)"),
        );
    }
}

#[test]
fn a_prerelease_of_the_floor_sorts_below_it() {
    let d = rejected(entity(&ghost("1.8.0-beta.1", ""), &cx()));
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
    let d = rejected(entity(&ghost(&above, ""), &cx()));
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
    let document = loaded(entity(&ghost(&e.to_string(), ""), &cx()));
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 26, 0));
    assert_eq!(document.format_version, e);
}

/// Neither the Beta APIs toggle nor a base-game pack makes `beta` a version.
#[test]
fn the_beta_literal_is_no_version_with_or_without_the_beta_apis() {
    let mut beta = cx();
    beta.beta_apis = true;
    beta.is_base_game_pack = true;
    for cx in [cx(), beta] {
        let d = rejected(entity(&ghost("beta", ""), &cx));
        expect(
            &d,
            "visual/unknown_version",
            Severity::Error,
            &format!(
                "Unknown/unsupported version value specified in format_version field in {PATH}"
            ),
        );
        none_of_kind(&d, Kind::Toggle);
    }
}

#[test]
fn the_any_version_is_no_version() {
    let d = rejected(entity(&ghost("*", ""), &cx()));
    expect(
        &d,
        "visual/unknown_version",
        Severity::Error,
        &format!("Unknown/unsupported version value specified in format_version field in {PATH}"),
    );
}
