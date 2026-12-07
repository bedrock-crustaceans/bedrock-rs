//! The configuration against the script modules of a stack: which folder a module uses, the
//! dependency filter, and the folders no module uses.

use bedrock_addon_core::diagnostic::DiagnosticDetail;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes::{
    NET_CONFIG_REJECTED, UNMATCHED_CONFIG_FOLDER, UNMATCHED_CONFIG_FOLDER_EXPECTED,
};
use bedrock_addon_family_script::{ScriptModuleRef, ScriptPlugin};
use bedrock_addon_family_server_config::{
    ConfigSource, PackPermissions, PluginVerdict, ScriptConfig,
};
use uuid::Uuid;

use crate::script_config::common::{
    MODULE, VARS, config, expected, fixture, folders, has_stack, link_findings, plugin, plugins,
    rows, seen, stack,
};

fn uuid(text: &str) -> Uuid {
    text.parse().unwrap()
}

const SERVER_ONLY: &str = r#"{"allowed_modules": ["@minecraft/server"]}"#;
const UI_ONLY: &str = r#"{"allowed_modules": ["@minecraft/server-ui"]}"#;

// ---- every fixture with a stack ----

#[test]
fn each_stack_fixture_gives_the_link_findings_its_expected_toml_lists() {
    for name in rows().into_iter().filter(|name| has_stack(name)) {
        assert_eq!(
            seen(&link_findings(&name)),
            expected(&fixture(&name), &["link"]),
            "{name}: the findings differ from expected.toml"
        );
    }
}

#[test]
fn filtering_a_stack_gives_each_plugin_the_verdict_it_gets_alone() {
    for name in rows().into_iter().filter(|name| has_stack(name)) {
        let config = config(&name);
        let plugins = plugins(&name);
        let single: Vec<PluginVerdict> = plugins.iter().map(|p| config.filter(p)).collect();
        assert_eq!(config.filter_stack(&plugins), single, "{name}");
    }
}

// ---- lookup and precedence ----

#[test]
fn the_default_folder_refuses_a_module_it_does_not_list() {
    let (config, verdicts) = stack("default_folder_only");
    assert!(!verdicts[0].runs);
    assert!(verdicts[0].dropped.is_empty());
    let finding = verdicts[0].diagnostics.first_error().unwrap();
    assert_eq!(
        finding.code.id(),
        "server_config/plugin_module_not_configured"
    );
    assert_eq!(
        config.for_module(uuid(MODULE)).source,
        ConfigSource::Default
    );
}

#[test]
fn a_module_s_own_folder_is_used_instead_of_default() {
    let (config, verdicts) = stack("module_folder");
    assert!(verdicts[0].runs);
    assert!(verdicts[0].diagnostics.is_empty());
    let used = config.for_module(uuid(MODULE));
    assert_eq!(used.source, ConfigSource::Folder(MODULE.to_owned()));
    assert_eq!(
        used.permissions.allowed_modules,
        ["@minecraft/server", "@minecraft/server-net"]
    );
}

#[test]
fn a_folder_named_for_the_header_uuid_is_never_used() {
    // Only script modules are looked up, not the header's UUID.
    let (config, verdicts) = stack("header_uuid_folder");
    assert!(!verdicts[0].runs);
    assert_eq!(
        config.for_module(uuid(MODULE)).source,
        ConfigSource::Default
    );
}

#[test]
fn a_module_folder_without_permissions_allows_nothing() {
    let (config, verdicts) = stack("module_folder_without_permissions");
    assert!(!verdicts[0].runs);
    let used = config.for_module(uuid(MODULE));
    assert!(used.permissions.allowed_modules.is_empty());
    assert_eq!(used.variables.len(), 1);
}

#[test]
fn a_module_folder_s_variables_are_not_merged_with_default_s() {
    let (config, verdicts) = stack("module_and_default_variables");
    assert!(verdicts.iter().all(|verdict| verdict.runs));
    let own = config.for_module(uuid(VARS));
    assert_eq!(own.variables.keys().collect::<Vec<_>>(), ["own"]);
    assert_eq!(own.secrets.keys().collect::<Vec<_>>(), ["s"]);
    let other = config.for_module(uuid("a0000000-0000-4000-8000-000000000002"));
    assert_eq!(other.variables.keys().collect::<Vec<_>>(), ["default_only"]);
    assert!(other.secrets.is_empty());
}

#[test]
fn a_module_folder_in_upper_case_is_never_used() {
    let (config, verdicts) = stack("upper_case_module_folder");
    assert!(!verdicts[0].runs);
    assert_eq!(
        config.for_module(uuid(MODULE)).source,
        ConfigSource::Default
    );
    assert!(config.packs.contains_key(&MODULE.to_uppercase()));
}

#[test]
fn no_default_folder_refuses_every_dependency() {
    let (config, verdicts) = stack("no_default_folder");
    assert!(!verdicts[0].runs);
    assert_eq!(config, ScriptConfig::default());
}

#[test]
fn no_config_folder_refuses_every_dependency() {
    let (config, verdicts) = stack("no_config_folder");
    assert!(!verdicts[0].runs);
    assert_eq!(config, ScriptConfig::default());
}

#[test]
fn a_plugin_without_dependencies_runs_without_any_configuration() {
    let verdict = ScriptConfig::default().filter(&plugin("bare", MODULE, &[]));
    assert!(verdict.runs);
    assert!(verdict.diagnostics.is_empty());
}

#[test]
fn a_plugin_built_by_hand_is_filtered_as_the_discovered_one() {
    // The filter's input can be built by hand, without a manifest and a discovery: the plugin
    // a host already knows (its pack, its module, what it depends on).
    use bedrock_addon_family_script::{ResolvedDependency, ScriptVersion};
    let header = uuid("b0000000-0000-4000-8000-0000000000ff");
    let mut built = ScriptPlugin::new("p", header, uuid(MODULE), ScriptVersion::new(1, 0, 0));
    // Without a dependency it runs under any configuration, as a discovered one does.
    assert!(ScriptConfig::default().filter(&built).runs);
    // With the dependencies a discovery would have kept, the verdicts are the discovered
    // plugin's: one required module the folder does not allow, one optional.
    let mut optional = ResolvedDependency::new("@minecraft/server-ui", ScriptVersion::new(1, 0, 0));
    optional.optional = true;
    built.dependencies = vec![
        ResolvedDependency::new("@minecraft/server", ScriptVersion::new(1, 0, 0)),
        ResolvedDependency::new("@minecraft/server-net", ScriptVersion::new(1, 0, 0)),
        optional,
    ];
    let discovered = plugin(
        "p",
        MODULE,
        &[
            ("@minecraft/server", false),
            ("@minecraft/server-net", false),
            ("@minecraft/server-ui", true),
        ],
    );
    assert_eq!(built.name, discovered.name);
    let config = folders(&[("default", SERVER_ONLY)]);
    let verdict = config.filter(&built);
    assert!(!verdict.runs);
    assert_eq!(verdict.dropped, ["@minecraft/server-ui"]);
    assert_eq!(verdict, config.filter(&discovered));
    assert_eq!(config.filter_stack([&built]), [verdict]);
    // The hand-built plugin answers for its folders too.
    let own = folders(&[("default", SERVER_ONLY), (MODULE, SERVER_ONLY)]);
    assert!(own.unmatched_folders([&built]).is_empty());
}

#[test]
fn a_folder_named_no_uuid_is_read_and_never_used() {
    let (config, verdicts) = stack("folder_named_no_uuid");
    assert!(verdicts[0].runs);
    assert!(config.packs.contains_key("not-a-uuid"));
}

#[test]
fn a_file_beside_the_folders_is_ignored() {
    let (config, verdicts) = stack("file_beside_the_folders");
    assert!(verdicts[0].runs);
    assert!(config.packs.is_empty());
}

#[test]
fn a_folder_whose_permissions_are_refused_never_falls_back_to_default() {
    // The folder stands for the module, whatever its files are worth.
    let config = folders(&[("default", SERVER_ONLY), (MODULE, "{ broken")]);
    let verdict = config.filter(&plugin("p", MODULE, &[("@minecraft/server", false)]));
    assert!(!verdict.runs);
    // With a third folder for another module, each module still has only its own.
    let other = "a0000000-0000-4000-8000-000000000002";
    let config = folders(&[
        ("default", SERVER_ONLY),
        (MODULE, "{ broken"),
        (other, UI_ONLY),
    ]);
    assert!(
        !config
            .filter(&plugin("p", MODULE, &[("@minecraft/server", false)]))
            .runs
    );
    assert!(
        !config
            .filter(&plugin("q", other, &[("@minecraft/server", false)]))
            .runs
    );
    assert!(
        config
            .filter(&plugin("q", other, &[("@minecraft/server-ui", false)]))
            .runs
    );
    let third = "a0000000-0000-4000-8000-000000000003";
    assert!(
        config
            .filter(&plugin("r", third, &[("@minecraft/server", false)]))
            .runs
    );
}

// ---- the dependency filter ----

#[test]
fn a_wildcard_allows_every_dependency() {
    let (config, verdicts) = stack("wildcard");
    assert!(verdicts[0].runs);
    assert!(
        config
            .default
            .permissions
            .is_module_allowed("@anything/at-all")
    );
}

#[test]
fn the_module_match_is_exact() {
    let permissions = PackPermissions {
        allowed_modules: vec!["@minecraft/server".to_owned()],
        ..PackPermissions::default()
    };
    assert!(permissions.is_module_allowed("@minecraft/server"));
    for other in [
        "@minecraft/server-net",
        "@Minecraft/Server",
        "@minecraft/server@2.0.0",
        "@minecraft/serve",
        "",
        "*",
    ] {
        assert!(!permissions.is_module_allowed(other), "{other}");
    }
    assert!(!PackPermissions::default().is_module_allowed("@minecraft/server"));
}

#[test]
fn a_module_name_with_a_version_suffix_matches_nothing() {
    let (_, verdicts) = stack("module_with_version_suffix");
    assert!(!verdicts[0].runs);
}

#[test]
fn a_module_name_in_upper_case_matches_nothing() {
    let (_, verdicts) = stack("module_in_upper_case");
    assert!(!verdicts[0].runs);
}

#[test]
fn allowed_modules_that_is_a_string_refuses_the_plugin() {
    let (_, verdicts) = stack("allowed_modules_a_string");
    assert!(!verdicts[0].runs);
}

#[test]
fn allowed_modules_with_mixed_elements_allows_the_strings() {
    let (_, verdicts) = stack("allowed_modules_mixed_elements");
    assert!(verdicts[0].runs);
}

#[test]
fn an_optional_dependency_not_allowed_is_dropped_and_the_plugin_runs() {
    let (_, verdicts) = stack("optional_dependency_not_allowed");
    assert!(verdicts[0].runs);
    assert_eq!(verdicts[0].dropped, ["@minecraft/server-net"]);
}

#[test]
fn each_dependency_the_folder_does_not_allow_has_its_own_finding() {
    let config = folders(&[("default", SERVER_ONLY)]);
    let verdict = config.filter(&plugin(
        "many",
        MODULE,
        &[
            ("@minecraft/server-ui", true),
            ("@minecraft/server", false),
            ("@minecraft/server-net", false),
            ("@minecraft/server-admin", true),
            ("@minecraft/common", false),
        ],
    ));
    assert!(!verdict.runs);
    assert_eq!(
        verdict.dropped,
        ["@minecraft/server-ui", "@minecraft/server-admin"]
    );
    let texts: Vec<(String, String, String)> = seen(&verdict.diagnostics)
        .into_iter()
        .map(|f| (f.code, f.severity, f.text.unwrap()))
        .collect();
    let refused = |module: &str| {
        (
            "server_config/plugin_module_not_configured".to_owned(),
            "error".to_owned(),
            format!(
                "Plugin [many - 1.0.0] - requesting dependency on module [{module}] but it is not configured to use it."
            ),
        )
    };
    let dropped = (
        "core/dropped_field".to_owned(),
        "info".to_owned(),
        "field dropped".to_owned(),
    );
    assert_eq!(
        texts,
        [
            dropped.clone(),
            refused("@minecraft/server-net"),
            dropped,
            refused("@minecraft/common")
        ]
    );
}

#[test]
fn a_permissions_file_that_gives_no_list_refuses_the_plugin() {
    // The folder's own file stands for the module, and gives no list.
    for name in [
        "permissions_syntax_error",
        "permissions_empty",
        "roots_that_are_no_objects",
        "permissions_null_root",
    ] {
        let (_, verdicts) = stack(name);
        assert!(!verdicts[0].runs, "{name}");
    }
}

#[test]
fn a_permissions_file_the_reader_accepts_lets_the_plugin_run() {
    for name in [
        "permissions_with_comments",
        "permissions_trailing_comma",
        "permissions_with_bom",
        "permissions_text_after_the_root",
        "permissions_unknown_member",
    ] {
        let (_, verdicts) = stack(name);
        assert!(verdicts[0].runs, "{name}");
    }
}

#[test]
fn the_shipped_default_folder_refuses_the_modules_it_does_not_list() {
    let (_, verdicts) = stack("shipped_default_unlisted_modules");
    assert_eq!(verdicts.len(), 3);
    assert!(verdicts.iter().all(|verdict| !verdict.runs));
}

#[test]
fn a_world_a_client_hosts_allows_every_module() {
    let config = ScriptConfig::client_hosted();
    assert_eq!(config.default.permissions.allowed_modules, ["*"]);
    assert!(config.packs.is_empty());
    let verdict = config.filter(&plugin("p", MODULE, &[("@minecraft/server-net", false)]));
    assert!(verdict.runs);
}

// ---- the folders nothing uses ----

const HEADER: &str = "b0000000-0000-4000-8000-0000000000ff";
const STRANGER: &str = "c0000000-0000-4000-8000-000000000009";

/// `default`, the folder of module [`MODULE`], and one folder of each kind no module uses: the
/// header's UUID in either case, the module's UUID without dashes and in braces, another UUID,
/// and a name that is no UUID.
fn every_kind_of_folder() -> ScriptConfig {
    folders(&[
        ("default", SERVER_ONLY),
        (MODULE, SERVER_ONLY),
        (HEADER, SERVER_ONLY),
        (&HEADER.to_uppercase(), SERVER_ONLY),
        (&MODULE.replace('-', ""), SERVER_ONLY),
        (&format!("{{{MODULE}}}"), SERVER_ONLY),
        (STRANGER, SERVER_ONLY),
        ("notes", SERVER_ONLY),
    ])
}

#[test]
fn each_kind_of_folder_no_module_uses_is_an_information() {
    let header = HEADER;
    let simple = MODULE.replace('-', "");
    let braced = format!("{{{MODULE}}}");
    let stranger = STRANGER;
    let config = every_kind_of_folder();
    let plugins = [plugin("p", MODULE, &[])];
    let found: Vec<(String, String, Option<Uuid>)> = config
        .unmatched_folders(&plugins)
        .iter()
        .map(|d| {
            let folder = d
                .code
                .args_of(&UNMATCHED_CONFIG_FOLDER)
                .or_else(|| d.code.args_of(&UNMATCHED_CONFIG_FOLDER_EXPECTED))
                .unwrap_or_else(|| panic!("{:?}", d.code))[0]
                .clone();
            let expected = match d.detail.as_deref() {
                Some(DiagnosticDetail::Uuid(uuid)) => Some(*uuid),
                _ => None,
            };
            (folder, d.severity.to_string(), expected)
        })
        .collect();
    let module = Some(uuid(MODULE));
    // Every unmatched folder is an information of ours: the server has no line for a folder
    // it does not use; the module's folder is named where it is known.
    let near = |folder: &str| (folder.to_owned(), "info".to_owned(), module);
    let info = |folder: &str| (folder.to_owned(), "info".to_owned(), None);
    // In folder order (sorted by name); `default` and the module's own folder are used.
    let mut expected = vec![
        near(&header.to_uppercase()),
        near(&simple),
        near(header),
        info(stranger),
        info("notes"),
        near(&braced),
    ];
    expected.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(found, expected);
}

#[test]
fn without_a_plugin_every_folder_but_default_is_unmatched() {
    let alone = every_kind_of_folder().unmatched_folders(&[]);
    assert_eq!(alone.len(), 7);
    assert_eq!(alone.max_severity(), Some(Severity::Info));
}

/// The server loads an entry when a pack asks for it and names that pack in the error: a
/// rejected entry of `default` is told once for each script module that falls back to it, and
/// not for a module that has a folder of its own.
#[test]
fn a_rejected_default_entry_is_told_for_each_module_that_falls_back_to_it() {
    const FIRST: &str = "a0000000-0000-4000-8000-0000000000a1";
    const SECOND: &str = "a0000000-0000-4000-8000-0000000000a2";
    const REJECTED: &str = r#"{"module_permissions": {"@minecraft/server-net": {"bogus_key": 1}}}"#;
    let config = folders(&[("default", REJECTED), (MODULE, SERVER_ONLY)]);
    // The error is the pack's, so reading the folder tells nothing of it.
    assert!(
        config.diagnostics().is_empty(),
        "{:?}",
        config.diagnostics()
    );
    let modules = [FIRST, MODULE, SECOND].map(|module| ScriptModuleRef {
        pack_uuid: uuid(HEADER),
        module_uuid: uuid(module),
    });
    let told: Vec<(Vec<String>, String, String)> = config
        .default_rejections(modules)
        .iter()
        .map(|d| {
            let args = d.code.args_of(&NET_CONFIG_REJECTED).expect("a rejection");
            (
                args[..2].to_vec(),
                d.location.path.as_ref().unwrap().to_string(),
                d.location.json_path.to_string(),
            )
        })
        .collect();
    let at = |module: &str| {
        (
            vec!["@minecraft/server-net".to_owned(), module.to_owned()],
            "config/default/permissions.json".to_owned(),
            "module_permissions/@minecraft~1server-net".to_owned(),
        )
    };
    assert_eq!(told, [at(FIRST), at(SECOND)]);
}
