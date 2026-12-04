//! `format_version` handling of the camera documents: what routes to which struct, the floor
//! and the ceiling, and the files without a readable version.

use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    EnvelopeCheck, Family, MissingVersion, RangeModel, Selection, VersionChain, check_chain, select,
};
use bedrock_addon_family_camera::LOADER;
use bedrock_addon_family_camera::history::{
    EntityFamily, EntityHistory, ListFamily, ListHistory, PresetFamily, PresetHistory,
    SplineFamily, SplineHistory,
};

use crate::common::*;

const NO_VERSION: &str = "no valid version passed by the caller or found in the input";
const MALFORMED: &str = "Malformed format version";

fn selects<F: Family>(version: &str) -> Selection {
    select::<F>(&FormatVersionInput::parse(version).expect("a version"))
}

fn splines_payload() -> String {
    format!(
        r#""minecraft:camera_custom_splines": {{"splines": [{}]}}"#,
        spline_json("ex:s", "")
    )
}

fn unsupported(version: &str) -> (&'static str, String, String) {
    finding(
        "core/no_parser_for_version",
        "format_version",
        &format!("unsupported version: no parser available for version {version}"),
    )
}

// The chains.

#[test]
fn the_preset_chain_is_1_19_50_then_1_26_50() {
    let versions = <PresetHistory as VersionChain<PresetFamily>>::VERSIONS;
    assert_eq!(
        versions,
        [FormatVersion::new(1, 19, 50), FormatVersion::new(1, 26, 50)]
    );
}

#[test]
fn the_other_chains_have_one_version_each() {
    assert_eq!(
        <ListHistory as VersionChain<ListFamily>>::VERSIONS,
        [FormatVersion::new(1, 19, 50)]
    );
    assert_eq!(
        <SplineHistory as VersionChain<SplineFamily>>::VERSIONS,
        [FormatVersion::new(1, 26, 0)]
    );
    assert_eq!(
        <EntityHistory as VersionChain<EntityFamily>>::VERSIONS,
        [FormatVersion::new(0, 0, 0)]
    );
}

#[test]
fn the_chains_pass_the_chain_check() {
    check_chain::<PresetFamily>().expect("presets");
    check_chain::<ListFamily>().expect("lists");
    check_chain::<SplineFamily>().expect("splines");
    check_chain::<EntityFamily>().expect("camera entities");
}

#[test]
fn each_family_names_its_payload_key() {
    assert_eq!(PresetFamily::PAYLOAD_KEY, "minecraft:camera_preset");
    assert_eq!(ListFamily::PAYLOAD_KEY, "minecraft:camera_list");
    assert_eq!(SplineFamily::PAYLOAD_KEY, "minecraft:camera_custom_splines");
    assert_eq!(EntityFamily::PAYLOAD_KEY, "minecraft:camera_entity");
}

#[test]
fn the_loader_walks_presets_lists_and_splines() {
    assert_eq!(
        LOADER.walk.directories,
        ["cameras/presets", "cameras/lists", "cameras/splines"]
    );
}

#[test]
fn each_family_has_its_floor() {
    assert_eq!(PresetFamily::FLOOR, FormatVersion::new(1, 19, 50));
    assert_eq!(ListFamily::FLOOR, FormatVersion::new(1, 19, 50));
    assert_eq!(SplineFamily::FLOOR, FormatVersion::new(1, 26, 0));
    assert_eq!(EntityFamily::FLOOR, FormatVersion::new(0, 0, 0));
}

#[test]
fn presets_are_closed_to_the_engine_version() {
    assert_eq!(PresetFamily::RANGE_MODEL, RangeModel::ClosedToEngine);
}

#[test]
fn each_family_checks_its_envelope_from_its_own_version() {
    assert_eq!(PresetFamily::ENVELOPE.check, EnvelopeCheck::Never);
    assert_eq!(ListFamily::ENVELOPE.check, EnvelopeCheck::Never);
    assert_eq!(
        SplineFamily::ENVELOPE.check,
        EnvelopeCheck::From(FormatVersion::new(1, 26, 0))
    );
    assert_eq!(EntityFamily::ENVELOPE.check, EnvelopeCheck::Always);
}

#[test]
fn every_family_rejects_a_missing_version() {
    assert!(matches!(
        PresetFamily::ENVELOPE.missing,
        MissingVersion::Reject { .. }
    ));
    assert!(matches!(
        ListFamily::ENVELOPE.missing,
        MissingVersion::Reject { .. }
    ));
    assert!(matches!(
        SplineFamily::ENVELOPE.missing,
        MissingVersion::Reject { .. }
    ));
    assert!(matches!(
        EntityFamily::ENVELOPE.missing,
        MissingVersion::Reject { .. }
    ));
}

#[test]
fn the_preset_chain_has_no_beta_struct() {
    const HAS_BETA: bool = <PresetHistory as VersionChain<PresetFamily>>::HAS_BETA;
    let has_beta = HAS_BETA;
    assert!(!has_beta, "Beta = Infallible");
}

// Which struct a version selects.

#[test]
fn each_preset_version_selects_the_struct_whose_range_holds_it() {
    assert_eq!(selects::<PresetFamily>("1.19.40"), Selection::BelowFloor);
    assert_eq!(selects::<PresetFamily>("1.19.50"), Selection::Struct(0));
    assert_eq!(selects::<PresetFamily>("1.21.60"), Selection::Struct(0));
    assert_eq!(selects::<PresetFamily>("1.26.40"), Selection::Struct(0));
    assert_eq!(selects::<PresetFamily>("1.26.50"), Selection::Struct(1));
    assert_eq!(
        selects::<PresetFamily>(&ENGINE_VERSION.to_string()),
        Selection::Struct(1)
    );
    assert_eq!(selects::<PresetFamily>("1.26.61"), Selection::Unsupported);
}

#[test]
fn each_list_version_selects_the_struct_whose_range_holds_it() {
    assert_eq!(selects::<ListFamily>("1.19.40"), Selection::BelowFloor);
    assert_eq!(selects::<ListFamily>("1.19.50"), Selection::Struct(0));
    assert_eq!(
        selects::<ListFamily>(&ENGINE_VERSION.to_string()),
        Selection::Struct(0)
    );
    assert_eq!(selects::<ListFamily>("1.26.61"), Selection::Unsupported);
}

#[test]
fn each_spline_version_selects_the_struct_whose_range_holds_it() {
    assert_eq!(selects::<SplineFamily>("1.25.90"), Selection::BelowFloor);
    assert_eq!(selects::<SplineFamily>("1.26.0"), Selection::Struct(0));
    assert_eq!(selects::<SplineFamily>("1.26.61"), Selection::Unsupported);
}

#[test]
fn each_entity_version_selects_the_struct_whose_range_holds_it() {
    assert_eq!(selects::<EntityFamily>("0.0.0"), Selection::Struct(0));
    assert_eq!(selects::<EntityFamily>("1.26.61"), Selection::Unsupported);
}

#[test]
fn the_beta_literal_selects_nothing() {
    for outcome in [
        rejects(preset(&preset_json("beta", r#""identifier": "ex:a""#))),
        rejects(list(&list_json("beta", "ex:l", r#"["ex:a"]"#))),
    ] {
        let found = errors(&outcome);
        assert!(
            matches!(
                found[0].0,
                "core/beta_format_version"
                    | "core/no_parser_for_version"
                    | "core/unsupported_version"
            ),
            "{found:?}"
        );
    }
}

// Presets.

#[test]
fn a_preset_below_1_19_50_is_unsupported() {
    for version in ["1.0.0", "1.19.40"] {
        let d = rejects(preset(&preset_json(version, r#""identifier": "ex:a""#)));
        assert_eq!(errors(&d), [unsupported(version), failed_presets()]);
    }
}

#[test]
fn a_preset_at_the_floor_loads() {
    loads(preset(&preset_with("1.19.50", r#""pos_x": 1"#)));
}

#[test]
fn a_preset_above_the_engine_is_unsupported() {
    let d = rejects(preset(&preset_json("1.26.61", r#""identifier": "ex:a""#)));
    assert_eq!(errors(&d), [unsupported("1.26.61"), failed_presets()]);
}

#[test]
fn align_target_and_camera_forward_is_an_unknown_member_at_1_21_70() {
    let d = rejects(preset(&preset_with(
        "1.21.70",
        r#""align_target_and_camera_forward": true"#,
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            "minecraft:camera_preset/align_target_and_camera_forward",
            UNRECOGNIZED
        )]
    );
}

#[test]
fn starting_rot_loads_at_1_26_50() {
    let document = loads(preset(&preset_with(
        "1.26.50",
        r#""starting_rot": [10, 20]"#,
    )));
    assert_eq!(document.starting_rot, Some(pair(10.0, 20.0)));
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 26, 50));
    assert!(!document.version().upgraded);
}

#[test]
fn a_preset_below_1_26_50_has_no_starting_rot() {
    // The copy step leaves it unset.
    let older = loads(preset(&preset_with("1.26.49", r#""pos_x": 1"#)));
    assert_eq!(older.starting_rot, None);
    assert_eq!(older.version().parsed_as, FormatVersion::new(1, 19, 50));
}

#[test]
fn starting_rot_is_an_unknown_member_below_1_26_50() {
    // As in vanilla's own struct.
    let d = rejects(preset(&preset_with(
        "1.26.49",
        r#""starting_rot": [10, 20]"#,
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            "minecraft:camera_preset/starting_rot",
            UNRECOGNIZED
        )]
    );
}

/// Below 1.26.50 the legacy slice reads presets; from 1.26.50 the strict slice does and the
/// same values are type errors.
#[test]
fn from_1_26_50_no_scalar_is_coerced() {
    for (members, path) in [
        (r#""snap_to_target": 1"#, "snap_to_target"),
        (r#""player_effects": 0"#, "player_effects"),
        (r#""pos_x": true"#, "pos_x"),
        (r#""view_offset": [true, 2]"#, "view_offset/0"),
        (r#""aim_assist": {"distance": true}"#, "aim_assist/distance"),
        (
            r#""aim_assist": {"angle": [1, false]}"#,
            "aim_assist/angle/1",
        ),
    ] {
        for version in ["1.26.50", "1.26.60"] {
            let d = rejects(preset(&preset_with(version, members)));
            let found = errors(&d);
            assert_eq!(found.len(), 2, "{version} {members}: {found:?}");
            assert_eq!(
                (found[0].0, found[0].1.as_str()),
                (
                    "core/invalid_type",
                    format!("minecraft:camera_preset/{path}").as_str()
                ),
                "{version} {members}"
            );
            assert_eq!(found[1], failed_presets());
        }
    }
}

#[test]
fn a_preset_without_format_version_is_not_loaded() {
    let d = rejects(preset(&format!("{{{PRESET_PAYLOAD}}}")));
    assert_eq!(
        errors(&d),
        [
            finding("core/no_valid_version", "", NO_VERSION),
            failed_presets()
        ]
    );
}

#[test]
fn an_unreadable_preset_version_is_malformed() {
    for version in [
        r#""abc""#,
        "true",
        "null",
        "{}",
        "[1, 21]",
        r#"[1, 21, "0"]"#,
    ] {
        let d = rejects(preset(&format!(
            r#"{{"format_version": {version}, {PRESET_PAYLOAD}}}"#
        )));
        assert_eq!(
            errors(&d),
            [
                finding("core/malformed_format_version", "format_version", MALFORMED),
                failed_presets()
            ],
            "{version}"
        );
    }
}

#[test]
fn a_three_integer_preset_version_routes_then_fails_the_string_bind() {
    let d = rejects(preset(&format!(
        r#"{{"format_version": [1, 21, 0], {PRESET_PAYLOAD}}}"#
    )));
    let found = errors(&d);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(
        (found[0].0, found[0].1.as_str()),
        ("core/invalid_type", "format_version")
    );
    assert_eq!(found[1], failed_presets());
}

#[test]
fn a_three_integer_preset_version_is_routed_before_it_is_bound() {
    // Routed first: the same array below the floor is unsupported.
    let d = rejects(preset(&format!(
        r#"{{"format_version": [1, 0, 0], {PRESET_PAYLOAD}}}"#
    )));
    assert_eq!(errors(&d)[0].0, "core/no_parser_for_version");
}

/// The four camera documents read through the game's document input: the version is the first
/// textual `"format_version"`, a number read as its text (`1.26` is 1.26.0). A preset routes on
/// the number, then fails the string bind of `format_version`, like the three-integer array.
#[test]
fn a_number_version_of_a_preset_routes_then_fails_the_string_bind() {
    let d = rejects(preset(&format!(
        r#"{{"format_version": 1.21, {PRESET_PAYLOAD}}}"#
    )));
    let found = errors(&d);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(
        (found[0].0, found[0].1.as_str()),
        ("core/invalid_type", "format_version")
    );
    assert_eq!(found[1], failed_presets());
}

#[test]
fn a_number_version_of_a_preset_below_the_floor_is_unsupported() {
    let d = rejects(preset(&format!(
        r#"{{"format_version": 1.19, {PRESET_PAYLOAD}}}"#
    )));
    assert_eq!(errors(&d)[0].0, "core/no_parser_for_version");
}

// Lists.

#[test]
fn a_list_below_1_19_50_is_rejected() {
    let d = rejects(list(&list_json("1.19.40", "ex:l", r#"["minecraft:free"]"#)));
    assert_eq!(
        errors(&d),
        [
            finding(
                "core/unsupported_version",
                "format_version",
                "unsupported format_version"
            ),
            finding("camera/list_invalid", "", "Invalid Camera List file")
        ]
    );
}

#[test]
fn a_list_at_1_19_50_loads() {
    loads(list(&list_json("1.19.50", "ex:l", r#"["minecraft:free"]"#)));
}

#[test]
fn a_list_above_the_engine_is_invalid() {
    let d = rejects(list(&list_json("1.26.61", "ex:l", r#"["minecraft:free"]"#)));
    assert_eq!(
        errors(&d),
        [
            finding(
                "core/unsupported_version",
                "format_version",
                "unsupported format_version"
            ),
            finding("camera/list_invalid", "", "Invalid Camera List file")
        ]
    );
}

#[test]
fn a_list_at_the_engine_version_loads() {
    loads(list(&list_json("1.26.60", "ex:l", r#"["minecraft:free"]"#)));
}

#[test]
fn a_list_without_format_version_is_invalid() {
    let d = rejects(list(
        r#"{"minecraft:camera_list": {"identifier": "ex:l", "cameras": ["ex:a"]}}"#,
    ));
    assert_eq!(
        errors(&d),
        [
            finding("core/format_version_required", "", "missing required field"),
            finding("camera/list_invalid", "", "Invalid Camera List file")
        ]
    );
}

/// A camera list is read by a plain loader with a semantic-version constraint on its
/// `format_version` member, not through the game's document input: a number stays a malformed
/// version.
#[test]
fn a_number_version_of_a_camera_list_stays_malformed() {
    let text =
        list_json("1.21.60", "ex:l", r#"["minecraft:free"]"#).replace(r#""1.21.60""#, "1.21");
    let d = rejects(list(&text));
    assert_eq!(
        errors(&d)[0],
        finding("core/malformed_format_version", "format_version", MALFORMED)
    );
}

// Splines.

#[test]
fn a_spline_file_without_format_version_is_not_loaded() {
    let d = rejects(spline(&format!("{{{}}}", splines_payload())));
    assert_eq!(
        errors(&d)[0],
        finding("core/no_valid_version", "", NO_VERSION)
    );
}

#[test]
fn an_unreadable_spline_version_is_malformed() {
    let d = rejects(spline(&format!(
        r#"{{"format_version": "abc", {}}}"#,
        splines_payload()
    )));
    assert_eq!(
        errors(&d)[0],
        finding("core/malformed_format_version", "format_version", MALFORMED)
    );
}

/// A three-integer array is a version: the spline struct does not bind `format_version`.
#[test]
fn a_three_integer_spline_version_loads() {
    loads(spline(&format!(
        r#"{{"format_version": [1, 26, 0], {}}}"#,
        splines_payload()
    )));
}

#[test]
fn a_spline_version_outside_1_26_0_to_the_engine_is_unsupported() {
    for version in ["1.25.90", "1.26.61"] {
        let d = rejects(spline(&format!(
            r#"{{"format_version": "{version}", {}}}"#,
            splines_payload()
        )));
        assert_eq!(errors(&d)[0], unsupported(version), "{version}");
    }
}

#[test]
fn a_number_version_of_a_spline_file_is_read_as_its_text() {
    let document = loads(spline(&format!(
        r#"{{"format_version": 1.26, {}}}"#,
        splines_payload()
    )));
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 26, 0))
    );
}

#[test]
fn a_number_version_of_a_spline_file_below_the_floor_is_unsupported() {
    let rejected = rejects(spline(&format!(
        r#"{{"format_version": 1.25, {}}}"#,
        splines_payload()
    )));
    assert_eq!(errors(&rejected)[0].0, "core/no_parser_for_version");
}

// Camera entities.

#[test]
fn one_struct_at_0_0_0_reads_every_entity_version_up_to_the_engines() {
    for version in ["0.0.0", "1.0.0", "1.26.10", "1.26.50", "1.26.60"] {
        let text = entity_json("minecraft:free", "").replace("1.26.10", version);
        loads(entity(&text));
    }
}

#[test]
fn an_entity_version_above_the_engine_is_unsupported() {
    let text = entity_json("minecraft:free", "").replace("1.26.10", "1.26.61");
    assert_eq!(
        errors(&rejects(entity(&text)))[0].0,
        "core/no_parser_for_version"
    );
}

#[test]
fn an_entity_without_format_version_is_refused() {
    let d = rejects(entity(
        r#"{"minecraft:camera_entity": {"description": {"identifier": "a:b"}, "components": {}}}"#,
    ));
    assert_eq!(errors(&d)[0].0, "core/no_valid_version");
}

#[test]
fn a_number_version_of_an_entity_document_is_read_as_its_text() {
    let text = entity_json("minecraft:free", "").replace(r#""1.26.10""#, "1.26");
    let document = loads(entity(&text));
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 26, 0))
    );
}
