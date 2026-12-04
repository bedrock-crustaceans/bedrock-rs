//! The script module's discovery under the permission list a server configuration gives it:
//! the script module's own folder when the server has one, else `default` (the effective list
//! of `ScriptConfig::for_module`), handed to the discovery as its gate.

use bedrock_addon::families::script::{ModuleCatalog, ScriptContext, ScriptDiscovery};
use bedrock_addon::families::server_config::{ConfigFolder, ScriptConfig, ScriptConfigFiles};

use crate::script_module::common::{Brief, JS, brief, legacy, main_js, module, row};

/// A permission list that allows the server alone.
const SERVER_ONLY: &str = r#"{"allowed_modules": ["@minecraft/server"]}"#;
/// A permission list that allows the server and server-ui.
const BOTH: &str = r#"{"allowed_modules": ["@minecraft/server", "@minecraft/server-ui"]}"#;

/// A pack whose script module depends on server-ui and the server.
fn ui_and_server() -> String {
    legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server-ui", "version": "2.0.0" },
           { "module_name": "@minecraft/server", "version": "2.0.0" }"#,
    )
}

/// A configuration folder `name` with the `permissions.json` text `permissions`.
fn folder(name: &str, permissions: &str) -> ConfigFolder {
    let mut folder = ConfigFolder::new(name);
    folder.permissions = Some(bytes::Bytes::copy_from_slice(permissions.as_bytes()));
    folder
}

/// The name of the configuration folder of the script module of [`ui_and_server`].
fn own_folder() -> String {
    module(&ui_and_server()).module_uuid.to_string()
}

/// The findings of discovering [`ui_and_server`] under the configuration of `folders`, and
/// whether its script runs.
fn discovered_under(folders: Vec<ConfigFolder>) -> (Vec<Brief>, bool) {
    let script = module(&ui_and_server());
    let config = ScriptConfig::parse(&ScriptConfigFiles {
        folders,
        ..ScriptConfigFiles::default()
    });
    let cx = config.context(ScriptContext::default(), script.module_uuid);
    let found = ScriptDiscovery::new(&ModuleCatalog::shipped()).discover(&script, &main_js(), &cx);
    (brief(found.diagnostics()), found.plugin().is_some())
}

/// What a list that allows the server alone makes of [`ui_and_server`].
fn server_ui_refused() -> (Vec<Brief>, bool) {
    (
        vec![row(
            "script/plugin_module_not_configured",
            "error",
            "dependencies/0",
        )],
        false,
    )
}

#[test]
fn a_default_list_without_a_dependency_s_module_refuses_the_script() {
    assert_eq!(
        discovered_under(vec![folder("default", SERVER_ONLY)]),
        server_ui_refused()
    );
}

#[test]
fn a_default_list_with_every_dependency_s_module_lets_the_script_run() {
    assert_eq!(
        discovered_under(vec![folder("default", BOTH)]),
        (Vec::new(), true)
    );
}

#[test]
fn the_module_s_own_folder_stands_in_for_default_either_way_round() {
    let own = own_folder();
    assert_eq!(
        discovered_under(vec![folder("default", SERVER_ONLY), folder(&own, BOTH)]),
        (Vec::new(), true)
    );
    assert_eq!(
        discovered_under(vec![folder("default", BOTH), folder(&own, SERVER_ONLY)]),
        server_ui_refused()
    );
}

/// No configuration at all is an empty `default`: every module is refused.
#[test]
fn without_a_configuration_every_module_is_refused() {
    assert_eq!(
        discovered_under(Vec::new()),
        (
            vec![
                row(
                    "script/plugin_module_not_configured",
                    "error",
                    "dependencies/0",
                ),
                row(
                    "script/plugin_module_not_configured",
                    "error",
                    "dependencies/1",
                ),
            ],
            false
        )
    );
}
