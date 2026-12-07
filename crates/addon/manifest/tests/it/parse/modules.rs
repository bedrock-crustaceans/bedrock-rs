//! The modules: their types, their UUIDs and the pack type they decide.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::pack_identity::PackType;
use bedrock_addon_manifest::{ManifestFormat, ModuleType};

use crate::common::{
    HEADER, fixture, format_2, format_3, has, loads, parse, rejected, with_engine,
};

#[test]
fn two_modules_with_one_uuid_are_both_kept() {
    let document = parse(&with_engine("modules_duplicate_uuid.json")).unwrap();
    assert_eq!(document.modules.len(), 2);
    assert_eq!(document.modules[0].uuid, document.modules[1].uuid);
}

#[test]
fn the_lenient_path_substitutes_resources_for_an_unknown_module_type() {
    let document = parse(&fixture("malformed/modules_unknown_type_fv0.json")).unwrap();
    assert_eq!(document.modules[0].module_type, ModuleType::Resources);
}

#[test]
fn a_module_with_the_header_uuid_is_refused_from_format_1() {
    let text = format_2("", "").replace("22222222-2222-2222-2222-222222222222", HEADER);
    let diagnostics = rejected(&text);
    assert!(has(
        &diagnostics,
        Severity::Error,
        "header/uuid",
        |c| matches!(c.id(), "core/duplicate_uuid")
    ));
}

#[test]
fn a_format_0_module_with_the_header_uuid_gets_another_uuid_with_a_warning() {
    let text = format!(
        r#"{{ "format_version": 0, "header": {{ "name": "Old", "pack_id": "{HEADER}",
           "packs_version": [1, 0, 0],
           "modules": [ {{ "type": "data", "uuid": "{HEADER}", "version": [1, 0, 0] }} ] }} }}"#
    );
    let document = loads(&text);
    assert!(has(
        document.diagnostics(),
        Severity::Warning,
        "header/pack_id",
        |c| matches!(c.id(), "core/duplicate_uuid")
    ));
    assert_ne!(document.header.uuid, document.modules[0].uuid);
    assert_eq!(document.format, ManifestFormat::V1);
    assert_eq!(document.original_format, ManifestFormat::V0);
}

/// A manifest of two modules, `first` then `last`.
fn two_modules(first: &str, last: &str) -> String {
    format!(
        r#"{{ "format_version": 2, "header": {{ "name": "x", "uuid": "{HEADER}", "version": [1, 0, 0] }},
           "modules": [
             {{ "type": "{first}", "uuid": "22222222-2222-2222-2222-222222222222", "version": [1, 0, 0] }},
             {{ "type": "{last}", "uuid": "33333333-3333-3333-3333-333333333333", "version": [1, 0, 0] }} ] }}"#
    )
}

#[test]
fn the_last_module_decides_the_pack_type() {
    assert_eq!(
        loads(&two_modules("resources", "skin_pack")).pack_type(),
        PackType::Skins
    );
    assert_eq!(
        loads(&two_modules("skin_pack", "persona_piece")).pack_type(),
        PackType::PersonaPiece
    );
}

/// Modules of different behaviour / resource kinds are refused (`MultipleModules`).
#[test]
fn modules_of_a_behavior_and_a_resource_kind_are_refused() {
    let diagnostics = rejected(&two_modules("data", "resources"));
    assert!(has(&diagnostics, Severity::Error, "modules", |c| matches!(
        c.id(),
        "core/multiple_modules"
    )));
}

// No `min_engine_version` in the header: like every pack type but behaviour and resource packs,
// a music pack gets the "manifest property ignored" warning for one (what the game does for a
// music pack is not known).
#[test]
fn music_module_reads_as_pack_type_music() {
    let document = loads(
        r#"{"format_version":2,"header":{"name":"m","uuid":"d0fea28d-f732-444b-b94c-16bf45255478","version":[1,0,0]},"modules":[{"type":"music","uuid":"6b7c1a4e-0000-4000-8000-000000000001","version":[1,0,0]}]}"#,
    );
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
    assert_eq!(document.modules[0].module_type, ModuleType::Music);
    assert_eq!(document.pack_type(), PackType::Music);
}

/// `test/resource_packs/test_agent/manifest.json` of the 1.26.70 client, verbatim: the one
/// pack of the game with an `app_script` module, which makes it a resource pack.
const TEST_AGENT: &str = r#"{
    "format_version": 3,
    "header": {
        "description": "App-scoped helper scripts for the TestAgent's Game_ExecuteAppScript JSON-RPC method",
        "name": "Test Agent",
        "uuid": "6f50fb1a-8252-4e01-9094-b8b151c6a8ca",
        "version": "1.0.0",
        "min_engine_version": "1.26.0"
    },
    "modules": [
        {
            "description": "Test agent app script helpers",
            "type": "app_script",
            "uuid": "93246f76-5a69-440a-a4e3-70ad3f50e019",
            "version": "1.0.0",
            "language": "javascript",
            "entry": "app_scripts/index.js"
        },
        {
            "description": "Test agent resources",
            "type": "resources",
            "uuid": "61fd8489-c00f-40a8-abdf-36cfbb871b21",
            "version": "1.0.0"
        }
    ],
    "dependencies": [
        {
            "module_name": "@minecraft/app-multiplayer-game",
            "version": "1.0.0-beta"
        }
    ]
}"#;

#[test]
fn an_app_script_module_declares_a_resource_pack() {
    let document = loads(TEST_AGENT);
    assert_eq!(document.modules[0].module_type, ModuleType::AppScript);
    assert_eq!(document.pack_type(), PackType::Resource);
    assert!(
        !document
            .diagnostics()
            .iter()
            .any(|d| d.severity >= Severity::Warning),
        "{:?}",
        document.diagnostics()
    );
}

#[test]
fn the_module_type_table_names_each_type_and_its_pack_type() {
    let table = [
        ("invalid", PackType::Invalid),
        ("addon", PackType::Addon),
        ("data", PackType::Behavior),
        ("plugin", PackType::Behavior),
        ("client_data", PackType::Behavior),
        ("interface", PackType::Behavior),
        ("behaviorpack", PackType::Behavior),
        ("script", PackType::Behavior),
        ("resourcepack", PackType::Resource),
        ("resources", PackType::Resource),
        ("client_script", PackType::Resource),
        ("world_template", PackType::WorldTemplate),
        ("worldtemplate", PackType::WorldTemplate),
        ("skin_pack", PackType::Skins),
        ("skinpack", PackType::Skins),
        ("persona_piece", PackType::PersonaPiece),
        ("app_script", PackType::Resource),
        ("music", PackType::Music),
    ];
    assert_eq!(
        table.len(),
        ModuleType::ALL.len(),
        "a row for every module type"
    );
    for (name, pack_type) in table {
        let ty = ModuleType::from_name(name).unwrap();
        assert_eq!(ty.name(), name);
        assert_eq!(ty.pack_type(), pack_type, "{name}");
    }
    assert_eq!(ModuleType::from_name("javascript"), None);
}

/// Module types are matched exactly: no case folding at all.
#[test]
fn a_module_type_is_matched_with_its_case() {
    let diagnostics =
        rejected(&format_2("", "").replace("\"type\": \"data\"", "\"type\": \"DATA\""));
    assert!(has(
        &diagnostics,
        Severity::Error,
        "modules/0/type",
        |c| matches!(c.id(), "core/manifest_invalid_value")
    ));
}

#[test]
fn an_unknown_member_of_a_format_3_module_is_refused() {
    let module = rejected(&format_3("", "").replace(
        "\"type\": \"resources\",",
        "\"type\": \"resources\", \"main\": \"x\",",
    ));
    assert!(has(
        &module,
        Severity::Error,
        "modules/0/main",
        |c| matches!(c.id(), "core/unrecognized_field")
    ));
}
