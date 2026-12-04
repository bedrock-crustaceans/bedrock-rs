//! A dedicated server's script configuration held against the script modules of the stack:
//! the configuration folders, the modules it allows and the permission levels of its commands.
//! None of these is stack content, so `StackSet::link()` holds none of them: each is told by
//! the function that meets the configuration and the stack.

use bedrock_addon::diagnostic::codes::{UNMATCHED_CONFIG_FOLDER, UNMATCHED_CONFIG_FOLDER_EXPECTED};
use bedrock_addon::diagnostic::{DiagnosticDetail, Phase, Severity};
use bedrock_addon::families::script::ScriptPlugin;
use bedrock_addon::families::server_config::{ConfigFolder, ScriptConfig, ScriptConfigFiles};
use bedrock_addon::pack::StackSet;
use uuid::Uuid;

use super::common::{
    MAIN, SERVER, Told, header, loaded, module, script_pack, told, told_of, world,
};

/// The plugins of the world's behaviour stack: the way from a stack to the scripts that run.
fn plugins(set: &StackSet) -> Vec<&ScriptPlugin> {
    set.behavior
        .scripts()
        .iter()
        .filter_map(|bundle| bundle.plugin.as_ref())
        .collect()
}

/// A server configuration whose folders `folders` each hold a `permissions.json`.
fn config(folders: &[(&str, &str)]) -> ScriptConfig {
    ScriptConfig::parse(&ScriptConfigFiles {
        folders: folders
            .iter()
            .map(|(name, permissions)| {
                let mut folder = ConfigFolder::new(*name);
                folder.permissions = Some(bytes::Bytes::copy_from_slice(permissions.as_bytes()));
                folder
            })
            .collect(),
        ..ScriptConfigFiles::default()
    })
}

/// The permissions of a folder that allows `@minecraft/server` alone.
const ALLOW_SERVER: &str = r#"{"allowed_modules": ["@minecraft/server"]}"#;

/// Two script packs and a pack without a script module, which is no plugin.
fn two_plugins_and_a_data_pack() -> StackSet {
    world(vec![
        script_pack(1, MAIN, SERVER, &[("scripts/main.js", "")]),
        script_pack(2, MAIN, SERVER, &[("scripts/main.js", "")]),
        super::super::common::behavior_pack(3, &[]),
    ])
}

/// A configuration of `default`, the folder of pack 1's module, and four folders no module
/// uses: pack 2's header UUID, pack 2's module UUID in upper case, pack 3's header UUID and
/// `notes`.
fn config_of_six_folders() -> ScriptConfig {
    let own = module(1).to_string();
    let of_header = header(2).to_string();
    let upper = module(2).to_string().to_uppercase();
    let data_only = header(3).to_string();
    config(&[
        ("default", ALLOW_SERVER),
        (&own, ALLOW_SERVER),
        (&of_header, ALLOW_SERVER),
        (&upper, ALLOW_SERVER),
        (&data_only, ALLOW_SERVER),
        ("notes", ALLOW_SERVER),
    ])
}

/// An unmatched folder as the test compares it: code, severity, phase, the folder, the file
/// and the module UUID it names.
type Unmatched = (&'static str, Severity, Phase, String, String, Option<Uuid>);

/// Every unmatched folder is an information of ours, of the link phase, at the folder, in
/// name order: a folder named for a header UUID or for the module's UUID in another spelling
/// names the folder the module does use; any other names nothing. `default` and the folder a
/// module uses are no finding.
#[test]
fn a_config_folder_no_script_module_of_the_stack_uses_is_an_information() {
    let set = two_plugins_and_a_data_pack();
    let plugins = plugins(&set);
    assert_eq!(plugins.len(), 2);
    let found = config_of_six_folders().unmatched_folders(plugins.iter().copied());
    let told: Vec<Unmatched> = found
        .iter()
        .map(|f| {
            let folder = f
                .code
                .args_of(&UNMATCHED_CONFIG_FOLDER)
                .or_else(|| f.code.args_of(&UNMATCHED_CONFIG_FOLDER_EXPECTED))
                .unwrap_or_else(|| panic!("{f}"))[0]
                .clone();
            let expected = match f.detail.as_deref() {
                Some(DiagnosticDetail::Uuid(uuid)) => Some(*uuid),
                _ => None,
            };
            let file = f
                .location
                .path
                .as_ref()
                .map_or_default(|path| path.as_str().to_owned());
            (f.code.id(), f.severity, f.phase, folder, file, expected)
        })
        .collect();
    let of_header = header(2).to_string();
    let upper = module(2).to_string().to_uppercase();
    let data_only = header(3).to_string();
    let mut wanted = vec![
        (
            "core/unmatched_config_folder_expected",
            Severity::Info,
            Phase::Link,
            of_header.clone(),
            format!("config/{of_header}"),
            Some(module(2)),
        ),
        (
            "core/unmatched_config_folder_expected",
            Severity::Info,
            Phase::Link,
            upper.clone(),
            format!("config/{upper}"),
            Some(module(2)),
        ),
        (
            "core/unmatched_config_folder",
            Severity::Info,
            Phase::Link,
            data_only.clone(),
            format!("config/{data_only}"),
            None,
        ),
        (
            "core/unmatched_config_folder",
            Severity::Info,
            Phase::Link,
            "notes".to_owned(),
            "config/notes".to_owned(),
            None,
        ),
    ];
    wanted.sort_by(|a, b| a.3.cmp(&b.3));
    assert_eq!(told, wanted);
}

/// `link()` holds no configuration.
#[test]
fn the_pass_tells_no_config_folder() {
    let set = two_plugins_and_a_data_pack();
    assert!(set.link().iter().all(|finding| {
        !matches!(
            finding.code.id(),
            "core/unmatched_config_folder" | "core/unmatched_config_folder_expected"
        )
    }));
}

/// A pack that depends on `@minecraft/server` and `@minecraft/server-ui`.
pub fn requesting_server_ui() -> StackSet {
    world(vec![script_pack(
        1,
        MAIN,
        r#"{ "module_name": "@minecraft/server", "version": "2.0.0" },
           { "module_name": "@minecraft/server-ui", "version": "2.0.0" }"#,
        &[("scripts/main.js", "")],
    )])
}

/// The stack is discovered without the server's list: nothing is refused there.
#[test]
fn the_load_refuses_no_module_the_configuration_may_refuse() {
    assert_eq!(loaded(&requesting_server_ui()), []);
}

#[test]
fn a_module_the_configuration_does_not_allow_stops_the_plugin_with_the_game_s_line() {
    let set = requesting_server_ui();
    let plugins = plugins(&set);
    let verdicts = config(&[("default", ALLOW_SERVER)]).filter_stack(plugins.iter().copied());
    assert_eq!(verdicts.len(), 1);
    assert!(!verdicts[0].runs);
    let found: Vec<(&str, Severity, String)> = verdicts[0]
        .diagnostics
        .iter()
        .map(|f| (f.code.id(), f.severity, f.code.to_string()))
        .collect();
    assert_eq!(
        found,
        [(
            "server_config/plugin_module_not_configured",
            Severity::Error,
            "Plugin [bp 1 - 1.0.0] - requesting dependency on module [@minecraft/server-ui] \
             but it is not configured to use it."
                .to_owned()
        )]
    );
}

/// A configuration whose list allows `@minecraft/server` and `@Minecraft/Server-UI`.
fn config_with_a_near_miss() -> ScriptConfig {
    config(&[(
        "default",
        r#"{"allowed_modules": ["@minecraft/server", "@Minecraft/Server-UI"]}"#,
    )])
}

/// Names are compared byte for byte: a near miss in the list allows nothing.
#[test]
fn a_near_miss_in_the_allowed_modules_allows_nothing() {
    let set = requesting_server_ui();
    let plugins = plugins(&set);
    assert!(!config_with_a_near_miss().filter(plugins[0]).runs);
}

/// A near miss in the list is the list's own information when it is read (the reader's notes
/// are ours).
#[test]
fn a_near_miss_in_the_allowed_modules_is_an_information_of_the_list() {
    let read: Vec<(&str, Severity, String)> = config_with_a_near_miss()
        .diagnostics()
        .iter()
        .map(|f| (f.code.id(), f.severity, f.location.json_path.to_string()))
        .collect();
    assert_eq!(
        read,
        [(
            "core/invalid_value",
            Severity::Info,
            "allowed_modules/1".to_owned()
        )]
    );
}

/// A `commands.json` that sets a level for `give` and for a name that is no command.
fn config_of_commands() -> ScriptConfig {
    ScriptConfig::parse(&ScriptConfigFiles {
        commands: Some(bytes::Bytes::from_static(
            br#"{"permission_levels": {"give": "admin", "nosuchcommand": "any"}}"#,
        )),
        ..ScriptConfigFiles::default()
    })
}

/// The command table is the crate's own data: the file's own reading tells the miss, as a
/// note at the member, of no link phase.
#[test]
fn a_permission_level_for_no_command_is_an_unresolved_command_of_the_file_s_reading() {
    let config = config_of_commands();
    let found: Vec<Told> = told_of(config.diagnostics());
    assert_eq!(
        found,
        [told(
            "core/unresolved_reference",
            Severity::Info,
            "config/commands.json",
            "permission_levels/nosuchcommand"
        )]
    );
    let finding = config.diagnostics().iter().next().expect("the note");
    assert_ne!(finding.phase, Phase::Link);
    assert_eq!(
        finding.detail.as_deref(),
        Some(&DiagnosticDetail::Reference {
            kind: "command",
            id: "nosuchcommand".to_owned(),
            hint: None,
        })
    );
}
