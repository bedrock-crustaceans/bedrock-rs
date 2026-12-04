//! The script module of a manifest: its entry, the modules and versions it depends on.

use bedrock_addon::diagnostic::{DiagnosticDetail, ReferenceHint, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::StackSet;

use super::super::common::stacks_of;
use super::common::{MAIN, SERVER, loaded, main_world, script_pack, told, world};

/// A script module whose entry names a file the pack does not have.
fn entry_naming_no_file() -> StackSet {
    world(vec![script_pack(
        1,
        r#", "entry": "scripts/gone.js""#,
        SERVER,
        &[("scripts/main.js", "")],
    )])
}

/// A script module without an entry.
fn without_an_entry() -> StackSet {
    world(vec![script_pack(1, "", SERVER, &[("scripts/main.js", "")])])
}

/// A script module whose entry names a file of the pack.
fn entry_naming_its_file() -> StackSet {
    main_world(SERVER, "")
}

/// A pack that depends on the module `name`, version 2.0.0.
fn depending_on(name: &str) -> StackSet {
    main_world(
        &format!(r#"{{ "module_name": "{name}", "version": "2.0.0" }}"#),
        "",
    )
}

/// A pack that asks for a version of `@minecraft/server` no engine has.
fn asking_for_an_unavailable_version() -> StackSet {
    main_world(
        r#"{ "module_name": "@minecraft/server", "version": "9.9.9" }"#,
        "",
    )
}

/// A pack that asks for two versions of `@minecraft/server`.
fn asking_for_two_versions() -> StackSet {
    main_world(
        r#"{ "module_name": "@minecraft/server", "version": "1.5.0" },
           { "module_name": "@minecraft/server", "version": "2.0.0" }"#,
        "",
    )
}

/// A pack that asks for a stable version and for the beta, with the Beta APIs on.
fn asking_for_a_stable_version_and_the_beta() -> StackSet {
    stacks_of(
        vec![script_pack(
            1,
            MAIN,
            r#"{ "module_name": "@minecraft/server", "version": "2.0.0" },
               { "module_name": "@minecraft/server", "version": "beta" }"#,
            &[("scripts/main.js", "")],
        )],
        Vec::new(),
        LoadOptions {
            beta_apis: true,
            ..LoadOptions::default()
        },
    )
}

/// A pack that depends on a native module by its UUID, `uuid`.
fn depending_by_uuid(uuid: &str) -> StackSet {
    main_world(
        &format!(r#"{{ "uuid": "{uuid}", "version": [0, 1, 0] }}"#),
        "",
    )
}

/// The UUIDs vanilla knows as native modules.
const NATIVE_MODULE_UUIDS: [&str; 2] = [
    "b26a4d4c-afdf-4690-88f8-931846312678",
    "2bd50a27-ab5f-4f40-a596-3641627c635e",
];

/// A script module whose entry differs in case from the file the pack has.
fn entry_in_another_case() -> StackSet {
    world(vec![script_pack(
        1,
        r#", "entry": "scripts/Main.js""#,
        SERVER,
        &[("scripts/main.js", "")],
    )])
}

/// Every world here, for the tests of what every script rule shares.
pub fn worlds() -> Vec<StackSet> {
    vec![
        entry_naming_no_file(),
        without_an_entry(),
        entry_naming_its_file(),
        depending_on("@minecraft/nope"),
        depending_on("@Minecraft/Server"),
        asking_for_an_unavailable_version(),
        asking_for_two_versions(),
        asking_for_a_stable_version_and_the_beta(),
        depending_by_uuid(NATIVE_MODULE_UUIDS[0]),
        entry_in_another_case(),
    ]
}

/// The entry is looked up with its `scripts/` root removed: a name that is no script file.
#[test]
fn an_entry_that_names_no_file_is_a_missing_main_file_error() {
    assert_eq!(
        loaded(&entry_naming_no_file()),
        [told(
            "script/plugin_missing_main_file",
            Severity::Error,
            "manifest.json",
            "modules/0/entry"
        )]
    );
}

#[test]
fn a_script_module_without_an_entry_is_a_missing_required_field_error() {
    assert_eq!(
        loaded(&without_an_entry()),
        [told(
            "script/plugin_entry_not_supported_missing_required_field",
            Severity::Error,
            "manifest.json",
            "modules/0"
        )]
    );
}

/// The prefix is what is stripped: a file that is there is no finding, and the plugin runs.
#[test]
fn an_entry_that_names_a_file_of_the_pack_is_no_finding_and_the_plugin_runs() {
    let set = entry_naming_its_file();
    assert_eq!(loaded(&set), []);
    assert!(set.behavior.scripts()[0].plugin.is_some());
}

/// A module no engine has is refused, and so is a name in another case: names are matched
/// byte for byte (the dedicated server agrees). The same reference against the server's list
/// of allowed modules is the configuration's to tell (`server_config`).
#[test]
fn a_module_name_no_engine_has_is_unknown_byte_for_byte() {
    for name in ["@minecraft/nope", "@Minecraft/Server"] {
        let set = depending_on(name);
        assert_eq!(
            loaded(&set),
            [told(
                "script/plugin_unknown_module",
                Severity::Error,
                "manifest.json",
                "dependencies/0"
            )],
            "{name}"
        );
        assert_eq!(set.behavior.scripts()[0].plugin, None, "{name}");
    }
}

#[test]
fn a_version_no_engine_has_is_unavailable() {
    assert_eq!(
        loaded(&asking_for_an_unavailable_version()),
        [told(
            "core/script_module_version_unavailable",
            Severity::Error,
            "manifest.json",
            "dependencies/0"
        )]
    );
}

#[test]
fn two_versions_of_one_module_conflict_at_the_second() {
    assert_eq!(
        loaded(&asking_for_two_versions()),
        [told(
            "core/script_module_version_conflict",
            Severity::Error,
            "manifest.json",
            "dependencies/1"
        )]
    );
}

/// A stable request that the beta version another request names serves is promoted: a lint
/// of the load, and the plugin runs (the Beta APIs let the beta request through).
#[test]
fn a_stable_request_the_beta_serves_is_promoted_with_an_information() {
    let set = asking_for_a_stable_version_and_the_beta();
    assert_eq!(
        loaded(&set),
        [told(
            "core/script_module_promoted",
            Severity::Info,
            "manifest.json",
            "dependencies/0"
        )]
    );
    assert!(set.behavior.scripts()[0].plugin.is_some());
}

#[test]
fn each_pack_of_a_stack_is_told_its_own_faulty_request_once() {
    let two = world(vec![
        script_pack(
            1,
            MAIN,
            r#"{ "module_name": "@minecraft/server", "version": "9.9.9" }"#,
            &[("scripts/main.js", "")],
        ),
        script_pack(
            2,
            MAIN,
            r#"{ "module_name": "@minecraft/server", "version": "8.8.8" }"#,
            &[("scripts/main.js", "")],
        ),
    ]);
    let unavailable: Vec<_> = two
        .load_all()
        .iter()
        .filter(|f| f.code.id() == "core/script_module_version_unavailable")
        .map(|f| f.location.pack.clone())
        .collect();
    assert_eq!(unavailable.len(), 2);
    assert_ne!(unavailable[0], unavailable[1]);
}

#[test]
fn a_dependency_by_the_uuid_of_a_native_module_is_a_deprecation_warning() {
    assert_eq!(
        loaded(&depending_by_uuid(NATIVE_MODULE_UUIDS[0])),
        [told(
            "script/plugin_dependency_by_uuid",
            Severity::Warning,
            "manifest.json",
            "dependencies/0"
        )]
    );
}

#[test]
fn a_dependency_by_the_uuid_of_a_native_module_stands_for_its_version_0_1_0() {
    let set = depending_by_uuid(NATIVE_MODULE_UUIDS[0]);
    let plugin = set.behavior.scripts()[0].plugin.as_ref().expect("it runs");
    let resolved: Vec<(&str, String)> = plugin
        .dependencies
        .iter()
        .map(|d| (d.module_name.as_str(), d.resolved.to_string()))
        .collect();
    assert_eq!(resolved, [("@minecraft/server", "0.1.0".to_owned())]);
}

/// The UUID names a native module, not a pack: no pack of the world has it, and the pack that
/// depends on it is on the stack all the same.
#[test]
fn a_dependency_on_either_native_module_uuid_hides_no_pack() {
    for uuid in NATIVE_MODULE_UUIDS {
        let set = depending_by_uuid(uuid);
        assert_eq!(set.behavior.packs().len(), 1, "{uuid}");
        assert!(
            set.selection()
                .iter()
                .all(|finding| finding.code.id() != "core/missing_dependency"),
            "{uuid}"
        );
    }
}

/// Any UUID but the two vanilla knows is a pack's, and a pack no one has hides the pack that
/// depends on it.
#[test]
fn a_dependency_on_any_other_uuid_is_a_missing_pack_dependency() {
    for uuid in [
        "b26a4d4c-afdf-4690-88f8-931846312679",
        "00000000-0000-4000-8000-0000000000aa",
    ] {
        let set = depending_by_uuid(uuid);
        let missing = set
            .selection()
            .iter()
            .filter(|finding| finding.code.id() == "core/missing_dependency")
            .count();
        assert_eq!((set.behavior.packs().len(), missing), (0, 1), "{uuid}");
    }
}

#[test]
fn an_entry_in_another_case_than_its_file_is_a_missing_main_file_error() {
    assert_eq!(
        loaded(&entry_in_another_case()),
        [told(
            "script/plugin_missing_main_file",
            Severity::Error,
            "manifest.json",
            "modules/0/entry"
        )]
    );
}

#[test]
fn the_missing_main_file_names_the_file_of_the_other_case_as_its_hint() {
    let set = entry_in_another_case();
    let finding = set.behavior.scripts()[0]
        .findings()
        .next()
        .expect("the finding");
    assert_eq!(
        finding.detail.as_deref(),
        Some(&DiagnosticDetail::Reference {
            kind: "script file",
            id: "Main.js".to_owned(),
            hint: Some(ReferenceHint::CaseMismatch("main.js".to_owned())),
        })
    );
}

#[test]
fn the_missing_main_file_is_told_with_the_game_s_line() {
    let set = entry_in_another_case();
    let finding = set.behavior.scripts()[0]
        .findings()
        .next()
        .expect("the finding");
    assert_eq!(
        finding.code.to_string(),
        "Plugin [bp 1 - 1.0.0] - does not contain main file [Main.js]."
    );
}
