//! The block descriptors a block names, the walk over a block's component sections that every
//! block rule uses (`src/pack/link/content/block.rs`), and what the other block rules tell when
//! their family is off.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::block::*;
use super::common::{NO_LINTS, block, one, said, said_of, text};
use crate::link::common::hosted;

/// With the `geometry` feature off no geometry rule is compiled: nothing is told.
#[cfg(not(feature = "geometry"))]
#[test]
fn without_the_geometry_family_no_geometry_or_bone_is_told() {
    let file = block(
        "demo:lamp",
        r#""minecraft:geometry": {"identifier": "geometry.none", "bone_visibility": {"tail": false}}, "minecraft:material_instances": {"*": {"texture": "demo_lamp"}}"#,
    );
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(said(&found, &["geometry", "bone"]), []);
}

#[cfg(not(feature = "texture_atlas"))]
#[test]
fn without_the_texture_atlas_family_no_tile_is_told() {
    let file = block(
        "demo:lamp",
        r#""minecraft:geometry": "minecraft:geometry.cross", "minecraft:material_instances": {"*": {"texture": "demo_none"}}"#,
    );
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(said(&found, &["atlas key"]), []);
}

#[cfg(not(feature = "loot"))]
#[test]
fn without_the_loot_family_no_loot_table_is_told() {
    let file = block("demo:lamp", r#""minecraft:loot": "loot_tables/none.json""#);
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(said(&found, &["loot table"]), []);
}

#[cfg(not(all(feature = "lang", feature = "languages")))]
#[test]
fn without_the_text_families_no_lang_key_is_told() {
    let file = block("demo:lamp", r#""minecraft:display_name": "tile.none""#);
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(said(&found, &["lang key"]), []);
}

const BLOCK_KINDS: [&str; 2] = ["block", "block state"];

fn placed_on(filter: &str) -> String {
    block(
        "demo:lamp",
        &format!(
            r#""minecraft:placement_filter": {{"conditions": [{{"allowed_faces": ["up"], "block_filter": [{filter}]}}]}}"#
        ),
    )
}

const BASE: (&str, &str) = (
    "blocks/base.json",
    r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:base", "states": {"demo:lit": [false, true]}}, "components": {}}}"#,
);

#[test]
fn a_block_of_the_stack_or_of_the_game_resolves() {
    let file = placed_on(
        r#""demo:base", {"name": "demo:base", "states": {"demo:lit": true}}, "minecraft:stone", "stone""#,
    );
    let found = link(&[(FILE, &file), BASE], &[]);
    assert_eq!(said(&found, &BLOCK_KINDS), [], "{found:#?}");
}

#[test]
fn a_block_the_host_says_the_game_has_resolves() {
    let host = hosted(&[("block", "host:block")]);
    let found = link_with(
        &[(FILE, &placed_on(r#""host:block""#))],
        &[],
        host,
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &BLOCK_KINDS), []);
}

#[test]
fn a_block_nothing_defines_is_an_error_at_the_member_that_names_it() {
    const FILTER: &str =
        "minecraft:block/components/minecraft:placement_filter/conditions/0/block_filter";

    let file = placed_on(r#""demo:none", {"name": "demo:nothing"}"#);
    let found = link_with(&[(FILE, &file)], &[], LoadOptions::default(), NO_LINTS);
    assert_eq!(
        said(&found, &BLOCK_KINDS),
        [
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                &format!("{FILTER}/0"),
                "block",
                "demo:none"
            ),
            one(
                "core/unresolved_reference_worded",
                Severity::Error,
                FILE,
                &format!("{FILTER}/1/name"),
                "block",
                "demo:nothing"
            ),
        ]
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
    // The game's link pass holds the descriptor: its line.
    assert_eq!(
        text(finding).as_deref(),
        Some(
            "-> components -> minecraft:placement_filter -> conditions[0] -> block_filter[0]:  Missing referenced asset demo:none"
        )
    );
}

/// The states are the crate's own check: the game's block descriptor resolution has only
/// internal assertions for them, no content-log line: informations.
#[test]
fn a_state_the_block_does_not_have_and_a_value_it_cannot_take_are_informations() {
    const FILTER: &str =
        "minecraft:block/components/minecraft:placement_filter/conditions/0/block_filter";

    let file = placed_on(
        r#"{"name": "demo:base", "states": {"demo:dim": true}}, {"name": "demo:base", "states": {"demo:lit": 3}}"#,
    );
    let found = link(&[(FILE, &file), BASE], &[]);
    assert_eq!(
        said(&found, &BLOCK_KINDS),
        [
            one(
                "core/unresolved_reference",
                Severity::Info,
                FILE,
                &format!("{FILTER}/0/states/demo:dim"),
                "block state",
                "demo:dim"
            ),
            one(
                "core/invalid_reference",
                Severity::Info,
                FILE,
                &format!("{FILTER}/1/states/demo:lit"),
                "block state",
                "demo:lit"
            ),
        ]
    );
}

/// `{tags}` is a Molang expression: the game evaluates it, the pass does not read it.
#[test]
fn a_tag_expression_is_not_read() {
    let file = placed_on(r#"{"tags": "q.any_tag('demo:no_such_tag')"}"#);
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(found.iter().map(said_of).collect::<Vec<_>>(), []);
}

#[test]
fn the_blocks_a_corner_placement_connects_with_are_resolved() {
    let file = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:lamp", "traits": {"minecraft:placement_direction": {"enabled_states": ["minecraft:corner_and_cardinal_direction"], "blocks_to_corner_with": ["minecraft:stone", "demo:none"]}}}, "components": {}}}"#;
    let found = link(&[(FILE, file)], &[]);
    assert_eq!(
        said(&found, &BLOCK_KINDS),
        [one(
            "core/unresolved_reference_worded",
            Severity::Error,
            FILE,
            "minecraft:block/description/traits/minecraft:placement_direction/blocks_to_corner_with/1",
            "block",
            "demo:none"
        )],
        "{found:#?}"
    );
}

/// The item and feature members of a block archetype are the base game's alone and
/// are not looked up.
#[test]
fn the_members_of_a_block_archetype_are_not_checked() {
    let file = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:lamp", "internal_vanilla_data": {"block_archetype": {"minecraft:crop": {"seed_item": "demo:no_item", "grows_into_feature": "demo:no_feature"}}}}, "components": {}}}"#;
    let set = crate::link::common::stacks(&[(FILE, file)], &[], LoadOptions::default());
    let found = set.link();
    assert_eq!(found.iter().map(said_of).collect::<Vec<_>>(), []);
}

/// A deprecated trigger names an event of the block's own event handlers: the load checks it
/// (the block family's `rules::references`), the link pass tells nothing of it.
#[test]
fn a_deprecated_trigger_that_names_no_event_of_the_block_is_not_told_by_the_link_pass() {
    let file = r#"{"format_version": "1.19.40", "minecraft:block": {"description": {"identifier": "demo:lamp"}, "components": {
        "minecraft:on_interact": {"event": "demo:missing"}, "minecraft:on_step_on": {"event": "demo:there"}, "minecraft:on_placed": {"event": "demo:elsewhere", "target": "other"}, "minecraft:random_ticking": {"on_tick": {"event": "demo:gone"}}},
        "events": {"demo:there": {"sequence": [{"trigger": {"event": "demo:nowhere"}}, {"trigger": {"event": "demo:there"}}]}}}}"#;
    let found = linked_allow_listed_stack(file);
    assert_eq!(found.iter().map(said_of).collect::<Vec<_>>(), []);
}

/// A custom component is the scripts' to register: the link pass tells nothing of what it
/// names.
#[test]
fn the_link_pass_tells_nothing_of_a_block_s_custom_component() {
    let file = block(
        "demo:lamp",
        r#""demo:no_such_component": {"block": "demo:none"}"#,
    );
    let found = link(&[(FILE, &file)], &[]);
    assert_eq!(found.iter().map(said_of).collect::<Vec<_>>(), []);
}

/// A state named inside a Molang expression is the game's to look up when the expression
/// runs: the link pass tells nothing of it.
#[test]
fn the_link_pass_tells_nothing_of_a_state_named_in_a_molang_expression() {
    let file = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:lamp", "states": {"demo:lit": [false, true]}}, "components": {}, "permutations": [{"condition": "q.block_state('demo:no_such_state') == true", "components": {"minecraft:friction": 0.5}}]}}"#;
    let found = link(&[(FILE, file)], &[]);
    assert_eq!(found.iter().map(said_of).collect::<Vec<_>>(), []);
}

/// A permutation behind one the load takes out (`minecraft:breathability` below its legacy
/// release, without the experiment, skips its permutation with the block kept; a
/// `minecraft:sound` there refuses the block): what the link pass finds in it is at the index
/// the file has it at.
#[test]
fn a_finding_in_a_permutation_behind_a_skipped_one_is_at_the_index_of_the_file() {
    const FILTER: &str = "components/minecraft:placement_filter/conditions/0/block_filter/0";

    // A legacy file: no component is gated in a cereal one.
    let file = r#"{"format_version": "1.21.60", "minecraft:block": {
        "description": {"identifier": "demo:lamp", "states": {"demo:lit": [false, true]}},
        "components": {},
        "permutations": [
            {"condition": "q.block_state('demo:lit') == false", "components": {"minecraft:breathability": "air"}},
            {"condition": "q.block_state('demo:lit') == true", "components": {
                "minecraft:placement_filter": {"conditions": [{"allowed_faces": ["up"], "block_filter": ["demo:none"]}]}}},
            {"condition": "q.block_state('demo:lit') == false", "components": {"minecraft:breathability": "air"}},
            {"condition": "q.block_state('demo:lit') == true", "components": {
                "minecraft:placement_filter": {"conditions": [{"allowed_faces": ["up"], "block_filter": ["demo:nothing"]}]}}}
        ]}}"#;
    let set = crate::link::common::game_stacks(&[(FILE, file)], &[], LoadOptions::default());
    let blocks = set.behavior.blocks_server();
    let block = blocks
        .iter()
        .next()
        .unwrap_or_else(|| {
            panic!(
                "{:#?}",
                blocks
                    .diagnostics()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            )
        })
        .1;
    assert_eq!(block.permutations.len(), 2, "{:#?}", block.diagnostics());
    let found = set.link_with(&NO_LINTS);
    assert_eq!(
        paths(&found, &BLOCK_KINDS),
        [
            format!("minecraft:block/permutations/1/{FILTER}"),
            format!("minecraft:block/permutations/3/{FILTER}"),
        ],
        "{found:#?}"
    );
}

/// The same for a block of an older file, whose permutation is taken out by the last step
/// of the chain (a legacy component of a pack that is not allow-listed), with either value.
/// A rule of the load (`minecraft:sound` below its release) does not skip: it refuses the
/// block.
#[test]
fn a_finding_in_a_permutation_of_an_older_file_behind_a_skipped_one_is_at_the_index_of_the_file() {
    const FILTER: &str = "components/minecraft:placement_filter/conditions/0/block_filter/0";

    for skipped in [
        r#"{"condition": "q.block_state('demo:lit') == false", "components": {"minecraft:breathability": "air"}}"#,
        r#"{"condition": "q.block_state('demo:lit') == false", "components": {"minecraft:breathability": "solid"}}"#,
    ] {
        let file = format!(
            r#"{{"format_version": "1.21.60", "minecraft:block": {{
            "description": {{"identifier": "demo:lamp", "states": {{"demo:lit": [false, true]}}}},
            "components": {{}},
            "permutations": [
                {skipped},
                {{"condition": "q.block_state('demo:lit') == true", "components": {{
                    "minecraft:placement_filter": {{"conditions": [{{"allowed_faces": ["up"], "block_filter": ["demo:none"]}}]}}}}}},
                {skipped},
                {{"condition": "q.block_state('demo:lit') == true", "components": {{
                    "minecraft:placement_filter": {{"conditions": [{{"allowed_faces": ["up"], "block_filter": ["demo:nothing"]}}]}}}}}}
            ]}}}}"#
        );
        let set = crate::link::common::game_stacks(&[(FILE, &file)], &[], LoadOptions::default());
        let blocks = set.behavior.blocks_server();
        let block = blocks
            .iter()
            .next()
            .unwrap_or_else(|| {
                panic!(
                    "{:#?}",
                    blocks
                        .diagnostics()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                )
            })
            .1;
        assert_eq!(
            block.permutations.len(),
            2,
            "{skipped}: {:#?}",
            block.diagnostics()
        );
        let found = set.link_with(&NO_LINTS);
        assert_eq!(
            paths(&found, &BLOCK_KINDS),
            [
                format!("minecraft:block/permutations/1/{FILTER}"),
                format!("minecraft:block/permutations/3/{FILTER}"),
            ],
            "{skipped}"
        );
    }
}

/// Both at once: the step takes out a permutation and a rule one of those left; the link
/// pass names the last by the index the file has it at.
#[test]
fn a_finding_behind_permutations_a_step_and_a_rule_skip_is_at_the_index_of_the_file() {
    const FILTER: &str = "components/minecraft:placement_filter/conditions/0/block_filter/0";

    let file = r#"{"format_version": "1.21.60", "minecraft:block": {
        "description": {"identifier": "demo:lamp", "states": {"demo:lit": [false, true]}},
        "components": {},
        "permutations": [
            {"condition": "q.block_state('demo:lit') == false", "components": {"minecraft:breathability": "air"}},
            {"condition": "q.block_state('demo:lit') == false", "components": {"minecraft:breathability": "air"}},
            {"condition": "q.block_state('demo:lit') == true", "components": {
                "minecraft:placement_filter": {"conditions": [{"allowed_faces": ["up"], "block_filter": ["demo:none"]}]}}},
            {"condition": "q.block_state('demo:lit') == false", "components": {"minecraft:breathability": "air"}},
            {"condition": "q.block_state('demo:lit') == false", "components": {"minecraft:breathability": "air"}},
            {"condition": "q.block_state('demo:lit') == true", "components": {
                "minecraft:placement_filter": {"conditions": [{"allowed_faces": ["up"], "block_filter": ["demo:nothing"]}]}}}
        ]}}"#;
    let set = crate::link::common::game_stacks(&[(FILE, file)], &[], LoadOptions::default());
    let blocks = set.behavior.blocks_server();
    let block = blocks
        .iter()
        .next()
        .unwrap_or_else(|| {
            panic!(
                "{:#?}",
                blocks
                    .diagnostics()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            )
        })
        .1;
    assert_eq!(block.permutations.len(), 2, "{:#?}", block.diagnostics());
    let found = set.link_with(&NO_LINTS);
    assert_eq!(
        paths(&found, &BLOCK_KINDS),
        [
            format!("minecraft:block/permutations/2/{FILTER}"),
            format!("minecraft:block/permutations/5/{FILTER}"),
        ]
    );
}

/// A file with a number no double holds is refused (the game's "number too big" parse error):
/// the block never loads, so no permutation of it is checked or linked.
#[test]
fn a_number_no_double_holds_refuses_the_block_before_any_permutation_is_checked() {
    // The number in a custom component's parameters, which every version keeps.
    let file = r#"{"format_version": "1.21.60", "minecraft:block": {
        "description": {"identifier": "demo:lamp", "states": {"demo:lit": [false, true]}},
        "components": {"demo:note": {"n": 1e999}},
        "permutations": [
            {"condition": "q.block_state('demo:lit') == false", "components": {"minecraft:sound": "stone"}},
            {"condition": "q.block_state('demo:lit') == true", "components": {
                "minecraft:placement_filter": {"conditions": [{"allowed_faces": ["up"], "block_filter": ["demo:none"]}]}}}
        ]}}"#;
    let set = crate::link::common::game_stacks(&[(FILE, file)], &[], LoadOptions::default());
    let blocks = set.behavior.blocks_server();
    assert!(blocks.iter().next().is_none(), "the block is refused");
    let found = set.link_with(&NO_LINTS);
    assert_eq!(paths(&found, &BLOCK_KINDS), Vec::<String>::new());
}

/// A block of an older file whose permutations an upgrade step rebuilds and the retry of the
/// load leaves some out of (`rebuilt_block`): what the link pass finds is at the path the file
/// has.
#[cfg(feature = "molang")]
#[test]
fn a_finding_behind_a_permutation_left_out_and_inside_one_a_step_rebuilds_is_at_the_path_of_the_file()
 {
    let pack = crate::link::common::behavior_pack(LEGACY_ALLOWED, &[(FILE, &rebuilt_block())]);
    let set = crate::link::common::stacks_of(vec![pack], Vec::new(), LoadOptions::default());
    let found = set.link_with(&NO_LINTS);
    assert_eq!(
        paths(&found, &BLOCK_KINDS),
        [
            format!("{REBUILT}/1/{REBUILT_FILTER}"),
            format!("{REBUILT}/3/{REBUILT_FILTER}")
        ],
        "{found:#?}"
    );
}
