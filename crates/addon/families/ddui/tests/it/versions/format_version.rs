//! The `format_version` of roots and compositions: one struct each, at 1.21.130 exactly, and
//! what every other version, or a version of another JSON type, reads as.

use bedrock_addon_core::document::JsonDocument;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    Family, RangeModel, Selection, Single, VersionChain, check_chain, select, select_versions,
};
use bedrock_addon_family_ddui::history::{CompositionFamily, RootFamily};
use bedrock_addon_family_ddui::{FORMAT_VERSION, UiRoot};

use crate::common::*;

#[test]
fn the_chains_hold_the_one_struct() {
    assert_eq!(
        <<RootFamily as Family>::History as VersionChain<RootFamily>>::VERSIONS,
        [FORMAT_VERSION]
    );
    assert_eq!(
        <<CompositionFamily as Family>::History as VersionChain<CompositionFamily>>::VERSIONS,
        [FORMAT_VERSION]
    );
}

#[test]
fn the_chains_are_contiguous() {
    assert_eq!(check_chain::<RootFamily>(), Ok(()));
    assert_eq!(check_chain::<CompositionFamily>(), Ok(()));
}

#[test]
fn the_chains_are_floored_at_1_21_130_and_closed_to_their_latest_struct() {
    assert_eq!(FORMAT_VERSION, FormatVersion::new(1, 21, 130));
    assert_eq!(RootFamily::FLOOR, FORMAT_VERSION);
    assert_eq!(CompositionFamily::FLOOR, FORMAT_VERSION);
    assert_eq!(RootFamily::RANGE_MODEL, RangeModel::ClosedToLatest);
    assert_eq!(CompositionFamily::RANGE_MODEL, RangeModel::ClosedToLatest);
}

#[test]
fn the_chains_have_no_beta() {
    let beta = [
        <<RootFamily as Family>::History as VersionChain<RootFamily>>::HAS_BETA,
        <<CompositionFamily as Family>::History as VersionChain<CompositionFamily>>::HAS_BETA,
    ];
    assert_eq!(beta, [false, false]);
}

#[test]
fn the_payload_keys_are_ui_root_and_ui_composition() {
    assert_eq!(RootFamily::PAYLOAD_KEY, "minecraft:ui-root");
    assert_eq!(CompositionFamily::PAYLOAD_KEY, "minecraft:ui-composition");
}

#[test]
fn the_loader_walks_the_three_ddui_folders() {
    assert_eq!(
        bedrock_addon_family_ddui::LOADER.walk.directories,
        ["ddui/root", "ddui/composition", "ddui/styling"]
    );
}

/// The selection of the version input as written.
fn version(version: FormatVersion, prerelease: bool) -> FormatVersionInput {
    FormatVersionInput {
        version: Some(version),
        beta_literal: false,
        prerelease,
    }
}

/// Exactly 1.21.130: the ceiling is the struct's version, not the engine's.
#[test]
fn the_one_struct_covers_1_21_130_exactly() {
    for select in [
        |w: &FormatVersionInput| select::<RootFamily>(w),
        |w: &FormatVersionInput| select::<CompositionFamily>(w),
    ] {
        assert_eq!(
            select(&version(FORMAT_VERSION, false)),
            Selection::Struct(0)
        );
        assert_eq!(
            select(&version(FormatVersion::new(1, 21, 129), false)),
            Selection::BelowFloor
        );
        // A pre-release of the version sorts below it.
        assert_eq!(
            select(&version(FORMAT_VERSION, true)),
            Selection::BelowFloor
        );
        assert_eq!(
            select(&version(FormatVersion::new(1, 21, 131), false)),
            Selection::Unsupported
        );
        assert_eq!(
            select(&version(ENGINE_VERSION, false)),
            Selection::Unsupported
        );
    }
}

/// The model, not the constants, closes the range: the same chain under the default model
/// would reach the engine.
#[test]
fn the_range_model_closes_the_range_at_the_struct() {
    let open = select_versions(
        &[FORMAT_VERSION],
        FORMAT_VERSION,
        RangeModel::ClosedToEngine,
        None,
        &version(ENGINE_VERSION, false),
    );
    assert_eq!(open, Selection::Struct(0));
}

#[test]
fn format_version_1_21_130_loads_not_upgraded() {
    let document = loads(root(&demo_screen()));
    assert_eq!(document.description.identifier.as_str(), "demo:screen");
    assert_eq!(document.attribs.root_point, "minecraft:screen");
    assert_eq!(document.layout.markup.len(), 1);
    assert_eq!(document.version().written, Some(FORMAT_VERSION));
    assert_eq!(document.version().parsed_as, FORMAT_VERSION);
    assert!(!document.version().upgraded);
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_format_version_below_1_21_130_has_no_parser() {
    assert_eq!(
        found(&rejects(root(&versioned(r#""1.21.120""#)))),
        no_parser("1.21.120")
    );
    // The boundary: the last version below.
    assert_eq!(
        found(&rejects(root(&versioned(r#""1.21.129""#)))),
        no_parser("1.21.129")
    );
}

/// The ceiling is the struct's version, not the engine's.
#[test]
fn a_format_version_above_1_21_130_has_no_parser() {
    assert_eq!(
        found(&rejects(root(&versioned(r#""1.26.20""#)))),
        no_parser("1.26.20")
    );
    assert_eq!(
        found(&rejects(root(&versioned(r#""1.21.131""#)))),
        no_parser("1.21.131")
    );
    assert_eq!(
        found(&rejects(composition(
            &composition_json("demo:c", "", DIVIDER).replace(r#""1.21.130""#, r#""1.21.131""#)
        ))),
        no_parser("1.21.131")
    );
}

/// Not the warn-and-read-at-the-floor default: the envelope then has one member.
#[test]
fn a_missing_format_version_is_a_missing_object_with_the_member_count_as_a_note() {
    let text = demo_screen().replace(r#""format_version": "1.21.130", "#, "");
    assert!(!text.contains("format_version"));
    assert_eq!(
        found(&rejects(root(&text))),
        [
            info("core/document_member_count", "", MEMBER_COUNT),
            missing_object(ROOT_KEY)
        ]
    );
}

#[test]
fn a_beta_format_version_has_no_parser_for_any_pack() {
    let text = versioned(r#""beta""#);
    assert_eq!(found(&rejects(root(&text))), no_parser("beta"));
    // Neither the Beta APIs toggle nor a pack the game ships changes it: no beta slice.
    let mut beta = cx(E20, false);
    beta.beta_apis = true;
    assert_eq!(found(&rejects(root_in(&text, &beta))), no_parser("beta"));
    let text = text.replace("demo:screen", "minecraft:screen");
    assert_eq!(
        found(&rejects(root_in(&text, &cx(E20, true)))),
        no_parser("beta")
    );
}

#[test]
fn a_pre_release_of_1_21_130_has_no_parser() {
    assert_eq!(
        found(&rejects(root(&versioned(r#""1.21.130-beta.1""#)))),
        no_parser("1.21.130-beta.1")
    );
}

#[test]
fn a_format_version_string_that_is_no_version_is_malformed() {
    assert_eq!(
        found(&rejects(root(&versioned(r#""abc""#)))),
        malformed_version()
    );
}

/// The version as the game's document input reads it: a number is read as its text (`1` is
/// 1.0.0, `1.21` is 1.21.0) and has no parser.
#[test]
fn a_number_format_version_is_read_as_its_text_and_has_no_parser() {
    assert_eq!(found(&rejects(root(&versioned("1")))), no_parser("1.0.0"));
    assert_eq!(
        found(&rejects(root(&versioned("1.21")))),
        no_parser("1.21.0")
    );
}

/// An array of three numbers is the version they spell.
#[test]
fn an_array_format_version_of_three_numbers_is_the_version() {
    let document = loads(root(&versioned("[1, 21, 130]")));
    assert_eq!(document.version().written, Some(FORMAT_VERSION));
    assert!(document.diagnostics().is_empty());
}

/// A `null` gives no version and is "Malformed format version".
#[test]
fn a_null_format_version_is_malformed() {
    assert_eq!(
        found(&rejects(root(&versioned("null")))),
        malformed_version()
    );
}

/// Two members, the payload among them, and no `format_version`: the load has no version.
#[test]
fn two_members_without_a_format_version_reach_the_load_without_a_version() {
    let text = demo_screen().replace(r#""format_version": "1.21.130""#, r#""other": "1.21.130""#);
    assert_eq!(found(&rejects(root(&text))), no_valid_version());
}

#[test]
fn parse_as_written_gives_the_one_struct() {
    let path = PackPath::from_static("ddui/root/test.json");
    let written =
        UiRoot::parse_as_written(&path, demo_screen().as_bytes(), &cx(E20, false)).expect("parses");
    let Single(value) = written.value();
    assert_eq!(value, loads(root(&demo_screen())).value());
}

#[test]
fn parse_as_written_refuses_what_the_load_refuses() {
    let path = PackPath::from_static("ddui/root/test.json");
    let cx = cx(E20, false);
    let rejected = UiRoot::parse_as_written(&path, versioned(r#""1.26.20""#).as_bytes(), &cx)
        .expect_err("no parser");
    assert_eq!(found(&rejected.diagnostics), no_parser("1.26.20"));
    let rejected = UiRoot::parse_as_written(&path, b"{", &cx).expect_err("no JSON");
    assert_eq!(found(&rejected.diagnostics)[1], missing_object(ROOT_KEY));
}
