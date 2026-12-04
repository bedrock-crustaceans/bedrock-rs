//! A legacy block whose permutations an upgrade step rebuilds (the legacy components move to
//! `deprecated`, a `queued_ticking` with them) and the retry of the load leaves some out of (a
//! condition the block-state rule rejects and the default rule compiles): what the load, the
//! step and the Molang walk tell is at the path the file has, through either entry, the load
//! and the upgrade of the document as written.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::{Content, Document, JsonDocument};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_block_server::Block;
use bedrock_addon_family_block_server::history::{self, BlockHistory};
use bedrock_addon_json::JsonPath;

#[allow(unused_imports)]
use crate::common::*;

/// The permutations of [`rebuilt_block`].
const AT: &str = "minecraft:block/permutations";
/// The member of a rebuilt permutation that ticks.
const TICKING: &str = "components/minecraft:queued_ticking";

/// The path the block is read from.
const FILE: &str = "blocks/lamp.json";

/// A 1.18.0 block for an allow-listed pack: permutations 1 and 3 each tick an event nothing
/// defines, with an unknown member and a condition that does not compile; 0 and 2 are left
/// out.
fn rebuilt_block() -> String {
    const LEFT_OUT: &str =
        r#"{"condition": "q.is_baby", "components": {"minecraft:friction": 0.4}}"#;
    let ticking = |name: &str, filter: &str| {
        format!(
            r#"{{"condition": "q.block_property('demo:lit') == true", "components": {{
                "minecraft:queued_ticking": {{"interval_range": [1, 2], "looping": true, "bogus": 1,
                    "on_tick": {{"event": "{name}", "condition": "1 +"}}}},
                "minecraft:light_dampening": 16,
                "minecraft:placement_filter": {{"conditions": [{{"allowed_faces": ["up"], "block_filter": ["{filter}"]}}]}}}}}}"#
        )
    };
    format!(
        r#"{{"format_version": "1.18.0", "minecraft:block": {{
        "description": {{"identifier": "demo:lamp", "properties": {{"demo:lit": [false, true]}}}},
        "components": {{}},
        "permutations": [{LEFT_OUT}, {}, {LEFT_OUT}, {}]}}}}"#,
        ticking("demo:tick", "demo:none"),
        ticking("demo:tock", "demo:nothing"),
    )
}

/// An allow-listed pack's context with the Molang compile check.
fn rebuilt_context() -> LoadContext {
    molang(allow_listed())
}

/// The findings of `found` as `code path`, sorted, each once.
fn told(found: &Diagnostics) -> Vec<String> {
    let mut told: Vec<String> = found
        .iter()
        .map(|f| format!("{} {}", f.code.id(), f.location.json_path))
        .collect();
    told.sort();
    told.dedup();
    told
}

/// What the load of [`rebuilt_block`] tells, as [`told`] gives it.
fn expected() -> Vec<String> {
    let mut expected = vec![
        format!("core/dropped_field {AT}/0"),
        format!("core/dropped_field {AT}/2"),
        // The block-state rule's rejection of the condition: a kept error.
        format!("core/invalid_molang {AT}/0/condition"),
        format!("core/invalid_molang {AT}/2/condition"),
    ];
    for index in [1, 3] {
        expected.extend([
            // The step's own warning, at the component the file has.
            format!("core/deprecated_in_format {AT}/{index}/{TICKING}"),
            // Told by the reading of the rebuilt permutation, of `deprecated/queued_ticking`.
            format!("core/unrecognized_field {AT}/{index}/{TICKING}/bogus"),
            format!("core/unresolved_reference {AT}/{index}/{TICKING}/on_tick/event"),
            // The Molang walk, of the rebuilt member.
            format!("core/invalid_molang {AT}/{index}/{TICKING}/on_tick/condition"),
            // A rule of 1.26.20, told of the permutations as held once some are left out.
            format!(
                "core/invalid_value_formatted {AT}/{index}/components/minecraft:light_dampening"
            ),
        ]);
    }
    expected.sort();
    expected
}

/// [`rebuilt_block`] loaded.
fn loaded() -> Document<Block> {
    Block::parse(
        &PackPath::from_static(FILE),
        rebuilt_block().as_bytes(),
        &rebuilt_context(),
    )
    .expect("the block loads")
}

/// [`rebuilt_block`] read as written.
fn written() -> Document<BlockHistory> {
    Block::parse_as_written(
        &PackPath::from_static(FILE),
        rebuilt_block().as_bytes(),
        &rebuilt_context(),
    )
    .expect("it is read")
}

/// [`written`] upgraded.
fn upgraded() -> Document<Block> {
    history::upgrade(written(), &rebuilt_context()).expect("the block loads")
}

/// The `on_tick` of the second permutation held, inside what the step rebuilt.
fn held_on_tick() -> JsonPath {
    let mut member = JsonPath::new();
    for key in ["minecraft:block", "permutations"] {
        member.push(key);
    }
    member.push_index(1);
    for key in ["deprecated", "queued_ticking", "on_tick"] {
        member.push(key);
    }
    member
}

/// The load keeps the two permutations the retry leaves in, and tells every finding of the
/// load, the step and the Molang walk at the path the file has.
#[test]
fn a_finding_inside_a_permutation_a_step_rebuilds_is_at_the_path_of_the_file() {
    let loaded = loaded();
    assert_eq!(loaded.permutations.len(), 2);
    assert_eq!(told(loaded.diagnostics()), expected());
}

/// The upgrade of the document as written tells what the load tells, at the same paths.
#[test]
fn the_upgrade_of_a_rebuilt_block_as_written_tells_what_its_load_tells() {
    assert_eq!(told(upgraded().diagnostics()), expected());
}

/// Nothing is known of the file's places before the upgrade: a held path is itself.
#[test]
fn a_block_read_as_written_places_a_held_member_at_its_own_path() {
    let member = held_on_tick();
    assert_eq!(written().diagnostics().place_of(&member), member);
}

/// A member held inside what a step rebuilt is placed at the permutation of the file it came
/// from, past the permutations left out, through the load and through the upgrade.
#[test]
fn a_member_inside_a_permutation_a_step_rebuilds_is_placed_at_the_path_of_the_file() {
    let member = held_on_tick();
    for document in [loaded(), upgraded()] {
        assert_eq!(
            document.diagnostics().place_of(&member).to_string(),
            format!("{AT}/3/{TICKING}/on_tick")
        );
    }
}
