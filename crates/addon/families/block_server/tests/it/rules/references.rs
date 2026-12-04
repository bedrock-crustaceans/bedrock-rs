//! The references of a block the load checks on its own: a material instance that names
//! another, a trigger that names an event of the block, and the members whose names the load
//! leaves to the scripts or to the game when the block runs.

use bedrock_addon_core::diagnostic::{DiagnosticDetail, Diagnostics, Kind, Phase, Severity};
use bedrock_addon_core::load::LoadContext;

#[allow(unused_imports)]
use crate::common::*;

/// What a load finding of a reference says: the code's name, the severity, the JSON path and
/// the name of the reference (empty without one).
type Reference = (&'static str, Severity, String, String);

/// [`Reference`] of the `UnresolvedReference` findings of the block `text`, which must load in
/// `cx`; every one is of the validation phase.
#[track_caller]
fn references(text: &str, cx: &LoadContext) -> Vec<Reference> {
    let block = loads(text, cx);
    unresolved(block.diagnostics())
}

/// [`Reference`] of the `UnresolvedReference` findings among `found`.
#[track_caller]
fn unresolved(found: &Diagnostics) -> Vec<Reference> {
    found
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

/// One expected [`Reference`], an information.
fn told(path: &str, id: &str) -> Reference {
    (
        "core/unresolved_reference",
        Severity::Info,
        path.to_owned(),
        id.to_owned(),
    )
}

/// A 1.26.20 block `demo:lamp` with the JSON members `components`.
fn lamp(components: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.20", "minecraft:block": {{"description": {{"identifier": "demo:lamp"}}, "components": {{{components}}}}}}}"#
    )
}

/// A material instance that is the name of another instance must name one of the same
/// component: the load tells of one that names no instance.
#[test]
fn a_material_instance_that_names_no_instance_is_a_load_information() {
    let file = lamp(
        r#""minecraft:geometry": "minecraft:geometry.cross", "minecraft:material_instances": {"*": {"texture": "demo_lamp"}, "up": "*", "side": {"texture": "demo_lamp"}, "north": "side", "south": "sides"}"#,
    );
    assert_eq!(
        references(&file, &context()),
        [told(
            "minecraft:block/components/minecraft:material_instances/south",
            "sides"
        )]
    );
}

/// A deprecated trigger names an event of the block's own event handlers. The legacy triggers
/// and events of an allow-listed pack's legacy file (no cereal document has `deprecated` or
/// `deprecated_event_handlers`), each told at the member the file has.
#[test]
fn a_deprecated_trigger_that_names_no_event_of_the_block_is_a_load_information() {
    let file = r#"{"format_version": "1.19.40", "minecraft:block": {"description": {"identifier": "demo:lamp"}, "components": {
        "minecraft:on_interact": {"event": "demo:missing"}, "minecraft:on_step_on": {"event": "demo:there"}, "minecraft:on_placed": {"event": "demo:elsewhere", "target": "other"}, "minecraft:random_ticking": {"on_tick": {"event": "demo:gone"}}},
        "events": {"demo:there": {"sequence": [{"trigger": {"event": "demo:nowhere"}}, {"trigger": {"event": "demo:there"}}]}}}}"#;
    assert_eq!(
        references(file, &allow_listed()),
        [
            told(
                "minecraft:block/components/minecraft:on_interact/event",
                "demo:missing"
            ),
            told(
                "minecraft:block/components/minecraft:random_ticking/on_tick/event",
                "demo:gone"
            ),
            told(
                "minecraft:block/events/demo:there/sequence/0/trigger/event",
                "demo:nowhere"
            ),
        ]
    );
}

/// A custom component is the scripts' to register: the load tells nothing of what it names.
#[test]
fn the_load_tells_nothing_of_a_block_s_custom_component() {
    let file = lamp(r#""demo:no_such_component": {"block": "demo:none"}"#);
    assert_eq!(references(&file, &context()), []);
}

/// A state named inside a Molang expression is the game's to look up when the expression
/// runs: the load tells nothing of it.
#[test]
fn the_load_tells_nothing_of_a_state_named_in_a_molang_expression() {
    let file = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:lamp", "states": {"demo:lit": [false, true]}}, "components": {}, "permutations": [{"condition": "q.block_state('demo:no_such_state') == true", "components": {"minecraft:friction": 0.5}}]}}"#;
    assert_eq!(references(file, &context()), []);
}
