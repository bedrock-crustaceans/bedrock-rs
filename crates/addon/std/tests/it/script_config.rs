//! `read_script_config`, `read_script_config_files` and `read_server_properties`: a server's
//! `config/` folder and `server.properties` read from disk. The smoke test over a dedicated
//! server install of the game is `smoke::script_config`.

use std::fs;
use std::path::PathBuf;

use bedrock_addon::diagnostic::{Diagnostics, Severity};
use bedrock_addon::families::server_config::{
    CommandPermissionLevel, ConfigSource, ScriptConfig, ScriptProperties,
};
use bedrock_addon_std::{
    ReadError, read_script_config, read_script_config_files, read_server_properties,
};

const MODULE: &str = "a0000000-0000-4000-8000-000000000001";
const VARS: &str = "426f63cd-dd57-5b19-8d35-d73e1b7b1cc5";

/// The server root of a `config/` fixture of the `server_config` family.
fn fixture(name: &str) -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/server_config")
        .join("script_config")
        .join(name)
}

/// (code, severity, file) of each finding.
fn findings(diagnostics: &Diagnostics) -> Vec<(&'static str, Severity, String)> {
    diagnostics
        .iter()
        .map(|d| {
            let file = d.location.path.as_ref().map(ToString::to_string);
            (d.code.id(), d.severity, file.unwrap_or_default())
        })
        .collect()
}

#[test]
fn a_config_folder_is_read_folder_by_folder() {
    let dir = fixture("module_and_default_variables").join("config");
    let config = read_script_config(&dir).unwrap();
    assert!(config.diagnostics().is_empty());
    assert_eq!(config.default.source, ConfigSource::Default);
    assert_eq!(
        config.default.variables.keys().collect::<Vec<_>>(),
        ["default_only"]
    );
    assert_eq!(config.packs.keys().collect::<Vec<_>>(), [VARS]);
    let pack = &config.packs[VARS];
    assert_eq!(pack.source, ConfigSource::Folder(VARS.to_owned()));
    assert_eq!(pack.variables.keys().collect::<Vec<_>>(), ["own"]);
    assert_eq!(pack.secrets["s"].expose(), "x");
    assert_eq!(
        pack.permissions.allowed_modules,
        ["@minecraft/server", "@minecraft/server-admin"]
    );
}

#[test]
fn the_configuration_read_is_what_the_parser_makes_of_the_files_read() {
    let dir = fixture("module_and_default_variables").join("config");
    let config = read_script_config(&dir).unwrap();
    let files = read_script_config_files(&dir).unwrap();
    assert_eq!(files.folders.len(), 2);
    assert!(files.unreadable.is_empty());
    assert_eq!(ScriptConfig::parse(&files), config);
}

#[test]
fn a_missing_config_folder_is_an_empty_configuration() {
    let config = read_script_config(fixture("no_config_folder").join("config")).unwrap();
    assert_eq!(config, ScriptConfig::default());
    assert!(config.diagnostics().is_empty());
}

#[test]
fn a_config_path_that_is_a_file_is_an_io_error() {
    let path = fixture("file_beside_the_folders").join("config/afile.json");
    match read_script_config(&path) {
        Err(ReadError::Io(error)) => assert_eq!(error.path, path),
        other => panic!("{other:?}"),
    }
}

#[test]
fn files_beside_the_pack_folders_are_not_read() {
    let files =
        read_script_config_files(fixture("file_beside_the_folders").join("config")).unwrap();
    assert_eq!(files.folders.len(), 1);
    assert_eq!(&*files.folders[0].name, "default");
    assert!(files.commands.is_none());
    let config = ScriptConfig::parse(&files);
    assert!(config.diagnostics().is_empty());
    assert!(config.packs.is_empty());
}

#[test]
fn commands_json_at_the_root_is_read() {
    let config = read_script_config(fixture("commands_json").join("config")).unwrap();
    let commands = config.commands.as_ref().unwrap();
    assert_eq!(
        commands.permission_levels["list"],
        CommandPermissionLevel::Internal
    );
}

/// A `commands.json` in a pack's folder (`default/`) is seen and not read.
#[test]
fn commands_json_in_a_pack_folder_is_ignored_with_an_information() {
    let dir = fixture("commands_json_in_default").join("config");
    let files = read_script_config_files(&dir).unwrap();
    assert!(files.commands.is_none());
    assert!(files.folders[0].stray_commands);
    let config = read_script_config(&dir).unwrap();
    assert_eq!(config.commands, None);
    assert_eq!(
        findings(config.diagnostics()),
        [(
            "core/ignored_file",
            Severity::Info,
            "config/default/commands.json".to_owned()
        )]
    );
}

#[test]
fn a_folder_whose_name_is_no_uuid_is_read() {
    let config = read_script_config(fixture("folder_named_no_uuid").join("config")).unwrap();
    assert_eq!(config.packs.keys().collect::<Vec<_>>(), ["not-a-uuid"]);
    assert_eq!(
        findings(config.diagnostics()),
        [(
            "server_config/config_parse_failed_malformed_input",
            Severity::Error,
            "config/not-a-uuid/permissions.json".to_owned()
        )]
    );
}

#[test]
fn an_upper_case_folder_keeps_its_spelling() {
    let config = read_script_config(fixture("upper_case_module_folder").join("config")).unwrap();
    assert_eq!(
        config.packs.keys().collect::<Vec<_>>(),
        [&MODULE.to_uppercase()]
    );
}

/// A copy of fixture `name`'s `config/` in a temporary directory.
fn copy_of(name: &str) -> tempfile::TempDir {
    let from = fixture(name).join("config");
    let to = tempfile::tempdir().unwrap();
    for folder in fs::read_dir(&from).unwrap() {
        let folder = folder.unwrap().path();
        let target = to.path().join(folder.file_name().unwrap());
        fs::create_dir(&target).unwrap();
        for file in fs::read_dir(&folder).unwrap() {
            let file = file.unwrap().path();
            fs::copy(&file, target.join(file.file_name().unwrap())).unwrap();
        }
    }
    to
}

#[test]
fn a_file_that_cannot_be_read_is_an_open_failure_and_the_folder_is_used() {
    // A directory where the file should be cannot be read as a file on any platform.
    let config_dir = copy_of("unreadable_variables");
    fs::create_dir(config_dir.path().join(MODULE).join("variables.json")).unwrap();
    fs::create_dir(config_dir.path().join("commands.json")).unwrap();
    let files = read_script_config_files(config_dir.path()).unwrap();
    assert_eq!(files.unreadable.len(), 2);
    let config = read_script_config(config_dir.path()).unwrap();
    let pack = &config.packs[MODULE];
    assert_eq!(pack.permissions.allowed_modules, ["@minecraft/server"]);
    assert!(pack.variables.is_empty());
    assert_eq!(config.commands, None);
    assert_eq!(
        findings(config.diagnostics()),
        [
            (
                "server_config/config_open_failed",
                Severity::Error,
                format!("config/{MODULE}/variables.json")
            ),
            (
                "server_config/config_open_failed",
                Severity::Error,
                "config/commands.json".to_owned()
            )
        ]
    );
    assert_eq!(
        config.diagnostics().first_error().unwrap().code.to_string(),
        format!("Failed to open file 'config/{MODULE}/variables.json'")
    );
}

#[cfg(unix)]
#[test]
fn a_variables_file_of_mode_000_is_an_open_failure_of_permission_denied() {
    use std::os::unix::fs::PermissionsExt;
    let config_dir = copy_of("unreadable_variables");
    let path = config_dir.path().join(MODULE).join("variables.json");
    fs::write(&path, "{\"v\": 1}").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&path).is_ok() {
        eprintln!("skipped: this user reads a file of mode 000 (root)");
        return;
    }
    let config = read_script_config(config_dir.path()).unwrap();
    assert!(config.packs[MODULE].variables.is_empty());
    let finding = config.diagnostics().first_error().unwrap();
    assert_eq!(finding.code.id(), "server_config/config_open_failed");
    assert_eq!(
        finding.detail.as_deref(),
        Some(&bedrock_addon::diagnostic::DiagnosticDetail::Io(
            std::io::ErrorKind::PermissionDenied
        ))
    );
    assert_eq!(
        finding.code.to_string(),
        format!("Failed to open file 'config/{MODULE}/variables.json'")
    );
    assert_eq!(config.diagnostics().len(), 1);
}

#[test]
fn server_properties_are_read_and_parsed() {
    let path = bedrock_addon_test_support::fixture::of("families/server_config")
        .join("server_properties/scripting_disabled/server.properties");
    let properties = read_server_properties(&path).unwrap();
    assert_eq!(properties.get("enable-script"), Some("false"));
    let mut findings = Diagnostics::default();
    assert!(!properties.script(&mut findings).enable_script);
    assert!(findings.is_empty());
}

#[test]
fn a_missing_server_properties_holds_no_line() {
    let dir = tempfile::tempdir().unwrap();
    let properties = read_server_properties(dir.path().join("server.properties")).unwrap();
    assert!(properties.entries.is_empty());
    let mut findings = Diagnostics::default();
    assert_eq!(
        properties.script(&mut findings),
        ScriptProperties::default()
    );
}

#[test]
fn a_server_properties_path_that_is_a_folder_is_an_io_error() {
    let dir = tempfile::tempdir().unwrap();
    match read_server_properties(dir.path()) {
        Err(ReadError::Io(error)) => assert_eq!(error.path, dir.path()),
        other => panic!("{other:?}"),
    }
}
