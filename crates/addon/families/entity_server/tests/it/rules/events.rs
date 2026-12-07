//! The rules of the events: filters, the groups they name, `randomize` and `sequence`, the
//! responses and their gates.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Severity};

use crate::common::{codes, cx, doc, json, payload_with, stable, with_code};

fn filtered_event() -> String {
    payload_with(
        "demo:x",
        r#""events": { "demo:go": {
            "filters": { "test": "is_family", "value": "pig" },
            "sequence": [ { "filters": { "test": "is_family", "value": "cow" }, "add": { "component_groups": [] } } ]
        } }"#,
    )
}

#[test]
fn a_root_event_filter_below_1_19_20_is_dropped() {
    let (entity, found) = stable(&doc("1.19.10", &filtered_event()), &cx());
    let node = entity.events["demo:go"].node.as_object().unwrap();
    assert!(node.get("filters").is_none());
    // The game drops it without a line: an information of ours.
    assert!(codes(&found, Severity::Warning).is_empty(), "{found:#?}");
    assert_eq!(codes(&found, Severity::Info), ["core/dropped_field"]);
    // The text is ours: none is attached.
    assert_eq!(
        found.iter().next().unwrap().code,
        Code::from(&core_codes::DROPPED_FIELD)
    );
    let nested = node.get("sequence").unwrap().as_array().unwrap()[0]
        .as_object()
        .unwrap();
    assert!(nested.get("filters").is_some(), "nested filters are kept");
}

#[test]
fn a_root_event_filter_from_1_19_20_is_kept() {
    let (entity, found) = stable(&doc("1.19.20", &filtered_event()), &cx());
    let node = entity.events["demo:go"].node.as_object().unwrap();
    assert!(node.get("filters").is_some());
    assert!(codes(&found, Severity::Warning).is_empty(), "{found:#?}");
}

#[test]
fn an_event_naming_an_undefined_group_is_reported_and_kept() {
    let text = payload_with(
        "demo:x",
        r#""component_groups": { "demo:a": {} }, "events": { "demo:go": { "add": { "component_groups": ["demo:a", "demo:b"] } } }"#,
    );
    let (entity, found) = stable(&doc("1.26.50", &text), &cx());
    let unresolved = with_code(&found, "core/unresolved_reference");
    assert_eq!(unresolved.len(), 1);
    // The game stores the names and says nothing at load: the crate's own, an information.
    assert_eq!(unresolved[0].severity, Severity::Info);
    assert_eq!(
        unresolved[0].location.json_path.to_string(),
        "minecraft:entity/events/demo:go/add/component_groups/1"
    );
    assert_eq!(
        entity.events["demo:go"].node,
        json(r#"{ "add": { "component_groups": ["demo:a", "demo:b"] } }"#)
    );
}

/// Today's behaviour, not capture-checked: the game's text says the sequence is ignored, yet
/// both lists are validated (no content log of an entity event with both lists exists).
#[test]
fn an_event_with_randomize_and_sequence_still_validates_both_lists() {
    let text = payload_with(
        "demo:x",
        r#""events": { "demo:go": { "randomize": [ { "weight": 1, "add": { "component_groups": ["demo:r"] } } ], "sequence": [ { "add": { "component_groups": ["demo:s"] } } ] } }"#,
    );
    let (_, found) = stable(&doc("1.26.50", &text), &cx());
    let ignored = with_code(&found, "shapes/event_both_randomize_and_sequence");
    assert_eq!(ignored.len(), 1);
    assert_eq!(ignored[0].severity, Severity::Warning);
    assert_eq!(
        ignored[0].phase,
        bedrock_addon_core::diagnostic::Phase::Validate
    );
    assert!(
        bedrock_addon_core::diagnostic::testing::same_line(
            &ignored[0].code,
            "shapes/event_both_randomize_and_sequence",
            bedrock_addon_core::diagnostic::EVENT_BOTH_RANDOMIZE_AND_SEQUENCE
        ),
        "{:?}",
        ignored[0].code
    );
    assert_eq!(
        ignored[0].location.json_path.to_string(),
        "minecraft:entity/events/demo:go/sequence"
    );
    // The ignored sequence's group reference is still checked, after the randomize's (the
    // document's order).
    let unresolved: Vec<String> = with_code(&found, "core/unresolved_reference")
        .iter()
        .map(|d| d.location.json_path.to_string())
        .collect();
    assert_eq!(
        unresolved,
        [
            "minecraft:entity/events/demo:go/randomize/0/add/component_groups/0",
            "minecraft:entity/events/demo:go/sequence/0/add/component_groups/0",
        ]
    );
}

#[test]
fn an_unknown_or_item_response_is_an_unknown_member() {
    let text = payload_with(
        "demo:x",
        r#""events": { "demo:go": { "damage": { "amount": 1 }, "demo_thing": 1, "queue_command": { "command": "say hi" } } }"#,
    );
    let (_, found) = stable(&doc("1.26.50", &text), &cx());
    assert_eq!(
        codes(&found, Severity::Warning),
        ["core/child_not_valid", "core/child_not_valid"]
    );
}

#[test]
fn run_command_and_set_memory_need_their_toggles() {
    let event = |response: &str| {
        payload_with(
            "demo:x",
            &format!(r#""events": {{ "demo:go": {{ {response} }} }}"#),
        )
    };
    // `run_command` needs the legacy creator features; `set_memory` the Brain Prototype.
    let (_, found) = stable(
        &doc(
            "1.26.50",
            &event(r#""run_command": { "command": "say hi" }"#),
        ),
        &cx(),
    );
    assert_eq!(codes(&found, Severity::Info), ["core/missing_toggles"]);
    let (_, found) = stable(&doc("1.26.50", &event(r#""set_memory": {}"#)), &cx());
    assert_eq!(codes(&found, Severity::Info), ["core/turn_on_toggle"]);
}

#[test]
fn unleash_is_a_response_from_1_26_30() {
    let event = |response: &str| {
        payload_with(
            "demo:x",
            &format!(r#""events": {{ "demo:go": {{ {response} }} }}"#),
        )
    };
    // `unleash` arrived in 1.26.30.
    let (_, found) = stable(
        &doc("1.26.20", &event(r#""unleash": { "unleash_self": true }"#)),
        &cx(),
    );
    assert_eq!(codes(&found, Severity::Warning), ["core/child_not_valid"]);
    let (_, found) = stable(
        &doc("1.26.30", &event(r#""unleash": { "unleash_self": true }"#)),
        &cx(),
    );
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn execute_event_on_home_block_below_1_26_30_needs_upcoming_creator_features_outside_a_base_game_pack()
 {
    let event = |response: &str| {
        payload_with(
            "demo:x",
            &format!(r#""events": {{ "demo:go": {{ {response} }} }}"#),
        )
    };
    // `execute_event_on_home_block` is experimental below 1.26.30: Upcoming Creator
    // Features, which a base-game pack does not need (vanilla's own `creaking.json` uses it).
    let home = event(r#""execute_event_on_home_block": { "event": "demo:e" }"#);
    let (_, found) = stable(&doc("1.26.20", &home), &cx());
    // The crate's own: an information.
    assert!(codes(&found, Severity::Warning).is_empty(), "{found:#?}");
    assert_eq!(codes(&found, Severity::Info), ["core/turn_on_toggle"]);
    let mut ucf = cx();
    ucf.upcoming_creator_features = true;
    let mut base = cx();
    base.is_base_game_pack = true;
    for (version, cx) in [("1.26.20", &ucf), ("1.26.20", &base), ("1.26.30", &cx())] {
        let (_, found) = stable(&doc(version, &home), cx);
        assert!(found.is_empty(), "{version}: {found:#?}");
    }
}

/// `place_feature` (1.26.70) is a response of base-game packs only: elsewhere the name is
/// unknown, as any other. It requires `feature`.
#[test]
fn place_feature_is_a_response_of_a_base_game_pack() {
    let event = |response: &str| {
        doc(
            "1.26.70",
            &payload_with(
                "demo:x",
                &format!(r#""events": {{ "demo:go": {{ {response} }} }}"#),
            ),
        )
    };
    let place =
        event(r#""place_feature": { "feature": "minecraft:oak_tree_feature", "target": "self" }"#);
    let mut base = cx();
    base.is_base_game_pack = true;
    let (_, found) = stable(&place, &base);
    assert!(found.is_empty(), "{found:#?}");
    let (_, found) = stable(&place, &cx());
    assert_eq!(codes(&found, Severity::Warning), ["core/child_not_valid"]);
    assert_eq!(
        found
            .iter()
            .find(|f| f.code.id() == "core/child_not_valid")
            .map(|f| f.location.json_path.to_string())
            .as_deref(),
        Some("minecraft:entity/events/demo:go/place_feature")
    );
    // The missing `feature` is the schema reader's required child, told at the response.
    let (_, found) = stable(&event(r#""place_feature": { "target": "self" }"#), &base);
    let told: Vec<_> = found
        .iter()
        .filter(|f| f.severity >= Severity::Warning)
        .map(|f| (f.code.clone(), f.location.json_path.to_string()))
        .collect();
    assert_eq!(
        told,
        [(
            core_codes::REQUIRED_CHILD.with(["feature"]),
            "minecraft:entity/events/demo:go/place_feature".to_owned()
        )]
    );
}

#[test]
fn an_event_filter_with_numbered_subject_is_written_with_names() {
    let text = payload_with(
        "demo:x",
        r#""events": { "demo:go": { "sequence": [ { "filters": { "test": "has_component", "subject": 1, "operator": 1, "value": "minecraft:is_baby" } } ] } }"#,
    );
    let (entity, found) = stable(&doc("1.26.50", &text), &cx());
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(
        entity.events["demo:go"].node,
        json(
            r#"{ "sequence": [ { "filters": { "test": "has_component", "subject": "other", "operator": "!=", "value": "minecraft:is_baby" } } ] }"#
        )
    );
}

#[test]
fn an_unknown_filter_test_in_an_event_warns() {
    let text = payload_with(
        "demo:x",
        r#""events": { "demo:go": { "trigger": { "event": "demo:y", "filters": { "test": "no_such_test" } } } }"#,
    );
    let (_, found) = stable(&doc("1.26.50", &text), &cx());
    assert_eq!(
        codes(&found, Severity::Warning),
        ["core/filter_test_not_found"]
    );
}

/// grammar, `randomize:= [node & { weight: number }]`: a weight of
/// another JSON type is `InvalidType`.
#[test]
fn a_randomize_weight_must_be_a_number() {
    let text = |weight: &str| {
        doc(
            "1.26.50",
            &payload_with(
                "x:a",
                &format!(
                    r#""events": {{ "x:go": {{ "randomize": [ {{ "weight": {weight} }} ] }} }}"#
                ),
            ),
        )
    };
    let (_, found) = stable(&text("2"), &cx());
    assert!(found.is_empty(), "{found:#?}");
    let (_, found) = stable(&text(r#""2""#), &cx());
    assert_eq!(codes(&found, Severity::Info), ["core/invalid_type"]);
    assert_eq!(
        found.iter().next().unwrap().location.json_path.to_string(),
        "minecraft:entity/events/x:go/randomize/0/weight"
    );
}
