//! The references of an item the load checks on its own: a trigger that names an event of the
//! item, and the members whose names the load leaves to the scripts or to the game.

use bedrock_addon_core::diagnostic::{DiagnosticDetail, Kind, Phase, Severity};

use crate::item::common::*;

/// `(code, severity, JSON path, name)` of the `UnresolvedReference` findings of the item
/// `json`, which must load in a third-party pack; every one is of the validation phase.
#[track_caller]
fn references(json: &str) -> Vec<(&'static str, Severity, String, String)> {
    let document = loads(json, &third_party());
    document
        .diagnostics()
        .iter()
        .filter(|finding| finding.code.kind() == Kind::UnresolvedReference)
        .map(|finding| {
            assert_eq!(finding.phase, Phase::Validate, "{finding:#?}");
            let id = match finding.detail.as_deref() {
                Some(DiagnosticDetail::Reference { id, .. }) => id.clone(),
                _ => String::new(),
            };
            (
                finding.code.id(),
                finding.severity,
                finding.location.json_path.to_string(),
                id,
            )
        })
        .collect()
}

/// A trigger of an item names an event of the item's own `events`: the load tells of one that
/// names none, at the member the upgrade moved it to.
#[test]
fn a_trigger_that_names_no_event_of_the_item_is_a_load_information() {
    let file = r#"{"format_version": "1.20.40", "minecraft:item": {"description": {"identifier": "demo:wand"},
        "components": {"minecraft:digger": {"destroy_speeds": [{"block": "minecraft:stone", "speed": 2, "on_dig": {"event": "demo:missing"}}], "on_dig": {"event": "demo:there"}}},
        "events": {"demo:there": {}}}}"#;
    assert_eq!(
        references(file),
        [(
            "core/unresolved_reference",
            Severity::Info,
            "minecraft:item/components/minecraft:digger/destroy_speeds/0/__deprecated_on_dig/event"
                .to_owned(),
            "demo:missing".to_owned()
        )]
    );
}

/// A custom component is the scripts' to register; a cooldown category, a display name and a
/// tag name nothing a pack defines. The load tells nothing of them.
#[test]
fn the_load_tells_nothing_of_an_item_s_custom_component_cooldown_category_name_and_tag() {
    let file = item(
        "1.26.30",
        "demo:wand",
        r#""demo:no_such_component": {"item": "demo:none"}, "minecraft:cooldown": {"category": "demo_no_category", "duration": 1.0}, "minecraft:display_name": {"value": "item.demo.no_key"}, "minecraft:tags": {"tags": ["demo:no_tag"]}"#,
    );
    assert_eq!(references(&file), []);
}
