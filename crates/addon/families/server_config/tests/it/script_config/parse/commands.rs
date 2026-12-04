//! `config/commands.json`: the levels it sets, what refuses the whole file, where it is read,
//! and which of two members stands (the first, unlike the per-folder files).

use bedrock_addon_family_server_config::{
    CommandPermissionLevel, CommandsConfig, ScriptConfig, ScriptConfigFiles, UnreadableFile,
};
use bedrock_addon_json::{Span, Value};

use crate::script_config::common::{commands, config, findings, one};

#[test]
fn an_absent_file_is_no_configuration_and_no_finding() {
    let config = ScriptConfig::parse(&ScriptConfigFiles::default());
    assert_eq!(config.commands, None);
    assert!(config.diagnostics().is_empty());
}

#[test]
fn commands_json_loads_its_levels_and_keeps_an_unknown_member() {
    let config = config("commands_json");
    let commands = config.commands.as_ref().unwrap();
    assert_eq!(commands.default_permission_level, None);
    assert_eq!(
        commands.permission_levels["list"],
        CommandPermissionLevel::Internal
    );
    assert_eq!(
        commands.extra.get("unknown_member"),
        Some(&Value::from(1_i64))
    );
}

#[test]
fn every_level_name_loads_as_the_default_level() {
    for level in CommandPermissionLevel::ALL {
        let text = format!(r#"{{"default_permission_level": "{}"}}"#, level.name());
        let config = commands(&text);
        assert!(config.diagnostics().is_empty());
        assert_eq!(
            config.commands,
            Some(CommandsConfig {
                default_permission_level: Some(level),
                ..CommandsConfig::default()
            })
        );
    }
}

#[test]
fn a_bad_default_level_refuses_the_whole_file() {
    let config = config("commands_json_bad_level");
    assert_eq!(config.commands, None);
}

#[test]
fn a_bad_level_of_a_command_refuses_the_whole_file() {
    let text = r#"{"default_permission_level": "admin", "permission_levels": {"list": "internal", "say": "Admin", "op": 3}}"#;
    let config = commands(text);
    assert_eq!(config.commands, None);
    assert_eq!(
        findings(config.diagnostics()),
        [
            one("core/invalid_enum_value", "error", "permission_levels/say"),
            one("core/invalid_type", "error", "permission_levels/op"),
        ]
    );
    let offset = u32::try_from(text.find("\"Admin\"").unwrap()).unwrap();
    assert_eq!(
        config.diagnostics().iter().next().unwrap().location.span,
        Some(Span { offset, len: 7 })
    );
}

#[test]
fn members_of_the_wrong_type_refuse_the_whole_file() {
    for (text, path) in [
        (
            r#"{"default_permission_level": 1}"#,
            "default_permission_level",
        ),
        (r#"{"permission_levels": ["list"]}"#, "permission_levels"),
        (r#"{"permission_levels": []}"#, "permission_levels"),
        (r#"{"permission_levels": "internal"}"#, "permission_levels"),
        (r#"["list"]"#, ""),
        ("null", ""),
    ] {
        let config = commands(text);
        assert_eq!(config.commands, None, "{text}");
        assert_eq!(
            findings(config.diagnostics()),
            [one("core/invalid_type", "error", path)],
            "{text}"
        );
    }
}

#[test]
fn a_syntax_error_refuses_commands_json() {
    let config = config("commands_json_syntax_error");
    assert_eq!(config.commands, None);
}

#[test]
fn an_empty_commands_json_is_refused() {
    let config = commands("");
    assert_eq!(config.commands, None);
    let finding = config.diagnostics().first_error().unwrap();
    assert_eq!(
        finding.code.id(),
        "server_config/commands_malformed_empty_document"
    );
    assert_eq!(
        finding.code.to_string(),
        "Failed to parse JSON in file 'config/commands.json'\n:  malformed input"
    );
}

#[test]
fn an_unreadable_commands_json_is_a_read_error() {
    let config = ScriptConfig::parse(&ScriptConfigFiles {
        unreadable: vec![UnreadableFile {
            folder: None,
            file: "commands.json".into(),
            kind: std::io::ErrorKind::PermissionDenied,
        }],
        ..ScriptConfigFiles::default()
    });
    assert_eq!(config.commands, None);
    let finding = config.diagnostics().first_error().unwrap();
    assert_eq!(finding.code.id(), "server_config/config_open_failed");
    assert_eq!(
        finding.code.to_string(),
        "Failed to open file 'config/commands.json'"
    );
}

#[test]
fn a_commands_json_in_a_folder_is_not_read() {
    let config = config("commands_json_in_default");
    assert_eq!(config.commands, None);
}

#[test]
fn of_a_command_written_twice_the_first_stands() {
    // The server keeps the first of two members here (`list` still runs), unlike the
    // per-folder files, where the last stands.
    let config = config("commands_json_member_written_twice");
    let commands = config.commands.as_ref().unwrap();
    assert_eq!(
        commands.permission_levels["list"],
        CommandPermissionLevel::Any
    );
    assert_eq!(commands.permission_levels.len(), 1);
}

#[test]
fn the_first_of_two_members_stands_at_every_level() {
    let text = r#"{
  "default_permission_level": "host",
  "permission_levels": {"list": "any", "say": "admin", "list": "internal"},
  "default_permission_level": "owner", // a comment, with a , in it
  "note": {"a": 1, "a": 2},
  "permission_levels": {"list": "bogus"}
}"#;
    let config = commands(text);
    let commands = config.commands.as_ref().unwrap();
    assert_eq!(
        commands.default_permission_level,
        Some(CommandPermissionLevel::Host)
    );
    assert_eq!(
        commands
            .permission_levels
            .iter()
            .map(|(name, level)| (name.as_str(), *level))
            .collect::<Vec<_>>(),
        [
            ("list", CommandPermissionLevel::Any),
            ("say", CommandPermissionLevel::Admin)
        ]
    );
    let note = commands.extra.get("note").unwrap().as_object().unwrap();
    assert_eq!(note.get("a"), Some(&Value::from(1_i64)));
    // The later `permission_levels`, with its bad level, is never read.
    assert_eq!(
        findings(config.diagnostics()),
        [one("core/unrecognized_field", "info", "note")]
    );
}

#[test]
fn command_names_compare_by_their_value_and_values_are_not_names() {
    // The second key is written with an escape (`l`, backslash, `u0069`, `st`) and spells
    // `list`; a value that looks like a key is no key.
    let escaped = |text: &str| text.replace("U+", "\\u");
    assert!(escaped("lU+0069st").starts_with("l\\u0069"));
    let config = commands(&escaped(
        r#"{"permission_levels": {"list": "any", "lU+0069st": "internal", "say": "list"}}"#,
    ));
    assert_eq!(config.commands, None);
    assert_eq!(
        findings(config.diagnostics()),
        [one(
            "core/invalid_enum_value",
            "error",
            "permission_levels/say"
        )]
    );
    let config = commands(&escaped(
        r#"{"permission_levels": {"list": "any", "lU+0069st": "internal"}}"#,
    ));
    let commands = config.commands.as_ref().unwrap();
    assert_eq!(
        commands.permission_levels["list"],
        CommandPermissionLevel::Any
    );
}

#[test]
fn the_first_of_two_members_stands_also_when_text_follows_the_root() {
    // Whatever follows the root is ignored with an information; it must not change which of
    // two members stands.
    let root = r#"{"permission_levels":{"list":"any"},"permission_levels":{"list":"internal"}}"#;
    for tail in [
        " ]", " }", " {", " \"", " /", " xyz", " [", " ,", " \"a\"", "\n// c", " /* c",
    ] {
        let config = commands(&format!("{root}{tail}"));
        let commands = config
            .commands
            .as_ref()
            .unwrap_or_else(|| panic!("tail {tail:?}: the file loads"));
        assert_eq!(
            commands.permission_levels["list"],
            CommandPermissionLevel::Any,
            "tail {tail:?}: the first of the two members stands"
        );
        assert_eq!(commands.permission_levels.len(), 1, "tail {tail:?}");
        // A whole comment is no content; an unclosed one is.
        let expected = if tail == "\n// c" {
            Vec::new()
        } else {
            vec![one("core/syntax", "info", "")]
        };
        assert_eq!(findings(config.diagnostics()), expected, "tail {tail:?}");
    }
}

#[test]
fn a_syntax_fault_in_a_later_copy_of_a_command_member_refuses_the_file() {
    // The first of two members stands, and the server's reader still reads the whole text: a
    // later copy that is no JSON is the file's syntax error, not a member that silently lost.
    for text in [
        r#"{"default_permission_level": "any", "default_permission_level": bogus}"#,
        r#"{"permission_levels": {"list": "any"}, "permission_levels": {"list": tru}}"#,
        r#"{"permission_levels": {"list": "any", "list": [1 2]}}"#,
        // A missing comma after the copy that loses.
        r#"{"default_permission_level": "any", "default_permission_level": "host" "x": 1}"#,
    ] {
        let config = commands(text);
        assert_eq!(config.commands, None, "{text}");
        let found = findings(config.diagnostics());
        assert_eq!(found.len(), 1, "{text}: {found:?}");
        assert_eq!(
            (found[0].0.as_str(), found[0].1.as_str()),
            ("server_config/commands_malformed_malformed_input", "error"),
            "{text}"
        );
        assert_eq!(
            config.diagnostics().iter().next().unwrap().code.to_string(),
            "Failed to parse JSON in file 'config/commands.json'\n:  malformed input",
            "{text}"
        );
    }
}

#[test]
fn a_well_formed_later_copy_of_a_command_member_loses_in_silence() {
    let config = commands(
        r#"{"default_permission_level": "any", "default_permission_level": {"x": [1, 2]}}"#,
    );
    assert!(config.diagnostics().is_empty());
    assert_eq!(
        config.commands.unwrap().default_permission_level,
        Some(CommandPermissionLevel::Any)
    );
}
