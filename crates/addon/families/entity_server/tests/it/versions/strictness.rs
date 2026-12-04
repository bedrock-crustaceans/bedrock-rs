//! Strictness by version: an unknown or bad member refuses an entity from 1.21.89 on, and a
//! component read at its typed version is strict. The severity of an unknown member or
//! component is what each format version tells of the same small documents, through both of the reader's paths. A document at 1.26.50, 1.26.60 or beta
//! is read by the newest struct's reader; one at 1.21.88, 1.21.89 or 1.26.20 is read by an older
//! struct and carried to the newest by the steps (`into_latest`). Each finding is graded where
//! it is raised, by the format version of the document; the tables pin what that gives.

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_entity_server::Entity;

use crate::common::{
    FAILED_TO_LOAD, PARSE_ERRORS, codes, cx, doc, engine_component, outcome, parse_findings, stable,
};

/// The versions, oldest first: the last unstrict slice, the first strict one, the
/// `entity_version` slice, the newest struct's own slice and the one before, and beta.
const VERSIONS: [&str; 6] = [
    "1.21.88", "1.21.89", "1.26.20", "1.26.50", "1.26.60", "beta",
];

/// What each version tells of `payload`: `version loaded|refused` then one line per finding
/// at information or above, `severity code path`. The beta document is read with the Beta APIs
/// toggle on, which its envelope needs.
fn told(payload: &str) -> String {
    let mut out = String::new();
    for version in VERSIONS {
        let mut context = cx();
        context.beta_apis = version == "beta";
        let path = PackPath::new("entities/test.json").unwrap();
        let text = doc(version, payload);
        let (found, loaded) = match Entity::parse(&path, text.as_bytes(), &context) {
            Ok(document) => (document.diagnostics().clone(), true),
            Err(rejected) => (rejected.diagnostics, false),
        };
        out.push_str(version);
        out.push_str(if loaded { " loaded\n" } else { " refused\n" });
        for finding in found.iter().filter(|f| f.severity >= Severity::Info) {
            let _ = writeln!(
                out,
                "  {:?} {} {}",
                finding.severity,
                finding.code.id(),
                finding.location.json_path
            );
        }
    }
    out
}

#[test]
fn an_unknown_root_member_is_graded_by_the_version() {
    let found =
        told(r#"{"description": {"identifier": "demo:x"}, "components": {}, "made_up": {}}"#);
    assert_eq!(
        found,
        r"1.21.88 loaded
  Warning core/unrecognized_field minecraft:entity/made_up
1.21.89 refused
  Error core/unrecognized_field minecraft:entity/made_up
  Error entity_server/failed_to_load 
1.26.20 refused
  Error core/unrecognized_field minecraft:entity/made_up
  Error entity_server/failed_to_load 
1.26.50 refused
  Error core/unrecognized_field minecraft:entity/made_up
  Error entity_server/failed_to_load 
1.26.60 refused
  Error core/unrecognized_field minecraft:entity/made_up
  Error entity_server/failed_to_load 
beta refused
  Error core/unrecognized_field minecraft:entity/made_up
  Error entity_server/failed_to_load 
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_description_member_is_graded_by_the_version() {
    let found =
        told(r#"{"description": {"identifier": "demo:x", "demo_note": 1}, "components": {}}"#);
    assert_eq!(
        found,
        r"1.21.88 loaded
  Warning core/unrecognized_field minecraft:entity/description/demo_note
1.21.89 refused
  Error core/unrecognized_field minecraft:entity/description/demo_note
  Error entity_server/failed_to_load 
1.26.20 refused
  Error core/unrecognized_field minecraft:entity/description/demo_note
  Error entity_server/failed_to_load 
1.26.50 refused
  Error core/unrecognized_field minecraft:entity/description/demo_note
  Error entity_server/failed_to_load 
1.26.60 refused
  Error core/unrecognized_field minecraft:entity/description/demo_note
  Error entity_server/failed_to_load 
beta refused
  Error core/unrecognized_field minecraft:entity/description/demo_note
  Error entity_server/failed_to_load 
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_component_is_graded_by_the_version() {
    let found =
        told(r#"{"description": {"identifier": "demo:x"}, "components": {"demo:made_up": {}}}"#);
    assert_eq!(
        found,
        r"1.21.88 loaded
  Warning core/unrecognized_component minecraft:entity/components/demo:made_up
1.21.89 refused
  Error core/unrecognized_component minecraft:entity/components/demo:made_up
  Error entity_server/failed_to_load 
1.26.20 refused
  Error core/unrecognized_component minecraft:entity/components/demo:made_up
  Error entity_server/failed_to_load 
1.26.50 refused
  Error core/unrecognized_component minecraft:entity/components/demo:made_up
  Error entity_server/failed_to_load 
1.26.60 refused
  Error core/unrecognized_component minecraft:entity/components/demo:made_up
  Error entity_server/failed_to_load 
beta refused
  Error core/unrecognized_component minecraft:entity/components/demo:made_up
  Error entity_server/failed_to_load 
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_member_of_a_typed_component_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:pushable_by_block": {"unexpected_field": 1}}}"#,
    );
    assert_eq!(
        found,
        r"1.21.88 loaded
  Error core/child_not_valid minecraft:entity/components/minecraft:pushable_by_block/unexpected_field
  Info core/value_rewritten minecraft:entity/components/minecraft:pushable_by_block
  Info core/dropped_field minecraft:entity/components/minecraft:pushable_by_block/unexpected_field
1.21.89 loaded
  Error core/child_not_valid minecraft:entity/components/minecraft:pushable_by_block/unexpected_field
  Info core/value_rewritten minecraft:entity/components/minecraft:pushable_by_block
  Info core/dropped_field minecraft:entity/components/minecraft:pushable_by_block/unexpected_field
1.26.20 loaded
  Error core/child_not_valid minecraft:entity/components/minecraft:pushable_by_block/unexpected_field
  Info core/value_rewritten minecraft:entity/components/minecraft:pushable_by_block
  Info core/dropped_field minecraft:entity/components/minecraft:pushable_by_block/unexpected_field
1.26.50 loaded
  Error core/child_not_valid minecraft:entity/components/minecraft:pushable_by_block/unexpected_field
  Info core/value_rewritten minecraft:entity/components/minecraft:pushable_by_block
  Info core/dropped_field minecraft:entity/components/minecraft:pushable_by_block/unexpected_field
1.26.60 refused
  Error core/unrecognized_field minecraft:entity/components/minecraft:pushable_by_block/unexpected_field
  Error entity_server/failed_to_load 
beta refused
  Error core/unrecognized_field minecraft:entity/components/minecraft:pushable_by_block/unexpected_field
  Error entity_server/failed_to_load 
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_member_of_a_goal_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:behavior.float": {"priority": 1, "plain": 1}}}"#,
    );
    assert_eq!(
        found,
        r"1.21.88 loaded
  Info core/unrecognized_field minecraft:entity/components/minecraft:behavior.float/plain
1.21.89 loaded
  Info core/unrecognized_field minecraft:entity/components/minecraft:behavior.float/plain
1.26.20 refused
  Error core/unrecognized_field minecraft:entity/components/minecraft:behavior.float/plain
  Error entity_server/failed_to_load 
1.26.50 refused
  Error core/unrecognized_field minecraft:entity/components/minecraft:behavior.float/plain
  Error entity_server/failed_to_load 
1.26.60 refused
  Error core/unrecognized_field minecraft:entity/components/minecraft:behavior.float/plain
  Error entity_server/failed_to_load 
beta refused
  Error core/unrecognized_field minecraft:entity/components/minecraft:behavior.float/plain
  Error entity_server/failed_to_load 
",
        "\n{found}"
    );
}

#[test]
fn an_unknown_member_of_a_component_group_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {}, "component_groups": {"g": {"demo:made_up": {}, "minecraft:pushable_by_block": {"unexpected_field": 1}}}}"#,
    );
    assert_eq!(
        found,
        r"1.21.88 loaded
  Warning core/unrecognized_component minecraft:entity/component_groups/g/demo:made_up
  Error core/child_not_valid minecraft:entity/component_groups/g/minecraft:pushable_by_block/unexpected_field
  Info core/value_rewritten minecraft:entity/component_groups/g/minecraft:pushable_by_block
  Info core/dropped_field minecraft:entity/component_groups/g/minecraft:pushable_by_block/unexpected_field
1.21.89 refused
  Error core/unrecognized_component minecraft:entity/component_groups/g/demo:made_up
  Error core/child_not_valid minecraft:entity/component_groups/g/minecraft:pushable_by_block/unexpected_field
  Info core/value_rewritten minecraft:entity/component_groups/g/minecraft:pushable_by_block
  Info core/dropped_field minecraft:entity/component_groups/g/minecraft:pushable_by_block/unexpected_field
  Error entity_server/failed_to_load 
1.26.20 refused
  Error core/unrecognized_component minecraft:entity/component_groups/g/demo:made_up
  Error core/child_not_valid minecraft:entity/component_groups/g/minecraft:pushable_by_block/unexpected_field
  Info core/value_rewritten minecraft:entity/component_groups/g/minecraft:pushable_by_block
  Info core/dropped_field minecraft:entity/component_groups/g/minecraft:pushable_by_block/unexpected_field
  Error entity_server/failed_to_load 
1.26.50 refused
  Error core/unrecognized_component minecraft:entity/component_groups/g/demo:made_up
  Error core/child_not_valid minecraft:entity/component_groups/g/minecraft:pushable_by_block/unexpected_field
  Info core/value_rewritten minecraft:entity/component_groups/g/minecraft:pushable_by_block
  Info core/dropped_field minecraft:entity/component_groups/g/minecraft:pushable_by_block/unexpected_field
  Error entity_server/failed_to_load 
1.26.60 refused
  Error core/unrecognized_component minecraft:entity/component_groups/g/demo:made_up
  Error core/unrecognized_field minecraft:entity/component_groups/g/minecraft:pushable_by_block/unexpected_field
  Error entity_server/failed_to_load 
beta refused
  Error core/unrecognized_component minecraft:entity/component_groups/g/demo:made_up
  Error core/unrecognized_field minecraft:entity/component_groups/g/minecraft:pushable_by_block/unexpected_field
  Error entity_server/failed_to_load 
",
        "\n{found}"
    );
}

/// A deprecated component is told in the validate phase (cereal's "not present in the
/// Schema" line), graded by the document's version.
#[test]
fn a_deprecated_component_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:foot_size": {"value": 1}}}"#,
    );
    assert_eq!(
        found,
        r"1.21.88 loaded
  Warning core/component_not_in_schema minecraft:entity/components/minecraft:foot_size
1.21.89 refused
  Error core/component_not_in_schema minecraft:entity/components/minecraft:foot_size
  Error entity_server/failed_to_load 
1.26.20 refused
  Error core/component_not_in_schema minecraft:entity/components/minecraft:foot_size
  Error entity_server/failed_to_load 
1.26.50 refused
  Error core/component_not_in_schema minecraft:entity/components/minecraft:foot_size
  Error entity_server/failed_to_load 
1.26.60 refused
  Error core/component_not_in_schema minecraft:entity/components/minecraft:foot_size
  Error entity_server/failed_to_load 
beta refused
  Error core/no_parser_for_version 
",
        "\n{found}"
    );
}

/// A member inside `description/entity_version` that its hand checks do not read, and the
/// `entity_version` and `upgrades` members themselves below 1.26.20: below 1.26.20 only the
/// member itself is told, and from 1.26.20 on the members below it are information.
#[test]
fn an_unread_member_of_entity_version_is_graded_by_the_version() {
    let found = told(
        r#"{"description": {"identifier": "demo:x", "entity_version": {"upgrades": [{"upgrade_to": 1, "name": "h", "zz": 3}], "yy": 4}}, "components": {}, "upgrades": {"h": {}}}"#,
    );
    assert_eq!(
        found,
        r"1.21.88 loaded
  Warning core/unrecognized_field minecraft:entity/description/entity_version
  Warning core/unrecognized_field minecraft:entity/upgrades
1.21.89 refused
  Error core/unrecognized_field minecraft:entity/description/entity_version
  Error core/unrecognized_field minecraft:entity/upgrades
  Error entity_server/failed_to_load 
1.26.20 loaded
  Info core/turn_on_toggle_before minecraft:entity/description/entity_version
  Info core/unrecognized_field minecraft:entity/description/entity_version/yy
  Info core/unrecognized_field minecraft:entity/description/entity_version/upgrades/0/zz
1.26.50 loaded
  Info core/unrecognized_field minecraft:entity/description/entity_version/yy
  Info core/unrecognized_field minecraft:entity/description/entity_version/upgrades/0/zz
1.26.60 loaded
  Info core/unrecognized_field minecraft:entity/description/entity_version/yy
  Info core/unrecognized_field minecraft:entity/description/entity_version/upgrades/0/zz
beta refused
  Info core/unrecognized_field minecraft:entity/description/entity_version/yy
  Info core/unrecognized_field minecraft:entity/description/entity_version/upgrades/0/zz
  Error core/no_parser_for_version 
",
        "\n{found}"
    );
}

/// At the target version 1.26.50 (`InsomniaTargetWrongThresholdType`,
/// `InstantDespawnTargetWrongValueType`, `InstantDespawnTargetUnknownField`, all
/// `…_IsRejected`): a wrong type or an unknown member of a typed component refuses the whole
/// entity, with the member's entry and then vanilla's closing line.
#[test]
fn a_bad_member_of_a_typed_component_at_its_typed_version_refuses_the_entity() {
    for (key, fixture, member) in [
        (
            "minecraft:insomnia",
            "component/insomnia_days_as_text.json",
            "days_until_insomnia",
        ),
        (
            "minecraft:instant_despawn",
            "component/remove_child_entities_as_text.json",
            "remove_child_entities",
        ),
        (
            "minecraft:instant_despawn",
            "component/unexpected_field.json",
            "unexpected_field",
        ),
    ] {
        let (told, texts, loaded) = parse_findings(&engine_component("1.26.50", key, fixture));
        assert!(!loaded, "{fixture}: {told:#?}");
        let at = format!("minecraft:entity/components/{key}/{member}");
        assert!(
            told.iter()
                .any(|t| t.starts_with("Error ") && t.ends_with(&at)),
            "{fixture}: {told:#?}"
        );
        let last = texts.last().expect("an error");
        assert!(
            last.starts_with(&format!(
                "{FAILED_TO_LOAD}{PARSE_ERRORS}components/{key}/{member}: "
            )),
            "{fixture}: {texts:#?}"
        );
    }
}

/// The same snippets in a 1.26.40 document, below the typed version
/// (`…Legacy…_UsesThreeDayDefault`, `…_UsesFalseDefault`): the legacy reader is a schema
/// reader, strict from 1.15.0, so the line is the game's at error level, kept, and the entity
/// loads with the component at its defaults (the game tests' "uses the default").
#[test]
fn a_bad_member_of_a_component_below_its_typed_version_is_a_kept_error_with_the_game_s_text() {
    for (key, fixture, member, text) in [
        (
            "minecraft:insomnia",
            "component/insomnia_days_as_text.json",
            "days_until_insomnia",
            "unknown child schema option type.  Allowed types:  'float'",
        ),
        (
            "minecraft:instant_despawn",
            "component/remove_child_entities_as_text.json",
            "remove_child_entities",
            "unknown child schema option type.  Allowed types:  'bool'",
        ),
        (
            "minecraft:instant_despawn",
            "component/unexpected_field.json",
            "unexpected_field",
            "child 'unexpected_field' not valid here.",
        ),
    ] {
        let (told, texts, loaded) = parse_findings(&engine_component("1.26.40", key, fixture));
        assert!(loaded, "{fixture}: {told:#?}");
        let at = format!("minecraft:entity/components/{key}/{member}");
        assert!(
            told.iter()
                .any(|t| t.starts_with("Error ") && t.ends_with(&at)),
            "{fixture}: {told:#?}"
        );
        assert!(texts.iter().any(|t| t == text), "{fixture}: {texts:#?}");
    }
}

/// The game's snippets of valid members load without a warning or an error, below the typed version and at it.
#[test]
fn valid_insomnia_and_instant_despawn_members_load_without_a_finding_at_1_26_40_and_1_26_50() {
    for version in ["1.26.40", "1.26.50"] {
        for (key, fixture) in [
            (
                "minecraft:insomnia",
                "component/insomnia_fractional_days.json",
            ),
            ("minecraft:insomnia", "component/empty.json"),
            (
                "minecraft:instant_despawn",
                "component/remove_child_entities_true.json",
            ),
            (
                "minecraft:instant_despawn",
                "component/remove_child_entities_false.json",
            ),
            ("minecraft:instant_despawn", "component/empty.json"),
        ] {
            let (told, _, loaded) = parse_findings(&engine_component(version, key, fixture));
            assert!(loaded, "{version} {fixture}: {told:#?}");
            assert!(
                told.iter()
                    .all(|t| !t.starts_with("Error") && !t.starts_with("Warning")),
                "{version} {fixture}: {told:#?}"
            );
        }
    }
}

/// From 1.21.89 every slice is registered with the strict mask, so an unknown member of a
/// component read at its typed version refuses the entity, also in a document the steps carry
/// to the newest struct.
#[test]
fn an_unknown_member_of_a_goal_at_its_typed_version_refuses_the_entity() {
    let goal = |version: &str| {
        doc(
            version,
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:behavior.aquatic_charge_attack": {"priority": 1, "made_up": 1}}}"#,
        )
    };
    for version in ["1.26.0", "1.26.50"] {
        let (told, _, loaded) = parse_findings(&goal(version));
        assert!(!loaded, "{version}: {told:#?}");
        assert!(told.contains(&
            "Error core/unrecognized_field minecraft:entity/components/minecraft:behavior.aquatic_charge_attack/made_up".to_owned()), "{version}: {told:#?}");
    }
}

/// An unknown component refuses the entity from 1.21.89, also in a document the steps carry to
/// the newest struct; below 1.21.89 it is a warning.
#[test]
fn an_unknown_component_refuses_the_entity_from_1_21_89() {
    let component = |version: &str| {
        doc(
            version,
            r#"{"description": {"identifier": "demo:x"}, "components": {"demo:made_up": {}}}"#,
        )
    };
    for version in ["1.21.90", "1.26.50"] {
        let (told, _, loaded) = parse_findings(&component(version));
        assert!(!loaded, "{version}: {told:#?}");
        assert!(
            told.contains(
                &"Error core/unrecognized_component minecraft:entity/components/demo:made_up"
                    .to_owned()
            ),
            "{version}: {told:#?}"
        );
    }
    let (told, _, loaded) = parse_findings(&component("1.21.80"));
    assert!(loaded, "{told:#?}");
    assert!(
        told.contains(
            &"Warning core/unrecognized_component minecraft:entity/components/demo:made_up"
                .to_owned()
        ),
        "{told:#?}"
    );
}

/// A component converted from a document below its typed version is read by the legacy
/// reader, outside the strict slice (`behavior.panic`, typed at 1.26.60, in a 1.26.50
/// document): the legacy goal reader reads the keys it knows and nothing
/// else, so the unknown member is an information.
#[test]
fn an_unknown_member_of_a_goal_converted_below_its_typed_version_is_an_information() {
    let (told, _, loaded) = parse_findings(&doc(
        "1.26.50",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:behavior.panic": {"speed_multiplier": 1.25, "made_up": 1}}}"#,
    ));
    assert!(loaded, "{told:#?}");
    assert!(
        told.contains(
            &"Info core/unrecognized_field minecraft:entity/components/minecraft:behavior.panic/made_up"
                .to_owned()
        ),
        "{told:#?}"
    );
}

/// At the 1.26.60 target (`BreakDoor…RejectsUnknownField`,
/// `Attack…RejectsUnknownField`, `Container…RejectsUnknownField` and the wrong types): the
/// components typed at 1.26.60 refuse the entity, the member's entry an error, then the
/// closing line.
#[test]
fn the_components_typed_at_1_26_60_refuse_a_bad_member_at_1_26_60() {
    for (key, fixture, member) in [
        (
            "minecraft:annotation.break_door",
            "component/unexpected_field.json",
            "unexpected_field",
        ),
        (
            "minecraft:attack",
            "component/unexpected_field.json",
            "unexpected_field",
        ),
        (
            "minecraft:inventory",
            "component/unexpected_field.json",
            "unexpected_field",
        ),
        (
            "minecraft:annotation.break_door",
            "component/break_time_as_text.json",
            "break_time",
        ),
        (
            "minecraft:attack",
            "component/damage_as_text.json",
            "damage",
        ),
        (
            "minecraft:inventory",
            "component/inventory_size_as_text.json",
            "inventory_size",
        ),
    ] {
        let (told, texts, loaded) = parse_findings(&engine_component("1.26.60", key, fixture));
        assert!(!loaded, "{key} {fixture}: {told:#?}");
        let at = format!("minecraft:entity/components/{key}/{member}");
        assert!(
            told.iter()
                .any(|t| t.starts_with("Error ") && t.ends_with(&at)),
            "{key} {fixture}: {told:#?}"
        );
        assert!(
            texts.last().is_some_and(|t| t.starts_with(FAILED_TO_LOAD)),
            "{key} {fixture}: {texts:#?}"
        );
    }
}

/// The hand-written legacy `attack` reader reads four keys and passes over the rest: an information.
#[test]
fn an_unknown_member_of_attack_in_a_1_26_50_document_is_an_information() {
    let (told, _, loaded) = parse_findings(&engine_component(
        "1.26.50",
        "minecraft:attack",
        "component/unexpected_field.json",
    ));
    assert!(loaded, "{told:#?}");
    assert!(
        told.contains(
            &"Info core/unrecognized_field minecraft:entity/components/minecraft:attack/unexpected_field"
                .to_owned()
        ),
        "{told:#?}"
    );
}

/// Two unknown members, of the payload and of the description: from 1.21.89 (a strict slice)
/// each refuses the entity, below it each is a warning.
#[test]
fn unknown_members_refuse_a_1_26_50_entity_and_are_warnings_in_a_1_21_80_one() {
    let payload = r#"{
      "description": { "identifier": "demo:x", "demo_note": 1 },
      "components": {},
      "demo_root": true
    }"#;
    let refused = outcome(&doc("1.26.50", payload), &cx());
    assert!(refused.value.is_none());
    assert_eq!(
        codes(&refused.diagnostics, Severity::Error),
        ["core/unrecognized_field", "core/unrecognized_field"],
        "{:#?}",
        refused.diagnostics
    );
    let (_, diagnostics) = stable(&doc("1.21.80", payload), &cx());
    assert_eq!(
        codes(&diagnostics, Severity::Warning),
        ["core/unrecognized_field", "core/unrecognized_field"],
        "{diagnostics:#?}"
    );
}
