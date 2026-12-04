//! Stage 2, discovery: whether a pack's script module makes a plugin, and the findings on
//! the way (the language, the entry and its main file, the gates on each dependency, the
//! permission list). The fixture rows first, then the manifests written inline.

use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_script::{ScriptContext, ScriptDiscovery, ScriptFiles, ScriptRuntime};

use crate::script_module::common::{
    JS, SERVER_UI_UUID, SERVER_UUID, bds_catalog, brief, check, comprehensive, discover,
    discover_with, legacy, listed, main_js, module, row,
};

#[test]
fn a_second_script_module_is_skipped_with_a_warning() {
    check("two_script_modules");
}

#[test]
fn a_module_without_a_language_runs_as_javascript() {
    check("language_cases/absent");
}

#[test]
fn an_empty_language_runs_as_javascript() {
    check("language_cases/empty");
}

#[test]
fn the_language_in_upper_case_runs_as_javascript() {
    check("language_cases/upper");
}

#[test]
fn the_language_in_mixed_case_runs_as_javascript() {
    check("language_cases/mixed");
}

#[test]
fn typescript_is_an_unsupported_runtime() {
    check("language_bad/typescript");
}

#[test]
fn js_is_an_unsupported_runtime() {
    check("language_bad/js");
}

#[test]
fn java_script_with_a_space_is_an_unsupported_runtime() {
    check("language_bad/java_script");
}

#[test]
fn an_entry_ending_in_ts_is_not_supported() {
    check("entry_extension/ts");
}

#[test]
fn an_entry_ending_in_upper_case_js_is_not_supported() {
    check("entry_extension/upper_js");
}

#[test]
fn an_entry_ending_in_mjs_is_not_supported() {
    check("entry_extension/mjs");
}

#[test]
fn a_legacy_module_without_an_entry_misses_a_required_field() {
    check("entry_extension/absent");
}

#[test]
fn a_v3_module_without_an_entry_misses_a_required_field() {
    check("entry_extension/absent_v3");
}

#[test]
fn an_entry_whose_file_is_missing_disables_the_script() {
    check("entry_missing_file");
}

#[test]
fn an_entry_without_the_scripts_root_names_the_file_below_it() {
    check("entry_without_root");
}

#[test]
fn an_entry_without_the_scripts_root_is_not_the_file_at_the_pack_root() {
    check("entry_root_only");
}

#[test]
fn the_beta_selector_needs_the_beta_apis() {
    check("beta_selector/off");
}

#[test]
fn the_beta_selector_of_a_v3_pack_needs_the_beta_apis() {
    check("beta_selector/off_v3");
}

#[test]
fn with_the_beta_apis_the_beta_selector_resolves_to_the_newest_beta() {
    check("beta_selector/on");
}

#[test]
fn with_the_beta_apis_an_explicit_beta_resolves() {
    check("beta_selector/on_explicit");
}

#[test]
fn an_unshipped_beta_meets_the_beta_apis_gate_first() {
    check("beta_explicit_unshipped/minor_8_off");
}

#[test]
fn an_unshipped_beta_of_minor_0_meets_the_beta_apis_gate_first() {
    check("beta_explicit_unshipped/minor_0_off");
}

#[test]
fn with_the_beta_apis_an_unshipped_beta_is_an_unavailable_version() {
    check("beta_explicit_unshipped/minor_8_on");
}

#[test]
fn a_major_0_version_needs_the_beta_apis() {
    check("major_zero/off");
}

#[test]
fn with_the_beta_apis_a_major_0_version_resolves() {
    check("major_zero/on");
}

#[test]
fn with_the_beta_apis_an_unshipped_major_0_version_is_unavailable() {
    check("major_zero/unshipped_on");
}

/// The game drops it silently; we note it with an info.
#[test]
fn an_optional_beta_dependency_is_dropped_without_the_beta_apis() {
    check("beta_optional_v3/off");
}

#[test]
fn with_the_beta_apis_an_optional_beta_dependency_resolves() {
    check("beta_optional_v3/on");
}

#[test]
fn a_v3_beta_dependency_that_is_not_optional_needs_the_beta_apis() {
    check("beta_optional_v3/not_optional");
}

/// The game's 1.26.20 development build allows the internal APIs; ours follows the published
/// server, which refuses them.
#[test]
fn the_internal_selector_needs_the_internal_apis() {
    check("internal/selector");
}

#[test]
fn an_explicit_internal_version_needs_the_internal_apis() {
    check("internal/explicit");
}

#[test]
fn the_beta_apis_do_not_open_the_internal_apis() {
    check("internal/beta_on");
}

#[test]
fn a_pack_of_package_origin_resolves_the_internal_selector() {
    check("internal/package_origin");
}

#[test]
fn a_build_that_allows_the_internal_apis_resolves_an_internal_version() {
    check("internal/allow_internal");
}

#[test]
fn an_optional_internal_dependency_is_dropped() {
    check("internal/optional_v3");
}

#[test]
fn the_alpha_selector_resolves_with_an_info() {
    check("alpha/selector");
}

/// The game neither gates an alpha nor says anything of it; we note it with an info.
#[test]
fn an_explicit_alpha_version_resolves_with_an_info() {
    check("alpha/explicit");
}

#[test]
fn with_the_beta_apis_the_alpha_selector_still_resolves_with_an_info() {
    check("alpha/beta_on");
}

#[test]
fn the_gametest_module_needs_the_beta_apis() {
    check("gametest/explicit");
}

#[test]
fn the_gametest_beta_selector_needs_the_beta_apis() {
    check("gametest/selector");
}

#[test]
fn with_the_beta_apis_the_gametest_module_runs_beside_the_server() {
    check("gametest/on");
}

#[test]
fn an_optional_gametest_dependency_is_dropped_without_the_beta_apis() {
    check("gametest/optional_v3");
}

#[test]
fn a_module_the_permission_list_lacks_is_not_configured() {
    check("unknown_module/nonexistent");
}

#[test]
fn a_module_name_in_another_case_is_not_configured() {
    check("unknown_module/case");
}

#[test]
fn without_a_permission_list_an_unknown_module_is_refused() {
    check("unknown_module/no_permissions");
}

#[test]
fn a_known_module_the_permission_list_lacks_is_not_configured() {
    check("not_allowed");
}

#[test]
fn a_dependency_by_the_server_uuid_is_deprecated_and_resolves_to_0_1_0() {
    check("uuid_dependency");
}

#[test]
fn a_legacy_pack_with_script_eval_runs_with_it() {
    check("script_eval/legacy");
}

#[test]
fn a_v3_pack_with_script_eval_runs_with_it() {
    check("script_eval/v3");
}

#[test]
fn a_pack_without_script_eval_runs_without_it() {
    check("script_eval/without");
}

#[test]
fn every_dependency_is_filtered_after_one_rejected_the_plugin() {
    let found = discover(&legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server", "version": "beta" },
           { "module_name": "@minecraft/common", "version": "1.0.0" },
           { "module_name": "@minecraft/server", "version": "internal" },
           { "module_name": "@minecraft/server", "version": "alpha" }"#,
    ));
    assert!(found.plugin().is_none());
    assert_eq!(
        brief(found.diagnostics()),
        [
            row("script/plugin_beta_apis", "error", "dependencies/0"),
            row(
                "script/plugin_module_not_configured",
                "error",
                "dependencies/1"
            ),
            row("script/plugin_internal_apis", "error", "dependencies/2"),
            row("core/script_alpha_dependency", "info", "dependencies/3"),
        ]
    );
}

/// A format-2 manifest whose entry names a missing file, with a dependency on the server at
/// `version` and one by the server's UUID.
fn missing_main_and_uuid_dependency(version: &str) -> String {
    legacy(
        "p",
        1,
        r#", "entry": "scripts/missing.js""#,
        &format!(
            r#"{{ "module_name": "@minecraft/server", "version": "{version}" }},
               {{ "uuid": "{SERVER_UUID}", "version": [0, 1, 0] }}"#
        ),
    )
}

#[test]
fn a_gated_dependency_hides_the_missing_main_file_and_the_uuid_warning() {
    // The UUID warning and the missing main file are looked for only when no dependency
    // rejected the plugin.
    assert_eq!(
        brief(discover(&missing_main_and_uuid_dependency("beta")).diagnostics()),
        [row("script/plugin_beta_apis", "error", "dependencies/0")]
    );
}

#[test]
fn without_a_gated_dependency_the_uuid_warning_comes_before_the_missing_main_file() {
    assert_eq!(
        brief(discover(&missing_main_and_uuid_dependency("2.0.0")).diagnostics()),
        [
            row(
                "script/plugin_dependency_by_uuid",
                "warning",
                "dependencies/1"
            ),
            row(
                "script/plugin_missing_main_file",
                "error",
                "modules/0/entry"
            ),
        ]
    );
}

#[test]
fn the_language_is_checked_before_the_entry_and_the_entry_before_the_dependencies() {
    let dependency = r#"{ "module_name": "@minecraft/server", "version": "beta" }"#;
    let both = legacy(
        "p",
        1,
        r#", "language": "typescript", "entry": "scripts/main.ts""#,
        dependency,
    );
    assert_eq!(
        brief(discover(&both).diagnostics()),
        [row(
            "script/plugin_unsupported_runtime",
            "error",
            "modules/0/language"
        )]
    );
    let entry = legacy("p", 1, r#", "entry": "scripts/main.ts""#, dependency);
    assert_eq!(
        brief(discover(&entry).diagnostics()),
        [row(
            "script/plugin_entry_not_supported_invalid_value",
            "error",
            "modules/0/entry"
        )]
    );
}

#[test]
fn the_entry_loses_only_a_leading_scripts_root() {
    // (entry, files, main).
    let runs = [
        ("scripts/sub/main.js", "scripts/sub/main.js", "sub/main.js"),
        ("sub/main.js", "scripts/sub/main.js", "sub/main.js"),
        ("scripts\\main.js", "scripts/main.js", "main.js"),
        ("scripts/.hidden.js", "scripts/.hidden.js", ".hidden.js"),
        ("scripts/a.b.js", "scripts/a.b.js", "a.b.js"),
    ];
    for (entry, file, main) in runs {
        let entry_json = entry.replace('\\', "\\\\");
        let text = legacy("p", 1, &format!(r#", "entry": "{entry_json}""#), "");
        let found = discover_with(&text, &ScriptFiles::from_pack_paths([file]), |_| {});
        assert_eq!(brief(found.diagnostics()), [], "{entry}");
        assert_eq!(found.plugin().expect("runs").main.as_str(), main, "{entry}");
    }
}

#[test]
fn an_entry_that_names_no_file_below_scripts_is_a_missing_main_file() {
    // (entry, the name vanilla prints as missing).
    let missing = [
        ("./scripts/main.js", "./scripts/main.js"),
        ("/scripts/main.js", "/scripts/main.js"),
        ("other/main.js", "other/main.js"),
        ("Scripts/main.js", "Scripts/main.js"),
        ("scripts/Main.js", "Main.js"),
    ];
    for (entry, printed) in missing {
        let text = legacy("p", 1, &format!(r#", "entry": "{entry}""#), "");
        let found = discover(&text);
        assert!(found.plugin().is_none(), "{entry}");
        assert_eq!(
            listed(found.diagnostics()),
            [(
                "script/plugin_missing_main_file".to_owned(),
                "error",
                "modules/0/entry".to_owned(),
                format!("Plugin [p - 3.2.1] - does not contain main file [{printed}]."),
            )],
            "{entry}"
        );
    }
}

#[test]
fn an_entry_without_the_js_extension_is_not_supported() {
    for entry in [
        "scripts/main",
        "scripts/main.js.txt",
        "scripts/main.js/",
        "",
        "scripts/js",
    ] {
        let text = legacy("p", 1, &format!(r#", "entry": "{entry}""#), "");
        let found = discover(&text);
        assert_eq!(
            listed(found.diagnostics()),
            [(
                "script/plugin_entry_not_supported_invalid_value".to_owned(),
                "error",
                "modules/0/entry".to_owned(),
                format!(
                    "Plugin [p - 3.2.1] - entry [{entry}] not supported for runtime [JavaScript]."
                ),
            )],
            "{entry:?}"
        );
    }
}

#[test]
fn script_files_are_the_js_files_below_scripts() {
    let files = ScriptFiles::from_pack_paths([
        "scripts/main.js",
        "scripts/lib/b.js",
        "scripts/.hidden.js",
        "scripts/a.JS",
        "scripts/a.mjs",
        "scripts/a.ts",
        "scripts/a.js.map",
        "scripts/noext",
        "main.js",
        "Scripts/c.js",
        "manifest.json",
    ]);
    assert_eq!(files.len(), 3);
    for member in ["main.js", "lib/b.js", ".hidden.js"] {
        assert!(files.contains(member), "{member}");
    }
    for other in [
        "a.JS",
        "a.mjs",
        "c.js",
        "scripts/main.js",
        "Main.js",
        "lib/B.js",
    ] {
        assert!(!files.contains(other), "{other}");
    }
    assert!(ScriptFiles::from_pack_paths(["manifest.json"]).is_empty());
    assert!(ScriptFiles::from_members(["x.js"]).contains("x.js"));
}

#[test]
fn a_second_script_module_is_skipped_without_its_language_being_read() {
    let text = legacy("p", 1, r#", "language": "typescript", "entry": "scripts/main.js""#, "").replace(
        r#""modules": [ "#,
        r#""modules": [ { "type": "script", "uuid": "44444444-4444-4444-4444-444444444444", "version": [9, 9, 9],
                          "entry": "scripts/main.js" }, "#,
    );
    // The first module is now the inserted one, which runs; the second (typescript) is skipped
    // and its language is never looked at.
    let found = discover(&text);
    assert_eq!(
        listed(found.diagnostics()),
        [(
            "core/multiple_script_modules".to_owned(),
            "warning",
            "modules/1".to_owned(),
            "Plugin [p - 3.2.1] - skipped, only one script module allowed per pack.".to_owned(),
        )]
    );
    assert_eq!(
        found.plugin().expect("runs").module_version.to_string(),
        "9.9.9"
    );
}

#[test]
fn the_later_script_modules_are_skipped_also_when_the_first_is_disabled() {
    let swapped = legacy("p", 1, r#", "language": "typescript", "entry": "scripts/main.js""#, "").replace(
        r#" } ],
  "dependencies""#,
        r#" }, { "type": "script", "uuid": "44444444-4444-4444-4444-444444444444", "version": [9, 9, 9],
                 "entry": "scripts/main.js" } ],
  "dependencies""#,
    );
    let found = discover(&swapped);
    assert!(found.plugin().is_none());
    assert_eq!(
        brief(found.diagnostics()),
        [
            row(
                "script/plugin_unsupported_runtime",
                "error",
                "modules/0/language"
            ),
            row("core/multiple_script_modules", "warning", "modules/1"),
        ]
    );
}

/// A manifest that depends on the editor module's beta and on the server.
fn editor_and_server() -> String {
    legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server-editor", "version": "beta" },
           { "module_name": "@minecraft/server", "version": "2.0.0" }"#,
    )
}

#[test]
fn an_editor_module_is_dropped_outside_an_editor_world() {
    let found = discover(&editor_and_server());
    assert_eq!(
        listed(found.diagnostics()),
        [(
            "script/plugin_not_editor_world".to_owned(),
            "info",
            "dependencies/0".to_owned(),
            "Plugin [p - 3.2.1] - skipping dependency on [@minecraft/server-editor] because this is not an editor world."
                .to_owned(),
        )]
    );
    let plugin = found
        .plugin()
        .expect("the script runs without the editor module");
    let names: Vec<&str> = plugin
        .dependencies
        .iter()
        .map(|d| d.module_name.as_str())
        .collect();
    assert_eq!(names, ["@minecraft/server"]);
}

/// In an editor world the filter lets the editor module through to the other gates: here
/// the Beta APIs gate, since no beta of a module the catalog lacks is `0.0.0-beta`.
#[test]
fn in_an_editor_world_the_editor_module_meets_the_other_gates() {
    let editor = discover_with(&editor_and_server(), &main_js(), |cx| {
        cx.editor_world = true;
    });
    assert_eq!(
        brief(editor.diagnostics()),
        [row("script/plugin_beta_apis", "error", "dependencies/0")]
    );
}

#[test]
fn an_optional_dependency_a_permission_refuses_is_dropped() {
    let text = comprehensive(
        "p",
        JS,
        r#"{ "module_name": "@minecraft/common", "version": "1.0.0", "optional": true },
           { "module_name": "@minecraft/server", "version": "2.0.0", "optional": true }"#,
    );
    let found = discover(&text);
    assert_eq!(
        brief(found.diagnostics()),
        [row("core/dropped_field", "info", "dependencies/0")]
    );
    let plugin = found.plugin().expect("runs");
    assert_eq!(plugin.dependencies.len(), 1);
    assert!(plugin.dependencies[0].optional);
}

/// The findings of discovering a pack that depends on server-ui and the server under the
/// permission list `allowed`, and whether its script runs.
fn under_permissions(allowed: &[&str]) -> (Vec<(String, &'static str, String)>, bool) {
    let text = legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server-ui", "version": "2.0.0" },
           { "module_name": "@minecraft/server", "version": "2.0.0" }"#,
    );
    let allowed: Vec<String> = allowed.iter().map(|name| (*name).to_owned()).collect();
    let cx = ScriptContext {
        allowed_modules: Some(&allowed),
        ..ScriptContext::default()
    };
    let found = ScriptDiscovery::new(&bds_catalog()).discover(&module(&text), &main_js(), &cx);
    (brief(found.diagnostics()), found.plugin().is_some())
}

#[test]
fn the_wildcard_of_a_permission_list_allows_every_module() {
    // `"*"` in `allowed_modules` of a server configuration allows every module.
    assert_eq!(under_permissions(&["*"]), (Vec::new(), true));
    assert_eq!(
        under_permissions(&["@minecraft/server", "*"]),
        (Vec::new(), true)
    );
}

#[test]
fn a_pattern_in_a_permission_list_is_a_name_like_any_other() {
    assert_eq!(
        under_permissions(&["@minecraft/*", "@minecraft/server"]),
        (
            vec![row(
                "script/plugin_module_not_configured",
                "error",
                "dependencies/0"
            )],
            false
        )
    );
}

#[test]
fn the_package_origin_lifts_the_three_gates_and_not_the_permissions() {
    let text = legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server", "version": "beta" },
           { "module_name": "@minecraft/server-gametest", "version": "beta" },
           { "module_name": "@minecraft/common", "version": "1.0.0" }"#,
    );
    let package = discover_with(&text, &main_js(), |cx| cx.is_package_origin = true);
    assert_eq!(
        brief(package.diagnostics()),
        [row(
            "script/plugin_module_not_configured",
            "error",
            "dependencies/2"
        )]
    );
    let beta = discover_with(&text, &main_js(), |cx| cx.beta_apis = true);
    assert_eq!(brief(beta.diagnostics()), brief(package.diagnostics()));
    let neither = discover(&text);
    assert_eq!(
        brief(neither.diagnostics()),
        [
            row("script/plugin_beta_apis", "error", "dependencies/0"),
            row("script/plugin_beta_apis_module", "error", "dependencies/1"),
            row(
                "script/plugin_module_not_configured",
                "error",
                "dependencies/2"
            ),
        ]
    );
}

#[test]
fn a_beta_selector_of_a_module_without_a_beta_is_gated_by_its_major() {
    // the fixtures unit test: `0.0.0-beta`, then the Beta APIs gate since the major is 0.
    let text = legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/nonexistent", "version": "alpha" }"#,
    );
    let found = discover_with(&text, &main_js(), |cx| cx.allowed_modules = None);
    assert_eq!(
        listed(found.diagnostics()),
        [(
            "script/plugin_beta_apis".to_owned(),
            "error",
            "dependencies/0".to_owned(),
            "Plugin [p - 3.2.1] - requesting dependency on beta APIs [@minecraft/nonexistent - 0.0.0-alpha], but the Beta APIs experiment is not enabled."
                .to_owned(),
        )]
    );
}

#[test]
fn a_build_that_allows_the_internal_apis_resolves_the_internal_selector() {
    let text = legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server", "version": "internal" }"#,
    );
    let allowed = discover_with(&text, &main_js(), |cx| cx.allow_internal = true);
    assert_eq!(brief(allowed.diagnostics()), []);
    assert_eq!(
        allowed.plugin().expect("runs").dependencies[0]
            .resolved
            .to_string(),
        "2.9.0-internal"
    );
}

#[test]
fn a_tag_that_only_starts_with_alpha_is_no_alpha_dependency() {
    let other = legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server", "version": "3.0.0-alpha.1" }"#,
    );
    assert!(
        !listed(discover(&other).diagnostics())
            .iter()
            .any(|(code, ..)| code == "core/script_alpha_dependency")
    );
}

#[test]
fn an_unknown_module_is_refused_before_the_main_file_is_looked_for() {
    // Vanilla accepts the name at discovery and fails at context creation; ours reports it
    // with the dependency, before the main file is looked at.
    let text = legacy(
        "p",
        1,
        r#", "entry": "scripts/missing.js""#,
        r#"{ "module_name": "@minecraft/nonexistent", "version": "1.0.0" }"#,
    );
    let found = discover_with(&text, &main_js(), |cx| cx.allowed_modules = None);
    assert_eq!(
        brief(found.diagnostics()),
        [row(
            "script/plugin_unknown_module",
            "error",
            "dependencies/0"
        )]
    );
}

#[test]
fn the_server_ui_uuid_stands_for_server_ui_at_0_1_0() {
    // Either UUID is the deprecation warning and a dependency on 0.1.0, whatever version is
    // written.
    let text = legacy(
        "p",
        1,
        JS,
        &format!(r#"{{ "uuid": "{SERVER_UI_UUID}", "version": [9, 9, 9] }}"#),
    );
    let found = discover(&text);
    assert_eq!(
        listed(found.diagnostics()),
        [(
            "script/plugin_dependency_by_uuid".to_owned(),
            "warning",
            "dependencies/0".to_owned(),
            "Plugin [p - 3.2.1] dependency by UUID is deprecated and only supports version 0.1.0, use module_name instead."
                .to_owned(),
        )]
    );
    let plugin = found.plugin().expect("the script runs");
    let resolved: Vec<String> = plugin
        .dependencies
        .iter()
        .map(|d| format!("{} {} {}", d.module_name, d.requested, d.resolved))
        .collect();
    assert_eq!(resolved, ["@minecraft/server-ui 0.1.0 0.1.0"]);
}

#[test]
fn both_native_uuids_in_one_manifest_warn_once_each_and_resolve_to_0_1_0() {
    let both = legacy(
        "p",
        1,
        JS,
        &format!(
            r#"{{ "uuid": "{SERVER_UUID}", "version": [0, 1, 0] }},
               {{ "uuid": "{SERVER_UI_UUID}", "version": [0, 1, 0] }}"#
        ),
    );
    let found = discover(&both);
    assert_eq!(
        brief(found.diagnostics()),
        [
            row(
                "script/plugin_dependency_by_uuid",
                "warning",
                "dependencies/0"
            ),
            row(
                "script/plugin_dependency_by_uuid",
                "warning",
                "dependencies/1"
            ),
        ]
    );
    let names: Vec<String> = found
        .plugin()
        .expect("the script runs")
        .dependencies
        .iter()
        .map(|d| format!("{} {}", d.module_name, d.resolved))
        .collect();
    assert_eq!(
        names,
        ["@minecraft/server 0.1.0", "@minecraft/server-ui 0.1.0"]
    );
}

#[test]
fn the_plugin_carries_what_the_host_needs() {
    let text = legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server", "version": "2.0.0" }"#,
    )
    .replace(
        r#""dependencies""#,
        r#""capabilities": ["script_eval"], "dependencies""#,
    );
    let found = discover(&text);
    let plugin = found.plugin().expect("runs");
    assert_eq!(plugin.pack_name, "p");
    assert_eq!(plugin.runtime, ScriptRuntime::JavaScript);
    assert_eq!(plugin.main.as_str(), "main.js");
    assert_eq!(plugin.entry, "scripts/main.js");
    assert_eq!(plugin.name, "p - 3.2.1");
    assert!(plugin.script_eval);
    assert_eq!(
        plugin
            .min_engine_version
            .as_ref()
            .map(ToString::to_string)
            .as_deref(),
        Some("1.21.0")
    );
    let dependency = &plugin.dependencies[0];
    assert_eq!(
        dependency
            .module_uuid
            .map(|uuid| uuid.to_string())
            .as_deref(),
        Some(SERVER_UUID)
    );
    assert_eq!(dependency.requested.to_string(), "2.0.0");
    assert_eq!(dependency.resolved.to_string(), "2.8.0");
    assert!(!dependency.optional);
}

/// A plugin built by hand (as a host that discovers nothing does) has the defaults a
/// discovered one has, and so has a dependency built by hand.
#[test]
fn a_plugin_and_a_dependency_built_with_new_have_the_defaults_of_a_discovered_one() {
    use bedrock_addon_family_script::{
        ResolvedDependency, ScriptPath, ScriptPlugin, ScriptRuntime, ScriptVersion,
    };
    let header = uuid::Uuid::from_u128(0xb000_0000_0000_4000_8000_0000_0000_00ff);
    let module = uuid::Uuid::from_u128(0xa000_0000_0000_4000_8000_0000_0000_0001);
    let version = ScriptVersion::new(1, 0, 0);
    let built = ScriptPlugin::new("p", header, module, version.clone());
    assert_eq!(built.name, "p - 1.0.0");
    assert_eq!(
        (built.pack_name.as_str(), built.pack_uuid, built.module_uuid),
        ("p", header, module)
    );
    assert_eq!(built.module_version, version);
    assert_eq!(built.runtime, ScriptRuntime::JavaScript);
    assert_eq!(built.entry, "scripts/main.js");
    assert_eq!(built.main, ScriptPath::new("main.js"));
    assert!(built.dependencies.is_empty());
    assert!(!built.script_eval && !built.is_package_origin);
    assert_eq!(built.min_engine_version, None);
    let required = ResolvedDependency::new("@minecraft/server-net", ScriptVersion::new(1, 0, 0));
    assert_eq!(
        (
            required.module_name.as_str(),
            required.optional,
            required.module_uuid
        ),
        ("@minecraft/server-net", false, None)
    );
    assert_eq!(required.requested, required.resolved);
}

#[test]
fn a_context_for_a_pack_takes_its_toggles_from_the_load_context() {
    let mut cx = LoadContext::detached();
    assert_eq!(ScriptContext::for_pack(&cx), ScriptContext::default());
    cx.beta_apis = true;
    cx.is_base_game_pack = true;
    let script = ScriptContext::for_pack(&cx);
    assert!(script.beta_apis && script.is_package_origin);
    assert!(!script.editor_world && !script.allow_internal);
    assert_eq!(script.allowed_modules, None);
}

#[test]
fn script_files_are_the_same_in_whatever_order_the_pack_lists_them() {
    let forward = ScriptFiles::from_pack_paths(["scripts/a.js", "scripts/b.js", "scripts/c/d.js"]);
    let backward = ScriptFiles::from_pack_paths([
        "scripts/c/d.js",
        "scripts/b.js",
        "scripts/a.js",
        "scripts/a.js",
    ]);
    assert_eq!(forward, backward);
    assert_eq!(format!("{forward:?}"), format!("{backward:?}"));
    assert_eq!(backward.len(), 3);
}

#[test]
fn the_same_input_prints_the_same_debug_text() {
    // A catalog and a discovery, built again for each print.
    let print = || {
        let catalog = bds_catalog();
        let text = legacy(
            "p",
            1,
            JS,
            r#"{ "module_name": "@minecraft/server", "version": "1.5.0" },
               { "module_name": "@minecraft/server", "version": "9.0.0" },
               { "module_name": "@minecraft/server-ui", "version": "2.0.0" }"#,
        );
        let module = module(&text);
        let mut discovery = ScriptDiscovery::new(&catalog);
        let found = discovery.discover(&module, &main_js(), &ScriptContext::default());
        format!("{catalog:?}\n{module:?}\n{found:?}\n{discovery:?}")
    };
    let first = print();
    assert!(first.contains("core/script_module_version_conflict"));
    for _ in 0..8 {
        assert_eq!(print(), first);
    }
}
