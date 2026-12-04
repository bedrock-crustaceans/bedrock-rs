//! The script configuration of the game's own server install: its `config/` folder and its
//! `server.properties`, read from disk.
//!
//! Run with `BEDROCK_ADDON_CORPUS=<corpus> cargo nextest run -p bedrock_addon_std
//! smoke::script_config::`; without the variable every test skips.

use bedrock_addon::families::script::{
    CatalogEntry, CatalogModule, ModuleCatalog, ScriptContext, ScriptDiscovery, ScriptFiles,
    ScriptModule, ScriptPlugin, ScriptVersion,
};
use bedrock_addon::families::server_config::{ScriptProperties, ServerNet};
use bedrock_addon_std::{read_script_config, read_script_config_files, read_server_properties};

use crate::common::game_files;

const MODULE: &str = "a0000000-0000-4000-8000-000000000001";

/// The plugin of a pack `probe` whose script module depends on `module`: its manifest read
/// by the script module's reader and discovered without a permission list, on an engine
/// that serves the module.
fn plugin(module: &str) -> ScriptPlugin {
    let manifest = format!(
        r#"{{
    "format_version": 2,
    "header": {{ "name": "probe", "description": "",
        "uuid": "b0000000-0000-4000-8000-000000000001", "version": [1, 0, 0],
        "min_engine_version": [1, 21, 0] }},
    "modules": [{{ "type": "script", "uuid": "{MODULE}", "version": [1, 0, 0],
        "entry": "scripts/main.js" }}],
    "dependencies": [{{ "module_name": "{module}", "version": "1.0.0" }}]
}}"#
    );
    let read = ScriptModule::parse(
        &bedrock_addon::storage::PackPath::from_static("manifest.json"),
        manifest.as_bytes(),
        &bedrock_addon::load::LoadContext::detached(),
    )
    .expect("a manifest");
    let script = read.value().clone().expect("a script module");
    let mut catalog = ModuleCatalog::new();
    catalog.insert(
        module,
        CatalogModule {
            versions: vec![CatalogEntry::new(ScriptVersion::new(1, 0, 0))],
            ..CatalogModule::default()
        },
    );
    ScriptDiscovery::new(&catalog)
        .discover(
            &script,
            &ScriptFiles::from_members(["main.js"]),
            &ScriptContext::default(),
        )
        .plugin()
        .cloned()
        .expect("the plugin")
}

/// The server install: its `config/` folder and its `server.properties` read with zero
/// errors, and in fact without a finding.
#[test]
fn the_server_install_s_config_and_properties_read_without_a_finding() {
    let Some(server) = game_files::source("bds-1.26.36.1") else {
        game_files::skipped("bds-1.26.36.1");
        return;
    };
    let files = read_script_config_files(server.join("config")).unwrap();
    let config = read_script_config(server.join("config")).unwrap();
    let properties = read_server_properties(server.join("server.properties")).unwrap();
    let mut property_findings = properties.diagnostics().clone();
    let script = properties.script(&mut property_findings);
    println!(
        "smoke script_config: server install config/: {} folder(s), {} file(s), commands.json {}, {} allowed module(s), {} finding(s); server.properties: {} applied line(s), {} finding(s)",
        files.folders.len(),
        files
            .folders
            .iter()
            .map(|f| usize::from(f.permissions.is_some())
                + usize::from(f.variables.is_some())
                + usize::from(f.secrets.is_some()))
            .sum::<usize>(),
        if files.commands.is_some() {
            "present"
        } else {
            "absent"
        },
        config.default.permissions.allowed_modules.len(),
        config.diagnostics().len(),
        properties.entries.len(),
        property_findings.len(),
    );
    // Exact counts: one folder (`default`) with one file, six allowed modules, 40 lines.
    assert_eq!(files.folders.len(), 1);
    assert!(files.unreadable.is_empty());
    assert!(files.commands.is_none());
    assert!(
        config.diagnostics().is_empty(),
        "{:?}",
        config.diagnostics()
    );
    assert!(config.packs.is_empty());
    assert_eq!(config.commands, None);
    assert_eq!(
        config.default.permissions.allowed_modules,
        [
            "@minecraft/server-gametest",
            "@minecraft/server",
            "@minecraft/server-ui",
            "@minecraft/server-admin",
            "@minecraft/server-editor",
            "@minecraft/debug-utilities"
        ]
    );
    assert_eq!(
        config.default.permissions.server_net,
        ServerNet::Unrestricted
    );
    assert!(config.default.variables.is_empty());
    assert!(config.default.secrets.is_empty());
    assert!(property_findings.is_empty(), "{property_findings:?}");
    assert_eq!(properties.entries.len(), 40);
    assert_eq!(script, ScriptProperties::default());
}

/// What the shipped configuration means for a pack: `@minecraft/server` runs, server-net does
/// not.
#[test]
fn the_server_install_s_configuration_runs_a_server_plugin_and_no_server_net_one() {
    let Some(server) = game_files::source("bds-1.26.36.1") else {
        game_files::skipped("bds-1.26.36.1");
        return;
    };
    let config = read_script_config(server.join("config")).unwrap();
    assert!(config.filter(&plugin("@minecraft/server")).runs);
    assert!(!config.filter(&plugin("@minecraft/server-net")).runs);
    assert!(
        config
            .unmatched_folders(&[plugin("@minecraft/server")])
            .is_empty()
    );
}
