//! What the `config/` tests share: a fixture row's `config/` folder read as a driver reads it,
//! the plugins of its `stack.toml`, and the configurations built from texts.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::fs;
use std::path::{Path, PathBuf};

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_script::{
    CatalogEntry, CatalogModule, ModuleCatalog, ScriptContext, ScriptDiscovery, ScriptFiles,
    ScriptModule, ScriptPlugin, ScriptVersion,
};
use bedrock_addon_family_server_config::{
    COMMANDS_FILE, CONFIG_DIR, ConfigFolder, NetModuleConfig, PERMISSIONS_FILE, PluginVerdict,
    SECRETS_FILE, ScriptConfig, ScriptConfigFiles, ServerNet, UnreadableFile, VARIABLES_FILE,
};
use bytes::Bytes;
use uuid::Uuid;

pub use crate::expected::{expected, seen};

/// The module UUID most fixtures use for their pack.
pub const MODULE: &str = "a0000000-0000-4000-8000-000000000001";
/// The module UUID of the variables fixtures.
pub const VARS: &str = "426f63cd-dd57-5b19-8d35-d73e1b7b1cc5";

/// The row whose `variables.json` the server could not open. A file of mode 000 cannot be
/// committed, so [`files`] marks it unreadable as a driver would.
pub const UNREADABLE: &str = "unreadable_variables";

/// The server root of fixture `name`.
pub fn fixture(name: &str) -> PathBuf {
    crate::expected::fixture("script_config", name)
}

/// The names of every `config/` fixture row.
pub fn rows() -> Vec<String> {
    crate::expected::rows("script_config")
}

fn read(path: &Path) -> Option<Bytes> {
    fs::read(path).ok().map(Bytes::from)
}

/// The `config/` folder of fixture `name`, read as a driver reads it.
pub fn files(name: &str) -> ScriptConfigFiles {
    let dir = fixture(name).join(CONFIG_DIR);
    let mut files = ScriptConfigFiles {
        commands: read(&dir.join(COMMANDS_FILE)),
        ..ScriptConfigFiles::default()
    };
    if name == UNREADABLE {
        files.unreadable.push(UnreadableFile {
            folder: Some(MODULE.into()),
            file: VARIABLES_FILE.into(),
            kind: std::io::ErrorKind::PermissionDenied,
        });
    }
    let Ok(entries) = fs::read_dir(&dir) else {
        return files;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if !path.is_dir() {
            continue;
        }
        let mut folder = ConfigFolder::new(path.file_name().unwrap().to_str().unwrap());
        folder.permissions = read(&path.join(PERMISSIONS_FILE));
        folder.variables = read(&path.join(VARIABLES_FILE));
        folder.secrets = read(&path.join(SECRETS_FILE));
        folder.stray_commands = path.join(COMMANDS_FILE).exists();
        files.folders.push(folder);
    }
    files
}

/// The parsed `config/` folder of fixture `name`.
pub fn config(name: &str) -> ScriptConfig {
    ScriptConfig::parse(&files(name))
}

/// A `config/` with one folder `folder` holding `permissions.json` = `text`.
pub fn permissions(folder: &str, text: &str) -> ScriptConfig {
    folders(&[(folder, text)])
}

/// A `config/` whose folders hold the given `permissions.json` texts.
pub fn folders(entries: &[(&str, &str)]) -> ScriptConfig {
    ScriptConfig::parse(&ScriptConfigFiles {
        folders: entries
            .iter()
            .map(|(name, text)| {
                let mut folder = ConfigFolder::new(*name);
                folder.permissions = Some(Bytes::copy_from_slice(text.as_bytes()));
                folder
            })
            .collect(),
        ..ScriptConfigFiles::default()
    })
}

/// A `config/` with a `default` folder holding `variables.json` = `text`.
pub fn variables(text: &str) -> ScriptConfig {
    let mut entry = ConfigFolder::new("default");
    entry.variables = Some(Bytes::copy_from_slice(text.as_bytes()));
    ScriptConfig::parse(&ScriptConfigFiles {
        folders: vec![entry],
        ..ScriptConfigFiles::default()
    })
}

/// A `config/` with a `default` folder holding `secrets.json` = `text`.
pub fn secrets(text: &[u8]) -> ScriptConfig {
    let mut entry = ConfigFolder::new("default");
    entry.secrets = Some(Bytes::copy_from_slice(text));
    ScriptConfig::parse(&ScriptConfigFiles {
        folders: vec![entry],
        ..ScriptConfigFiles::default()
    })
}

/// A `config/` holding `commands.json` = `text`.
pub fn commands(text: &str) -> ScriptConfig {
    ScriptConfig::parse(&ScriptConfigFiles {
        commands: Some(Bytes::copy_from_slice(text.as_bytes())),
        ..ScriptConfigFiles::default()
    })
}

/// A `config/` with the folder of `MODULE` whose server-net entry is `entry`.
pub fn net(entry: &str) -> ScriptConfig {
    permissions(
        MODULE,
        &format!(r#"{{"module_permissions": {{"@minecraft/server-net": {entry}}}}}"#),
    )
}

/// What `@minecraft/server-net` may reach for the script module `MODULE`: the folder of that
/// name, else `default`.
pub fn server_net(config: &ScriptConfig) -> &ServerNet {
    &config
        .for_module(MODULE.parse().unwrap())
        .permissions
        .server_net
}

/// The server-net configuration of the script module `MODULE`, which must have loaded.
pub fn configured(config: &ScriptConfig) -> &NetModuleConfig {
    match server_net(config) {
        ServerNet::Configured(net) => net,
        other => panic!("{other:?}"),
    }
}

/// (code, severity, path below the server-net entry) of each finding of `config`.
pub fn net_findings(config: &ScriptConfig) -> Vec<(String, String, String)> {
    seen(config.diagnostics())
        .into_iter()
        .map(|f| {
            let path = f
                .path
                .strip_prefix("module_permissions/@minecraft~1server-net")
                .unwrap()
                .trim_start_matches('/')
                .to_owned();
            (f.code, f.severity, path)
        })
        .collect()
}

/// The allowed modules of folder `folder`.
pub fn modules(config: &ScriptConfig, folder: &str) -> Vec<String> {
    config.packs[folder].permissions.allowed_modules.clone()
}

/// (code, severity, path) of each finding.
pub fn findings(diagnostics: &Diagnostics) -> Vec<(String, String, String)> {
    seen(diagnostics)
        .into_iter()
        .map(|f| (f.code, f.severity, f.path))
        .collect()
}

/// One finding as (code, severity, path).
pub fn one(code: &str, severity: &str, path: &str) -> (String, String, String) {
    (code.to_owned(), severity.to_owned(), path.to_owned())
}

/// The plugin of a pack called `name` (header `header`) whose script module `module` of
/// `version` depends on `dependencies` (`(module name, optional)`): its format-3 manifest
/// read by the script module's reader and discovered as a stack discovers it, without a
/// permission list, on an engine that serves each named module.
pub fn discovered(
    name: &str,
    version: &str,
    header: Uuid,
    module: Uuid,
    dependencies: &[(String, bool)],
) -> ScriptPlugin {
    let listed: Vec<String> = dependencies
        .iter()
        .map(|(module_name, optional)| {
            format!(
                r#"{{ "module_name": {module_name:?}, "version": "1.0.0", "optional": {optional} }}"#
            )
        })
        .collect();
    let manifest = format!(
        r#"{{
    "format_version": 3,
    "header": {{ "name": {name:?}, "description": "", "uuid": "{header}", "version": "1.0.0",
        "min_engine_version": "1.26.30" }},
    "modules": [{{ "type": "script", "uuid": "{module}", "version": {version:?},
        "entry": "scripts/main.js" }}],
    "dependencies": [{}]
}}"#,
        listed.join(", ")
    );
    let read = ScriptModule::parse(
        &PackPath::from_static("manifest.json"),
        manifest.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap_or_else(|rejected| panic!("{manifest}\n{rejected:?}"));
    let script = read.value().clone().expect("a script module");
    let mut catalog = ModuleCatalog::new();
    for (module_name, _) in dependencies {
        catalog.insert(
            module_name,
            CatalogModule {
                versions: vec![CatalogEntry::new(ScriptVersion::new(1, 0, 0))],
                ..CatalogModule::default()
            },
        );
    }
    // Every gate but the permission list is open: the list is what these tests are about.
    let cx = ScriptContext {
        beta_apis: true,
        editor_world: true,
        allow_internal: true,
        ..ScriptContext::default()
    };
    let found = ScriptDiscovery::new(&catalog).discover(
        &script,
        &ScriptFiles::from_members(["main.js"]),
        &cx,
    );
    found
        .plugin()
        .cloned()
        .unwrap_or_else(|| panic!("{name}: {:?}", found.diagnostics()))
}

/// The plugin of pack `name` (header `b0000000-…-0000000000ff`, version 1.0.0) whose script
/// module `module` depends on `dependencies`.
pub fn plugin(name: &str, module: &str, dependencies: &[(&str, bool)]) -> ScriptPlugin {
    let dependencies: Vec<(String, bool)> = dependencies
        .iter()
        .map(|(module, optional)| ((*module).to_owned(), *optional))
        .collect();
    discovered(
        name,
        "1.0.0",
        "b0000000-0000-4000-8000-0000000000ff".parse().unwrap(),
        module.parse().unwrap(),
        &dependencies,
    )
}

/// The script modules of fixture `name`'s `stack.toml`.
pub fn plugins(name: &str) -> Vec<ScriptPlugin> {
    struct Pack {
        name: String,
        version: String,
        header: Uuid,
        module: Uuid,
        dependencies: Vec<(String, bool)>,
    }
    let mut packs: Vec<Pack> = Vec::new();
    for (table, mut keys) in crate::expected::tables(&fixture(name).join("stack.toml")) {
        match table.as_str() {
            "pack" => packs.push(Pack {
                name: keys.remove("name").unwrap(),
                version: keys.remove("version").unwrap(),
                header: keys["header_uuid"].parse().unwrap(),
                module: keys["script_module_uuid"].parse().unwrap(),
                dependencies: Vec::new(),
            }),
            "dependency" => packs.last_mut().unwrap().dependencies.push((
                keys.remove("module_name").unwrap(),
                keys["optional"] == "true",
            )),
            other => panic!("unknown table {other}"),
        }
    }
    packs
        .iter()
        .map(|pack| {
            discovered(
                &pack.name,
                &pack.version,
                pack.header,
                pack.module,
                &pack.dependencies,
            )
        })
        .collect()
}

/// Whether fixture `name` has a stack to run against its configuration.
pub fn has_stack(name: &str) -> bool {
    fixture(name).join("stack.toml").is_file()
}

/// The configuration of fixture `name` and the verdict of its stack's filter on each pack.
pub fn stack(name: &str) -> (ScriptConfig, Vec<PluginVerdict>) {
    let config = config(name);
    let verdicts = config.filter_stack(&plugins(name));
    (config, verdicts)
}

/// The findings of running the stack of fixture `name` against its configuration: the folders
/// no module uses, then each pack's dependency filter.
pub fn link_findings(name: &str) -> Diagnostics {
    let config = config(name);
    let plugins = plugins(name);
    let mut findings = config.unmatched_folders(&plugins);
    for verdict in config.filter_stack(&plugins) {
        findings.extend(verdict.diagnostics.iter().cloned());
    }
    findings
}
