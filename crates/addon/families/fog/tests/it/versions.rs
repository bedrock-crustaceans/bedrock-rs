//! `format_version` handling: what is refused before a parser is chosen, which era's struct
//! reads which version, the floor and the ceiling of the chain, and the engine a keyframe needs.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{RangeModel, Selection, select_versions};
use bedrock_addon_family_fog::{FogColor, Keyframed};

use crate::common::{
    AIR, EVERY_KEYED_MEMBER, V1_16_100, V1_21_0, V1_21_90, V1_26_20, air, air_of, as_written,
    base_game, count, default_fog, density, doc, engine, era_documents, expect, expect_at,
    expect_prefix, find, ice_caves, latest, lines, loaded, lush_caves, pack, parse, refused,
    rejected,
};

const INVALID: &str = "Invalid 'format_version' in fog settings JSON";
const UNSUPPORTED: &str = "Unsupported 'format_version' value in fog settings JSON";

/// `doc("1.21.90", …)` with its version member replaced by `written` (raw JSON).
fn versioned(written: &str) -> String {
    doc("1.21.90", "").replace("\"1.21.90\"", written)
}

/// The members of 1.21.0: a density of `weather`.
const WEATHER: &str =
    r#""volumetric": {"density": {"weather": {"max_density": 0.1, "uniform": true}}}"#;

#[test]
fn a_document_without_a_format_version_is_refused() {
    let text = doc("1.21.90", "").replace(r#""format_version": "1.21.90", "#, "");
    let d = rejected(parse(&text, &pack()));
    expect(&d, "fog/invalid_version", Severity::Error, INVALID);
    assert_eq!(d.len(), 1, "{:?}", lines(&d));
}

#[test]
fn a_format_version_that_is_not_a_version_string_is_refused() {
    for written in ["1.16", "null", "true", "{}", "\"abc\"", "\"\"", "[1, 2]"] {
        let d = rejected(parse(&versioned(written), &pack()));
        expect(&d, "fog/invalid_version", Severity::Error, INVALID);
        assert_eq!(d.len(), 1, "{written}: {:?}", lines(&d));
    }
}

#[test]
fn a_format_version_below_1_16_100_is_refused() {
    for version in ["1.16.0", "1.16.99", "1.16.100-beta.1", "0.0.1"] {
        let d = rejected(parse(&doc(version, ""), &pack()));
        expect(&d, "fog/unsupported_version", Severity::Error, UNSUPPORTED);
        assert_eq!(d.len(), 1, "{version}: {:?}", lines(&d));
    }
}

#[test]
fn the_floor_1_16_100_is_read() {
    let document = loaded(parse(&doc("1.16.100", ""), &pack()));
    assert_eq!(document.version().parsed_as, V1_16_100);
}

#[test]
fn the_vanilla_default_fog_is_read_at_1_16_100_and_upgraded() {
    let document = loaded(parse(&default_fog(), &base_game()));
    assert_eq!(document.version().written, Some(V1_16_100));
    assert_eq!(document.version().parsed_as, V1_16_100);
    assert!(document.version().upgraded);
}

#[test]
fn a_weather_density_is_read_from_1_21_0() {
    let document = loaded(parse(&doc("1.21.0", WEATHER), &pack()));
    assert_eq!(document.version().parsed_as, V1_21_0);
    let density = document
        .volumetric
        .as_ref()
        .unwrap()
        .density
        .as_ref()
        .unwrap();
    assert_eq!(
        density.weather.as_ref().unwrap().max_density,
        Some(Keyframed::Single(0.1))
    );
}

#[test]
fn a_weather_density_is_refused_below_1_21_0() {
    let d = rejected(parse(&doc("1.20.80", WEATHER), &pack()));
    expect_at(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'weather' not valid here.",
        "minecraft:fog_settings/volumetric/density/weather",
    );
    refused(&d);
}

#[test]
fn henyey_greenstein_g_is_read_from_1_21_90() {
    let document = loaded(parse(&lush_caves(), &base_game()));
    assert_eq!(document.version().parsed_as, V1_21_90);
}

#[test]
fn henyey_greenstein_g_is_refused_below_1_21_90() {
    let d = rejected(parse(
        &lush_caves().replace("1.21.90", "1.21.80"),
        &base_game(),
    ));
    expect_at(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'henyey_greenstein_g' not valid here.",
        "minecraft:fog_settings/volumetric/henyey_greenstein_g",
    );
    refused(&d);
}

#[test]
fn a_1_21_90_document_stamped_1_26_20_is_read_by_the_newest_struct_without_an_upgrade() {
    let direct = loaded(parse(
        &lush_caves().replace("1.21.90", "1.26.20"),
        &base_game(),
    ));
    assert_eq!(direct.version().parsed_as, V1_26_20);
    assert!(!direct.version().upgraded);
}

#[test]
fn the_vanilla_ice_caves_fog_is_read_at_1_21_90_and_upgraded() {
    let converted = loaded(parse(&ice_caves(), &base_game()));
    assert_eq!(converted.version().parsed_as, V1_21_90);
    assert!(converted.version().upgraded);
}

#[test]
fn a_format_version_above_the_engine_has_no_parser() {
    let above = FormatVersion::new(
        ENGINE_VERSION.major,
        ENGINE_VERSION.minor,
        ENGINE_VERSION.patch + 1,
    )
    .to_string();
    let d = rejected(parse(&doc(&above, ""), &pack()));
    expect(
        &d,
        "core/no_parser_for_version",
        Severity::Error,
        &format!("unsupported version: no parser available for version {above}"),
    );
    refused(&d);
}

/// The game's parser is exact: 1.26.30 has no parser although the engine is 1.26.30, and one
/// patch above the newest struct is already too far.
#[test]
fn a_format_version_above_1_26_20_has_no_parser_on_any_engine() {
    let d = rejected(parse(&doc("1.26.30", ""), &engine(1, 26, 30)));
    expect(
        &d,
        "core/no_parser_for_version",
        Severity::Error,
        "unsupported version: no parser available for version 1.26.30",
    );
    refused(&d);
    let d = rejected(parse(&doc("1.26.21", ""), &pack()));
    expect_prefix(
        &d,
        "core/no_parser_for_version",
        Severity::Error,
        "unsupported version",
    );
}

#[test]
fn a_prerelease_is_noted_and_read_by_the_struct_before_its_version() {
    let document = loaded(parse(&doc("1.21.90-beta.1", ""), &pack()));
    assert_eq!(document.version().parsed_as, V1_21_0);
    assert!(
        find(
            document.diagnostics(),
            "core/prerelease_format_version",
            Severity::Info
        )
        .is_some()
    );
}

#[test]
fn a_prerelease_of_1_21_90_refuses_the_members_1_21_90_adds() {
    let g = r#""volumetric": {"henyey_greenstein_g": {"air": {"henyey_greenstein_g": 0.4}}}"#;
    let d = rejected(parse(&doc("1.21.90-beta.1", g), &pack()));
    assert!(find(&d, "core/prerelease_format_version", Severity::Info).is_some());
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'henyey_greenstein_g' not valid here.",
    );
}

/// The game refuses the literal `"beta"` as an invalid format version. To us it is a beta
/// document, and the fog family has no beta struct, so it has no parser with or without the
/// beta toggle (the struct is selected before the permission is asked).
#[test]
fn the_beta_literal_has_no_parser_with_or_without_beta_apis() {
    let d = rejected(parse(&doc("beta", ""), &pack()));
    assert_eq!(count(&d, "core/no_parser_for_version", Severity::Error), 1);
    assert_eq!(d.len(), 1, "{:?}", lines(&d));

    let mut toggled = pack();
    toggled.beta_apis = true;
    let d = rejected(parse(&doc("beta", ""), &toggled));
    assert_eq!(count(&d, "core/no_parser_for_version", Severity::Error), 1);
    assert_eq!(d.len(), 1, "{:?}", lines(&d));
}

#[test]
fn a_version_of_two_parts_is_read_as_its_patch_zero() {
    let document = loaded(parse(&doc("1.21", WEATHER), &pack()));
    assert_eq!(document.version().parsed_as, V1_21_0);

    let red = air(&AIR.replace("\"#ABD2FF\"", "[255, 0, 0]"));
    let document = loaded(parse(&doc("1.26", &red), &pack()));
    assert_eq!(document.version().parsed_as, V1_21_90);
    let color = air_of(&document).fog_color.clone();
    assert_eq!(color, Some(FogColor::Array([255, 0, 0])));
    assert_eq!(color.unwrap().unit_rgb(), [1.0, 0.0, 0.0]);
}

/// The game's dispatcher takes a version array, and the parser it selects then fails; we refuse
/// the array at the envelope.
#[test]
fn a_format_version_array_is_refused_at_the_envelope() {
    for written in ["[1, 21, 90]", "[1, 26, 20]"] {
        let d = rejected(parse(&versioned(written), &pack()));
        assert_eq!(
            count(&d, "core/malformed_format_version", Severity::Error),
            1
        );
        assert_eq!(d.len(), 1, "{written}: {:?}", lines(&d));
    }
}

/// The air setting with the four members of the older schema and `fog_density`, which only the
/// 1.26.20 parser accepts (as an unknown member).
fn air_with_fog_density() -> String {
    air(&format!(r#"{AIR}, "fog_density": 1"#))
}

#[test]
fn a_member_only_1_26_20_accepts_is_refused_just_below_it() {
    for version in ["1.26.19", "1.26.20-beta.1"] {
        let d = rejected(parse(&doc(version, &air_with_fog_density()), &pack()));
        expect_at(
            &d,
            "core/child_not_valid",
            Severity::Error,
            "child 'fog_density' not valid here.",
            "minecraft:fog_settings/distance/air/fog_density",
        );
        refused(&d);
    }
}

#[test]
fn the_1_26_20_prerelease_is_read_by_the_1_21_90_struct() {
    let below = loaded(parse(&doc("1.26.20-beta.1", &air(AIR)), &pack()));
    assert_eq!(below.version().parsed_as, V1_21_90);
}

#[test]
fn at_1_26_20_an_unknown_member_is_read_by_the_newest_struct_with_an_info() {
    let document = loaded(parse(&doc("1.26.20", &air_with_fog_density()), &pack()));
    assert_eq!(document.version().parsed_as, V1_26_20);
    let unknown = find(
        document.diagnostics(),
        "core/unrecognized_field",
        Severity::Info,
    )
    .unwrap();
    assert_eq!(
        unknown.location.json_path.to_string(),
        "minecraft:fog_settings/distance/air/fog_density"
    );
}

/// The document with a root member `extra` beside the two the format has.
fn with_extra_root_member(version: &str) -> String {
    doc(version, "").replacen('{', r#"{"extra": 1, "#, 1)
}

#[test]
fn an_extra_root_member_is_refused_by_the_envelope_at_1_26_20() {
    let d = rejected(parse(&with_extra_root_member("1.26.20"), &pack()));
    expect(
        &d,
        "core/document_member_count",
        Severity::Error,
        "A Minecraft Document must have exactly two members: \"format_version\" and a payload member",
    );
    refused(&d);
}

#[test]
fn an_extra_root_member_is_refused_by_the_schema_below_1_26_20() {
    let d = rejected(parse(&with_extra_root_member("1.21.90"), &pack()));
    expect_at(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'extra' not valid here.",
        "extra",
    );
    refused(&d);
}

/// The chain is contiguous from the floor and closed at its newest struct.
#[test]
fn the_chain_selects_by_range_and_is_closed_at_1_26_20() {
    let versions = [V1_16_100, V1_21_0, V1_21_90, V1_26_20];
    let select = |version: (u16, u16, u16), prerelease| {
        select_versions(
            &versions,
            V1_16_100,
            RangeModel::ClosedToLatest,
            None,
            &FormatVersionInput {
                version: Some(FormatVersion::new(version.0, version.1, version.2)),
                beta_literal: false,
                prerelease,
            },
        )
    };
    assert_eq!(select((1, 16, 99), false), Selection::BelowFloor);
    assert_eq!(select((1, 16, 100), false), Selection::Struct(0));
    assert_eq!(select((1, 20, 80), false), Selection::Struct(0));
    assert_eq!(select((1, 21, 0), false), Selection::Struct(1));
    assert_eq!(select((1, 21, 89), false), Selection::Struct(1));
    assert_eq!(select((1, 21, 90), false), Selection::Struct(2));
    assert_eq!(select((1, 26, 19), false), Selection::Struct(2));
    // The range model covers no pre-release of the newest struct; the game's dispatcher is a
    // plain `<` and sends it to the 1.21.90 root, which the loader does itself
    // (`the_1_26_20_prerelease_is_read_by_the_1_21_90_struct`).
    assert_eq!(select((1, 26, 20), true), Selection::Unsupported);
    assert_eq!(select((1, 26, 20), false), Selection::Struct(3));
    assert_eq!(select((1, 26, 21), false), Selection::Unsupported);
    assert_eq!(select((1, 26, 50), false), Selection::Unsupported);
}

#[test]
fn each_era_s_document_is_read_as_written_by_its_own_struct() {
    for (version, members, parsed_as) in era_documents() {
        let written = loaded(as_written(&doc(version, &members), &pack()));
        assert_eq!(written.parsed_version(), parsed_as, "{version}");
    }
}

/// Each older era's read refuses a member a later era adds (an unknown member fails the strict
/// schema), on the history path too, so a document an era holds never has one and the one shape
/// all three eras are read in loses nothing between them.
#[test]
fn an_era_read_as_written_refuses_the_members_a_later_era_adds() {
    let weather =
        r#""volumetric": {"density": {"weather": {"max_density": 0.5, "uniform": true}}}"#;
    let hg = r#""volumetric": {"henyey_greenstein_g": {"air": {"henyey_greenstein_g": -0.5}}}"#;
    for (version, members, member, path) in [
        (
            "1.20.80",
            weather,
            "weather",
            "minecraft:fog_settings/volumetric/density/weather",
        ),
        (
            "1.16.100",
            hg,
            "henyey_greenstein_g",
            "minecraft:fog_settings/volumetric/henyey_greenstein_g",
        ),
        (
            "1.21.80",
            hg,
            "henyey_greenstein_g",
            "minecraft:fog_settings/volumetric/henyey_greenstein_g",
        ),
    ] {
        let d = rejected(as_written(&doc(version, members), &pack()));
        expect_at(
            &d,
            "core/child_not_valid",
            Severity::Error,
            &format!("child '{member}' not valid here."),
            path,
        );
    }
}

#[test]
fn the_era_that_adds_a_member_reads_it_as_written() {
    let weather =
        r#""volumetric": {"density": {"weather": {"max_density": 0.5, "uniform": true}}}"#;
    let hg = r#""volumetric": {"henyey_greenstein_g": {"air": {"henyey_greenstein_g": -0.5}}}"#;
    for (version, members, parsed_as) in [("1.21.0", weather, V1_21_0), ("1.21.90", hg, V1_21_90)] {
        let written = loaded(as_written(&doc(version, members), &pack()));
        assert_eq!(written.parsed_version(), parsed_as, "{version}");
    }
}

/// A keyframed `max_density`.
fn keyed_max_density() -> String {
    latest(&density(
        r#""uniform": true, "max_density": {"0.5": 0.1, "0.0": 0.02}"#,
    ))
}

#[test]
fn a_keyframe_is_refused_by_an_engine_below_1_26_30() {
    let d = rejected(parse(&keyed_max_density(), &engine(1, 26, 20)));
    let gate = find(&d, "core/unsupported_value_form", Severity::Error).unwrap();
    assert_eq!(
        gate.location.json_path.to_string(),
        "minecraft:fog_settings/volumetric/density/air/max_density"
    );
    refused(&d);
    rejected(parse(&keyed_max_density(), &engine(1, 26, 29)));
}

#[test]
fn a_single_value_needs_no_keyframe_engine() {
    loaded(parse(
        &latest(&density(r#""uniform": true, "max_density": 0.1"#)),
        &engine(1, 26, 20),
    ));
}

#[test]
fn every_keyed_member_is_gated_at_its_own_path() {
    let d = rejected(parse(&latest(EVERY_KEYED_MEMBER), &engine(1, 26, 20)));
    assert_eq!(
        count(&d, "core/unsupported_value_form", Severity::Error),
        5,
        "{:?}",
        lines(&d)
    );
    let mut gated: Vec<String> = d
        .iter()
        .filter(|f| f.code.id() == "core/unsupported_value_form")
        .map(|f| f.location.json_path.to_string())
        .collect();
    gated.sort();
    assert_eq!(
        gated,
        [
            "density/air/max_density_height",
            "density/air/zero_density_height",
            "henyey_greenstein_g/water/henyey_greenstein_g",
            "media_coefficients/cloud/absorption",
            "media_coefficients/cloud/scattering",
        ]
        .map(|member| format!("minecraft:fog_settings/volumetric/{member}"))
    );
}

/// Below 1.26.20 an object where a number belongs is a type error.
#[test]
fn a_keyframe_below_1_26_20_is_an_unknown_child_option() {
    let d = rejected(parse(
        &doc("1.21.90", &density(r#""max_density": {"0": 0.5}"#)),
        &pack(),
    ));
    assert_eq!(count(&d, "core/unknown_child_option", Severity::Error), 1);
}
