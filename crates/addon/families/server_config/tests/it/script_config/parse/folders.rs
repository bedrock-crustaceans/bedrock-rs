//! The folders of `config/` and the files a driver could not open.

use bedrock_addon_core::diagnostic::DiagnosticDetail;
use bedrock_addon_family_server_config::{
    ConfigFolder, ScriptConfig, ScriptConfigFiles, UnreadableFile,
};
use bytes::Bytes;

use crate::script_config::common::{MODULE, UNREADABLE, config, modules, seen};

#[test]
fn an_unreadable_file_is_a_read_error_and_the_folder_s_other_files_are_used() {
    // The file exists and cannot be opened (mode 000 on the server); the other files of the
    // folder are used.
    let config = config(UNREADABLE);
    assert!(config.packs[MODULE].variables.is_empty());
    assert_eq!(modules(&config, MODULE), ["@minecraft/server"]);
    let finding = config.diagnostics().first_error().unwrap();
    assert_eq!(finding.code.id(), "server_config/config_open_failed");
    assert_eq!(
        finding.detail.as_deref(),
        Some(&DiagnosticDetail::Io(std::io::ErrorKind::PermissionDenied))
    );
}

#[test]
fn an_unreadable_file_built_with_new_holds_what_it_was_given() {
    let unreadable = UnreadableFile::new(
        Some(MODULE),
        "permissions.json",
        std::io::ErrorKind::PermissionDenied,
    );
    assert_eq!(
        unreadable,
        UnreadableFile {
            folder: Some(MODULE.into()),
            file: "permissions.json".into(),
            kind: std::io::ErrorKind::PermissionDenied,
        }
    );
}

#[test]
fn folders_are_read_in_name_order_whatever_the_listing_order() {
    let folder = |name: &str| {
        let mut entry = ConfigFolder::new(name);
        entry.permissions = Some(Bytes::from_static(b"{ broken"));
        entry
    };
    let listing = |names: &[&str]| {
        ScriptConfig::parse(&ScriptConfigFiles {
            folders: names.iter().map(|name| folder(name)).collect(),
            ..ScriptConfigFiles::default()
        })
    };
    let one = listing(&["b", "default", "a"]);
    let other = listing(&["default", "a", "b"]);
    assert_eq!(one, other);
    assert_eq!(one.packs.keys().collect::<Vec<_>>(), ["a", "b"]);
    let files: Vec<String> = seen(one.diagnostics())
        .into_iter()
        .map(|finding| finding.file)
        .collect();
    assert_eq!(
        files,
        [
            "config/a/permissions.json",
            "config/b/permissions.json",
            "config/default/permissions.json"
        ]
    );
}
