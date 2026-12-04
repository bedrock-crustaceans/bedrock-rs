//! `format_version`: the floor, the newest struct and the versions between, array and malformed
//! versions, and what reads as which struct.

use bedrock_addon::diagnostic::codes;
use bedrock_addon::diagnostic::{Code as C, Diagnostics, Severity};
use bedrock_addon::pack::settings::SettingValue;
use bedrock_addon::version::{ENGINE_VERSION, FormatVersion};

use crate::pack::settings::common::{
    EMPTY_ENTRY, WORLD, closes, document, fixture, loads, names, one_entry, parse_text, refused,
    refused_text,
};

/// "unsupported version: no parser available for version <version>".
fn no_parser(version: &str) -> C {
    codes::NO_PARSER_FOR_VERSION.with([version.to_owned()])
}

/// The errors of a rejected file: `first`, then the closing finding.
fn rejected_with(found: &Diagnostics, name: &str, first: &C) {
    let errors: Vec<&C> = found
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| &d.code)
        .collect();
    assert_eq!(errors.len(), 2, "{found:#?}");
    assert_eq!(errors[0], first);
    closes(found, name);
}

/// The fixture `name` with its `format_version` value's text replaced by `version`.
fn with_version(name: &str, from: &str, version: &str) -> String {
    let text = String::from_utf8(fixture(name)).unwrap();
    assert!(text.contains(from));
    text.replacen(from, version, 1)
}

#[test]
fn a_version_below_the_floor_has_no_parser() {
    let name = "below_floor.json";
    rejected_with(&refused(name), name, &no_parser("1.21.90"));
}

#[test]
fn a_version_above_the_engine_has_no_parser() {
    let name = "above_engine.json";
    assert!(FormatVersion::new(1, 27, 50) > ENGINE_VERSION);
    rejected_with(&refused(name), name, &no_parser("1.27.50"));
}

/// The game refuses a version between its two structs; we read it as the older struct and say
/// so in an information.
#[test]
fn a_version_between_the_structs_loads_with_an_information_that_the_game_refuses_it() {
    let name = "between_structs.json";
    for version in ["1.21.110", "1.26.20"] {
        let text = with_version(name, "\"1.21.110\"", &format!("\"{version}\""));
        let loaded = parse_text(name, &text).unwrap_or_else(|r| panic!("{:#?}", r.diagnostics));
        assert_eq!(loaded.version().parsed_as, FormatVersion::new(1, 21, 100));
        assert_eq!(
            names(loaded.diagnostics(), Severity::Info),
            ["core/vanilla_rejects_version"],
            "{version}"
        );
        assert!(names(loaded.diagnostics(), Severity::Warning).is_empty());
    }
    // Exactly the versions vanilla 1.26.20 reads, and our own newest, carry no info.
    for version in ["1.21.100", "1.26.40"] {
        let text = with_version(name, "\"1.21.110\"", &format!("\"{version}\""));
        let loaded = parse_text(name, &text).unwrap();
        assert!(loaded.diagnostics().is_empty(), "{version}");
    }
}

#[test]
fn a_prerelease_of_the_floor_is_below_it() {
    let name = "between_structs.json";
    let text = with_version(name, "\"1.21.110\"", "\"1.21.100-beta.1\"");
    let found = match parse_text(name, &text) {
        Ok(_) => panic!("loaded"),
        Err(rejected) => rejected.diagnostics,
    };
    rejected_with(&found, name, &no_parser("1.21.100-beta.1"));
}

#[test]
fn a_file_without_a_version_has_no_valid_version() {
    let name = "missing_version.json";
    rejected_with(&refused(name), name, &C::from(&codes::NO_VALID_VERSION));
}

#[test]
fn an_array_version_loads_with_an_information() {
    let loaded = loads("array_version.json");
    assert_eq!(
        loaded.version().written,
        Some(FormatVersion::new(1, 21, 100))
    );
    assert_eq!(
        names(loaded.diagnostics(), Severity::Info),
        ["core/format_version_array"]
    );
    assert_eq!(loaded.diagnostics().len(), 1);
}

#[test]
fn a_version_that_is_no_version_is_malformed() {
    let name = "malformed_version.json";
    let malformed = C::from(&codes::MALFORMED_FORMAT_VERSION);
    rejected_with(&refused(name), name, &malformed);
    assert_eq!(malformed.to_string(), "Malformed format version");
    let text = with_version(name, "\"1.x\"", "1.21");
    let found = match parse_text(name, &text) {
        Ok(_) => panic!("loaded"),
        Err(rejected) => rejected.diagnostics,
    };
    rejected_with(&found, name, &malformed);
}

#[test]
fn the_beta_literal_has_no_parser_whoever_asks() {
    // The family has no beta struct, and the file belongs to no pack that could be permitted.
    let name = "between_structs.json";
    let text = with_version(name, "\"1.21.110\"", "\"beta\"");
    let found = match parse_text(name, &text) {
        Ok(_) => panic!("loaded"),
        Err(rejected) => rejected.diagnostics,
    };
    rejected_with(&found, name, &no_parser("beta"));
}

#[test]
fn an_old_version_with_three_members_reports_only_the_version() {
    let name = "old_version_three_members.json";
    rejected_with(&refused(name), name, &no_parser("1.21.90"));
}

/// A document of `version` with one empty entry.
fn at(
    version: &str,
) -> Result<
    bedrock_addon::document::Document<bedrock_addon::pack::settings::SavedSettings>,
    bedrock_addon::document::Rejected,
> {
    parse_text(WORLD, &document(&format!("\"{version}\""), EMPTY_ENTRY))
}

/// Below, at and above the floor.
#[test]
fn the_versions_around_the_floor() {
    rejected_with(
        &at("1.21.99").unwrap_err().diagnostics,
        WORLD,
        &no_parser("1.21.99"),
    );
    assert!(at("1.21.100").unwrap().diagnostics().is_empty());
    assert_eq!(
        names(at("1.21.101").unwrap().diagnostics(), Severity::Info),
        ["core/vanilla_rejects_version"]
    );
}

#[test]
fn the_versions_around_the_newest_struct() {
    let below = at("1.26.39").unwrap();
    assert_eq!(
        names(below.diagnostics(), Severity::Info),
        ["core/vanilla_rejects_version"]
    );
    assert_eq!(below.version().parsed_as.to_string(), "1.21.100");
    let newest = at("1.26.40").unwrap();
    assert!(newest.diagnostics().is_empty());
    assert_eq!(newest.version().parsed_as.to_string(), "1.26.40");
    rejected_with(
        &at("1.26.41").unwrap_err().diagnostics,
        WORLD,
        &no_parser("1.26.41"),
    );
}

#[test]
fn an_array_version_below_the_floor_is_named_in_dotted_form_and_gets_no_array_info() {
    let found = refused_text(WORLD, &document("[1, 21, 90]", EMPTY_ENTRY));
    let version = found
        .iter()
        .find_map(|d| match &d.code {
            code if code.is(&codes::NO_PARSER_FOR_VERSION) => Some(code.args()[0].clone()),
            _ => None,
        })
        .expect("no parser");
    assert_eq!(version, "1.21.90");
    assert!(names(&found, Severity::Info).is_empty());
}

#[test]
fn a_list_value_under_an_array_version_of_the_old_struct_is_a_type_error() {
    let text = document("[1, 26, 39]", &one_entry(r#"{"banana:fruits": []}"#));
    let found = refused_text(WORLD, &text);
    assert_eq!(
        names(&found, Severity::Error),
        ["core/invalid_type", "pack_settings/load_failed"]
    );
    assert!(
        found.iter().any(|d| d.severity == Severity::Error
            && matches!(d.code.id(), "core/invalid_type")
            && d.location.json_path.to_string()
                == "minecraft:pack_settings/settings/0/values/banana:fruits"),
        "{found:#?}"
    );
}

#[test]
fn a_list_value_under_an_array_version_of_the_newest_struct_loads_with_an_information() {
    let text = document("[1, 26, 40]", &one_entry(r#"{"banana:fruits": []}"#));
    let loaded = parse_text(WORLD, &text).unwrap();
    assert_eq!(
        loaded.settings[0].values["banana:fruits"],
        SettingValue::StringList(Vec::new())
    );
    assert_eq!(
        names(loaded.diagnostics(), Severity::Info),
        ["core/format_version_array"]
    );
}
