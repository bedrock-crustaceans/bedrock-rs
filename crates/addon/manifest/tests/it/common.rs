//! Helpers of the manifest tests: the fixture folder, the parse with the server-default
//! capability registry, and small manifests built around extra members.

use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Code, Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Document, Rejected};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_manifest::{CapabilityRegistry, Manifest};

/// The manifest fixture directory.
pub fn fixtures() -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
}

/// The bytes of `manifest/<relative>`.
pub fn fixture(relative: &str) -> Vec<u8> {
    let path = fixtures().join(relative);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Parses `bytes` as `manifest.json` with the server-default capability registry.
pub fn parse(bytes: &[u8]) -> Result<Document<Manifest>, Rejected> {
    Manifest::parse(
        &PackPath::from_static("manifest.json"),
        bytes,
        &CapabilityRegistry::default(),
    )
}

/// Parses `text`.
pub fn parse_str(text: &str) -> Result<Document<Manifest>, Rejected> {
    parse(text.as_bytes())
}

/// The manifest `text`, which must load.
pub fn loads(text: &str) -> Document<Manifest> {
    match parse_str(text) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// The findings of `text`, which must be rejected.
pub fn rejected(text: &str) -> Diagnostics {
    match parse_str(text) {
        Ok(document) => panic!("loaded: {:#?}", document.value()),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The findings of a parse, loaded or not.
pub fn findings(result: &Result<Document<Manifest>, Rejected>) -> &Diagnostics {
    match result {
        Ok(document) => document.diagnostics(),
        Err(rejected) => &rejected.diagnostics,
    }
}

/// Whether `diagnostics` has a finding of `severity` at `path` whose code satisfies `code`.
pub fn has(
    diagnostics: &Diagnostics,
    severity: Severity,
    path: &str,
    code: impl Fn(&Code) -> bool,
) -> bool {
    diagnostics.iter().any(|d: &Diagnostic| {
        d.severity == severity && d.location.json_path.to_string() == path && code(&d.code)
    })
}

/// The number of findings of `severity` at `path` whose code satisfies `code`.
pub fn count(
    diagnostics: &Diagnostics,
    severity: Severity,
    path: &str,
    code: impl Fn(&Code) -> bool,
) -> usize {
    diagnostics
        .iter()
        .filter(|d| {
            d.severity == severity && d.location.json_path.to_string() == path && code(&d.code)
        })
        .count()
}

/// A format-2 behaviour pack manifest around `header_extra` (members added to the header) and
/// `root_extra` (members added to the root), both written as JSON members with a leading comma.
pub fn format_2(header_extra: &str, root_extra: &str) -> String {
    format!(
        r#"{{
  "format_version": 2,
  "header": {{
    "name": "Ruby",
    "uuid": "11111111-1111-1111-1111-111111111111",
    "version": [1, 0, 0],
    "min_engine_version": [1, 26, 20]{header_extra}
  }},
  "modules": [
    {{ "type": "data", "uuid": "22222222-2222-2222-2222-222222222222", "version": [1, 0, 0] }}
  ]{root_extra}
}}"#
    )
}

/// A format-3 resource pack manifest around `header_extra` and `root_extra` (`format_version`
/// the integer 3, the `u8` the game binds).
pub fn format_3(header_extra: &str, root_extra: &str) -> String {
    format!(
        r#"{{
  "format_version": 3,
  "header": {{
    "name": "Ruby",
    "uuid": "11111111-1111-1111-1111-111111111111",
    "version": "1.0.0",
    "min_engine_version": "1.26.20"{header_extra}
  }},
  "modules": [
    {{ "type": "resources", "uuid": "22222222-2222-2222-2222-222222222222", "version": "1.0.0" }}
  ]{root_extra}
}}"#
    )
}

/// The header UUID of [`format_2`] and [`format_3`].
pub const HEADER: &str = "11111111-1111-1111-1111-111111111111";

/// [`format_2`] with `format_version` written as `format` (a JSON value's text).
pub fn legacy_with_format(format: &str) -> String {
    format_2("", "").replacen(
        "\"format_version\": 2",
        &format!("\"format_version\": {format}"),
        1,
    )
}

/// [`format_3`] with `format_version` written as `value`.
pub fn format_3_at(value: &str) -> String {
    format_3("", "").replacen(
        "\"format_version\": 3",
        &format!("\"format_version\": {value}"),
        1,
    )
}

/// The findings of `text`, which must load, as `(code name, severity, path)`.
pub fn told(text: &str) -> Vec<(String, Severity, String)> {
    let document = parse(text.as_bytes()).unwrap_or_else(|r| panic!("{:#?}", r.diagnostics));
    document
        .diagnostics()
        .iter()
        .map(|d| {
            (
                d.code.id().to_owned(),
                d.severity,
                d.location.json_path.to_string(),
            )
        })
        .collect()
}

/// Parse, write, parse again: the values must be equal.
pub fn round_trip(text: &str) -> Manifest {
    let first = loads(text).into_value();
    let written = first.to_json().unwrap();
    let second = parse_str(&written)
        .unwrap_or_else(|rejected| panic!("{written}\n{:#?}", rejected.diagnostics))
        .into_value();
    assert_eq!(first, second, "written:\n{written}");
    second
}

/// A format-0 manifest: no `format_version`, `pack_id`, `packs_version` and the modules in
/// its header, and `metadata_extra` (members with a leading comma) after the modules.
pub fn format_0(metadata_extra: &str) -> String {
    format!(
        r#"{{"header": {{"pack_id": "11111111-1111-1111-1111-111111111111", "name": "x", "packs_version": "1.0.0", "modules": [{{"type": "resources", "uuid": "22222222-2222-2222-2222-222222222222", "version": "1.0.0"}}]{metadata_extra}}}}}"#
    )
}

/// The malformed fixture `file` with `"min_engine_version": [1, 26, 20]` added to the header,
/// so a fixture that exercises another member can load.
pub fn with_engine(file: &str) -> Vec<u8> {
    let text = String::from_utf8(fixture(&format!("malformed/{file}"))).unwrap();
    text.replacen(
        "\"header\": {",
        "\"header\": {\n    \"min_engine_version\": [1, 26, 20],",
        1,
    )
    .into_bytes()
}

/// The manifest fixture `pack_settings/<name>.json`, parsed.
pub fn settings_fixture(name: &str) -> Result<Document<Manifest>, Rejected> {
    parse(&fixture(&format!("pack_settings/{name}.json")))
}

/// The manifest fixture `pack_settings/<name>.json`, which must load.
pub fn settings_loaded(name: &str) -> Document<Manifest> {
    settings_fixture(name).unwrap_or_else(|rejected| panic!("{name}: {:#?}", rejected.diagnostics))
}

/// The findings of the manifest fixture `pack_settings/<name>.json`, which must be rejected.
pub fn settings_refused(name: &str) -> Diagnostics {
    match settings_fixture(name) {
        Ok(document) => panic!("{name} loaded: {:#?}", document.settings),
        Err(rejected) => rejected.diagnostics,
    }
}

/// The text of `script_pack_settings/<name>`, a file copied verbatim from the build.
pub fn template(name: &str) -> String {
    String::from_utf8(fixture(&format!("script_pack_settings/{name}"))).unwrap()
}

/// `template` (a C++ `fmt` template: `{}` a parameter, `{{` / `}}` a brace) with `args` in its
/// parameters, as the engine test fills it.
pub fn fill(template: &str, args: &[&str]) -> String {
    let mut out = String::new();
    let mut args = args.iter();
    let mut rest = template;
    while let Some(at) = rest.find(['{', '}']) {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        if let Some(after) = tail.strip_prefix("{{") {
            out.push('{');
            rest = after;
        } else if let Some(after) = tail.strip_prefix("}}") {
            out.push('}');
            rest = after;
        } else if let Some(after) = tail.strip_prefix("{}") {
            out.push_str(args.next().expect("an argument per parameter"));
            rest = after;
        } else {
            panic!("a lone brace in the template");
        }
    }
    out.push_str(rest);
    assert!(args.next().is_none(), "every argument used");
    out
}

/// The manifest template (`format_version` the integer 3, two
/// `dependencies` objects with trailing commas) around one setting definition, with the
/// UUIDs of `ScriptPackSettingsTests-multiselect-filled.json`.
pub fn script_pack_settings_manifest(setting: &str) -> String {
    fill(
        &template("ScriptPackSettingsTests-manifest.json"),
        &[
            "aa6516db-e06e-47de-afa2-6363e2efa31b",
            "00000000-0000-4000-8000-000000000001",
            "1.0.0",
            setting,
        ],
    )
}

/// The two texts of the engine test's multiselect manifest with a `selection_text`: the
/// template filled with its two fragments, and `ScriptPackSettingsTests-multiselect-filled.json`,
/// that manifest assembled.
pub fn selection_text_manifests() -> [String; 2] {
    let setting = fill(
        &template("ScriptPackSettingsTests-multiselect.json"),
        &[
            "e:multiselect",
            &format!(
                "{}select something{}",
                template("ScriptPackSettingsTests-multiselect-selection_text-fragment.txt"),
                template("ScriptPackSettingsTests-multiselect-fragment2.txt").trim_end()
            ),
        ],
    );
    [
        script_pack_settings_manifest(&setting),
        template("ScriptPackSettingsTests-multiselect-filled.json"),
    ]
}

/// The engine test's multiselect manifest without a `selection_text`.
pub fn multiselect_manifest() -> String {
    script_pack_settings_manifest(&fill(
        &template("ScriptPackSettingsTests-multiselect.json"),
        &["e:multiselect", ""],
    ))
}
