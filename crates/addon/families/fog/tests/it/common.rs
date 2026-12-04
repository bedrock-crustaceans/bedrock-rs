//! What the fog tests share: the pack contexts, documents built from members, finding
//! diagnostics by code and vanilla text, and the fixture files. `bedrock_addon`'s stack tests
//! include this file too.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, JsonDocument as _, Rejected};
use bedrock_addon_core::load::{LoadContext, LoadOptions};
use bedrock_addon_core::pack_identity::{PackPath, PackType};
use bedrock_addon_core::version::{FormatVersion, MinEngineVersion};
use bedrock_addon_family_fog::history::FogHistory;
use bedrock_addon_family_fog::{FogColor, FogDistanceSetting, FogSettings, Keyframed};
use uuid::Uuid;

#[allow(unused_imports, reason = "each test file uses part of the helpers")]
pub use bedrock_addon_test_support::{clean, loaded, rejected, round_trip};

/// The closing line of a refused document.
pub const FAILED: &str = "Failed to validate fog schema";
/// `fog_end` below `fog_start`, in every distance setting.
pub const END_BELOW_START: &str = "Value for 'fog_end' was less than 'fog_start', 'fog_start' has to be less than or equal to 'fog_end'.";
/// A `render` distance starting above 1.
pub const RENDER_START_ABOVE: &str =
    "Value for 'fog_start' should not be greater than 1 when using 'render' distance type.";
/// A `render` distance starting below -1.
pub const RENDER_START_BELOW: &str =
    "Value for 'fog_start' should not be less than -1 when using 'render' distance type.";
/// A `render` distance ending above 1.
pub const RENDER_END_ABOVE: &str =
    "Value for 'fog_end' should not be greater than 1 when using 'render' distance type.";
/// A transition whose `mid_seconds` is not below its `max_seconds`.
pub const MID_BELOW_MAX: &str =
    "Value for 'mid_seconds' should be less than 'max_seconds' unless they are both set to 0.";
/// A uniform density with a height.
pub const UNIFORM_HEIGHTS: &str = "Values for 'max_density_height' and 'zero_density_height' are not used when 'uniform' equals true.";
/// A density that is not uniform and has no `max_density_height`.
pub const MAX_HEIGHT_REQUIRED: &str =
    "Value for 'max_density_height' is required unless 'uniform' equals true.";
/// A density that is not uniform and has no `zero_density_height`.
pub const ZERO_HEIGHT_REQUIRED: &str =
    "Value for 'zero_density_height' is required unless 'uniform' equals true.";
/// A `zero_density_height` below the `max_density_height`.
pub const ZERO_BELOW_MAX: &str =
    "Value for 'zero_density_height' has to be greater than or equal to 'max_density_height'.";
pub const V1_16_100: FormatVersion = FormatVersion::new(1, 16, 100);
pub const V1_21_0: FormatVersion = FormatVersion::new(1, 21, 0);
pub const V1_21_90: FormatVersion = FormatVersion::new(1, 21, 90);
pub const V1_26_20: FormatVersion = FormatVersion::new(1, 26, 20);

/// The four members a distance entry needs below 1.26.20.
pub const AIR: &str = r##""fog_start": 0.9, "fog_end": 1.0, "fog_color": "#ABD2FF", "render_distance_type": "render""##;

/// Every member that may be keyframed but `max_density`, keyed: five of them.
pub const EVERY_KEYED_MEMBER: &str = r##""volumetric": {
        "density": {"air": {"zero_density_height": {"0": 100}, "max_density_height": {"0": 50}}},
        "media_coefficients": {"cloud": {"scattering": {"0": [0.5, 0.5, 0.5]}, "absorption": {"0.5": "#000000"}}},
        "henyey_greenstein_g": {"water": {"henyey_greenstein_g": {"0.25": 0.5}}}}"##;

/// A resource pack's context at `min_engine_version` `a.b.c`.
pub fn rp(a: u16, b: u16, c: u16) -> LoadContext {
    LoadContext::for_pack(
        &LoadOptions::default(),
        Uuid::from_u128(7),
        PackType::Resource,
        Some(MinEngineVersion::new(a, b, c)),
        false,
    )
}

/// Loads `text` as `fogs/x.json`.
pub fn parse(text: &str, cx: &LoadContext) -> Result<Document<FogSettings>, Rejected> {
    FogSettings::parse(&PackPath::from_static("fogs/x.json"), text.as_bytes(), cx)
}

/// Reads `text` as `fogs/x.json` into the document of its own format version, not upgraded.
pub fn as_written(text: &str, cx: &LoadContext) -> Result<Document<FogHistory>, Rejected> {
    FogSettings::parse_as_written(&PackPath::from_static("fogs/x.json"), text.as_bytes(), cx)
}

/// A pack that is not the base game's, at `min_engine_version` 1.21.100.
pub fn pack() -> LoadContext {
    rp(1, 21, 100)
}

/// A base-game pack: the only kind that may use the `minecraft` namespace.
pub fn base_game() -> LoadContext {
    let mut cx = rp(1, 21, 100);
    cx.is_base_game_pack = true;
    cx
}

/// A pack loaded by an engine of version `a.b.c`.
pub fn engine(a: u16, b: u16, c: u16) -> LoadContext {
    let mut cx = pack();
    cx.engine_version = FormatVersion::new(a, b, c);
    cx
}

/// A document of `version` named `demo:fog` with `members` beside its description (`""` for
/// none).
pub fn doc(version: &str, members: &str) -> String {
    named(version, "demo:fog", members)
}

/// A document of `version` named `identifier`.
pub fn named(version: &str, identifier: &str, members: &str) -> String {
    let members = if members.is_empty() {
        String::new()
    } else {
        format!(", {members}")
    };
    format!(
        r#"{{"format_version": "{version}", "minecraft:fog_settings": {{"description": {{"identifier": "{identifier}"}}{members}}}}}"#
    )
}

/// A document of 1.26.20, the newest format, named `demo:fog`.
pub fn latest(members: &str) -> String {
    doc("1.26.20", members)
}

/// `"distance": {"air": {members}}`.
pub fn air(members: &str) -> String {
    format!(r#""distance": {{"air": {{{members}}}}}"#)
}

/// `"volumetric": {"density": {"air": {members}}}`.
pub fn density(members: &str) -> String {
    format!(r#""volumetric": {{"density": {{"air": {{{members}}}}}}}"#)
}

/// `"distance": {"water": {"transition_fog": {members}}}`.
pub fn transition(members: &str) -> String {
    format!(r#""distance": {{"water": {{"transition_fog": {{{members}}}}}}}"#)
}

/// The `distance.air` setting of `document`.
pub fn air_of(document: &FogSettings) -> &FogDistanceSetting {
    document.distance.as_ref().unwrap().air.as_ref().unwrap()
}

/// The `fog_color` of `document`'s `distance.air`.
pub fn air_color(document: &FogSettings) -> FogColor {
    air_of(document).fog_color.clone().unwrap()
}

/// The `max_density` of `document`'s `volumetric.density.air`.
pub fn max_density(document: &FogSettings) -> Keyframed<f32> {
    let density = document.volumetric.as_ref().unwrap().density.as_ref();
    let air = density.unwrap().air.as_ref().unwrap();
    air.max_density.clone().unwrap()
}

/// The paths of the dropped members (keyframes, colour elements), in the order they were
/// reported.
pub fn dropped(d: &Diagnostics) -> Vec<String> {
    d.iter()
        .filter(|f| f.code.id() == "core/dropped_field" && f.severity == Severity::Info)
        .map(|f| f.location.json_path.to_string())
        .collect()
}

/// The payload member of a fog file's text, as a JSON value.
pub fn payload_of(text: &str) -> bedrock_addon_json::Value {
    let root = bedrock_addon_json::from_str_jsonc(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    root.as_object()
        .and_then(|root| root.get("minecraft:fog_settings"))
        .unwrap_or_else(|| panic!("no payload: {text}"))
        .clone()
}

/// The documents of each era of the chain whose members only that era and later ones know:
/// `(format_version, members, the version its struct reads)`.
pub fn era_documents() -> [(&'static str, String, FormatVersion); 4] {
    let weather = r##""volumetric": {"density": {"weather": {"max_density": 0.5, "uniform": true}}, "media_coefficients": {"cloud": {"scattering": [0.5, 2, 0], "absorption": "#FFffFF"}}}"##;
    let hg = r#""volumetric": {"henyey_greenstein_g": {"air": {"henyey_greenstein_g": -0.5}}}"#;
    [
        (
            "1.20.80",
            density(r#""max_density": 0.5, "uniform": true"#),
            V1_16_100,
        ),
        ("1.21.0", weather.to_owned(), V1_21_0),
        ("1.21.90", hg.to_owned(), V1_21_90),
        ("1.26.20", air(AIR), V1_26_20),
    ]
}

/// Requires the closing line of a refused document.
#[track_caller]
pub fn refused(d: &Diagnostics) {
    expect(d, "fog/failed_to_validate", Severity::Error, FAILED);
}

/// One finding as a line: severity, code name, path and text.
pub fn line(f: &Diagnostic) -> String {
    let detail = f.detail.as_deref().map(ToString::to_string);
    format!(
        "{:?} {} {} {}{}",
        f.severity,
        f.code.id(),
        f.location.json_path,
        f.code,
        detail.unwrap_or_default()
    )
}

/// The findings, one line each.
pub fn lines(d: &Diagnostics) -> Vec<String> {
    d.iter().map(line).collect()
}

/// The finding with code `name` and severity, if any.
pub fn find<'d>(d: &'d Diagnostics, name: &str, severity: Severity) -> Option<&'d Diagnostic> {
    d.iter()
        .find(|f| f.code.id() == name && f.severity == severity)
}

/// How many findings have code `name` and `severity`.
pub fn count(d: &Diagnostics, name: &str, severity: Severity) -> usize {
    d.iter()
        .filter(|f| f.code.id() == name && f.severity == severity)
        .count()
}

/// Requires a finding with code `name`, `severity` and vanilla's `text` exactly.
#[track_caller]
pub fn expect(d: &Diagnostics, name: &str, severity: Severity, text: &str) {
    assert!(
        d.iter()
            .any(|f| f.code.id() == name && f.severity == severity && f.code.to_string() == text),
        "no {severity:?} {name} \"{text}\" in\n{}",
        lines(d).join("\n")
    );
}

/// Requires a finding with code `name`, `severity` and `text` at the JSON path `at`.
#[track_caller]
pub fn expect_at(d: &Diagnostics, name: &str, severity: Severity, text: &str, at: &str) {
    assert!(
        d.iter().any(|f| f.code.id() == name
            && f.severity == severity
            && f.code.to_string() == text
            && f.location.json_path.to_string() == at),
        "no {severity:?} {name} \"{text}\" at {at} in\n{}",
        lines(d).join("\n")
    );
}

/// Requires a finding with code `name` and `severity` whose text starts with `prefix`.
#[track_caller]
pub fn expect_prefix(d: &Diagnostics, name: &str, severity: Severity, prefix: &str) {
    assert!(
        d.iter().any(|f| f.code.id() == name
            && f.severity == severity
            && f.code.to_string().starts_with(prefix)),
        "no {severity:?} {name} \"{prefix}…\" in\n{}",
        lines(d).join("\n")
    );
}

/// The vanilla default fog of the 1.16.100 pack, at 1.16.100.
pub fn default_fog() -> String {
    fixture("default_fog_setting.json")
}

/// The vanilla lush caves fog, at 1.21.90.
pub fn lush_caves() -> String {
    fixture("lush_caves_fog_setting.json")
}

/// `experimental_y_2026_drop_4/fogs/ice_caves_fog_setting.json` of 1.26.60, at 1.21.90.
pub fn ice_caves() -> String {
    fixture("ice_caves_fog_setting.json")
}

/// A document with an unknown member at every level of the 1.26.20 shape, fourteen of them.
pub fn unknown_members_everywhere() -> String {
    named(
        "1.26.20",
        "demo:fog\", \"a\": 1}, \"b\": [2], \"x\": {\"y\": \"z",
        r#""distance": {"c": 3, "water": {"d": 4, "transition_fog": {"e": 5, "init_fog": {"f": 6}}}},
           "volumetric": {"g": 7, "density": {"h": 8, "air": {"uniform": true, "i": 9}},
             "media_coefficients": {"j": 10, "cloud": {"k": 11}},
             "henyey_greenstein_g": {"l": 12, "water": {"m": 13}}}"#,
    )
}

/// Requires a file of the game at 1.16.100 to be an identity through the upgrade: the document
/// in its own shape writes the payload the file has and reads back as itself; upgraded, it is
/// what loading the file gives, without a finding; and the newest shape written has every
/// member of the old file, unchanged.
#[track_caller]
pub fn assert_upgrades_by_identity(name: &str, text: &str) {
    let written = loaded(as_written(text, &base_game()));
    assert_eq!(written.parsed_version(), V1_16_100, "{name}");
    assert!(
        matches!(written.value(), FogHistory::V1_16_100(_)),
        "{name}"
    );
    let own = written.to_json().unwrap();
    assert_eq!(
        loaded(as_written(&own, &base_game())).value(),
        written.value(),
        "{name}"
    );
    assert_eq!(payload_of(&own), payload_of(text), "{name}");

    let upgraded = loaded(bedrock_addon_family_fog::history::upgrade(
        written,
        &base_game(),
    ));
    let direct = loaded(parse(text, &base_game()));
    assert_eq!(upgraded.value(), direct.value(), "{name}");
    assert_eq!(upgraded.version(), direct.version(), "{name}");
    assert!(
        upgraded.diagnostics().is_empty() && direct.diagnostics().is_empty(),
        "{name}: {:?} {:?}",
        lines(upgraded.diagnostics()),
        lines(direct.diagnostics())
    );
    let after = direct.to_json().unwrap();
    assert_eq!(payload_of(&after), payload_of(text), "{name}");
    round_trip(&direct, |t| parse(t, &base_game()));
}

/// A 1.21.90 document whose air colour and air scattering have four elements each.
pub fn legacy_colours_of_four_elements() -> String {
    doc(
        "1.21.90",
        &format!(
            r#"{}, "volumetric": {{"media_coefficients": {{"air": {{"scattering": [0.5, 0.25, 0.125, 9], "absorption": [0, 0, 0]}}}}}}"#,
            air(
                r#""fog_color": [1, 2, 3, 4], "fog_start": 0.5, "fog_end": 1.5, "render_distance_type": "render""#
            )
        ),
    )
}

/// A transition of every shape, which an older schema takes on any distance setting.
pub const TRANSITION: &str = r##""transition_fog": {"init_fog": {"fog_start": 0, "fog_end": 1, "fog_color": "#000000", "render_distance_type": "fixed"}, "min_percent": 0.2, "mid_seconds": 2, "mid_percent": 0.5, "max_seconds": 4}"##;

/// A 1.21.90 document whose distance setting `entry` has a transition.
pub fn transition_on(entry: &str) -> String {
    doc(
        "1.21.90",
        &format!(r#""distance": {{"{entry}": {{{AIR}, {TRANSITION}}}}}"#),
    )
}

/// A document of `version` whose air setting is a `render` distance from 1.5 to 2.
pub fn render_range_warned_at(version: &str) -> String {
    doc(
        version,
        &air(&AIR.replace("0.9", "1.5").replace("1.0", "2")),
    )
}

/// A fixture file's text, from the fog crate's `tests/fixtures`.
pub fn fixture(name: &str) -> String {
    let path = bedrock_addon_test_support::fixture::of("families/fog").join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}
