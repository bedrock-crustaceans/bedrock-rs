//! The blocks an item places, stands for or names in a block descriptor
//! (`src/pack/link/content/item_block.rs`).

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::item::*;
use super::common::{NO_LINTS, one, said, said_of, text};
use crate::link::common::hosted;

const KINDS: [&str; 2] = ["block", "block state"];
const BASE: (&str, &str) = (
    "blocks/base.json",
    r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:base", "states": {"demo:lit": [false, true]}}, "components": {}}}"#,
);

fn placing(block: &str) -> String {
    wand(&format!(
        r#""minecraft:block_placer": {{"block": {block}}}"#
    ))
}

#[test]
fn a_placed_block_of_the_stack_or_of_the_game_resolves() {
    for written in [
        r#""demo:base""#,
        r#"{"name": "demo:base", "states": {"demo:lit": true}}"#,
        r#""minecraft:stone""#,
    ] {
        let found = link(&[(FILE, &placing(written)), BASE], &[]);
        assert_eq!(said(&found, &KINDS), [], "{written}");
    }
}

#[test]
fn a_placed_block_the_host_says_the_game_has_resolves() {
    let host = hosted(&[("block", "host:block")]);
    let found = linked(
        &[(FILE, &placing(r#""host:block""#))],
        &[],
        host,
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &KINDS), []);
}

#[test]
fn a_placed_block_nothing_defines_is_an_error_at_the_member_that_names_it() {
    let found = linked(
        &[(FILE, &placing(r#""demo:none""#))],
        &[],
        LoadOptions::default(),
        NO_LINTS,
    );
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            FILE,
            &format!("{COMPONENTS}/minecraft:block_placer/block"),
            "block",
            "demo:none"
        )]
    );
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "block")
        .unwrap();
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("bp 1")
    );
    assert_eq!(
        text(finding).as_deref(),
        Some(
            "-> components -> minecraft:block_placer -> block:  Missing referenced asset demo:none"
        )
    );
}

/// The object form names the block in `name`, and its states are held to the block's. A
/// state is the crate's own check of a block of the stack: no validator line, no line of the
/// game at all: an information.
#[test]
fn a_state_the_placed_block_does_not_have_is_an_information() {
    let object = placing(r#"{"name": "demo:base", "states": {"demo:dim": true}}"#);
    let found = link(&[(FILE, &object), BASE], &[]);
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            &format!("{COMPONENTS}/minecraft:block_placer/block/states/demo:dim"),
            "block state",
            "demo:dim"
        )]
    );
}

/// A legacy item `demo:wand` that stands for the block `block` (`minecraft:block`).
fn legacy(block: &str) -> String {
    format!(
        r#"{{"format_version": "1.10", "minecraft:item": {{"description": {{"identifier": "demo:wand"}}, "components": {{"minecraft:block": "{block}"}}}}}}"#
    )
}

#[test]
fn the_block_of_a_legacy_item_resolves_to_a_block_of_the_stack_or_of_the_game() {
    for known in ["demo:base", "minecraft:stone", "stone"] {
        let found = link(&[(FILE, &legacy(known)), BASE], &[]);
        assert_eq!(said(&found, &KINDS), [], "{known}");
    }
}

/// A miss of the block a legacy item stands for reaches only the developer log (the block
/// registry's lookup): an information.
#[test]
fn the_block_of_a_legacy_item_nothing_defines_is_an_information() {
    let found = link(&[(FILE, &legacy("demo:none"))], &[]);
    assert_eq!(
        said(&found, &KINDS),
        [one(
            "core/unresolved_reference",
            Severity::Info,
            FILE,
            &format!("{COMPONENTS}/minecraft:block"),
            "block",
            "demo:none"
        )]
    );
}

#[test]
fn the_block_descriptors_of_an_item_are_resolved() {
    let file = wand(
        r#""minecraft:digger": {"destroy_speeds": [{"block": "minecraft:stone", "speed": 2}, {"block": "demo:none_a", "speed": 2}, {"block": {"tags": "q.any_tag('demo:no_tag')"}, "speed": 2}]},
           "minecraft:block_placer": {"block": "minecraft:stone", "use_on": ["minecraft:dirt", {"name": "demo:none_b"}]},
           "minecraft:entity_placer": {"entity": "minecraft:pig", "use_on": ["demo:none_c"], "dispense_on": ["minecraft:dirt", "demo:none_d"]}"#,
    );
    let found = linked(&[(FILE, &file)], &[], LoadOptions::default(), NO_LINTS);
    assert_eq!(
        said(&found, &KINDS),
        [
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                &format!("{COMPONENTS}/minecraft:block_placer/use_on/1/name"),
                "block",
                "demo:none_b"
            ),
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                &format!("{COMPONENTS}/minecraft:digger/destroy_speeds/1/block"),
                "block",
                "demo:none_a"
            ),
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                &format!("{COMPONENTS}/minecraft:entity_placer/use_on/0"),
                "block",
                "demo:none_c"
            ),
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                &format!("{COMPONENTS}/minecraft:entity_placer/dispense_on/1"),
                "block",
                "demo:none_d"
            ),
        ],
        "{found:#?}"
    );
}

/// Three legacy seeds, whose crops are a name no block has, a block of the game and a block
/// of the pack.
const SEEDS: [(&str, &str); 4] = [
    (
        "items/bad_seeds.json",
        r#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "demo:bad_seeds"}, "components": {"minecraft:seed": {"crop_result": "demo:not_a_block"}}}}"#,
    ),
    (
        "items/wheat_seeds.json",
        r#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "demo:wheat_seeds"}, "components": {"minecraft:seed": {"crop_result": "wheat"}}}}"#,
    ),
    (
        "items/crop_seeds.json",
        r#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "demo:crop_seeds"}, "components": {"minecraft:seed": {"crop_result": "demo:crop"}}}}"#,
    ),
    (
        "blocks/crop.json",
        r#"{"format_version": "1.21.0", "minecraft:block": {"description": {"identifier": "demo:crop"}, "components": {}}}"#,
    ),
];

/// A legacy seed's `crop_result` names a block of the block registry or the built-ins. The
/// game's text for an unknown name goes to the developer log alone: an information of ours.
#[test]
fn an_unknown_crop_result_is_an_information() {
    let found = link(&SEEDS, &[]);
    let told: Vec<_> = said(&found, &KINDS)
        .into_iter()
        .filter(|said| said.2 == "items/bad_seeds.json")
        .collect();
    assert_eq!(
        told,
        [one(
            "core/unresolved_reference_worded",
            Severity::Info,
            "items/bad_seeds.json",
            "minecraft:item/components/minecraft:seed/crop_result",
            "block",
            "demo:not_a_block"
        )],
        "{found:#?}"
    );
    let finding = found
        .iter()
        .find(|finding| said_of(finding).4 == "block")
        .unwrap();
    assert_eq!(
        text(finding).as_deref(),
        Some(
            "Item[demo:bad_seeds] Seed Component : Failed to load crop_result[demo:not_a_block]. Are you using valid block names?"
        )
    );
}

#[test]
fn a_crop_of_a_built_in_or_a_pack_s_block_resolves() {
    let found = link(&SEEDS, &[]);
    for resolved in ["items/wheat_seeds.json", "items/crop_seeds.json"] {
        let told: Vec<_> = said(&found, &KINDS)
            .into_iter()
            .filter(|said| said.2 == resolved)
            .collect();
        assert_eq!(told, [], "{resolved}");
    }
}
