//! Stage 1: the script side of a manifest read on its own: the fixture rows, each a pack
//! folder mirroring a probe run, then the manifests written inline.

use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_script::{ScriptModule, ScriptTarget};
use bedrock_addon_manifest::Manifest;

use crate::script_module::common::{
    JS, SERVER_UI_UUID, SERVER_UUID, brief, check, comprehensive, engine, legacy, module, parse,
    row,
};

#[test]
fn a_legacy_pack_s_release_dependency_resolves_to_the_newest_of_its_major() {
    check("control_legacy");
}

#[test]
fn a_legacy_module_of_type_javascript_refuses_the_pack() {
    check("type_javascript_legacy");
}

#[test]
fn a_v3_module_of_type_javascript_refuses_the_pack() {
    check("type_javascript_v3");
}

#[test]
fn a_legacy_version_star_is_no_semantic_version() {
    check("version_star_legacy");
}

#[test]
fn a_legacy_version_of_two_parts_is_no_semantic_version() {
    check("version_partial_legacy/two_parts");
}

#[test]
fn a_legacy_version_of_one_part_is_no_semantic_version() {
    check("version_partial_legacy/one_part");
}

#[test]
fn a_legacy_version_that_is_a_number_is_of_the_wrong_type() {
    check("version_number_legacy");
}

#[test]
fn a_legacy_version_array_is_read() {
    check("version_array_legacy");
}

#[test]
fn a_v3_version_array_is_of_an_invalid_type() {
    check("version_array_v3");
}

/// The game prints this as the literal `Pack error: '%s'.`; we name the dependency.
#[test]
fn a_v3_version_that_is_no_version_is_invalid() {
    check("version_invalid_v3/abc");
}

#[test]
fn a_v3_version_star_is_invalid() {
    check("version_invalid_v3/star");
}

#[test]
fn a_legacy_dependency_with_a_name_and_a_uuid_is_dropped_with_a_warning() {
    check("name_and_uuid_legacy");
}

#[test]
fn a_v3_dependency_with_a_name_and_a_uuid_refuses_the_pack() {
    check("name_and_uuid_v3");
}

#[test]
fn a_legacy_optional_beta_dependency_still_needs_the_beta_apis() {
    check("optional_legacy");
}

#[test]
fn a_version_with_build_metadata_resolves_without_it() {
    check("build_metadata");
}

#[test]
fn an_unknown_member_of_a_v3_module_refuses_the_pack() {
    check("unknown_member_v3");
}

#[test]
fn a_legacy_dependency_that_is_no_object_refuses_the_pack() {
    let refused = parse(&legacy("p", 1, JS, r#""@minecraft/server""#)).expect_err("refused");
    assert_eq!(
        brief(&refused),
        [row("core/wrong_type_property", "error", "dependencies/0")]
    );
}

#[test]
fn a_legacy_module_name_of_the_wrong_type_refuses_the_pack() {
    let refused = parse(&legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": 7, "version": "2.0.0" }"#,
    ))
    .expect_err("refused");
    assert_eq!(
        brief(&refused),
        [row(
            "core/wrong_type_property",
            "error",
            "dependencies/0/module_name"
        )]
    );
}

#[test]
fn a_legacy_element_without_a_module_name_is_refused_as_a_pack_dependency() {
    // The game's finding on a missing `module_name` cannot fire: `module_name` is what makes an element a module
    // dependency, so one without it is a pack dependency, and what it lacks is the pack
    // dependency's `uuid`. No finding names `module_name`.
    for (dependency, findings) in [
        (
            r#"{ "version": "2.0.0" }"#,
            vec![row("core/missing_property", "error", "dependencies/0/uuid")],
        ),
        (
            r#"{ "module_name": null, "version": [1, 0, 0] }"#,
            vec![row("core/missing_property", "error", "dependencies/0/uuid")],
        ),
        (
            "{ }",
            vec![
                row("core/missing_property", "error", "dependencies/0/uuid"),
                row("core/missing_property", "error", "dependencies/0/version"),
            ],
        ),
    ] {
        let refused = parse(&legacy("p", 1, JS, dependency)).expect_err("refused");
        assert_eq!(brief(&refused), findings, "{dependency}");
    }
}

/// With its `uuid` an element without `module_name` is a pack dependency, and the script side
/// has no dependency.
#[test]
fn a_legacy_element_with_a_uuid_and_no_module_name_is_no_script_dependency() {
    let pack = r#"{ "uuid": "33333333-3333-3333-3333-333333333333", "version": [1, 0, 0] }"#;
    let (module, diagnostics) = parse(&legacy("p", 1, JS, pack)).expect("loads");
    assert_eq!(brief(&diagnostics), []);
    assert_eq!(module.expect("a script module").dependencies.len(), 0);
}

#[test]
fn a_legacy_version_string_of_letters_refuses_the_pack() {
    let dependency = r#"{ "module_name": "@minecraft/server", "version": "abc" }"#;
    let refused = parse(&legacy("p", 1, JS, dependency)).expect_err("refused");
    assert_eq!(
        brief(&refused),
        [row(
            "core/manifest_not_semver",
            "error",
            "dependencies/0/version"
        )]
    );
}

#[test]
fn a_legacy_version_of_another_type_refuses_the_pack() {
    for version in ["true", "{}", "2.5"] {
        let dependency =
            format!(r#"{{ "module_name": "@minecraft/server", "version": {version} }}"#);
        let refused = parse(&legacy("p", 1, JS, &dependency)).expect_err("refused");
        assert_eq!(
            brief(&refused),
            [row(
                "core/manifest_wrong_type",
                "error",
                "dependencies/0/version"
            )],
            "{version}"
        );
    }
}

#[test]
fn a_legacy_dependency_without_a_version_refuses_the_pack() {
    let refused = parse(&legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server" }"#,
    ))
    .expect_err("refused");
    assert_eq!(
        brief(&refused),
        [row(
            "core/missing_property",
            "error",
            "dependencies/0/version"
        )]
    );
}

#[test]
fn a_legacy_manifest_ignores_unknown_members_of_a_module_and_a_dependency() {
    let text = legacy(
        "p",
        1,
        r#", "language": "javascript", "entry": "scripts/main.js", "main": "x""#,
        r#"{ "module_name": "@minecraft/server", "version": "2.0.0", "note": 1 }"#,
    );
    let (module, diagnostics) = parse(&text).expect("loads");
    assert_eq!(brief(&diagnostics), []);
    assert_eq!(module.expect("a script module").dependencies.len(), 1);
}

/// The game ignores a legacy `optional` silently; we note it with an info.
#[test]
fn a_legacy_optional_is_ignored_with_an_info_whatever_it_says() {
    for optional in ["true", "false", "\"yes\"", "null"] {
        let dependency = format!(
            r#"{{ "module_name": "@minecraft/server", "version": "2.0.0", "optional": {optional} }}"#
        );
        let (module, diagnostics) = parse(&legacy("p", 1, JS, &dependency)).expect("loads");
        assert_eq!(
            brief(&diagnostics),
            [row(
                "core/ignored_member",
                "info",
                "dependencies/0/optional"
            )],
            "{optional}"
        );
        assert!(!module.expect("a script module").dependencies[0].optional);
    }
}

#[test]
fn a_v3_version_that_is_a_number_refuses_the_pack() {
    let refused = parse(&comprehensive(
        "p",
        JS,
        r#"{ "module_name": "@minecraft/server", "version": 2 }"#,
    ))
    .expect_err("refused");
    assert_eq!(
        brief(&refused),
        [row("core/invalid_type", "error", "dependencies/0/version")]
    );
}

#[test]
fn an_unknown_member_of_a_v3_dependency_refuses_the_pack() {
    let refused = parse(&comprehensive(
        "p",
        JS,
        r#"{ "module_name": "@minecraft/server", "version": "2.0.0", "note": 1 }"#,
    ))
    .expect_err("refused");
    assert_eq!(
        brief(&refused),
        [row(
            "core/unrecognized_field",
            "error",
            "dependencies/0/note"
        )]
    );
}

#[test]
fn a_v3_dependency_without_its_version_refuses_the_pack() {
    let refused = parse(&comprehensive(
        "p",
        JS,
        r#"{ "module_name": "@minecraft/server" }"#,
    ))
    .expect_err("refused");
    assert_eq!(
        brief(&refused),
        [row(
            "core/missing_required_field",
            "error",
            "dependencies/0/version"
        )]
    );
}

#[test]
fn a_v3_element_without_a_module_name_is_refused_as_a_pack_dependency() {
    // The game's finding on a missing `module_name` cannot fire: the element without `module_name` goes to the pack
    // branch, whose required member is `uuid`. No finding names `module_name`.
    for (dependency, findings) in [
        (
            r#"{ "version": "2.0.0" }"#,
            vec![row(
                "core/missing_required_field",
                "error",
                "dependencies/0/uuid",
            )],
        ),
        (
            "{ }",
            vec![
                row(
                    "core/missing_required_field",
                    "error",
                    "dependencies/0/uuid",
                ),
                row(
                    "core/missing_required_field",
                    "error",
                    "dependencies/0/version",
                ),
            ],
        ),
    ] {
        let refused = parse(&comprehensive("p", JS, dependency)).expect_err("refused");
        assert_eq!(brief(&refused), findings, "{dependency}");
    }
}

/// With its `uuid` a format-3 element without `module_name` is a pack dependency, and the
/// script side has no dependency.
#[test]
fn a_v3_element_with_a_uuid_and_no_module_name_is_no_script_dependency() {
    let pack = r#"{ "uuid": "33333333-3333-3333-3333-333333333333", "version": "1.0.0" }"#;
    let (module, diagnostics) = parse(&comprehensive("p", JS, pack)).expect("loads");
    assert_eq!(brief(&diagnostics), []);
    assert_eq!(module.expect("a script module").dependencies.len(), 0);
}

#[test]
fn a_v3_optional_is_read_and_is_no_finding() {
    let text = comprehensive(
        "p",
        JS,
        r#"{ "module_name": "@minecraft/server", "version": "2.0.0", "optional": true },
           { "module_name": "@minecraft/server-ui", "version": "2.0.0", "optional": false },
           { "module_name": "@minecraft/server-admin", "version": "beta" }"#,
    );
    let (module, diagnostics) = parse(&text).expect("loads");
    assert_eq!(brief(&diagnostics), []);
    let optional: Vec<bool> = module
        .expect("a script module")
        .dependencies
        .iter()
        .map(|d| d.optional)
        .collect();
    assert_eq!(optional, [true, false, false]);
}

#[test]
fn of_a_version_written_twice_the_last_decides_the_form() {
    // The last of two members stands, also for what stage 1 reads from the text.
    let text = comprehensive(
        "p",
        JS,
        r#"{ "module_name": "@minecraft/server", "version": "2.0", "version": "2.0.0" }"#,
    );
    let document = ScriptModule::parse(
        &PackPath::from_static("manifest.json"),
        text.as_bytes(),
        &engine(FormatVersion::new(1, 26, 20)),
    )
    .expect("the last version is a full one");
    assert_eq!(brief(document.diagnostics()), []);
    let reversed = text.replace(
        r#""2.0", "version": "2.0.0""#,
        r#""2.0.0", "version": "2.0""#,
    );
    let refused = ScriptModule::parse(
        &PackPath::from_static("manifest.json"),
        reversed.as_bytes(),
        &engine(FormatVersion::new(1, 26, 20)),
    )
    .expect_err("the last version is the relaxed form, which this engine refuses");
    assert_eq!(
        brief(&refused.diagnostics),
        [row(
            "core/dependency_invalid_version",
            "error",
            "dependencies/0/version"
        )]
    );
}

#[test]
fn a_syntax_fault_in_the_copy_of_a_dependency_member_that_loses_refuses_the_manifest() {
    // Of a member written twice the last stands, and the text is still read whole: an
    // earlier copy that is no JSON refuses the manifest, and the script side reads no form
    // from a text the manifest reader did not take.
    let faulty = legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server", "version": tru, "version": "2.0.0" }"#,
    );
    let rejected = parse(&faulty).expect_err("the manifest is refused");
    assert_eq!(
        rejected.first_error().map(|f| f.code.id()),
        Some("core/syntax")
    );
}

#[test]
fn a_well_formed_copy_of_a_dependency_member_that_loses_is_not_read() {
    let sound = legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server", "version": [9, 9], "version": "2.0.0" }"#,
    );
    let (script, _) = parse(&sound).expect("the manifest loads");
    assert_eq!(script.expect("a script module").dependencies.len(), 1);
}

#[test]
fn a_manifest_with_a_byte_order_mark_reads_alike() {
    let text = legacy(
        "p",
        1,
        JS,
        r#"{ "module_name": "@minecraft/server", "version": "beta", "optional": true }"#,
    );
    let with_bom = format!("\u{feff}{text}");
    assert_eq!(
        parse(&with_bom).expect("loads"),
        parse(&text).expect("loads")
    );
}

#[test]
fn a_manifest_without_a_script_module_has_no_script_side_and_keeps_its_findings() {
    let text = legacy(
        "p",
        1,
        "",
        r#"{ "module_name": "@minecraft/server", "version": "2.0.0", "optional": true }"#,
    )
    .replace(r#""type": "script""#, r#""type": "data""#);
    let (module, diagnostics) = parse(&text).expect("loads");
    assert_eq!(module, None);
    assert_eq!(
        brief(&diagnostics),
        [row(
            "core/ignored_member",
            "info",
            "dependencies/0/optional"
        )]
    );
}

/// The manifest of a pack with a `data` module before its script module, which depends on
/// `@minecraft/server` twice.
fn beside_a_data_module() -> String {
    legacy(
        "p",
        1,
        r#", "description": "never read by the script system", "entry": "scripts/main.js""#,
        r#"{ "module_name": "@minecraft/server", "version": "2.0.0" },
           { "module_name": "@minecraft/server", "version": "2.0.0" }"#,
    )
    .replace(
        r#""modules": [ "#,
        r#""modules": [ { "type": "data", "uuid": "55555555-5555-5555-5555-555555555555", "version": [1, 0, 0] }, "#,
    )
}

#[test]
fn a_script_module_beside_a_data_module_is_found_at_its_index() {
    // A `data` and a `script` module in one pack are normal.
    let (parsed, diagnostics) = parse(&beside_a_data_module()).expect("loads");
    assert_eq!(brief(&diagnostics), []);
    let parsed = parsed.expect("a script module");
    assert_eq!(parsed.path.to_string(), "modules/1");
    assert!(parsed.skipped.is_empty());
    assert_eq!(parsed.language, None);
}

#[test]
fn stage_1_keeps_the_same_dependency_twice() {
    assert_eq!(module(&beside_a_data_module()).dependencies.len(), 2);
}

/// A format-2 manifest whose first dependency the legacy reader drops (an element with both
/// `module_name` and `uuid`), then a pack dependency, a module dependency and a dependency by
/// the server-ui UUID.
fn manifest_with_a_dropped_element() -> String {
    legacy(
        "p",
        1,
        JS,
        &format!(
            r#"{{ "module_name": "@minecraft/server", "uuid": "{SERVER_UUID}", "version": "2.0.0" }},
               {{ "uuid": "33333333-3333-3333-3333-333333333333", "version": [1, 0, 0] }},
               {{ "module_name": "@minecraft/server", "version": "beta" }},
               {{ "uuid": "{SERVER_UI_UUID}", "version": [0, 1, 0] }}"#
        ),
    )
}

#[test]
fn paths_are_the_files_when_the_legacy_reader_drops_an_element() {
    // The first element is dropped; the second is the manifest's first dependency and
    // the file's second.
    let (parsed, diagnostics) = parse(&manifest_with_a_dropped_element()).expect("loads");
    assert_eq!(
        brief(&diagnostics),
        [row("core/invalid_property", "warning", "dependencies/0")]
    );
    let parsed = parsed.expect("a script module");
    assert_eq!(parsed.dependencies[0].path.to_string(), "dependencies/2");
    assert_eq!(
        parsed.uuid_dependencies.len(),
        1,
        "one pack dependency names a native module"
    );
    assert_eq!(
        parsed.uuid_dependencies[0].path.to_string(),
        "dependencies/3"
    );
}

/// The script side viewed from the opened manifest has the file's places too, since the
/// manifest keeps them, and is the same value as the one stage 1 reads.
#[test]
fn the_script_side_of_an_opened_manifest_keeps_the_file_s_places() {
    let text = manifest_with_a_dropped_element();
    let parsed = module(&text);
    let manifest = Manifest::parse(
        &PackPath::from_static("manifest.json"),
        text.as_bytes(),
        &bedrock_addon_manifest::CapabilityRegistry::default(),
    )
    .expect("loads");
    let viewed = ScriptModule::from_manifest(&manifest).expect("a script module");
    assert_eq!(viewed.dependencies[0].path.to_string(), "dependencies/2");
    assert_eq!(
        viewed.uuid_dependencies[0].path.to_string(),
        "dependencies/3"
    );
    assert_eq!(
        viewed.dependencies[0].module_name,
        parsed.dependencies[0].module_name
    );
    assert_eq!(
        viewed.dependencies[0].version,
        parsed.dependencies[0].version
    );
    assert_eq!(
        (viewed.module_uuid, &viewed.module_version),
        (parsed.module_uuid, &parsed.module_version)
    );
    assert_eq!(viewed.plugin_name(), "p - 3.2.1");
}

#[test]
fn a_manifest_whose_dependencies_were_edited_after_reading_ignores_the_stale_places() {
    use bedrock_addon_manifest::Dependency;
    // The reader drops the first element, so the places are the file's (`dependencies/1`, ...)
    // and no longer the positions the manifest holds its dependencies at.
    let text = legacy(
        "p",
        1,
        JS,
        &format!(
            r#"{{ "module_name": "@minecraft/server", "uuid": "{SERVER_UUID}", "version": "2.0.0" }},
               {{ "module_name": "@minecraft/server", "version": "beta" }},
               {{ "uuid": "{SERVER_UI_UUID}", "version": [0, 1, 0] }}"#
        ),
    );
    let mut manifest = Manifest::parse(
        &PackPath::from_static("manifest.json"),
        text.as_bytes(),
        &bedrock_addon_manifest::CapabilityRegistry::default(),
    )
    .expect("loads")
    .into_value();
    let read = ScriptModule::from_manifest(&manifest).expect("a script module");
    assert_eq!(read.dependencies[0].path.to_string(), "dependencies/1");
    // Edited by hand: a dependency is pushed, so the places no longer match the list.
    let pushed = manifest.dependencies[0].clone();
    manifest.dependencies.push(pushed);
    let edited = ScriptModule::from_manifest(&manifest).expect("a script module");
    let held: Vec<String> = manifest
        .dependencies
        .iter()
        .enumerate()
        .filter(|(_, dependency)| matches!(dependency, Dependency::NativeModule { .. }))
        .map(|(index, _)| format!("dependencies/{index}"))
        .collect();
    let paths: Vec<String> = edited
        .dependencies
        .iter()
        .map(|dependency| dependency.path.to_string())
        .collect();
    assert_eq!(
        paths, held,
        "a stale place must give way to the position the list holds"
    );
}

#[test]
fn a_client_script_module_is_the_client_target() {
    let text = legacy("p", 1, JS, "").replace(r#""type": "script""#, r#""type": "client_script""#);
    assert_eq!(module(&text).target, ScriptTarget::Client);
    assert_eq!(module(&legacy("p", 1, JS, "")).target, ScriptTarget::Server);
}

#[test]
fn a_target_and_its_module_type_name_each_other() {
    for (target, name) in [
        (ScriptTarget::Server, "script"),
        (ScriptTarget::Client, "client_script"),
    ] {
        assert_eq!(target.module_type(), name);
        assert_eq!(ScriptTarget::from_module_type(name), Some(target));
    }
    for other in ["Script", "javascript", "data", "client_data", ""] {
        assert_eq!(ScriptTarget::from_module_type(other), None, "{other:?}");
    }
}

#[test]
fn only_the_two_native_module_uuids_are_native_dependencies() {
    let text = legacy(
        "p",
        1,
        JS,
        &format!(
            r#"{{ "uuid": "{SERVER_UUID}", "version": [0, 1, 0] }},
               {{ "uuid": "{SERVER_UI_UUID}", "version": [1, 2, 3] }},
               {{ "uuid": "6f4b6893-1bb6-42fd-b458-7fa3d0c89616", "version": [0, 1, 0] }}"#
        ),
    );
    let module = module(&text);
    let uuids: Vec<String> = module
        .uuid_dependencies
        .iter()
        .map(|d| d.uuid.to_string())
        .collect();
    // The gametest module's UUID is an ordinary pack dependency.
    assert_eq!(uuids, [SERVER_UUID, SERVER_UI_UUID]);
}

#[test]
fn the_script_eval_capability_is_read_onto_the_script_module() {
    let with = legacy("p", 1, JS, "").replace(
        r#""dependencies""#,
        r#""capabilities": ["script_eval"], "dependencies""#,
    );
    assert!(module(&with).script_eval);
    assert!(!module(&legacy("p", 1, JS, "")).script_eval);
}
