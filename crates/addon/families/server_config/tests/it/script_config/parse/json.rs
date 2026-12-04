//! The text of a per-folder file read as JSON: syntax faults, an empty file, comments, a
//! trailing comma, a byte-order mark, text after the root, the shape of the root, the depth
//! limit, bytes that are no UTF-8, and a member written twice.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_server_config::{ConfigFolder, ScriptConfig, ScriptConfigFiles};
use bytes::Bytes;

use crate::script_config::common::{MODULE, config, modules, permissions, seen, variables};

#[test]
fn a_syntax_error_refuses_permissions_json_and_names_it() {
    // The game names the sibling `variables.json` in its message; we name `permissions.json`.
    let config = config("permissions_syntax_error");
    assert!(modules(&config, MODULE).is_empty());
    let finding = config.diagnostics().first_error().unwrap();
    assert_eq!(
        finding.code.id(),
        "server_config/config_parse_failed_malformed_input"
    );
    assert_eq!(
        finding.location.path.as_ref().map(ToString::to_string),
        Some(format!("config/{MODULE}/permissions.json"))
    );
}

#[test]
fn an_empty_file_is_refused() {
    let config = config("permissions_empty");
    assert!(modules(&config, MODULE).is_empty());
    // White space alone is an empty file too.
    let blank = permissions("default", " \n\t");
    assert_eq!(
        blank.diagnostics().first_error().unwrap().code.id(),
        "server_config/config_parse_failed_empty_document"
    );
}

#[test]
fn comments_are_read_past() {
    let config = config("permissions_with_comments");
    assert_eq!(modules(&config, MODULE), ["@minecraft/server"]);
}

#[test]
fn a_trailing_comma_is_accepted() {
    // The game refuses the file with a parse error; the reader accepts a trailing comma.
    let config = config("permissions_trailing_comma");
    assert_eq!(
        modules(&config, MODULE),
        ["@minecraft/server", "@minecraft/server-ui"]
    );
}

#[test]
fn a_byte_order_mark_is_skipped() {
    let config = config("permissions_with_bom");
    assert_eq!(modules(&config, MODULE), ["@minecraft/server"]);
}

#[test]
fn text_after_the_root_is_ignored() {
    let config = config("permissions_text_after_the_root");
    assert_eq!(modules(&config, MODULE), ["@minecraft/server"]);
}

#[test]
fn a_root_that_is_no_object_leaves_each_file_s_part_empty() {
    let config = config("roots_that_are_no_objects");
    let pack = &config.packs[MODULE];
    assert!(pack.permissions.allowed_modules.is_empty());
    assert!(pack.variables.is_empty());
    assert!(pack.secrets.is_empty());
}

#[test]
fn a_null_root_is_empty() {
    let config = config("permissions_null_root");
    assert!(modules(&config, MODULE).is_empty());
}

#[test]
fn a_string_number_or_boolean_root_reads_as_empty_with_an_information() {
    for text in ["\"text\"", "5", "true"] {
        let config = permissions("default", text);
        let findings: Vec<_> = config.diagnostics().iter().collect();
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].code.id(), "core/invalid_type");
        assert_eq!(findings[0].severity, Severity::Info);
        assert_eq!(config.default, ScriptConfig::default().default);
    }
}

#[test]
fn an_empty_array_is_no_object_at_any_map_level() {
    // jsoncpp's object reads refuse an array, an empty one too.
    for (text, path) in [
        (r#"{"module_permissions": []}"#, "module_permissions"),
        (
            r#"{"module_permissions": {"@acme/other": []}}"#,
            "module_permissions/@acme~1other",
        ),
        (
            r#"{"module_permissions": {"@minecraft/server-net": []}}"#,
            "module_permissions/@minecraft~1server-net",
        ),
        ("[]", ""),
    ] {
        let config = permissions("default", text);
        let findings = seen(config.diagnostics());
        assert_eq!(findings.len(), 1, "{text}");
        assert_eq!(findings[0].code, "core/invalid_type", "{text}");
        assert_eq!(findings[0].severity, "info", "{text}");
        assert_eq!(findings[0].path, path, "{text}");
        assert!(config.default.permissions.module_permissions.is_empty());
    }
    for file in ["variables", "secrets"] {
        let mut entry = ConfigFolder::new("default");
        let bytes = Some(Bytes::from_static(b"[]"));
        if file == "variables" {
            entry.variables = bytes;
        } else {
            entry.secrets = bytes;
        }
        let config = ScriptConfig::parse(&ScriptConfigFiles {
            folders: vec![entry],
            ..ScriptConfigFiles::default()
        });
        let findings = seen(config.diagnostics());
        assert_eq!(findings.len(), 1, "{file}");
        assert_eq!(findings[0].code, "core/invalid_type", "{file}");
        assert_eq!(findings[0].file, format!("config/default/{file}.json"));
    }
}

/// `variables.json` whose one variable is `arrays` arrays deep: the file nests `arrays` + 1
/// levels.
fn nested(arrays: usize) -> ScriptConfig {
    variables(&format!(
        "{{\"v\": {}1{}}}",
        "[".repeat(arrays),
        "]".repeat(arrays)
    ))
}

#[test]
fn a_file_nested_128_levels_loads_and_one_nested_129_is_refused() {
    // On the test's own thread: the reader holds a file at the limit on any thread a load
    // runs on (on a stack of a megabyte too: the crate's unit tests).
    // 128 levels: the root object and 127 arrays.
    let at_the_limit = nested(127);
    assert!(at_the_limit.diagnostics().is_empty());
    assert_eq!(at_the_limit.default.variables.len(), 1);
    // 129 levels.
    let past_it = nested(128);
    let finding = past_it.diagnostics().first_error().unwrap();
    assert_eq!(
        finding.code.id(),
        "server_config/config_parse_failed_malformed_input"
    );
    assert_eq!(past_it.diagnostics().len(), 1);
    assert!(past_it.default.variables.is_empty());
}

#[test]
fn a_file_that_is_not_utf8_is_refused() {
    let mut entry = ConfigFolder::new("default");
    entry.variables = Some(Bytes::from_static(b"{\"a\": \"\xff\"}"));
    let config = ScriptConfig::parse(&ScriptConfigFiles {
        folders: vec![entry],
        ..ScriptConfigFiles::default()
    });
    assert_eq!(
        config.diagnostics().first_error().unwrap().code.id(),
        "server_config/config_parse_failed_malformed_input"
    );
}

/// Requires `config` to hold exactly one finding, the file's syntax error.
fn refused(config: &ScriptConfig, what: &str) {
    let found: Vec<(&str, Severity)> = config
        .diagnostics()
        .iter()
        .map(|f| (f.code.id(), f.severity))
        .collect();
    assert_eq!(
        found,
        [(
            "server_config/config_parse_failed_malformed_input",
            Severity::Error
        )],
        "{what}"
    );
}

#[test]
fn a_syntax_fault_in_an_earlier_copy_of_a_member_refuses_the_file() {
    // The last of two members stands (jsoncpp), and the server still reads the whole text:
    // an earlier copy that is no JSON is the file's syntax error, the part empty.
    for text in [
        r#"{"allowed_modules": bogus, "allowed_modules": ["*"]}"#,
        r#"{"allowed_modules": ["a" "b"], "allowed_modules": ["*"]}"#,
        // In the server-net entry, whose last member stands too.
        r#"{"module_permissions": {"@minecraft/server-net":
            {"force_tls": tru, "force_tls": true}}}"#,
        // A missing comma between the copies.
        r#"{"allowed_modules": ["x"] "allowed_modules": ["*"]}"#,
    ] {
        let config = permissions("default", text);
        refused(&config, text);
        assert!(
            config.default.permissions.allowed_modules.is_empty(),
            "{text}"
        );
        assert!(
            config.default.permissions.module_permissions.is_empty(),
            "{text}"
        );
    }
    let config = variables(r#"{"v": [1 2], "v": 3}"#);
    refused(&config, "variables");
    assert!(config.default.variables.is_empty());
    let config = crate::script_config::common::secrets(br#"{"s": "a" x, "s": "b"}"#);
    refused(&config, "secrets");
    assert!(config.default.secrets.is_empty());
}

#[test]
fn a_well_formed_copy_of_a_member_that_loses_loses_in_silence() {
    let config = permissions(
        "default",
        r#"{"allowed_modules": {"x": [1]}, "allowed_modules": ["*"]}"#,
    );
    assert!(config.diagnostics().is_empty());
    assert_eq!(config.default.permissions.allowed_modules, ["*"]);
}
