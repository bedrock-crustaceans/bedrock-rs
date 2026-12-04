//! The 44 synthetic malformed manifests, one row per file: whether the manifest loads and the
//! finding it must produce (code by `matches!`, severity, JSON path). The rows that
//! differ from the corpus's own expectation table name the reason.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code as C, Severity};

use crate::common::{findings, fixture, fixtures, has, parse, with_engine};

/// What one fixture must do.
struct Row {
    file: &'static str,
    /// The manifest loads (no error-level finding).
    loads: bool,
    severity: Severity,
    /// The JSON path of the expected finding.
    path: &'static str,
    code: fn(&C) -> bool,
}

const E: Severity = Severity::Error;
const W: Severity = Severity::Warning;
const I: Severity = Severity::Info;

#[rustfmt::skip]
const TABLE: &[Row] = &[
    // fv0 metadata is read from the header, strictly: error 9.
    Row { file: "fv0_metadata_wrong_type.json", loads: false, severity: E, path: "header/metadata", code: |c| matches!(c.id(), "core/wrong_type_property") },
    // 256 is version 256.0.0 (a number read as its text), above the comprehensive slice
    // [3.0.0, 3.0.0]: no parser.
    Row { file: "fv_256.json", loads: false, severity: E, path: "format_version", code: |c| matches!(c.id(), "core/no_parser_for_version") },
    // 258 is 258.0.0: no parser.
    Row { file: "fv_258.json", loads: false, severity: E, path: "format_version", code: |c| matches!(c.id(), "core/no_parser_for_version") },
    // A number is read as its text: 3 is the comprehensive format, which refuses the
    // array version of this format-2 fixture.
    Row { file: "fv_3.json", loads: false, severity: E, path: "header/version", code: |c| matches!(c.id(), "core/invalid_type") },
    // Absent → 0: the deprecated path looks for `pack_id`.
    Row { file: "fv_absent.json", loads: false, severity: E, path: "header/pack_id", code: |c| matches!(c.id(), "core/missing_property") },
    // The game gives no version for these: "Malformed format version", nothing read.
    Row { file: "fv_array.json", loads: false, severity: E, path: "format_version", code: |c| matches!(c.id(), "core/malformed_format_version") },
    Row { file: "fv_bool.json", loads: false, severity: E, path: "format_version", code: |c| matches!(c.id(), "core/malformed_format_version") },
    Row { file: "fv_neg1.json", loads: false, severity: E, path: "format_version", code: |c| matches!(c.id(), "core/malformed_format_version") },
    Row { file: "fv_null.json", loads: false, severity: E, path: "format_version", code: |c| matches!(c.id(), "core/malformed_format_version") },
    Row { file: "fv_object.json", loads: false, severity: E, path: "format_version", code: |c| matches!(c.id(), "core/malformed_format_version") },
    Row { file: "fv_string.json", loads: false, severity: I, path: "format_version", code: |c| matches!(c.id(), "core/wrong_type_property") },
    Row { file: "header_absent.json", loads: false, severity: E, path: "header", code: |c| matches!(c.id(), "core/missing_property") },
    Row { file: "header_wrong_type.json", loads: false, severity: E, path: "header", code: |c| matches!(c.id(), "core/wrong_type_property") },
    // Syntax errors: `MalformedInput` (vanilla 5), nothing read (the corpus expected
    // vanilla's partial-tree warning).
    Row { file: "malformed_nan.json", loads: false, severity: E, path: "", code: |c| matches!(c.id(), "core/syntax") },
    Row { file: "malformed_single_quotes.json", loads: false, severity: E, path: "", code: |c| matches!(c.id(), "core/syntax") },
    // The game refuses a trailing comma; we accept it, and the fixture then lacks
    // `min_engine_version`.
    Row { file: "malformed_trailing_comma.json", loads: false, severity: E, path: "header/min_engine_version", code: |c| matches!(c.id(), "core/missing_property") },
    Row { file: "malformed_unquoted_key.json", loads: false, severity: E, path: "", code: |c| matches!(c.id(), "core/syntax") },
    Row { file: "malformed_unterminated.json", loads: false, severity: E, path: "", code: |c| matches!(c.id(), "core/syntax") },
    Row { file: "min_engine_above_current.json", loads: false, severity: E, path: "header/min_engine_version", code: |c| c.args_of(&core_codes::VERSION_TOO_HIGH).is_some_and(|args| args[0] == "1.99.0") },
    Row { file: "min_engine_below_1_13.json", loads: false, severity: E, path: "header/min_engine_version", code: |c| c.args_of(&core_codes::VERSION_TOO_LOW).is_some_and(|args| args == ["1.5.0", "1.13.0"]) },
    // Strict path: an absent `modules` is error 9, not warning 20.
    Row { file: "modules_absent.json", loads: false, severity: E, path: "modules", code: |c| matches!(c.id(), "core/wrong_type_property") },
    Row { file: "modules_missing_type.json", loads: false, severity: E, path: "modules/0/type", code: |c| matches!(c.id(), "core/manifest_invalid_value") },
    // Lenient path: warning 19 and `resources`.
    Row { file: "modules_unknown_type_fv0.json", loads: true, severity: W, path: "header/modules/0/type", code: |c| matches!(c.id(), "core/invalid_property") },
    Row { file: "modules_unknown_type_fv2.json", loads: false, severity: E, path: "modules/0/type", code: |c| matches!(c.id(), "core/manifest_invalid_value") },
    // fv0: warning 11, the UUID as the name.
    Row { file: "name_empty_fv0.json", loads: true, severity: W, path: "header/name", code: |c| matches!(c.id(), "core/empty_property") },
    // fv2: `manifestvalidation.noname` and no report entry, not the corpus's error 10:
    // an information, ours.
    Row { file: "name_empty_fv2.json", loads: true, severity: I, path: "header/name", code: |c| matches!(c.id(), "core/empty_property") },
    Row { file: "root_not_object.json", loads: false, severity: E, path: "header", code: |c| matches!(c.id(), "core/missing_property") },
    // a missing UUID is `missing_property` and rejected (vanilla: random).
    Row { file: "uuid_absent.json", loads: false, severity: E, path: "header/uuid", code: |c| matches!(c.id(), "core/missing_property") },
    Row { file: "uuid_empty.json", loads: false, severity: E, path: "header/uuid", code: |c| matches!(c.id(), "core/empty_property") },
    Row { file: "uuid_malformed.json", loads: false, severity: E, path: "header/uuid", code: |c| matches!(c.id(), "core/malformed_property_uuid") },
    Row { file: "uuid_malformed_fv0.json", loads: true, severity: W, path: "header/pack_id", code: |c| matches!(c.id(), "core/malformed_property_uuid") },
    Row { file: "uuid_nil_explicit.json", loads: false, severity: E, path: "header/uuid", code: |c| matches!(c.id(), "core/malformed_property_uuid") },
    Row { file: "uuid_wrong_type.json", loads: false, severity: E, path: "header/uuid", code: |c| matches!(c.id(), "core/wrong_type_property") },
    Row { file: "version_absent.json", loads: false, severity: E, path: "header/version", code: |c| matches!(c.id(), "core/missing_property") },
    Row { file: "version_long.json", loads: false, severity: E, path: "header/version", code: |c| matches!(c.id(), "core/manifest_wrong_type") },
    Row { file: "version_out_of_range.json", loads: false, severity: E, path: "header/version", code: |c| matches!(c.id(), "core/manifest_wrong_type") },
    Row { file: "version_short.json", loads: false, severity: E, path: "header/version", code: |c| matches!(c.id(), "core/manifest_wrong_type") },
    Row { file: "version_string_component.json", loads: false, severity: E, path: "header/version", code: |c| matches!(c.id(), "core/manifest_wrong_type") },
];

/// The fixtures that produce no finding at the member they exercise.
const QUIET: &[(&str, &str)] = &[
    // Two modules with one UUID: the game compares modules with the header only.
    ("modules_duplicate_uuid.json", ""),
    ("modules_empty.json", "modules"),
    ("version_as_string.json", "header/version"),
    ("version_bool_elem.json", "header/version"),
    ("version_float.json", "header/version"),
    ("version_null_elem.json", "header/version"),
];

#[test]
fn every_malformed_fixture_is_in_a_table() {
    let mut files: Vec<String> = std::fs::read_dir(fixtures().join("malformed"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    let mut listed: Vec<&str> = TABLE
        .iter()
        .map(|row| row.file)
        .chain(QUIET.iter().map(|(file, _)| *file))
        .collect();
    listed.sort_unstable();
    assert_eq!(files.len(), 44);
    assert_eq!(files, listed);
}

#[test]
fn each_malformed_fixture_produces_its_finding() {
    let mut failures = Vec::new();
    for row in TABLE {
        let result = parse(&fixture(&format!("malformed/{}", row.file)));
        if result.is_ok() != row.loads {
            failures.push(format!("{}: loads = {}", row.file, result.is_ok()));
        }
        if !has(findings(&result), row.severity, row.path, row.code) {
            let list: Vec<String> = findings(&result)
                .iter()
                .map(|d| {
                    format!(
                        "{} {} at {:?}",
                        d.severity,
                        d.code.id(),
                        d.location.json_path.to_string()
                    )
                })
                .collect();
            failures.push(format!(
                "{}: expected finding missing; got {list:?}",
                row.file
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn quiet_fixtures_produce_no_finding_at_their_member() {
    for (file, path) in QUIET {
        let result = parse(&with_engine(file));
        let at_member: Vec<_> = findings(&result)
            .iter()
            .filter(|d| path.is_empty() || d.location.json_path.to_string() == *path)
            .collect();
        assert!(at_member.is_empty(), "{file}: {at_member:?}");
        assert!(result.is_ok(), "{file}: {:?}", findings(&result));
    }
}
