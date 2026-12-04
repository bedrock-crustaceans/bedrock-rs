//! `format_version` handling: what parses as which struct of a payload's chain, the floor and
//! the ceiling, partial, pre-release and beta versions, and the members a struct of another
//! version declares.

use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{
    EnvelopeCheck, Family, MissingVersion, RangeModel, Selection, VersionChain, check_chain, select,
};
use bedrock_addon_family_deferred_settings::history;
use bedrock_addon_family_deferred_settings::{
    AtmosphereSettings, ColorGradingSettings, CubemapSettings, Keyframes, LightingSettings,
    LocalLightSettings, PbrFallbackSettings, ShadowSettings, WaterSettings,
};

use crate::common::*;

const NO_VERSION: &str = "no valid version passed by the caller or found in the input";
const MALFORMED: &str = "Malformed format version";

fn no_parser(version: &str) -> String {
    format!("unsupported version: no parser available for version {version}")
}

#[test]
fn an_unreadable_format_version_is_malformed() {
    for version in [
        r#""x.y""#,
        "1.21",
        "null",
        "true",
        "[1, 21]",
        r#"[1, 21, "40"]"#,
        r#""""#,
        r#""1.21.*""#,
    ] {
        every_payload(
            |key| format!(r#"{{"format_version": {version}, "{key}": {{}}}}"#),
            (
                "deferred_settings/malformed_version",
                "format_version",
                MALFORMED,
            ),
        );
    }
}

#[test]
fn a_partial_version_is_its_patch_0_and_needs_an_exact_struct() {
    assert_eq!(
        one_error::<LightingSettings>(&doc("1.21", LIGHTING, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.0")
        )
    );
    assert_eq!(
        one_error::<CubemapSettings>(&doc("1.21", CUBEMAP, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.0")
        )
    );
    let lighting = loads::<LightingSettings>(&doc("1.26", LIGHTING, ""));
    assert_eq!(lighting.version().parsed_as, FormatVersion::new(1, 26, 0));
    assert!(!lighting.version().upgraded);
    let water = loads::<WaterSettings>(&doc("1.26", WATER, &named("test:w", "")));
    assert_eq!(water.version().parsed_as, FormatVersion::new(1, 26, 0));
    assert!(water.version().upgraded);
}

#[test]
fn above_the_newest_struct_there_is_no_parser() {
    for (found, version) in [
        (
            one_error::<WaterSettings>(&doc("1.26.30", WATER, &named("t:w", ""))),
            "1.26.30",
        ),
        (
            one_error::<ColorGradingSettings>(&doc("1.21.100", GRADING, "")),
            "1.21.100",
        ),
        (
            one_error::<LightingSettings>(&doc("1.26.10", LIGHTING, "")),
            "1.26.10",
        ),
        (
            one_error::<AtmosphereSettings>(&doc("1.26.21", ATMOSPHERE, &named("t:a", ""))),
            "1.26.21",
        ),
        (
            one_error::<CubemapSettings>(&doc("1.21.131", CUBEMAP, "")),
            "1.21.131",
        ),
        (
            one_error::<ShadowSettings>(&doc("1.21.81", SHADOWS, "")),
            "1.21.81",
        ),
        (
            one_error::<PbrFallbackSettings>(&doc("1.21.41", PBR, "")),
            "1.21.41",
        ),
        (
            one_error::<LocalLightSettings>(&doc("1.21.121", LOCAL, "")),
            "1.21.121",
        ),
    ] {
        assert_eq!(
            found,
            finding(
                "core/no_parser_for_version",
                "format_version",
                &no_parser(version)
            )
        );
    }
}

#[test]
fn between_two_structs_there_is_no_parser() {
    assert_eq!(
        one_error::<LightingSettings>(&doc("1.21.50", LIGHTING, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.50")
        )
    );
    assert_eq!(
        one_error::<WaterSettings>(&doc("1.21.100", WATER, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.100")
        )
    );
    assert_eq!(
        one_error::<AtmosphereSettings>(&doc("1.26.0", ATMOSPHERE, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.26.0")
        )
    );
    assert_eq!(
        one_error::<ColorGradingSettings>(&doc("1.21.80", GRADING, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.80")
        )
    );
}

#[test]
fn below_the_first_struct_there_is_no_parser() {
    assert_eq!(
        one_error::<LightingSettings>(&doc("1.21.30", LIGHTING, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.30")
        )
    );
    assert_eq!(
        one_error::<WaterSettings>(&doc("1.21.30", WATER, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.30")
        )
    );
    assert_eq!(
        one_error::<CubemapSettings>(&doc("1.21.120", CUBEMAP, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.120")
        )
    );
    assert_eq!(
        one_error::<ShadowSettings>(&doc("1.21.70", SHADOWS, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.70")
        )
    );
    assert_eq!(
        one_error::<LocalLightSettings>(&doc("1.21.110", LOCAL, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.110")
        )
    );
    assert_eq!(
        one_error::<PbrFallbackSettings>(&doc("1.21.39", PBR, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.39")
        )
    );
}

#[test]
fn the_beta_literal_is_malformed_with_or_without_beta_apis() {
    // The game refuses the file with "Malformed format version": `fromString("beta")` is no
    // version there. Here there is no beta struct, so no parser with or without the toggle,
    // and the finding has the game's text.
    let json = doc("beta", SHADOWS, "");
    assert_eq!(
        one_error::<ShadowSettings>(&json),
        finding(
            "deferred_settings/beta_unsupported",
            "format_version",
            MALFORMED
        )
    );
    let mut cx = LoadContext::detached();
    cx.beta_apis = true;
    let d = parse_with::<ShadowSettings>(&json, &cx)
        .unwrap_err()
        .diagnostics;
    assert_eq!(
        errors(&d),
        [finding(
            "deferred_settings/beta_unsupported",
            "format_version",
            MALFORMED
        )]
    );
    // A payload with a chain says the same.
    assert_eq!(
        one_error::<WaterSettings>(&doc("beta", WATER, "")),
        finding(
            "deferred_settings/beta_unsupported",
            "format_version",
            MALFORMED
        )
    );
    let d = parse_with::<WaterSettings>(&doc("beta", WATER, ""), &cx)
        .unwrap_err()
        .diagnostics;
    assert_eq!(
        errors(&d),
        [finding(
            "deferred_settings/beta_unsupported",
            "format_version",
            MALFORMED
        )]
    );
}

#[test]
fn a_prerelease_of_a_struct_version_has_no_parser() {
    assert_eq!(
        one_error::<LightingSettings>(&doc("1.21.80-beta.1", LIGHTING, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.80-beta.1")
        )
    );
    // The first struct's pre-release is no "use json format version … or higher" case here.
    assert_eq!(
        one_error::<LightingSettings>(&doc("1.21.40-beta.1", LIGHTING, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.40-beta.1")
        )
    );
    // A pre-release of a payload's one struct is no "beta" either.
    assert_eq!(
        one_error::<ShadowSettings>(&doc("1.21.80-beta.1", SHADOWS, "")),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.80-beta.1")
        )
    );
}

#[test]
fn two_members_without_a_version_have_no_valid_version() {
    every_payload(
        |key| format!(r#"{{"{key}": {{}}, "foo": 1}}"#),
        ("core/no_valid_version", "", NO_VERSION),
    );
    every_payload(
        |_| r#"{"foo": {}, "bar": 1}"#.to_owned(),
        ("core/no_valid_version", "", NO_VERSION),
    );
}

#[test]
fn an_array_version_selects_a_struct_and_then_is_no_string() {
    assert_eq!(
        at(&[one_error::<PbrFallbackSettings>(&format!(
            r#"{{"format_version": [1, 21, 40], "{PBR}": {{}}}}"#
        ))]),
        [("core/invalid_type", "format_version")]
    );
    assert_eq!(
        at(&[one_error::<LightingSettings>(&format!(
            r#"{{"format_version": [1, 26, 0], "{LIGHTING}": {{}}}}"#
        ))]),
        [("core/invalid_type", "format_version")]
    );
    // An array naming no struct version has no parser first.
    assert_eq!(
        one_error::<PbrFallbackSettings>(&format!(
            r#"{{"format_version": [1, 21, 50], "{PBR}": {{}}}}"#
        )),
        finding(
            "core/no_parser_for_version",
            "format_version",
            &no_parser("1.21.50")
        )
    );
}

fn v(major: u16, minor: u16, patch: u16) -> FormatVersion {
    FormatVersion::new(major, minor, patch)
}

#[test]
fn each_chain_holds_the_struct_versions_of_its_payload() {
    assert_eq!(
        <history::lighting::LightingHistory as VersionChain<history::lighting::Family>>::VERSIONS,
        [
            v(1, 21, 40),
            v(1, 21, 60),
            v(1, 21, 70),
            v(1, 21, 80),
            v(1, 26, 0)
        ]
    );
    assert_eq!(
        <history::water::WaterHistory as VersionChain<history::water::Family>>::VERSIONS,
        [
            v(1, 21, 40),
            v(1, 21, 80),
            v(1, 21, 120),
            v(1, 26, 0),
            v(1, 26, 20)
        ]
    );
    assert_eq!(
        <history::atmosphere::AtmosphereHistory as VersionChain<history::atmosphere::Family>>::VERSIONS,
        [v(1, 21, 40), v(1, 26, 20)]
    );
    assert_eq!(
        <history::color_grading::ColorGradingHistory as VersionChain<
            history::color_grading::Family,
        >>::VERSIONS,
        [v(1, 21, 40), v(1, 21, 90)]
    );
    assert_eq!(
        <history::cubemap::CubemapHistory as VersionChain<history::cubemap::Family>>::VERSIONS,
        [v(1, 21, 130)]
    );
    assert_eq!(
        <history::shadows::ShadowsHistory as VersionChain<history::shadows::Family>>::VERSIONS,
        [v(1, 21, 80)]
    );
    assert_eq!(
        <history::pbr_fallback::PbrFallbackHistory as VersionChain<
            history::pbr_fallback::Family,
        >>::VERSIONS,
        [v(1, 21, 40)]
    );
    assert_eq!(
        <history::local_lighting::LocalLightingHistory as VersionChain<
            history::local_lighting::Family,
        >>::VERSIONS,
        [v(1, 21, 120)]
    );
}

/// What `version` selects in family `F`.
fn selects<F: Family>(version: &str) -> Selection {
    select::<F>(&FormatVersionInput::parse(version).expect("a version"))
}

/// The plan's parameters of one chain: its key, folder, floor, exact versions only, no beta
/// struct, a missing version rejected, the checked envelope.
#[track_caller]
fn chain<F: Family>(key: &str, directory: &str, floor: FormatVersion, versions: &[&str])
where
    F::History: VersionChain<F>,
{
    check_chain::<F>().expect(key);
    assert_eq!(F::PAYLOAD_KEY, key);
    assert!(
        bedrock_addon_family_deferred_settings::LOADER
            .walk
            .directories
            .contains(&directory),
        "{directory}"
    );
    assert_eq!(F::FLOOR, floor);
    assert_eq!(F::RANGE_MODEL, RangeModel::ExactOnly);
    assert!(matches!(F::ENVELOPE.missing, MissingVersion::Reject { .. }));
    assert_eq!(F::ENVELOPE.check, EnvelopeCheck::Always);
    let has_beta = <F::History as VersionChain<F>>::HAS_BETA;
    assert!(!has_beta, "Beta = Infallible");
    for (index, version) in versions.iter().enumerate() {
        assert_eq!(
            selects::<F>(version),
            Selection::Struct(index),
            "{key} {version}"
        );
        // One patch above a struct version selects nothing.
        let parsed = FormatVersionInput::parse(version).unwrap().version.unwrap();
        let above = format!("{}.{}.{}", parsed.major, parsed.minor, parsed.patch + 1);
        assert_eq!(
            selects::<F>(&above),
            Selection::Unsupported,
            "{key} {above}"
        );
        let tagged = format!("{version}-beta.1");
        assert_ne!(
            selects::<F>(&tagged),
            Selection::Struct(index),
            "{key} {tagged}"
        );
    }
    assert_eq!(
        F::FLOOR.to_string(),
        versions[0],
        "the floor is the first struct"
    );
}

#[test]
fn each_chain_selects_exactly_its_struct_versions_from_its_floor() {
    chain::<history::lighting::Family>(
        "minecraft:lighting_settings",
        "lighting",
        v(1, 21, 40),
        &["1.21.40", "1.21.60", "1.21.70", "1.21.80", "1.26.0"],
    );
    chain::<history::water::Family>(
        "minecraft:water_settings",
        "water",
        v(1, 21, 40),
        &["1.21.40", "1.21.80", "1.21.120", "1.26.0", "1.26.20"],
    );
    chain::<history::atmosphere::Family>(
        "minecraft:atmosphere_settings",
        "atmospherics",
        v(1, 21, 40),
        &["1.21.40", "1.26.20"],
    );
    chain::<history::color_grading::Family>(
        "minecraft:color_grading_settings",
        "color_grading",
        v(1, 21, 40),
        &["1.21.40", "1.21.90"],
    );
    chain::<history::cubemap::Family>(
        "minecraft:cubemap_settings",
        "cubemaps",
        v(1, 21, 130),
        &["1.21.130"],
    );
    chain::<history::shadows::Family>(
        "minecraft:shadow_settings",
        "shadows",
        v(1, 21, 80),
        &["1.21.80"],
    );
    chain::<history::pbr_fallback::Family>(
        "minecraft:pbr_fallback_settings",
        "pbr",
        v(1, 21, 40),
        &["1.21.40"],
    );
    chain::<history::local_lighting::Family>(
        "minecraft:local_light_settings",
        "local_lighting",
        v(1, 21, 120),
        &["1.21.120"],
    );
}

#[test]
fn keyframed_ambient_light_and_sky_need_1_26_0() {
    // At 1.21.80 both are plain values.
    let d = rejects::<LightingSettings>(&lighting("1.21.80", KEYFRAMED_AMBIENT));
    assert_eq!(
        errors(&d),
        [
            finding(
                "deferred_settings/rgb",
                "minecraft:lighting_settings/ambient/color",
                RGB_TEXT
            ),
            finding(
                "deferred_settings/must_be_number",
                "minecraft:lighting_settings/ambient/illuminance",
                "the input must be a number"
            ),
        ]
    );
    // And at 1.21.80 `sky.intensity` is a plain number too.
    assert_eq!(
        at(&[one_error::<LightingSettings>(&lighting(
            "1.21.80",
            r#""sky": {"intensity": {"0.0": 1.0}}"#
        ))]),
        [(
            "deferred_settings/must_be_number",
            "minecraft:lighting_settings/sky/intensity"
        )]
    );
}

#[test]
fn flash_below_1_21_80_is_unknown_with_the_version_it_needs() {
    let document = loads::<LightingSettings>(&lighting("1.21.70", FLASH_AT_1_21_70));
    assert_eq!(
        infos(document.diagnostics()),
        [
            finding(
                "deferred_settings/needs_format_version",
                "minecraft:lighting_settings/directional_lights/flash",
                "flash needs format_version 1.21.80"
            ),
            finding(
                "core/unrecognized_field",
                "minecraft:lighting_settings/directional_lights/note",
                "unrecognized field"
            ),
        ]
    );
    let lights = document.directional_lights.clone().unwrap();
    assert!(lights.flash.is_none());
    assert_eq!(
        lights.orbital.unwrap().sun.unwrap().illuminance,
        Some(Keyframes::Single(5.0))
    );
}

#[test]
fn a_lighting_member_of_a_newer_struct_names_the_version_it_needs() {
    for (version, members, path, text) in NEWER_LIGHTING_MEMBERS {
        let document = loads::<LightingSettings>(&lighting(version, members));
        assert_eq!(
            infos(document.diagnostics()),
            [finding(
                "deferred_settings/needs_format_version",
                path,
                text
            )],
            "{version}"
        );
        // The step's own value stands: an inserted sky is 1.0, not the unknown member's.
        if path.ends_with("/sky") {
            assert_eq!(
                document.sky.clone().unwrap().intensity,
                Some(Keyframes::at_noon(1.0))
            );
        }
    }
}

#[test]
fn the_biome_water_colour_contribution_needs_1_26_0() {
    let members = r#""biome_water_color_contribution": 0.5"#;
    for version in ["1.26.0", "1.26.20"] {
        let document = loads::<WaterSettings>(&water(version, members));
        assert_eq!(
            document.biome_water_color_contribution,
            Some(0.5),
            "{version}"
        );
        assert!(document.diagnostics().is_empty(), "{version}");
    }
    for version in ["1.21.40", "1.21.80", "1.21.120"] {
        let document = loads::<WaterSettings>(&water(version, members));
        assert_eq!(document.biome_water_color_contribution, None, "{version}");
        assert_eq!(
            infos(document.diagnostics()),
            [finding(
                "deferred_settings/needs_format_version",
                "minecraft:water_settings/biome_water_color_contribution",
                "biome_water_color_contribution needs format_version 1.26.0"
            )],
            "{version}"
        );
        assert!(!document.to_json().unwrap().contains("contribution"));
    }
    assert_eq!(
        one_error::<WaterSettings>(&water("1.26.10", members)).0,
        "core/no_parser_for_version"
    );
}

#[test]
fn a_water_member_of_a_newer_struct_is_unknown_with_the_version_it_needs() {
    for (version, members, path, text) in NEWER_WATER_MEMBERS {
        let document = loads::<WaterSettings>(&water(version, members));
        assert_eq!(
            infos(document.diagnostics()),
            [finding(
                "deferred_settings/needs_format_version",
                path,
                text
            )]
        );
        assert!(document.caustics.is_none());
        assert_eq!(document.waves().direction_increment, None);
    }
}

/// `sampleWidth` from 1.21.120 is unknown with the version that took it away; it is kept like
/// any other unknown member.
#[test]
fn the_water_sample_width_from_1_21_120_is_no_longer_used() {
    for version in ["1.21.120", "1.26.0", "1.26.20"] {
        let document = loads::<WaterSettings>(&water(version, r#""waves": {"sampleWidth": 0.5}"#));
        assert_eq!(
            infos(document.diagnostics()),
            [finding(
                "deferred_settings/no_longer_used",
                "minecraft:water_settings/waves/sampleWidth",
                "sampleWidth is no longer used (format_version 1.21.120)"
            )],
            "{version}"
        );
        assert!(document.to_json().unwrap().contains("sampleWidth"));
    }
}

/// Where the struct declares `sampleWidth`, it is a member and says nothing.
#[test]
fn the_water_sample_width_below_1_21_120_is_a_member() {
    for version in ["1.21.40", "1.21.80"] {
        let d = loads::<WaterSettings>(&water(version, r#""waves": {"sampleWidth": 0.5}"#));
        assert_eq!(warnings(d.diagnostics()), [], "{version}");
    }
}

#[test]
fn a_water_description_is_required_from_1_26_20() {
    assert_eq!(
        at(&[one_error::<WaterSettings>(&doc("1.26.20", WATER, ""))]),
        [(
            "core/missing_required_field",
            "minecraft:water_settings/description"
        )]
    );
}

/// The game keys a water file without a description by the empty identifier below 1.26.20.
#[test]
fn a_water_file_without_description_loads_unnamed_below_1_26_20() {
    for version in ["1.21.40", "1.21.80", "1.21.120", "1.26.0"] {
        let document = loads::<WaterSettings>(&doc(version, WATER, ""));
        assert!(document.description.is_none());
        assert_eq!(
            infos(document.diagnostics()),
            [finding(
                "core/missing_identifier",
                WATER,
                "no usable identifier"
            )],
            "{version}"
        );
    }
}

#[test]
fn an_atmosphere_description_is_required_from_1_26_20() {
    assert_eq!(
        at(&[one_error::<AtmosphereSettings>(&doc(
            "1.26.20", ATMOSPHERE, ""
        ))]),
        [(
            "core/missing_required_field",
            "minecraft:atmosphere_settings/description"
        )]
    );
}

/// The game keys an atmosphere file without a description by the empty identifier at 1.21.40.
#[test]
fn an_atmosphere_file_without_description_loads_unnamed_at_1_21_40() {
    let document = loads::<AtmosphereSettings>(&doc("1.21.40", ATMOSPHERE, ""));
    assert!(document.description.is_none());
    assert_eq!(
        infos(document.diagnostics()),
        [finding(
            "core/missing_identifier",
            ATMOSPHERE,
            "no usable identifier"
        )]
    );
}

#[test]
fn a_grading_temperature_at_1_21_40_is_unknown_with_the_version_it_needs() {
    let document = loads::<ColorGradingSettings>(&grading("1.21.40", TEMPERATURE_AT_1_21_40));
    assert_eq!(
        infos(document.diagnostics()),
        [finding(
            "deferred_settings/needs_format_version",
            "minecraft:color_grading_settings/color_grading/temperature",
            "temperature needs format_version 1.21.90"
        )]
    );
    // The step's own value stands: switched off, 6500.
    let temperature = document.color_grading.clone().unwrap().temperature.unwrap();
    assert_eq!(
        (temperature.enabled, temperature.temperature),
        (Some(false), Some(6500.0))
    );
}
