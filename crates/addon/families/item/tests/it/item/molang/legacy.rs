//! The legacy members' Molang: event and trigger conditions and `shoot` responses, kept as
//! JSON, are compiled with the item's other fields.

#[cfg(feature = "molang")]
use std::sync::Arc;

#[cfg(feature = "molang")]
use bedrock_addon_core::diagnostic::Severity;
#[cfg(feature = "molang")]
use bedrock_addon_core::load::LoadContext;
#[cfg(feature = "molang")]
use bedrock_addon_core::molang::MolangCheck;

use super::super::common::*;

/// The documents with `@` where a number stands, and the members down to the number from the
/// item: event conditions and the `shoot` members.
fn beyond_f32_cases() -> [(String, &'static [&'static str]); 4] {
    [
        (
            with_events(r#""demo:e": {"condition": @}"#, ""),
            &["events", "demo:e", "condition"],
        ),
        (
            with_events(r#""demo:e": {"condition": [@]}"#, ""),
            &["events", "demo:e", "condition", "0"],
        ),
        (
            with_events(
                r#""demo:fire": {"shoot": {"projectile": "minecraft:arrow", "launch_power": @}}"#,
                "",
            ),
            &["events", "demo:fire", "shoot", "launch_power"],
        ),
        (
            with_events(
                r#""demo:fire": {"shoot": {"projectile": "minecraft:arrow", "angle_offset": @}}"#,
                "",
            ),
            &["events", "demo:fire", "shoot", "angle_offset"],
        ),
    ]
}

/// The numbers beyond `f32` each case is read with, as written and as read.
const BEYOND_F32: [(&str, f64); 3] = [("1e39", 1e39_f64), ("-1e39", -1e39), ("4e38", 4e38)];

/// The legacy expressions are a check-only cache (`item/expressions.rs`): the event conditions
/// and the `shoot` members are read through `molang::read_list` / `molang::read`, where a
/// number beyond `f32` becomes the largest finite float, but only that copy holds it, so there
/// is no clamp to report: the findings are those of the same document with a plain number.
#[test]
fn a_legacy_expression_beyond_f32_is_not_told() {
    let listed = |d: &bedrock_addon_core::diagnostic::Diagnostics| {
        let mut all: Vec<String> = d.iter().map(|f| format!("{f:?}")).collect();
        all.sort();
        all
    };
    for (text, members) in &beyond_f32_cases() {
        for (wide, _) in BEYOND_F32 {
            let case = format!("{} = {wide}", members.join("/"));
            let document = loads(&text.replace('@', wide), &third_party());
            let plain = loads(&text.replace('@', "1"), &third_party());
            assert_eq!(
                listed(document.diagnostics()),
                listed(plain.diagnostics()),
                "{case}"
            );
        }
    }
}

#[cfg(not(feature = "molang"))]
#[test]
fn legacy_expressions_are_counted_without_the_molang_feature() {
    let json = with_events(r#""demo:e": {"condition": "query.is_sneaking"}"#, "");
    let d = findings(&json, &third_party());
    assert!(
        d.iter().any(|f| f
            .code
            .args_of(&bedrock_addon_core::diagnostic::codes::MOLANG_NOT_CHECKED)
            .is_some_and(|a| a[0] == "1")),
        "{d:#?}"
    );
}

#[cfg(feature = "molang")]
fn checking() -> LoadContext {
    let mut cx = third_party();
    cx.molang = Some(Arc::new(MolangCheck::new()));
    cx
}

/// The paths of the `InvalidMolang` findings, with their severities.
#[cfg(feature = "molang")]
fn invalid(d: &bedrock_addon_core::diagnostic::Diagnostics) -> Vec<(String, Severity)> {
    d.iter()
        .filter(|f| matches!(f.code.id(), "core/invalid_molang"))
        .map(|f| (f.location.json_path.to_string(), f.severity))
        .collect()
}

/// An event condition is compiled: one that does not compile is the parser's level-3 line, and
/// the item loads on, a kept error; a valid one is not told.
#[cfg(feature = "molang")]
#[test]
fn an_event_condition_is_compiled_and_a_failure_kept() {
    let json = with_events(
        r#""demo:e": {"sequence": [{"condition": "'a' + 1", "run_command": {"command": ["say hi"]}}]}"#,
        "",
    );
    let document = loads(&json, &checking());
    let found = invalid(document.diagnostics());
    assert!(
        found.contains(&(
            "minecraft:item/events/demo:e/sequence/0/condition".to_owned(),
            Severity::Error
        )),
        "{found:?}"
    );
    assert!(
        document
            .diagnostics()
            .iter()
            .filter(|f| matches!(f.code.id(), "core/invalid_molang"))
            .all(|f| f.kept),
        "{:#?}",
        document.diagnostics()
    );
    let valid = with_events(r#""demo:e": {"condition": "query.is_sneaking"}"#, "");
    assert!(invalid(loads(&valid, &checking()).diagnostics()).is_empty());
}

/// A side-car trigger of a 1.21.0 document: the item is refused for the deprecated side-car,
/// and the load stops at the refusal, so nothing of the trigger is compiled.
#[cfg(feature = "molang")]
#[test]
fn the_trigger_of_a_refused_side_car_is_not_compiled() {
    let side_car = r#"{"format_version": "1.21.0", "minecraft:item": {"description": {"identifier": "demo:x"}, "components": {"minecraft:max_stack_size": 1}, "__deprecated_components": {"on_use": {"on_use_trigger": {"event": "demo:e", "condition": "'a' + 1"}}}}}"#;
    let all = findings(side_car, &checking());
    assert!(
        all.iter().any(|f| f.severity == Severity::Error
            && f.code.id() == "item/deprecated_components_deprecated"),
        "{all:#?}"
    );
    assert!(invalid(&all).is_empty(), "{all:#?}");
}

/// A digger trigger at 1.26.0 (the 1.26.30 format does not bind `__deprecated_on_dig`: an
/// unknown member, which its strict slice refuses) is compiled, a failure a kept error.
#[cfg(feature = "molang")]
#[test]
fn a_legacy_trigger_condition_is_compiled() {
    let digger = item(
        "1.26.0",
        "demo:x",
        r#""minecraft:digger": {"destroy_speeds": [{"block": "minecraft:dirt", "speed": 2, "__deprecated_on_dig": {"event": "demo:e", "condition": "'a' + 1"}}]}"#,
    );
    let found = invalid(loads(&digger, &checking()).diagnostics());
    assert!(
        found.iter().any(|(p, severity)| p
            == "minecraft:item/components/minecraft:digger/destroy_speeds/0/__deprecated_on_dig/condition"
            && *severity == Severity::Error),
        "{found:?}"
    );
    assert!(
        loads(&digger, &checking())
            .diagnostics()
            .iter()
            .filter(|f| matches!(f.code.id(), "core/invalid_molang"))
            .all(|f| f.kept),
        "a kept error"
    );
}

/// The game parses no `condition` inside an ignored `sequence` (it loads the `randomize`
/// alone), so only the `randomize` child's condition is told.
#[cfg(feature = "molang")]
#[test]
fn the_conditions_of_an_ignored_sequence_are_not_compiled() {
    let json = with_events(
        r#""demo:e": {"randomize": [{"condition": "'a' + 1", "swing": {}}], "sequence": [{"condition": "'a' + 1", "swing": {}}]}"#,
        "",
    );
    let found = invalid(loads(&json, &checking()).diagnostics());
    assert_eq!(
        found,
        [(
            "minecraft:item/events/demo:e/randomize/0/condition".to_owned(),
            Severity::Error
        )]
    );
}

/// Events whose `shoot` holds a `launch_power` or an `angle_offset` that does not compile,
/// beside a sibling event and a sequence child.
#[cfg(feature = "molang")]
const REJECTED_SHOOTS: &str = r#""demo:fire": {"shoot": {"projectile": "minecraft:arrow", "launch_power": "'a' + 1"}, "swing": {}, "run_command": {"command": ["say hi"]}},
               "demo:other": {"swing": {}},
               "demo:seq": {"sequence": [{"shoot": {"projectile": "minecraft:arrow", "angle_offset": "'a' + 1"}, "swing": {}}, {"swing": {}}]}"#;

/// A rejected `launch_power` / `angle_offset` is told where it is, a kept error: the item
/// loads.
#[cfg(feature = "molang")]
#[test]
fn a_rejected_shoot_is_told_as_a_kept_error() {
    let document = loads(&with_events(REJECTED_SHOOTS, ""), &checking());
    let found = invalid(document.diagnostics());
    for path in [
        "minecraft:item/events/demo:fire/shoot/launch_power",
        "minecraft:item/events/demo:seq/sequence/0/shoot/angle_offset",
    ] {
        assert!(
            found.contains(&(path.to_owned(), Severity::Error)),
            "{path}: {found:?}"
        );
    }
    assert!(
        document
            .diagnostics()
            .iter()
            .filter(|f| matches!(f.code.id(), "core/invalid_molang"))
            .all(|f| f.kept),
        "kept errors: the item loads"
    );
}

/// A rejected `launch_power` / `angle_offset` fails the event's response validation
/// (`EventResponseCollection::validate`), the event gets status 3 and
/// `DefinitionEvent::evaluateEvent` does nothing for it: the LEAF event is inert, with all its
/// responses; its siblings and its parent stay.
#[cfg(feature = "molang")]
#[test]
fn a_rejected_shoot_makes_its_leaf_event_inert() {
    let document = loads(&with_events(REJECTED_SHOOTS, ""), &checking());
    let events = document.events.as_ref().unwrap().as_object().unwrap();
    let empty = |event: &bedrock_addon_json::Value| event.as_object().unwrap().is_empty();
    let fire = events.get("demo:fire").expect("the event stays registered");
    assert!(empty(fire), "the leaf event is inert, all responses gone");
    let other = events.get("demo:other").unwrap().as_object().unwrap();
    assert!(other.get("swing").is_some(), "a sibling event stays");
    let seq = events.get("demo:seq").unwrap().as_object().unwrap();
    let children = seq.get("sequence").unwrap().as_array().unwrap();
    assert_eq!(children.len(), 2, "the container keeps its children");
    assert!(empty(&children[0]), "the leaf child is inert");
    assert!(children[1].as_object().unwrap().get("swing").is_some());
}

#[cfg(feature = "molang")]
#[test]
fn a_shoot_that_compiles_stays() {
    let valid = with_events(
        r#""demo:fire": {"shoot": {"projectile": "minecraft:arrow", "launch_power": 2.0, "angle_offset": "query.is_sneaking"}}"#,
        "",
    );
    let document = loads(&valid, &checking());
    let events = document.events.as_ref().unwrap().as_object().unwrap();
    assert!(
        events
            .get("demo:fire")
            .unwrap()
            .as_object()
            .unwrap()
            .get("shoot")
            .is_some()
    );
}
