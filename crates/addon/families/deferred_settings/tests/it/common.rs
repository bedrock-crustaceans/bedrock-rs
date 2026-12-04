//! Helpers of the deferred-settings tests.

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, JsonDocument, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_deferred_settings::history;
use bedrock_addon_family_deferred_settings::{
    AtmosphereSettings, ColorGradingSettings, CubemapSettings, Keyframe, LightingSettings,
    LocalLightSettings, Mers, PbrFallbackSettings, ShadowSettings, TemperatureType,
    ToneMappingOperator, WaterSettings,
};

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::json::strict as json;

/// The fixture folder of this family. The file is included by the family crate's tests and by
/// `bedrock_addon`'s, so the folder is named by the package that owns it, which resolves the
/// same in both.
pub fn fixtures() -> std::path::PathBuf {
    bedrock_addon_test_support::fixture::of("families/deferred_settings")
}

/// The text of the fixture file `path` (relative to the family's fixture folder).
pub fn fixture(path: &str) -> String {
    std::fs::read_to_string(fixtures().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

pub const LIGHTING: &str = "minecraft:lighting_settings";
pub const WATER: &str = "minecraft:water_settings";
pub const ATMOSPHERE: &str = "minecraft:atmosphere_settings";
pub const GRADING: &str = "minecraft:color_grading_settings";
pub const CUBEMAP: &str = "minecraft:cubemap_settings";
pub const SHADOWS: &str = "minecraft:shadow_settings";
pub const PBR: &str = "minecraft:pbr_fallback_settings";
pub const LOCAL: &str = "minecraft:local_light_settings";

/// A document at `version` whose payload `key` has `members` (a JSON object's members).
pub fn doc(version: &str, key: &str, members: &str) -> String {
    format!(r#"{{"format_version": "{version}", "{key}": {{{members}}}}}"#)
}

/// `members` after a `description` naming `identifier`.
pub fn named(identifier: &str, members: &str) -> String {
    let comma = if members.is_empty() { "" } else { ", " };
    format!(r#""description": {{"identifier": "{identifier}"}}{comma}{members}"#)
}

/// Loads `json` as content `T`.
pub fn parse<T: Content>(json: &str) -> Result<Document<T>, Rejected> {
    parse_with(json, &LoadContext::detached())
}

/// Loads `json` as content `T` with `cx`.
pub fn parse_with<T: Content>(json: &str, cx: &LoadContext) -> Result<Document<T>, Rejected> {
    T::parse(&PackPath::from_static("test.json"), json.as_bytes(), cx)
}

/// The document of `json`, which must load.
#[track_caller]
pub fn loads<T: Content + std::fmt::Debug>(json: &str) -> Document<T> {
    match parse::<T>(json) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {json}\n{:#?}", rejected.diagnostics),
    }
}

/// The findings of `json`, which must be rejected.
#[track_caller]
pub fn rejects<T: Content + std::fmt::Debug>(json: &str) -> Diagnostics {
    match parse::<T>(json) {
        Ok(document) => panic!("loaded: {json}\n{:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// `(code name, JSON path, message)` of each finding of `severity`.
pub fn found<'a>(
    d: impl IntoIterator<Item = &'a Diagnostic>,
    severity: Severity,
) -> Vec<(&'static str, String, String)> {
    d.into_iter()
        .filter(|f| f.severity == severity)
        .map(|f| {
            (
                f.code.id(),
                f.location.json_path.to_string(),
                f.code.to_string(),
            )
        })
        .collect()
}

/// The errors of `d`.
pub fn errors<'a>(
    d: impl IntoIterator<Item = &'a Diagnostic>,
) -> Vec<(&'static str, String, String)> {
    found(d, Severity::Error)
}

/// The warnings of `d`.
pub fn warnings<'a>(
    d: impl IntoIterator<Item = &'a Diagnostic>,
) -> Vec<(&'static str, String, String)> {
    found(d, Severity::Warning)
}

/// The infos of `d`.
pub fn infos<'a>(
    d: impl IntoIterator<Item = &'a Diagnostic>,
) -> Vec<(&'static str, String, String)> {
    found(d, Severity::Info)
}

/// `(code name, JSON path)` of each entry.
pub fn at<'a>(found: &'a [(&'static str, String, String)]) -> Vec<(&'static str, &'a str)> {
    found
        .iter()
        .map(|(code, path, _)| (*code, path.as_str()))
        .collect()
}

/// One expected finding.
pub fn finding(code: &'static str, path: &str, message: &str) -> (&'static str, String, String) {
    (code, path.to_owned(), message.to_owned())
}

/// The one error of `json` loaded as `T`: `(code name, JSON path, message)`.
#[track_caller]
pub fn one_error<T: Content + std::fmt::Debug>(json: &str) -> (&'static str, String, String) {
    let d = rejects::<T>(json);
    let mut errors = errors(&d);
    assert_eq!(errors.len(), 1, "{json}\n{errors:#?}");
    errors.remove(0)
}

/// Writes `value`, reads the text back strictly (no finding at all) and requires the second
/// writing to be the same text; returns the text.
#[track_caller]
pub fn round_trip<T: Content + std::fmt::Debug + PartialEq>(value: &T) -> String {
    let written = value.to_json().expect("written");
    let again = match parse::<T>(&written) {
        Ok(document) => document,
        Err(rejected) => panic!("{written}\n{:#?}", rejected.diagnostics),
    };
    assert!(
        again.diagnostics().is_empty(),
        "{written}\n{:#?}",
        again.diagnostics()
    );
    assert_eq!(again.value(), value, "{written}");
    assert_eq!(again.to_json().expect("rewritten"), written);
    written
}

// ---- the documents of each payload ----------------------------------------------------------

/// A lighting file at `version` named `t:l` with `members`.
pub fn lighting(version: &str, members: &str) -> String {
    doc(version, LIGHTING, &named("t:l", members))
}

/// A water file at `version` named `t:w` with `members`.
pub fn water(version: &str, members: &str) -> String {
    doc(version, WATER, &named("t:w", members))
}

/// An atmosphere file at `version` named `t:a` with `members`.
pub fn atmosphere(version: &str, members: &str) -> String {
    doc(version, ATMOSPHERE, &named("t:a", members))
}

/// A colour-grading file at `version` named `t:g` with `members`.
pub fn grading(version: &str, members: &str) -> String {
    doc(version, GRADING, &named("t:g", members))
}

/// A colour-grading file with `members` in the tonal range `range`.
pub fn tones(range: &str, members: &str) -> String {
    grading(
        "1.21.90",
        &format!(r#""color_grading": {{"{range}": {{{members}}}}}"#),
    )
}

/// A shadow file with `members`.
pub fn shadows(members: &str) -> String {
    doc("1.21.80", SHADOWS, members)
}

/// A PBR fallback file with `members`.
pub fn pbr(members: &str) -> String {
    doc("1.21.40", PBR, members)
}

/// A cubemap file with `members`.
pub fn cubemap(members: &str) -> String {
    doc("1.21.130", CUBEMAP, members)
}

/// A local-light file with `members`.
pub fn local(members: &str) -> String {
    doc("1.21.120", LOCAL, members)
}

pub fn version(major: u16, minor: u16, patch: u16) -> FormatVersion {
    FormatVersion::new(major, minor, patch)
}

// ---- the texts of the findings ---------------------------------------------------------------

pub const RGB_TEXT: &str = "Expected [r, g, b], with values in the 0-255 range, or a hex value with 6 characters (e.g. RGB as #FFFFFF).";
pub const RGBA_TEXT: &str = "Expected [r, g, b, a], with values in the 0-255 range, or a hex value with 8 characters (e.g. ARGB as #FFFFFFFF).";
pub const RANGE: &str = "the input is outside of the accepted range";
pub const NUMBER: &str = "the input must be a number";

/// The one error must be an `InvalidValue` at `path` with cereal's range text.
#[track_caller]
pub fn out_of_range(found: &(&'static str, String, String), path: &str) {
    assert_eq!(
        (found.0, found.1.as_str()),
        ("core/outside_accepted_range", path)
    );
    assert!(found.2.starts_with(RANGE), "{}", found.2);
}

/// The one error of `json` loaded as every payload in turn must be `expected`.
#[track_caller]
pub fn every_payload(json: impl Fn(&str) -> String, expected: (&'static str, &str, &str)) {
    let expected = finding(expected.0, expected.1, expected.2);
    assert_eq!(one_error::<LightingSettings>(&json(LIGHTING)), expected);
    assert_eq!(one_error::<WaterSettings>(&json(WATER)), expected);
    assert_eq!(one_error::<AtmosphereSettings>(&json(ATMOSPHERE)), expected);
    assert_eq!(one_error::<ColorGradingSettings>(&json(GRADING)), expected);
    assert_eq!(one_error::<CubemapSettings>(&json(CUBEMAP)), expected);
    assert_eq!(one_error::<ShadowSettings>(&json(SHADOWS)), expected);
    assert_eq!(one_error::<PbrFallbackSettings>(&json(PBR)), expected);
    assert_eq!(one_error::<LocalLightSettings>(&json(LOCAL)), expected);
}

// ---- values: keyframes, the unbounded number, three numbers --------------------------------

/// A cubemap file whose `ambient_light_illuminance` is `value`.
pub fn illuminance(value: &str) -> String {
    doc(
        "1.21.130",
        CUBEMAP,
        &named(
            "t:c",
            &format!(r#""lighting": {{"ambient_light_illuminance": {value}}}"#),
        ),
    )
}

pub fn frame(time: f32, value: f32) -> Keyframe<f32> {
    Keyframe { time, value }
}

/// A cubemap file whose `ambient_light_illuminance` has two thousand keyframes, the times
/// descending.
pub fn two_thousand_keyframes() -> String {
    let keys: Vec<String> = (0..2_000)
        .rev()
        .map(|i| format!(r#""{:.6}": {}"#, f64::from(i) / 2_000.0, i % 100))
        .collect();
    illuminance(&format!("{{{}}}", keys.join(",")))
}

/// A lighting file whose `directional_lights.flash.illuminance`, the one number the game sets
/// no bound on, is `value`.
pub fn flash(value: &str) -> String {
    doc(
        "1.26.0",
        LIGHTING,
        &named(
            "t:l",
            &format!(r#""directional_lights": {{"flash": {{"illuminance": {value}}}}}"#),
        ),
    )
}

/// A colour-grading file whose midtones' `contrast` is `value`.
pub fn contrast(value: &str) -> String {
    doc(
        "1.21.90",
        GRADING,
        &named(
            "t:g",
            &format!(r#""color_grading": {{"midtones": {{"contrast": {value}}}}}"#),
        ),
    )
}

/// The shadow file members whose unknown members hold numbers beyond a double, and one a
/// double holds.
pub const BEYOND_A_DOUBLE: &str = r#""texel_size": 8, "zz": 1e999, "yy": {"deep": [1, -1e999, {"n": 1e400}], "s": "1e999"}, "ok": 1e39"#;

/// The next `f32` above `value`.
pub fn next_up(value: f32) -> f32 {
    let bits = value.to_bits();
    if value == 0.0 {
        f32::from_bits(1)
    } else if value > 0.0 {
        f32::from_bits(bits + 1)
    } else {
        f32::from_bits(bits - 1)
    }
}

/// The next `f32` below `value`.
pub fn next_down(value: f32) -> f32 {
    -next_up(-value)
}

/// `value` written with the digits of the double it widens to, so that it reads back as
/// exactly that float.
pub fn exact(value: f32) -> String {
    let text = f64::from(value).to_string();
    #[allow(clippy::cast_possible_truncation, reason = "the check itself")]
    let back = text.parse::<f64>().unwrap() as f32;
    assert_eq!(back.to_bits(), value.to_bits(), "{text}");
    text
}

// ---- lighting --------------------------------------------------------------------------------

/// Ambient light members whose colour and illuminance are keyframed.
pub const KEYFRAMED_AMBIENT: &str = r##""ambient": {"color": {"0.0": "#FFFFFF", "0.5": [1, 2, 3]}, "illuminance": {"0.0": 0.02, "0.5": 5}}"##;

/// Directional lights at 1.21.70 with a `flash`, which 1.21.80 brings, and an unknown member.
pub const FLASH_AT_1_21_70: &str =
    r#""directional_lights": {"sun": {"illuminance": 5}, "flash": {"illuminance": 3}, "note": 1}"#;

/// `(version, members, path, text)`: a lighting member at a version whose struct lacks it, the
/// path of the finding and its text.
pub const NEWER_LIGHTING_MEMBERS: [(&str, &str, &str, &str); 3] = [
    (
        "1.21.60",
        r#""sky": {"intensity": 0.5}"#,
        "minecraft:lighting_settings/sky",
        "sky needs format_version 1.21.70",
    ),
    (
        "1.21.40",
        r#""sky": {"intensity": 0.5}"#,
        "minecraft:lighting_settings/sky",
        "sky needs format_version 1.21.70",
    ),
    (
        "1.21.70",
        r#""directional_lights": {"orbital": {}}"#,
        "minecraft:lighting_settings/directional_lights/orbital",
        "orbital needs format_version 1.21.80",
    ),
];

/// `text` read as the lighting struct of its own version.
#[track_caller]
pub fn lighting_as_written(text: &str) -> Document<history::lighting::LightingHistory> {
    LightingSettings::parse_as_written(
        &PackPath::from_static("lighting/x.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap()
}

// ---- water -----------------------------------------------------------------------------------

/// `(version, members, path, text)`: a water member at a version whose struct lacks it, the
/// path of the finding and its text.
pub const NEWER_WATER_MEMBERS: [(&str, &str, &str, &str); 2] = [
    (
        "1.21.40",
        r#""caustics": {"enabled": false}"#,
        "minecraft:water_settings/caustics",
        "caustics needs format_version 1.21.80",
    ),
    (
        "1.21.40",
        r#""waves": {"direction_increment": 90}"#,
        "minecraft:water_settings/waves/direction_increment",
        "direction_increment needs format_version 1.21.80",
    ),
];

/// `(version, members)`: water members every struct of the chain reads as written.
pub fn water_of_every_struct() -> [(&'static str, String); 5] {
    let waves = r#""enabled": true, "frequency": 1.5, "octaves": 10, "depth": 0.5"#;
    [
        (
            "1.21.40",
            format!(
                r#""particle_concentrations": {{"cdom": 1.0}}, "waves": {{{waves}, "sampleWidth": 0.25}}"#
            ),
        ),
        (
            "1.21.80",
            format!(
                r#""caustics": {{"enabled": false, "texture": "textures/c"}}, "waves": {{{waves}, "sampleWidth": 0.25, "direction_increment": 45.0}}"#
            ),
        ),
        (
            "1.21.120",
            format!(
                r#""caustics": {{"scale": 2.0}}, "waves": {{{waves}, "direction_increment": 45.0}}"#
            ),
        ),
        (
            "1.26.0",
            format!(r#""waves": {{{waves}}}, "biome_water_color_contribution": 0.25"#),
        ),
        (
            "1.26.20",
            format!(r#""waves": {{{waves}}}, "biome_water_color_contribution": 0.25"#),
        ),
    ]
}

// ---- atmosphere ------------------------------------------------------------------------------

/// Atmosphere members, each a single value.
pub const SINGLE_VALUES: &str = r##""horizon_blend_stops": {"min": 0.1, "start": 0.2, "mie_start": 1.2, "max": 1},
            "rayleigh_strength": 50, "sun_mie_strength": 60, "moon_mie_strength": 20,
            "sun_glare_shape": 50, "sky_zenith_color": "#010203", "sky_horizon_color": [4, 5, 6]"##;

/// A 1.21.40 atmosphere file with a keyframed member and an unknown one.
pub fn atmosphere_1_21_40() -> String {
    atmosphere("1.21.40", r#""rayleigh_strength": {"0.5": 2.0}, "more": 1"#)
}

// ---- colour grading --------------------------------------------------------------------------

/// Every tone-mapping operator by its name.
pub const OPERATORS: [(&str, ToneMappingOperator); 6] = [
    ("reinhard", ToneMappingOperator::Reinhard),
    ("reinhard_luma", ToneMappingOperator::ReinhardLuma),
    ("reinhard_luminance", ToneMappingOperator::ReinhardLuminance),
    ("hable", ToneMappingOperator::Hable),
    ("aces", ToneMappingOperator::Aces),
    ("generic", ToneMappingOperator::Generic),
];

/// Every temperature type by its name.
pub const TEMPERATURE_TYPES: [(&str, TemperatureType); 2] = [
    ("white_balance", TemperatureType::WhiteBalance),
    ("color_temperature", TemperatureType::ColorTemperature),
];

/// A colour-grading file whose tone-mapping operator is `name`.
pub fn operator_text(name: &str) -> String {
    grading(
        "1.21.90",
        &format!(r#""tone_mapping": {{"operator": "{name}"}}"#),
    )
}

/// A colour-grading file whose temperature type is `name`.
pub fn temperature_type_text(name: &str) -> String {
    tones("temperature", &format!(r#""type": "{name}""#))
}

/// Colour-grading members at 1.21.40 with a `temperature`, which 1.21.90 brings.
pub const TEMPERATURE_AT_1_21_40: &str =
    r#""color_grading": {"temperature": {"enabled": true, "temperature": 3000}}"#;

/// A 1.21.40 colour-grading file.
pub fn grading_1_21_40() -> String {
    grading(
        "1.21.40",
        r#""color_grading": {"midtones": {"gain": [1.0, 2.0, 3.0]}, "highlights": {"enabled": true}}, "tone_mapping": {"operator": "hable"}"#,
    )
}

// ---- cubemap ---------------------------------------------------------------------------------

/// The documentation's example of a cubemap file.
pub const CUBEMAP_EXAMPLE: &str = r#"{
  "format_version": "1.21.130",
  "minecraft:cubemap_settings": {
    "description": { "identifier": "my_pack:default_cubemap" },
    "lighting": {
      "ambient_light_illuminance": { "0.0": 5.625, "1.0": 5.625 },
      "sky_light_contribution": 1.0,
      "directional_light_contribution": 0.0,
      "affected_by_atmospheric_scattering": false,
      "affected_by_volumetric_scattering": true
    }
  }
}"#;

/// A cubemap file with an unknown member in its description, its lighting and its payload.
pub fn cubemap_with_unknown_members() -> String {
    cubemap(&named(
        "t:c",
        r#""lighting": {"sky_light_contribution": 0.5, "glow": true}, "other": [1]"#,
    ))
    .replace(
        r#""identifier": "t:c""#,
        r#""identifier": "t:c", "author": "me""#,
    )
}

/// The four settings of the two scattering flags, `(atmospheric, volumetric)`.
pub const SCATTERING_FLAGS: [(bool, bool); 4] =
    [(true, false), (false, true), (true, true), (false, false)];

/// A cubemap file with the two scattering flags.
pub fn scattering(atmospheric: bool, volumetric: bool) -> String {
    cubemap(&named(
        "t:c",
        &format!(
            r#""lighting": {{"affected_by_atmospheric_scattering": {atmospheric}, "affected_by_volumetric_scattering": {volumetric}}}"#
        ),
    ))
}

// ---- pbr fallback ----------------------------------------------------------------------------

pub const MERS_KEY: &str = "global_metalness_emissive_roughness_subsurface";
pub const MER_KEY: &str = "global_metalness_emissive_roughness";

pub fn mers(metalness: u8, emissive: u8, roughness: u8, subsurface: u8) -> Mers {
    Mers {
        metalness,
        emissive,
        roughness,
        subsurface,
    }
}

/// A PBR fallback file whose blocks have the three-value form.
pub fn pbr_three_values() -> String {
    pbr(&format!(r#""blocks": {{"{MER_KEY}": [10, 20, 30]}}"#))
}

/// A PBR fallback file with its items alone.
pub fn pbr_items_alone() -> String {
    pbr(&format!(r#""items": {{"{MERS_KEY}": [9, 8, 7, 6]}}"#))
}

/// A PBR fallback file with the eight-digit hex form in every kind.
pub fn pbr_hex_forms() -> String {
    pbr(&format!(
        r##""blocks": {{"{MERS_KEY}": "#000000FF"}}, "actors": {{"{MERS_KEY}": "#0000FF00"}},
            "particles": {{"{MERS_KEY}": "#0a141e28"}}, "items": {{"{MERS_KEY}": "#FF000000"}}"##
    ))
}

// ---- local lights ----------------------------------------------------------------------------

/// The documentation's example of a local-light file.
pub fn local_light_example() -> String {
    local(
        r##""minecraft:torch": {"light_type": "point_light", "light_color": "#EFE39D"},
            "minecraft:sea_lantern": {"light_type": "static_light", "light_color": [1, 2, 3]}"##,
    )
}

/// A local-light file with a light without colour and one without either member.
pub fn local_lights_without_colour() -> String {
    local(r#""minecraft:torch": {"light_type": "point_light"}, "minecraft:fire": {}"#)
}

/// A local-light file whose torch has an unknown member.
pub fn local_light_with_radius() -> String {
    local(r#""minecraft:torch": {"light_type": "point_light", "radius": 4}"#)
}

/// A local-light file of two thousand blocks, each with a clamped channel and an unknown
/// member.
pub fn two_thousand_local_lights() -> String {
    let entries: Vec<String> = (0..2_000)
        .map(|i| format!(r#""test:block_{i}": {{"light_type": "point_light", "light_color": [{}, 300, 3], "extra": {i}}}"#, i % 256))
        .collect();
    local(&entries.join(","))
}
