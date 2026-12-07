//! `permissions.json`: `allowed_modules`, `module_permissions` and `commands_permission_level`,
//! and the members the server does not know.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes::NET_CONFIG_REJECTED;
use bedrock_addon_family_server_config::{CommandPermissionLevel, ConfigSource};
use bedrock_addon_json::Value;

use crate::script_config::common::{MODULE, config, permissions};

// ---- allowed_modules ----

#[test]
fn a_wildcard_module_is_kept_as_written() {
    let config = config("wildcard");
    assert_eq!(config.default.permissions.allowed_modules, ["*"]);
    assert_eq!(config.default.source, ConfigSource::Default);
}

#[test]
fn a_module_name_with_a_version_suffix_is_kept_as_written() {
    let config = config("module_with_version_suffix");
    assert_eq!(
        config.default.permissions.allowed_modules,
        ["@minecraft/server@2.0.0", "@minecraft/server-ui"]
    );
}

#[test]
fn a_module_name_in_upper_case_is_kept_as_written() {
    let config = config("module_in_upper_case");
    assert_eq!(
        config.default.permissions.allowed_modules,
        ["@Minecraft/Server"]
    );
}

#[test]
fn allowed_modules_that_is_a_string_is_an_empty_list() {
    let config = config("allowed_modules_a_string");
    assert!(config.default.permissions.allowed_modules.is_empty());
}

#[test]
fn allowed_modules_with_mixed_elements_keeps_the_strings() {
    let config = config("allowed_modules_mixed_elements");
    assert_eq!(
        config.default.permissions.allowed_modules,
        ["@minecraft/server", "@minecraft/server-admin"]
    );
}

// ---- members the server does not know ----

#[test]
fn an_unknown_member_of_permissions_is_kept() {
    let config = config("permissions_unknown_member");
    assert_eq!(
        config.default.permissions.allowed_modules,
        ["@minecraft/server"]
    );
    assert_eq!(
        config.default.permissions.extra.get("foo"),
        Some(&Value::from(1_i64))
    );
}

#[test]
fn a_member_named_extra_is_an_unknown_member() {
    let config = permissions(
        "default",
        r#"{"extra": {"a": 1}, "allowed_modules": ["*"]}"#,
    );
    assert_eq!(config.default.permissions.allowed_modules, ["*"]);
    assert!(config.default.permissions.extra.get("extra").is_some());
}

// ---- module_permissions ----

#[test]
fn another_module_s_settings_are_kept() {
    let config = config("other_module_settings");
    let settings = &config.default.permissions.module_permissions["@minecraft/server-ui"];
    assert_eq!(settings["a"], Value::from(1_i64));
}

/// 1.26.70: the `@minecraft/server` entry has one member, a command permission level whose
/// names are not those of `commands_permission_level`.
#[test]
fn the_server_module_entry_reads_a_maximum_command_level() {
    let config = permissions(
        "default",
        r#"{"allowed_modules":["@minecraft/server"],"module_permissions":{"@minecraft/server":{"max_player_command_permission_level":"gamedirectors"}}}"#,
    );
    assert_eq!(
        config
            .default
            .permissions
            .max_player_command_permission_level,
        Some(CommandPermissionLevel::GameDirectors)
    );
    assert!(
        config.diagnostics().is_empty(),
        "{:?}",
        config.diagnostics()
    );
    for (name, level) in [
        ("any", CommandPermissionLevel::Any),
        ("admin", CommandPermissionLevel::Admin),
        ("host", CommandPermissionLevel::Host),
        ("owner", CommandPermissionLevel::Owner),
    ] {
        let config = permissions(
            "default",
            &format!(
                r#"{{"module_permissions":{{"@minecraft/server":{{"max_player_command_permission_level":"{name}"}}}}}}"#
            ),
        );
        assert_eq!(
            config
                .default
                .permissions
                .max_player_command_permission_level,
            Some(level),
            "{name}"
        );
    }
}

/// The member is optional: an empty entry loads with no maximum.
#[test]
fn an_empty_server_module_entry_loads_with_no_maximum() {
    let config = permissions(
        "default",
        r#"{"module_permissions":{"@minecraft/server":{}}}"#,
    );
    assert_eq!(
        config
            .default
            .permissions
            .max_player_command_permission_level,
        None
    );
    assert!(config.diagnostics().is_empty());
}

#[test]
fn the_server_module_entry_refuses_the_commands_json_spellings() {
    // `commands.json` names `game_directors` and `internal`; this member does not.
    for written in [r#""game_directors""#, r#""internal""#, r#""Admin""#, "1"] {
        let config = permissions(
            MODULE,
            &format!(
                r#"{{"module_permissions":{{"@minecraft/server":{{"max_player_command_permission_level":{written}}}}}}}"#
            ),
        );
        assert_eq!(
            config.packs[MODULE]
                .permissions
                .max_player_command_permission_level,
            None,
            "{written}"
        );
        let rejected: Vec<_> = config
            .diagnostics()
            .iter()
            .filter_map(|d| {
                let args = d.code.args_of(&NET_CONFIG_REJECTED)?;
                Some((args[..2].to_vec(), d.location.json_path.to_string()))
            })
            .collect();
        assert_eq!(
            rejected,
            [(
                vec!["@minecraft/server".to_owned(), MODULE.to_owned()],
                "module_permissions/@minecraft~1server".to_owned()
            )],
            "{written}"
        );
    }
}

#[test]
fn module_permissions_that_is_no_object_is_dropped_with_an_information() {
    let config = permissions("default", r#"{"module_permissions": [1]}"#);
    let findings: Vec<_> = config.diagnostics().iter().collect();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].code.id(), "core/invalid_type");
    assert_eq!(findings[0].severity, Severity::Info);
    assert_eq!(
        findings[0].location.json_path.to_string(),
        "module_permissions"
    );
    assert!(config.default.permissions.module_permissions.is_empty());
    // A module whose value is no object has no settings; the others keep theirs.
    let config = permissions(
        "default",
        r#"{"module_permissions": {"@minecraft/server": 5, "@minecraft/server-ui": {"k": true}}}"#,
    );
    let paths: Vec<String> = config
        .diagnostics()
        .iter()
        .filter(|d| d.code.id() == "core/invalid_type")
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(paths, ["module_permissions/@minecraft~1server"]);
    assert_eq!(
        config
            .default
            .permissions
            .module_permissions
            .keys()
            .collect::<Vec<_>>(),
        ["@minecraft/server-ui"]
    );
}

// ---- commands_permission_level ----

#[test]
fn each_commands_permission_level_name_reads_as_its_level() {
    let config = config("commands_level_names");
    for level in CommandPermissionLevel::ALL {
        let folder = format!("l_{}", level.name());
        assert_eq!(
            config.packs[&folder].permissions.commands_permission_level,
            Some(level)
        );
    }
}

#[test]
fn the_level_names_are_the_six_of_the_schema_both_ways() {
    let names = [
        "any",
        "game_directors",
        "admin",
        "host",
        "owner",
        "internal",
    ];
    for (value, name) in names.into_iter().enumerate() {
        let level = CommandPermissionLevel::from_name(name).unwrap();
        assert_eq!(level as usize, value);
        assert_eq!(level.name(), name);
    }
    assert_eq!(CommandPermissionLevel::ALL.len(), names.len());
    for other in ["Any", "ANY", "operator", "", "game-directors"] {
        assert_eq!(CommandPermissionLevel::from_name(other), None, "{other}");
    }
}

#[test]
fn a_commands_permission_level_that_is_no_level_name_is_unset() {
    // The game is silent about it; we give an information.
    let config = config("commands_level_invalid");
    assert_eq!(
        config.packs["l_bogus"]
            .permissions
            .commands_permission_level,
        None
    );
    assert_eq!(
        config.packs["l_num"].permissions.commands_permission_level,
        None
    );
}
