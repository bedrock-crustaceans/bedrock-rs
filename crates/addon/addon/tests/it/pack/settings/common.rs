//! Fixture access and finding helpers shared by the pack-settings tests.

#![allow(
    dead_code,
    reason = "a helper module shared by the test files of this folder; none of them uses every helper"
)]

use std::path::PathBuf;

use bedrock_addon::diagnostic::{Code as C, Diagnostic, Diagnostics, Severity};
use bedrock_addon::document::{Document, Rejected};
use bedrock_addon::json::Value;
use bedrock_addon::manifest::{CapabilityRegistry, DropdownOption, Manifest, Setting};
use bedrock_addon::pack::settings::{PackSettings, SavedSettings, SettingValue, Settings};
use bedrock_addon::storage::PackPath;
use bedrock_addon_test_support::json::strict as json;
use indexmap::IndexMap;
use uuid::Uuid;

/// `tests/fixtures/pack/pack_settings/`.
pub fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pack/pack_settings")
}

/// The bytes of the fixture `name` (relative to the family's fixture folder).
pub fn fixture(name: &str) -> Vec<u8> {
    let path = fixtures().join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The fixture `name` parsed as the file `name`.
pub fn parse(name: &str) -> Result<Document<SavedSettings>, Rejected> {
    SavedSettings::parse_named(name, &fixture(name))
}

/// `text` parsed as the file `name`.
pub fn parse_text(name: &str, text: &str) -> Result<Document<SavedSettings>, Rejected> {
    SavedSettings::parse_named(name, text.as_bytes())
}

/// The fixture `name`, which must load.
pub fn loads(name: &str) -> Document<SavedSettings> {
    parse(name).unwrap_or_else(|rejected| panic!("{name}: {:#?}", rejected.diagnostics))
}

/// `text`, which must load.
pub fn loads_text(text: &str) -> Document<SavedSettings> {
    parse_text(WORLD, text).unwrap_or_else(|rejected| panic!("{:#?}", rejected.diagnostics))
}

/// The findings of the fixture `name`, which must be rejected.
pub fn refused(name: &str) -> Diagnostics {
    match parse(name) {
        Ok(document) => panic!("{name} loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The findings of `text`, which must be rejected.
pub fn refused_text(name: &str, text: &str) -> Diagnostics {
    match parse_text(name, text) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The name used for inline documents.
pub const WORLD: &str = "world_behavior_pack_settings.json";

/// The code names of the findings at `severity`, in order.
pub fn names(diagnostics: &Diagnostics, severity: Severity) -> Vec<&'static str> {
    diagnostics
        .iter()
        .filter(|d| d.severity == severity)
        .map(|d| d.code.id())
        .collect()
}

/// The rendered texts of the findings at `severity`, in order.
pub fn texts(diagnostics: &Diagnostics, severity: Severity) -> Vec<String> {
    diagnostics
        .iter()
        .filter(|d| d.severity == severity)
        .map(|d| d.code.to_string())
        .collect()
}

/// The finding at `path` (its JSON path as `Display` prints it).
pub fn at<'d>(diagnostics: &'d Diagnostics, path: &str) -> Vec<&'d Diagnostic> {
    diagnostics
        .iter()
        .filter(|d| d.location.json_path.to_string() == path)
        .collect()
}

/// A document of `version` (a JSON value's text) with the payload `payload`.
pub fn document(version: &str, payload: &str) -> String {
    format!(r#"{{"format_version": {version}, "minecraft:pack_settings": {payload}}}"#)
}

/// A payload with one entry for the vanilla tests' pack, holding `values` (an object's text).
pub fn one_entry(values: &str) -> String {
    format!(
        r#"{{"settings": [{{"pack_id": "d3349771-6782-4420-875a-fcd6179a8915", "values": {values}}}]}}"#
    )
}

/// The vanilla unit tests' pack.
pub const PACK: Uuid = Uuid::from_u128(0xd334_9771_6782_4420_875a_fcd6_179a_8915);

/// A payload with one empty entry for [`PACK`].
pub const EMPTY_ENTRY: &str =
    r#"{"settings": [{"pack_id": "d3349771-6782-4420-875a-fcd6179a8915", "values": {}}]}"#;

/// The closing finding of a rejected file: "Pack Settings failed to load [<name>]".
pub fn load_failed(name: &str) -> C {
    bedrock_addon::pack::settings::codes::LOAD_FAILED.with([name])
}

/// The errors of a rejected file end with exactly one closing finding naming it.
pub fn closes(diagnostics: &Diagnostics, name: &str) {
    let errors: Vec<&Diagnostic> = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    let last = errors.last().expect("an error");
    assert_eq!(last.code, load_failed(name), "{diagnostics:#?}");
    assert_eq!(
        last.code.to_string(),
        format!("Pack Settings failed to load [{name}]")
    );
    let closing = errors
        .iter()
        .filter(|d| matches!(d.code.id(), "pack_settings/load_failed"))
        .count();
    assert_eq!(closing, 1, "one closing finding per file");
}

/// The only error before the closing one is `code` at `path`.
pub fn fails_at(found: &Diagnostics, name: &str, path: &str, code: fn(&C) -> bool) {
    let errors: Vec<_> = found
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert_eq!(errors.len(), 2, "{found:#?}");
    assert!(code(&errors[0].code), "{found:#?}");
    assert_eq!(errors[0].location.json_path.to_string(), path);
    closes(found, name);
}

pub fn slider(min: f32, max: f32, default: f32) -> Setting {
    Setting::Slider {
        name: "banana:slider".to_owned(),
        text: "Slider".to_owned(),
        min,
        max,
        step: 1.0,
        default,
    }
}

pub fn options() -> Vec<DropdownOption> {
    ["apple", "banana"]
        .into_iter()
        .map(|name| DropdownOption {
            name: name.to_owned(),
            text: name.to_owned(),
        })
        .collect()
}

pub fn entry_of(values: Vec<(&str, SettingValue)>) -> Settings {
    Settings::new(
        PACK,
        values
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    )
}

pub fn changed_pack(id: Uuid) -> PackSettings {
    let mut settings = PackSettings::new(
        id,
        &[slider(1.0, 10.0, 3.0)],
        None,
        &mut Diagnostics::default(),
    );
    settings
        .set("banana:slider", SettingValue::Float(6.0))
        .unwrap();
    settings
}

/// `runtime/<case>/<file>`'s text.
pub fn text(case: &str, file: &str) -> String {
    String::from_utf8(fixture(&format!("runtime/{case}/{file}"))).unwrap()
}

/// The manifest `runtime/<case>/<file>`.
pub fn manifest_file(case: &str, file: &str) -> Manifest {
    let bytes = fixture(&format!("runtime/{case}/{file}"));
    Manifest::parse(
        &PackPath::new("manifest.json").unwrap(),
        &bytes,
        &CapabilityRegistry::default(),
    )
    .unwrap_or_else(|r| panic!("{case}: {:#?}", r.diagnostics))
    .into_value()
}

/// `runtime/<case>/manifest.json`.
pub fn manifest(case: &str) -> Manifest {
    manifest_file(case, "manifest.json")
}

/// The saved document `runtime/<case>/<file>`.
pub fn saved_file(case: &str, file: &str) -> SavedSettings {
    SavedSettings::parse_named(file, text(case, file).as_bytes())
        .unwrap_or_else(|r| panic!("{case}: {:#?}", r.diagnostics))
        .into_value()
}

/// `runtime/<case>/saved.json`.
pub fn saved(case: &str) -> SavedSettings {
    saved_file(case, "saved.json")
}

/// `runtime/<case>/expected.json`.
pub fn expected(case: &str) -> Value {
    json(&text(case, "expected.json"))
}

/// A JSON value as a setting value.
pub fn setting_value(value: &Value) -> SettingValue {
    if let Some(number) = value.as_number() {
        #[allow(clippy::cast_possible_truncation, reason = "the game reads a float")]
        return SettingValue::Float(number.as_f64() as f32);
    }
    if let Some(flag) = value.as_bool() {
        return SettingValue::Bool(flag);
    }
    if let Some(text) = value.as_str() {
        return SettingValue::String(text.to_owned());
    }
    let list = value.as_array().expect("a list");
    SettingValue::StringList(
        list.iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect(),
    )
}

/// An object of expected values.
pub fn values_of(value: &Value) -> IndexMap<String, SettingValue> {
    value
        .as_object()
        .expect("an object of values")
        .iter()
        .map(|(name, value)| (name.as_str().to_owned(), setting_value(value)))
        .collect()
}

/// The current values.
pub fn current(settings: &PackSettings) -> IndexMap<String, SettingValue> {
    settings
        .values()
        .iter()
        .map(|(name, entry)| (name.clone(), entry.value.clone()))
        .collect()
}

/// The values of the pack in `case`'s manifest over `global` (a resource pack's file).
pub fn global_values(case: &str, global: &SavedSettings) -> (PackSettings, Diagnostics) {
    let mut d = Diagnostics::default();
    let settings = PackSettings::for_pack(&manifest(case), None, global, &mut d)
        .expect("the pack has settings");
    (settings, d)
}

/// The values of the behaviour pack in `manifest` over `world`.
pub fn world_values(manifest: &Manifest, world: &SavedSettings) -> PackSettings {
    let mut d = Diagnostics::default();
    PackSettings::for_pack(manifest, Some(world), &SavedSettings::default(), &mut d)
        .expect("the pack has settings")
}

/// A document as JSON, for comparing with an expected file.
pub fn written(document: &SavedSettings) -> Value {
    json(&document.to_json().unwrap())
}

/// The pack ids of `document`, as strings.
pub fn ids(document: &SavedSettings) -> Vec<String> {
    document
        .settings
        .iter()
        .map(|entry| entry.pack_id.to_string())
        .collect()
}

/// An expected list of pack ids.
pub fn expected_ids(case: &str) -> Vec<String> {
    expected(case)
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect()
}

/// A 1.26.40 document holding one value for the vanilla tests' pack.
pub fn text_of_value(name: &str, value: &str) -> String {
    document(
        "\"1.26.40\"",
        &one_entry(&format!(r#"{{"{name}": {value}}}"#)),
    )
}
