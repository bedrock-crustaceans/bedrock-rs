//! The blocks a feature names and their states, the block a single-block feature places and
//! the multi-block a multi-block feature places.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::StackSet;

use super::super::common::{hosted, stacks};
use super::common::{
    Said, block, finding, said, said_of, texts, unresolved_error, unresolved_info,
};
use super::feature::{all_loaded, feature};

/// Documents that name the block `block` in members of every shape a feature names a block in: a descriptor
/// (string and object), a list of descriptors, one descriptor or a list under one name, a
/// `[block, weight]` pair, a specifier, and members of nested parts. Each with the JSON paths
/// of its members.
fn naming_blocks(block: &str) -> Vec<(&'static str, String, Vec<&'static str>)> {
    vec![
        (
            "features/ore.json",
            feature(
                "1.13.0",
                "ore_feature",
                "demo:ore",
                &format!(
                    r#", "count": 8, "replace_rules": [{{"places_block": {{"name": "{block}"}}, "may_replace": ["minecraft:stone", "{block}"]}}]"#
                ),
            ),
            vec![
                "minecraft:ore_feature/replace_rules/0/places_block/name",
                "minecraft:ore_feature/replace_rules/0/may_replace/1",
            ],
        ),
        (
            "features/single.json",
            feature(
                "1.21.40",
                "single_block_feature",
                "demo:single",
                &format!(
                    r#", "places_block": "minecraft:stone", "enforce_placement_rules": true, "enforce_survivability_rules": true, "may_attach_to": {{"top": "{block}", "sides": ["minecraft:stone", "{block}"]}}, "may_not_attach_to": {{"bottom": ["{block}"]}}, "may_replace": ["{block}"]"#
                ),
            ),
            vec![
                "minecraft:single_block_feature/may_attach_to/top",
                "minecraft:single_block_feature/may_attach_to/sides/1",
                "minecraft:single_block_feature/may_not_attach_to/bottom/0",
                "minecraft:single_block_feature/may_replace/0",
            ],
        ),
        (
            "features/plant.json",
            feature(
                "1.13.0",
                "growing_plant_feature",
                "demo:plant",
                &format!(
                    r#", "height_distribution": [[{{"range_min": 1, "range_max": 3}}, 1]], "growth_direction": "UP", "body_blocks": [["minecraft:stone", 1], ["{block}", 2]], "head_blocks": [[{{"name": "{block}"}}, 1]]"#
                ),
            ),
            vec![
                "minecraft:growing_plant_feature/body_blocks/1/0",
                "minecraft:growing_plant_feature/head_blocks/0/0/name",
            ],
        ),
        (
            "features/carver.json",
            feature(
                "1.13.0",
                "underwater_cave_carver_feature",
                "demo:carver",
                &format!(r#", "fill_with": "{block}", "replace_air_with": {{"name": "{block}"}}"#),
            ),
            vec![
                "minecraft:underwater_cave_carver_feature/fill_with",
                "minecraft:underwater_cave_carver_feature/replace_air_with/name",
            ],
        ),
        (
            "features/template.json",
            feature(
                "1.13.0",
                "structure_template_feature",
                "demo:template",
                &format!(
                    r#", "structure_name": "mystructure:hut", "constraints": {{"block_intersection": {{"block_allowlist": ["{block}"]}}}}"#
                ),
            ),
            vec![
                "minecraft:structure_template_feature/constraints/block_intersection/block_allowlist/0",
            ],
        ),
        (
            "features/tree.json",
            feature(
                "1.13.0",
                "tree_feature",
                "demo:tree",
                &format!(
                    r#", "base_block": ["minecraft:dirt", "{block}"], "may_grow_on": ["{block}"], "fallen_trunk": {{"log_length": 3, "trunk_block": "{block}", "trunk_decoration": {{"decoration_chance": 0.5, "decoration_block": "{block}"}}}}"#
                ),
            ),
            vec![
                "minecraft:tree_feature/base_block/1",
                "minecraft:tree_feature/may_grow_on/0",
                "minecraft:tree_feature/fallen_trunk/trunk_block",
                "minecraft:tree_feature/fallen_trunk/trunk_decoration/decoration_block",
            ],
        ),
    ]
}

/// The world of [`naming_blocks`] with `more` files.
fn world_naming_blocks(
    block: &str,
    more: &[(&'static str, &str)],
    options: LoadOptions,
) -> StackSet {
    let documents = naming_blocks(block);
    let mut files: Vec<(&'static str, &str)> = more.to_vec();
    files.extend(
        documents
            .iter()
            .map(|(path, text, _)| (*path, text.as_str())),
    );
    let set = stacks(&files, &[], options);
    all_loaded(&set, documents.len());
    set
}

#[test]
fn every_member_that_names_a_block_nothing_defines_is_an_information() {
    let set = world_naming_blocks("demo:lamp", &[], LoadOptions::default());
    let mut expected: Vec<_> = naming_blocks("demo:lamp")
        .iter()
        .flat_map(|(path, _, members)| {
            members
                .iter()
                .map(|at| unresolved_info(path, at, "block", "demo:lamp"))
                .collect::<Vec<_>>()
        })
        .collect();
    let mut found = said(&set.link(), &["block"]);
    expected.sort();
    found.sort();
    assert_eq!(found, expected);
}

#[test]
fn a_block_a_pack_defines_or_the_game_has_resolves() {
    let lamp = block("demo:lamp");
    let set = world_naming_blocks(
        "demo:lamp",
        &[("blocks/lamp.json", lamp.as_str())],
        LoadOptions::default(),
    );
    assert_eq!(said(&set.link(), &["block"]), []);
    // Without a host, the crate's list of the game's blocks.
    let set = world_naming_blocks("minecraft:gravel", &[], LoadOptions::default());
    assert_eq!(said(&set.link(), &["block"]), []);
}

#[test]
fn a_host_answers_for_a_block_of_a_feature() {
    let set = world_naming_blocks(
        "demo:lamp",
        &[],
        hosted(&[
            ("block", "demo:lamp"),
            ("block", "minecraft:stone"),
            ("block", "minecraft:dirt"),
        ]),
    );
    assert_eq!(said(&set.link(), &["block"]), []);
}

/// The block names of older versions the game's own features write (`minecraft:grass`
/// in `clay_with_dripleaves_feature.json`, `minecraft:planks` in `sculk_vein_feature.json`,
/// `minecraft:tallgrass`) are blocks of the game in every member a feature names a block
/// by, with a host or without one.
#[test]
fn a_legacy_block_name_of_the_game_s_own_features_resolves() {
    for name in ["minecraft:grass", "minecraft:planks", "minecraft:tallgrass"] {
        let set = world_naming_blocks(name, &[], LoadOptions::default());
        assert_eq!(said(&set.link(), &["block"]), [], "{name}");
        let host = hosted(&[("block", "minecraft:stone"), ("block", "minecraft:dirt")]);
        let set = world_naming_blocks(name, &[], host);
        assert_eq!(said(&set.link(), &["block"]), [], "{name}, with a host");
    }
}

/// The legacy names are a list, not a pattern: a name of the game that is neither a block nor a
/// legacy name is told.
#[test]
fn a_name_of_the_game_that_is_neither_a_block_nor_a_legacy_name_is_told() {
    let set = world_naming_blocks("minecraft:oak_button", &[], LoadOptions::default());
    let mut expected: Vec<_> = naming_blocks("minecraft:oak_button")
        .iter()
        .flat_map(|(path, _, members)| {
            members
                .iter()
                .map(|at| unresolved_info(path, at, "block", "minecraft:oak_button"))
                .collect::<Vec<_>>()
        })
        .collect();
    let mut found = said(&set.link(), &["block"]);
    expected.sort();
    found.sort();
    assert_eq!(found, expected);
}

/// A state of a block of the stack must be one of the block's, and its value one the state
/// can take; the states of the game's own blocks are not known and not checked.
#[test]
fn a_state_the_block_does_not_have_and_a_value_it_cannot_take_are_informations() {
    let lamp = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:lamp", "states": {"demo:lit": [false, true]}}, "components": {}}}"#;
    let ore = feature(
        "1.13.0",
        "ore_feature",
        "demo:ore",
        r#", "count": 8, "replace_rules": [{"places_block": {"name": "demo:lamp", "states": {"demo:lit": true}}, "may_replace": [{"name": "demo:lamp", "states": {"demo:dim": true}}, {"name": "demo:lamp", "states": {"demo:lit": 3}}, {"name": "minecraft:stone", "states": {"anything": 1}}]}]"#,
    );
    let set = stacks(
        &[("blocks/lamp.json", lamp), ("features/ore.json", &ore)],
        &[],
        LoadOptions::default(),
    );
    all_loaded(&set, 1);
    let rule = "minecraft:ore_feature/replace_rules/0/may_replace";
    assert_eq!(
        said(&set.link(), &["block", "block state"]),
        [
            // The states are the crate's own check, which the game does not make:
            // informations.
            finding(
                "core/unresolved_reference",
                Severity::Info,
                "features/ore.json",
                &format!("{rule}/0/states/demo:dim"),
                "block state",
                "demo:dim"
            ),
            finding(
                "core/invalid_reference",
                Severity::Info,
                "features/ore.json",
                &format!("{rule}/1/states/demo:lit"),
                "block state",
                "demo:lit"
            ),
        ]
    );
}

#[test]
fn a_block_a_single_block_feature_places_that_nothing_defines_is_a_kept_error() {
    const TEXT: &str = "Failed to resolve block for 'places_block' property.";

    let single = |places: &str| {
        feature(
            "1.21.40",
            "single_block_feature",
            "demo:single",
            &format!(
                r#", "places_block": {places}, "enforce_placement_rules": true, "enforce_survivability_rules": true"#
            ),
        )
    };
    for (places, expected) in [
        (r#""demo:lamp""#, vec![("", "demo:lamp")]),
        (r#"{"name": "demo:lamp"}"#, vec![("/name", "demo:lamp")]),
        (
            r#"[{"block": "minecraft:stone", "weight": 1}, {"block": "demo:lamp", "weight": 2}, {"block": {"name": "demo:lantern"}, "weight": 1}]"#,
            vec![("/1/block", "demo:lamp"), ("/2/block/name", "demo:lantern")],
        ),
        (r#""minecraft:stone""#, vec![]),
    ] {
        let text = single(places);
        let set = stacks(
            &[("features/single.json", &text)],
            &[],
            LoadOptions::default(),
        );
        all_loaded(&set, 1);
        let found = set.link();
        let expected: Vec<_> = expected
            .iter()
            .map(|(member, id)| {
                unresolved_error(
                    "features/single.json",
                    &format!("minecraft:single_block_feature/places_block{member}"),
                    "block",
                    id,
                )
            })
            .collect();
        assert_eq!(said(&found, &["block"]), expected, "{places}");
        // The setter logs at level 3 and returns
        // without the block, the feature kept: a kept error.
        assert!(
            found
                .iter()
                .filter(|finding| finding.code.id() == "core/unresolved_reference_worded")
                .all(|finding| finding.kept),
            "{found:#?}"
        );
        assert!(
            texts(&found, "block").iter().all(|text| text == TEXT),
            "{found:#?}"
        );
    }
}

/// A document below format 1.21.40 has a descriptor there, which the upgrade carries.
#[test]
fn an_old_single_block_feature_is_held_to_the_same_rule() {
    let old = feature(
        "1.13.0",
        "single_block_feature",
        "demo:single",
        r#", "places_block": {"name": "demo:lamp"}, "enforce_placement_rules": true, "enforce_survivability_rules": true"#,
    );
    let set = stacks(
        &[("features/single.json", &old)],
        &[],
        LoadOptions::default(),
    );
    all_loaded(&set, 1);
    assert_eq!(
        said(&set.link(), &["block"]),
        [unresolved_error(
            "features/single.json",
            "minecraft:single_block_feature/places_block/name",
            "block",
            "demo:lamp"
        )]
    );
}

const DOOR: &str = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:door", "traits": {"minecraft:multi_block": {"enabled_states": ["minecraft:multi_block_part"], "direction": "up"}}}, "components": {"minecraft:movable": {"movement_type": "popped"}}}}"#;

fn multi_block(places: &str) -> String {
    feature(
        "1.26.40",
        "multi_block_feature",
        "demo:place",
        &format!(r#", "places_block": {places}"#),
    )
}

/// The `InvalidReference` findings, and their texts, of a world with the door, a plain block and
/// a multi-block feature placing `places`.
fn multi_block_findings(places: &str, options: LoadOptions) -> (Vec<Said>, Vec<String>) {
    let (lamp, text) = (block("demo:lamp"), multi_block(places));
    let set = stacks(
        &[
            ("blocks/door.json", DOOR),
            ("blocks/lamp.json", lamp.as_str()),
            ("features/place.json", text.as_str()),
        ],
        &[],
        LoadOptions {
            upcoming_creator_features: true,
            ..options
        },
    );
    all_loaded(&set, 1);
    assert_eq!(
        set.behavior.blocks_server().len(),
        2,
        "{:#?}",
        set.behavior.blocks_server().rejected()
    );
    let found = set.link();
    let said: Vec<_> = found
        .iter()
        .map(said_of)
        .filter(|said| said.0 == "core/invalid_reference_worded")
        .collect();
    let texts = found
        .iter()
        .filter(|finding| finding.code.id() == "core/invalid_reference_worded")
        .map(|finding| finding.code.to_string())
        .collect();
    (said, texts)
}

#[test]
fn the_starting_part_of_a_multi_block_is_what_a_multi_block_feature_places() {
    for places in [
        r#""demo:door""#,
        r#"{"name": "demo:door"}"#,
        r#"{"name": "demo:door", "states": {"minecraft:multi_block_part": 0}}"#,
        // A block of the game: its traits are not known here, and nothing is told.
        r#""minecraft:oak_door""#,
        // A descriptor that names no block is the game's to evaluate.
        r#"{"tags": "q.any_tag('door')"}"#,
    ] {
        let (found, _) = multi_block_findings(places, LoadOptions::default());
        assert_eq!(found, [], "{places}");
    }
}

#[test]
fn a_block_that_is_no_multi_block_is_an_error_with_vanilla_s_text() {
    for (places, member) in [
        (r#""demo:lamp""#, ""),
        (r#"{"name": "demo:lamp"}"#, "/name"),
    ] {
        let (found, texts) = multi_block_findings(places, LoadOptions::default());
        assert_eq!(
            found,
            [finding(
                "core/invalid_reference_worded",
                Severity::Error,
                "features/place.json",
                &format!("minecraft:multi_block_feature/places_block{member}"),
                "block",
                "demo:lamp"
            )],
            "{places}"
        );
        assert_eq!(
            texts,
            ["Must place a multi-block in a 'minecraft:multi_block_feature'"]
        );
    }
}

#[test]
fn a_part_other_than_the_starting_one_is_an_error_with_vanilla_s_text() {
    let (found, texts) = multi_block_findings(
        r#"{"name": "demo:door", "states": {"minecraft:multi_block_part": 1}}"#,
        LoadOptions::default(),
    );
    assert_eq!(
        found,
        [finding(
            "core/invalid_reference_worded",
            Severity::Error,
            "features/place.json",
            "minecraft:multi_block_feature/places_block/states/minecraft:multi_block_part",
            "block state",
            "minecraft:multi_block_part"
        )]
    );
    assert_eq!(
        texts,
        [
            "If trying to place a multi-block in a 'minecraft:multi_block_feature' only the starting part may be used in field 'places_block'"
        ]
    );
}
