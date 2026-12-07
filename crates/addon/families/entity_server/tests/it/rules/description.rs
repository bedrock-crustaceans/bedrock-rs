//! The rules of the description: the identifier, aliases, `entity_version` and properties.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Severity};
use bedrock_addon_family_entity_server::PropertyDefault;
use bedrock_addon_family_entity_server::codes as entity_codes;

use crate::common::{
    codes, cx, doc, json, outcome, payload_with, refusing_codes, stable, with_code,
};

#[test]
fn a_custom_minecraft_identifier_is_rejected() {
    assert_eq!(
        refusing_codes("1.26.50", &payload_with("minecraft:my_mob", ""), &cx()),
        ["core/namespace_rule"]
    );
    // The rule's text is ours, so none is attached.
    let outcome = outcome(
        &doc("1.26.50", &payload_with("minecraft:my_mob", "")),
        &cx(),
    );
    assert_eq!(
        with_code(&outcome.diagnostics, "core/namespace_rule")[0].code,
        Code::from(&core_codes::NAMESPACE_RULE)
    );
}

#[test]
fn a_vanilla_override_may_use_the_minecraft_namespace() {
    stable(&doc("1.26.50", &payload_with("minecraft:cow", "")), &cx());
}

#[test]
fn a_base_game_pack_may_use_any_minecraft_identifier() {
    let mut base = cx();
    base.is_base_game_pack = true;
    stable(
        &doc("1.26.50", &payload_with("minecraft:my_mob", "")),
        &base,
    );
}

#[test]
fn a_leading_digit_warns_below_1_20_30_and_is_rejected_from_it() {
    let (_, found) = stable(&doc("1.20.20", &payload_with("x:1abc", "")), &cx());
    assert_eq!(codes(&found, Severity::Info), ["core/invalid_value"]);
    assert_eq!(
        refusing_codes("1.20.30", &payload_with("x:1abc", ""), &cx()),
        ["core/invalid_value"]
    );
}

#[test]
fn an_identifier_without_namespace_is_rejected() {
    assert_eq!(
        refusing_codes("1.26.50", &payload_with("nonamespace", ""), &cx()),
        ["core/namespace_rule"]
    );
}

#[test]
fn aliases_below_1_21_10_move_to_the_side_car_with_a_warning() {
    let payload = r#"{ "description": { "identifier": "demo:x", "aliases": { "demo:y": {} } }, "components": {} }"#;
    let (entity, found) = stable(&doc("1.21.0", payload), &cx());
    assert_eq!(codes(&found, Severity::Info), ["core/deprecated_member"]);
    let side_car = entity.deprecated.as_ref().expect("the side-car");
    assert_eq!(side_car.aliases["demo:y"], json("{}"));
    assert_eq!(crate::common::reparse(&entity), entity);
}

#[test]
fn aliases_from_1_21_10_are_dropped_with_vanilla_s_text() {
    let payload = r#"{ "description": { "identifier": "demo:x", "aliases": { "demo:y": {} } }, "components": {} }"#;
    let (entity, found) = stable(&doc("1.21.10", payload), &cx());
    assert!(entity.deprecated.is_none());
    let deprecated = with_code(&found, "entity_server/aliases_deprecated");
    assert_eq!(
        deprecated[0].code,
        Code::from(&entity_codes::ALIASES_DEPRECATED)
    );
}

fn versioned(version_json: &str, upgrades: &str) -> String {
    format!(
        r#"{{ "description": {{ "identifier": "x:golem", "entity_version": {version_json} }}, "components": {{}}, "upgrades": {upgrades} }}"#
    )
}

const HANDLERS: &str = r#"{ "x:v1": { "add": { "component_groups": [] } }, "x:v2": {} }"#;

#[test]
fn entity_version_loads_at_1_26_30() {
    let text = doc(
        "1.26.30",
        &versioned(
            r#"{ "upgrades": [ { "upgrade_to": 1, "name": "x:v1" }, { "upgrade_to": 2, "name": "x:v2" } ] }"#,
            HANDLERS,
        ),
    );
    let (entity, found) = stable(&text, &cx());
    assert!(found.is_empty(), "{found:#?}");
    let version = entity.description.entity_version.as_ref().unwrap();
    assert_eq!(version.upgrades.len(), 2);
    assert_eq!(entity.upgrades.len(), 2);
    assert_eq!(crate::common::reparse(&entity), entity);
}

#[test]
fn entity_version_at_1_26_20_without_upcoming_creator_features_loads_with_a_note() {
    let text = doc(
        "1.26.20",
        &versioned(
            r#"{ "upgrades": [ { "upgrade_to": 1, "name": "x:v1" } ] }"#,
            HANDLERS,
        ),
    );
    let (entity, found) = stable(&text, &cx());
    // 1.26.60 has no such gate: the changelog's toggle is told as an
    // information of the crate's own, and the version and its handlers load.
    assert!(codes(&found, Severity::Warning).is_empty(), "{found:#?}");
    assert_eq!(
        codes(&found, Severity::Info),
        ["core/turn_on_toggle_before"]
    );
    assert_eq!(
        found.iter().next().unwrap().code,
        core_codes::TURN_ON_TOGGLE_BEFORE.with([
            "member".to_string(),
            "entity_version".to_string(),
            bedrock_addon_core::version::FormatVersion::new(1, 26, 30).to_string(),
            "upcoming_creator_features".to_string()
        ])
    );
    assert!(entity.description.entity_version.is_some());
    assert_eq!(entity.upgrades.len(), 2);
    let mut ucf = cx();
    ucf.upcoming_creator_features = true;
    let (entity, found) = stable(&text, &ucf);
    assert!(found.is_empty(), "{found:#?}");
    assert!(entity.description.entity_version.is_some());
}

#[test]
fn entity_version_below_1_26_20_is_an_unknown_member() {
    let text = |version: &str| {
        doc(
            version,
            &versioned(
                r#"{ "upgrades": [ { "upgrade_to": 1, "name": "x:v1" } ] }"#,
                HANDLERS,
            ),
        )
    };
    // From 1.21.89 a strict slice refuses both; below, they are told and not kept.
    let refused = outcome(&text("1.26.10"), &cx());
    assert!(refused.value.is_none());
    assert_eq!(
        codes(&refused.diagnostics, Severity::Error),
        ["core/unrecognized_field", "core/unrecognized_field"]
    );
    let (entity, found) = stable(&text("1.21.80"), &cx());
    assert_eq!(
        codes(&found, Severity::Warning),
        ["core/unrecognized_field", "core/unrecognized_field"]
    );
    assert!(entity.description.entity_version.is_none());
    let payload = bedrock_addon_json::JsonPath::of_keys(["minecraft:entity"]);
    assert!(
        found
            .unknown()
            .get(&payload.child("description"), "entity_version")
            .is_none()
    );
    assert!(found.unknown().get(&payload, "upgrades").is_none());
}

/// One structure check: `entity_version` as written gives `text`, and both members are
/// dropped. The game's checks are kept errors (its level-3 lines, the entity loads
/// versionless); the handler lookup's text is ours, an information.
fn structure(id: &str, version_json: &str, line: &str) {
    let (entity, found) = stable(&doc("1.26.30", &versioned(version_json, HANDLERS)), &cx());
    let invalid = with_code(&found, id);
    assert_eq!(invalid.len(), 1, "{version_json}: {found:#?}");
    if line.starts_with("upgrade handler ") {
        assert_eq!(invalid[0].severity, Severity::Info, "{version_json}");
    } else {
        assert_eq!(
            (invalid[0].severity, invalid[0].kept),
            (Severity::Error, true),
            "{version_json}"
        );
    }
    assert!(
        invalid[0].code.id().starts_with("entity_server/")
            && bedrock_addon_core::diagnostic::testing::same_line(&invalid[0].code, id, line),
        "{version_json}: {:?}",
        invalid[0].code
    );
    assert!(entity.description.entity_version.is_none());
    assert!(entity.upgrades.is_empty());
}

#[test]
fn every_entity_version_structure_check_tells_the_game_s_text() {
    structure(
        "entity_server/version_not_object",
        "[]",
        "Error loading 'entity_version' as it is not a JSON object.",
    );
    structure(
        "entity_server/upgrades_not_array",
        r#"{ "upgrades": {} }"#,
        "Error loading 'entity_version' as 'upgrades' is not an array.",
    );
    structure(
        "entity_server/upgrade_entry_not_object",
        r#"{ "upgrades": [ 1 ] }"#,
        "Error loading 'entity_version' as 'upgrades' contains an entry that is not a JSON object.",
    );
    structure(
        "entity_server/no_integer_upgrade_to",
        r#"{ "upgrades": [ { "upgrade_to": "1", "name": "x:v1" } ] }"#,
        "Error loading 'entity_version' as an upgrade entry does not contain an integer 'upgrade_to'.",
    );
    structure(
        "entity_server/no_string_name",
        r#"{ "upgrades": [ { "upgrade_to": 1 } ] }"#,
        "Error loading 'entity_version' as an upgrade entry does not contain a string 'name'.",
    );
    structure(
        "entity_server/empty_name",
        r#"{ "upgrades": [ { "upgrade_to": 1, "name": "" } ] }"#,
        "Error loading 'entity_version' as an upgrade entry's 'name' is empty.",
    );
    structure(
        "entity_server/upgrade_to_zero",
        r#"{ "upgrades": [ { "upgrade_to": 0, "name": "x:v1" } ] }"#,
        "Error loading 'entity_version' as an upgrade entry 'upgrade_to' version is 0, which is reserved for versionless entities.",
    );
    structure(
        "entity_server/version_not_from_one",
        r#"{ "upgrades": [ { "upgrade_to": 2, "name": "x:v2" } ] }"#,
        "Error loading 'entity_version' as its version does not start at 1.",
    );
    structure(
        "entity_server/version_duplicate",
        r#"{ "upgrades": [ { "upgrade_to": 1, "name": "x:v1" }, { "upgrade_to": 1, "name": "x:v2" } ] }"#,
        "Error loading 'entity_version' as it contains multiple upgrade entries for version 1.",
    );
    structure(
        "entity_server/version_gap",
        r#"{ "upgrades": [ { "upgrade_to": 1, "name": "x:v1" }, { "upgrade_to": 3, "name": "x:v2" } ] }"#,
        "Error loading 'x:golem' as it contains a non-contiguous version between 1 and 3.",
    );
    structure(
        "entity_server/upgrade_handler_undefined",
        r#"{ "upgrades": [ { "upgrade_to": 1, "name": "x:missing" } ] }"#,
        "upgrade handler 'x:missing' is not defined in 'upgrades'",
    );
}

#[test]
fn property_defaults_read_as_expressions_or_values() {
    let text = payload_with(
        "demo:x",
        "",
    )
    .replace(
        r#""identifier": "demo:x" }"#,
        r#""identifier": "demo:x", "properties": {
            "demo:size": { "type": "float", "range": [0, 1], "default": "query.had_component_group('baby') ? 1 : 0" },
            "demo:r": { "type": "float", "range": [0, 1], "default": "math.random(0, 1)" },
            "demo:mood": { "type": "enum", "values": ["a", "b"], "default": "a" }
        } }"#,
    );
    let (entity, found) = stable(&doc("1.26.50", &text), &cx());
    assert!(codes(&found, Severity::Warning).is_empty(), "{found:#?}");
    assert_eq!(
        entity.properties()["demo:mood"].default,
        Some(PropertyDefault::Enum("a".to_owned()))
    );
    assert!(matches!(
        entity.properties()["demo:size"].default,
        Some(PropertyDefault::Expression(_))
    ));
}

/// one bad property (a bad `type`, a bad `range`, a non-scalar `default` or
/// an `int` default outside `i32`) drops the whole property group with "Error loading Actor
/// Properties"; the entity loads, so every finding is a warning.
#[test]
fn a_bad_property_drops_the_whole_property_group() {
    for bad in [
        r#"{"type": "color", "default": 1}"#,
        r#"{"type": "int", "default": 1, "range": [0]}"#,
        r#"{"type": "int", "default": [1]}"#,
        r#"{"type": "int", "default": 3000000000}"#,
    ] {
        let text = doc(
            "1.26.50",
            &format!(
                r#"{{"description": {{"identifier": "x:a", "properties": {{"x:good": {{"type": "bool", "default": true}}, "x:bad": {bad}}}}}, "components": {{}}}}"#
            ),
        );
        let (entity, found) = stable(&text, &cx());
        // Nothing refuses the entity: the group's line is a kept error.
        assert!(!found.has_errors(), "{bad}: {found:#?}");
        assert!(
            entity.properties().is_empty(),
            "{bad}: the group is dropped"
        );
        let dropped = with_code(&found, "entity_server/actor_properties_not_loaded");
        assert_eq!(dropped.len(), 1, "{bad}: {found:#?}");
        assert_eq!(
            dropped[0].code,
            Code::from(&entity_codes::ACTOR_PROPERTIES_NOT_LOADED)
        );
        assert_eq!(
            (dropped[0].severity, dropped[0].kept),
            (Severity::Error, true)
        );
    }
}

// ---- the entity validation functions ----

/// `clear_behaviors_on_component_changes` is read from a `"beta"` description only: another
/// document that writes it, even as `null`, is refused with the game's line at the member.
#[test]
fn clear_behaviors_on_component_changes_outside_beta_refuses_the_entity() {
    for member in ["false", "true", "null"] {
        let text = doc(
            "1.26.70",
            &format!(
                r#"{{"description": {{"identifier": "demo:x", "clear_behaviors_on_component_changes": {member}}}, "components": {{}}}}"#
            ),
        );
        let refused = outcome(&text, &cx());
        assert!(
            refused.value.is_none(),
            "{member}: {:#?}",
            refused.diagnostics
        );
        let told = with_code(&refused.diagnostics, "entity_server/beta_only_field");
        assert_eq!(told.len(), 1, "{member}: {:#?}", refused.diagnostics);
        assert_eq!(
            told[0].code,
            entity_codes::BETA_ONLY_FIELD.with(["clear_behaviors_on_component_changes"])
        );
        assert!(!told[0].kept && told[0].severity == Severity::Error);
        assert_eq!(
            told[0].location.json_path.to_string(),
            "minecraft:entity/description/clear_behaviors_on_component_changes"
        );
        assert!(
            with_code(&refused.diagnostics, "core/unrecognized_field").is_empty(),
            "{member}: {:#?}",
            refused.diagnostics
        );
    }
}

/// The name is a member of the description only: among the components, or those of a group, the
/// game refuses it.
#[test]
fn clear_behaviors_on_component_changes_in_a_component_map_is_an_error() {
    let text = doc(
        "1.26.70",
        r#"{"description": {"identifier": "demo:x"},
            "components": {"clear_behaviors_on_component_changes": true},
            "component_groups": {"demo:g": {"clear_behaviors_on_component_changes": true}}}"#,
    );
    let refused = outcome(&text, &cx());
    assert!(refused.value.is_none(), "{:#?}", refused.diagnostics);
    let told = with_code(
        &refused.diagnostics,
        "entity_server/description_only_component",
    );
    let paths: Vec<_> = told
        .iter()
        .map(|f| f.location.json_path.to_string())
        .collect();
    assert_eq!(
        paths,
        [
            "minecraft:entity/components/clear_behaviors_on_component_changes",
            "minecraft:entity/component_groups/demo:g/clear_behaviors_on_component_changes",
        ]
    );
    assert!(
        with_code(&refused.diagnostics, "core/unrecognized_component").is_empty(),
        "{:#?}",
        refused.diagnostics
    );
}
