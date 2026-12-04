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

#[test]
fn the_module_type_table_has_sixteen_names() {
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
    ];
    assert_eq!(ModuleType::ALL.len(), 16);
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
