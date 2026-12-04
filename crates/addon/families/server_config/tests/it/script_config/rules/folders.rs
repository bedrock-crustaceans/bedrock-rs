//! The findings about a folder: a file it could not open, and the files of `default` a pack
//! folder hides.

use bedrock_addon_core::diagnostic::DiagnosticDetail;
use bedrock_addon_family_server_config::{
    ConfigFolder, ScriptConfig, ScriptConfigFiles, UnreadableFile,
};
use bytes::Bytes;

use crate::script_config::common::{MODULE, seen};

#[test]
fn an_unreadable_permissions_file_is_named_in_its_finding() {
    // The game prints the path of the sibling `variables.json` for it; we name the file.
    let files = ScriptConfigFiles {
        folders: vec![ConfigFolder::new(MODULE)],
        unreadable: vec![UnreadableFile::new(
            Some(MODULE),
            "permissions.json",
            std::io::ErrorKind::PermissionDenied,
        )],
        ..ScriptConfigFiles::default()
    };
    let config = ScriptConfig::parse(&files);
    let finding = config.diagnostics().first_error().unwrap();
    assert_eq!(finding.code.id(), "server_config/config_open_failed");
    assert_eq!(
        finding.detail.as_deref(),
        Some(&DiagnosticDetail::Io(std::io::ErrorKind::PermissionDenied))
    );
    assert_eq!(
        finding.code.to_string(),
        format!("Failed to open file 'config/{MODULE}/permissions.json'")
    );
}

#[test]
fn a_module_folder_that_lacks_a_file_default_has_is_an_information() {
    // The server has no line for it; the folder stands for the module whatever it lacks, so
    // we point it out.
    let shadows = |config: &ScriptConfig| -> Vec<String> {
        seen(config.diagnostics())
            .into_iter()
            .filter(|f| f.code == "core/pack_config_shadows_default")
            .inspect(|f| assert_eq!(f.severity, "info"))
            .map(|f| f.file)
            .collect()
    };
    let folder =
        |name: &str, permissions: Option<&str>, variables: Option<&str>, secrets: Option<&str>| {
            let mut folder = ConfigFolder::new(name);
            let bytes = |text: &str| Bytes::copy_from_slice(text.as_bytes());
            folder.permissions = permissions.map(bytes);
            folder.variables = variables.map(bytes);
            folder.secrets = secrets.map(bytes);
            folder
        };
    let full = folder(
        "default",
        Some(r#"{"allowed_modules": ["@minecraft/server"]}"#),
        Some(r#"{"v": 1}"#),
        Some(r#"{"s": "x"}"#),
    );
    let parse = |folders: Vec<ConfigFolder>| {
        ScriptConfig::parse(&ScriptConfigFiles {
            folders,
            ..ScriptConfigFiles::default()
        })
    };
    // Each file the folder lacks and `default` has.
    let config = parse(vec![full.clone(), folder(MODULE, None, None, None)]);
    assert_eq!(
        shadows(&config),
        ["permissions.json", "variables.json", "secrets.json"]
            .map(|file| format!("config/{MODULE}/{file}"))
    );
    // A `permissions.json` without `allowed_modules` lacks the list too.
    let config = parse(vec![
        full.clone(),
        folder(MODULE, Some("{}"), Some("{}"), Some("{}")),
    ]);
    assert_eq!(
        shadows(&config),
        [format!("config/{MODULE}/permissions.json")]
    );
    // An empty list was written on purpose.
    let config = parse(vec![
        full.clone(),
        folder(
            MODULE,
            Some(r#"{"allowed_modules": []}"#),
            Some("{}"),
            Some("{}"),
        ),
    ]);
    assert!(shadows(&config).is_empty());
    // Nothing to hide: `default` has nothing.
    let config = parse(vec![folder(MODULE, None, None, None)]);
    assert!(shadows(&config).is_empty());
    let config = parse(vec![
        folder("default", Some("{}"), Some("{}"), Some("{}")),
        folder(MODULE, None, None, None),
    ]);
    assert!(shadows(&config).is_empty());
    // A folder no module can ever use hides nothing.
    let config = parse(vec![
        full.clone(),
        folder("not-a-uuid", None, None, None),
        folder(&MODULE.to_uppercase(), None, None, None),
    ]);
    assert!(shadows(&config).is_empty());
    // A file that was refused has its own error.
    let config = parse(vec![
        full,
        folder(MODULE, Some("{ broken"), Some("{}"), Some("{}")),
    ]);
    assert!(shadows(&config).is_empty());
}
