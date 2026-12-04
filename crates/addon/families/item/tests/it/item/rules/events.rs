//! The findings of an item's `events`: an event with both `randomize` and `sequence`, a
//! `condition` that is no expression, and a `shoot` member of the wrong type.

use bedrock_addon_core::diagnostic::Severity;

use super::super::common::*;

/// An item with an event of both `randomize` and `sequence`, one of `sequence` alone, and one
/// whose `sequence` holds such an event.
const RANDOMIZE_AND_SEQUENCE: &str = r#""demo:e": {"randomize": [{"weight": 1, "swing": {}}], "sequence": [{"swing": {}}]},
           "demo:ok": {"sequence": [{"swing": {}}]},
           "demo:nested": {"sequence": [{"randomize": [{"swing": {}}], "sequence": [{"swing": {}}]}]}"#;

/// `loadEvent` logs "Item event has both randomize and sequence tags. Sequence will be
/// ignored." at content-log level 2, area 16 when an event holds both, and loads only the
/// `randomize` (the `sequence` is loaded only without it): a warning at the event's
/// `sequence`.
#[test]
fn an_item_event_with_randomize_and_sequence_warns_and_ignores_the_sequence() {
    let document = loads(&with_events(RANDOMIZE_AND_SEQUENCE, ""), &third_party());
    let found: Vec<(String, Severity, String)> = document
        .diagnostics()
        .iter()
        .filter(|f| matches!(f.code.id(), "shapes/event_both_randomize_and_sequence"))
        .map(|f| {
            (
                f.location.json_path.to_string(),
                f.severity,
                f.code.to_string(),
            )
        })
        .collect();
    let text = "Item event has both randomize and sequence tags. Sequence will be ignored.";
    assert_eq!(
        found,
        [
            (
                "minecraft:item/events/demo:e/sequence".to_owned(),
                Severity::Warning,
                text.to_owned()
            ),
            (
                "minecraft:item/events/demo:nested/sequence/0/sequence".to_owned(),
                Severity::Warning,
                text.to_owned()
            ),
        ]
    );
}

/// An event `condition` that is no expression. `ExpressionNode::parse(Json)`
/// reads a number or a bool as a constant, `null` in silence, and logs
/// "Type not convertible to Molang expression" at level 3 for an object; the
/// constructor's result is dropped, so the event and the item stay: an object is a
/// kept error, a `null` element (the crate's own refusal, no slot for it) an information.
#[test]
fn an_event_condition_that_is_no_expression_is_graded_by_the_game_line() {
    let at = "minecraft:item/events/demo:e/condition";
    for (condition, expected) in [
        (r#"{"a": 1}"#, (Severity::Error, true)),
        (r#"[{"a": 1}]"#, (Severity::Error, true)),
        (
            r#"["query.is_sneaking", [{"a": 1}]]"#,
            (Severity::Error, true),
        ),
        (r"[null]", (Severity::Info, false)),
        // The object form is no exception, and it is not compiled
        (
            r#"{"expression": "query.is_sneaking", "version": 2}"#,
            (Severity::Error, true),
        ),
    ] {
        let json = with_events(
            &format!(r#""demo:e": {{"condition": {condition}, "swing": {{}}}}"#),
            "",
        );
        let document = loads(&json, &third_party());
        assert_eq!(
            wrong_typed(document.diagnostics()),
            [(at.to_owned(), expected.0, expected.1)],
            "{condition}"
        );
        let events = document.events.as_ref().unwrap().as_object().unwrap();
        let event = events.get("demo:e").unwrap().as_object().unwrap();
        assert!(event.get("swing").is_some(), "{condition}: the event stays");
    }
}

/// A `shoot` `launch_power` / `angle_offset` of a type the typed node cannot parse
/// (`canParse` takes a number, a bool and a string) is "child '%s' not valid here."
/// at level 3 (`LogUnknownChildSchemaOption`, from `_validate` with the
/// loader's `false`) and fails the validation, so the leaf event is
/// inert: a kept error, the item loads, the siblings stay.
#[test]
fn a_wrong_typed_shoot_member_is_a_kept_error_and_makes_its_event_inert() {
    for (field, value) in [
        ("launch_power", "null"),
        ("launch_power", "[1]"),
        ("angle_offset", r#"{"a": 1}"#),
    ] {
        let json = with_events(
            &format!(
                r#""demo:fire": {{"shoot": {{"projectile": "minecraft:arrow", "{field}": {value}}}, "swing": {{}}}},
                   "demo:other": {{"swing": {{}}}}"#
            ),
            "",
        );
        let document = loads(&json, &third_party());
        assert_eq!(
            wrong_typed(document.diagnostics()),
            [(
                format!("minecraft:item/events/demo:fire/shoot/{field}"),
                Severity::Error,
                true
            )],
            "{field} = {value}"
        );
        let events = document.events.as_ref().unwrap().as_object().unwrap();
        assert!(
            events
                .get("demo:fire")
                .unwrap()
                .as_object()
                .unwrap()
                .is_empty(),
            "{field} = {value}: the leaf event is inert"
        );
        assert!(
            events
                .get("demo:other")
                .unwrap()
                .as_object()
                .unwrap()
                .get("swing")
                .is_some(),
            "a sibling event stays"
        );
    }
}
