//! The feature a feature rule places: that something defines it, that the pregeneration pass
//! places cave carvers only, and that only the game's own rules place a feature of an internal
//! type. The tags a biome filter tests are the game's when it decorates a chunk: nothing checks
//! them.

use bedrock_addon::diagnostic::{Diagnostics, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::super::common::{hosted, link, link_with, stacks};
use super::common::{finding, said, stacks_with_game, tells_no_reference, texts};
use super::feature::{feature, vein};

const RULE: &str = "feature_rules/r.json";

const AT: &str = "minecraft:feature_rules/description/places_feature";

/// A rule `demo:r` in `pass` placing `feature`.
fn rule(pass: &str, feature: &str) -> String {
    format!(
        r#"{{"format_version": "1.13.0", "minecraft:feature_rules": {{"description": {{"identifier": "demo:r", "places_feature": "{feature}"}}, "conditions": {{"placement_pass": "{pass}"}}}}}}"#
    )
}

#[test]
fn a_feature_a_pack_defines_resolves() {
    let (text, vein) = (rule("surface_pass", "demo:vein"), vein("demo:vein"));
    let found = link(&[(RULE, text.as_str()), ("features/vein.json", &vein)], &[]);
    assert_eq!(said(&found, &["feature"]), []);
}

#[test]
fn a_host_answers_for_a_feature_of_the_game() {
    let text = rule("surface_pass", "minecraft:oak_tree_feature");
    let found = link_with(
        &[(RULE, text.as_str())],
        &[],
        hosted(&[("feature", "minecraft:oak_tree_feature")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["feature"]), []);
}

/// A feature the game registers in code (no file defines it; the game's own rules place it) is
/// the game's without a host.
#[test]
fn a_feature_the_game_registers_in_code_resolves_without_a_host() {
    for name in [
        "minecraft:legacy:forest_tree_feature",
        "minecraft:kelp_feature",
    ] {
        let text = rule("surface_pass", name);
        let found = link(&[(RULE, text.as_str())], &[]);
        assert_eq!(said(&found, &["feature"]), [], "{name}");
    }
}

/// A feature of the game's behaviour pack is the pack's or a host's to answer for: without
/// either it is missing.
#[test]
fn without_a_host_a_feature_of_the_game_s_pack_is_missing() {
    let text = rule("surface_pass", "minecraft:oak_tree_feature");
    let found = link(&[(RULE, text.as_str())], &[]);
    assert_eq!(
        said(&found, &["feature"]),
        [finding(
            "core/unresolved_reference",
            Severity::Info,
            RULE,
            AT,
            "feature",
            "minecraft:oak_tree_feature"
        )]
    );
}

#[test]
fn a_feature_nothing_defines_is_an_information() {
    let text = rule("surface_pass", "demo:gone");
    let found = link(&[(RULE, text.as_str())], &[]);
    assert_eq!(
        said(&found, &["feature"]),
        [finding(
            "core/unresolved_reference",
            Severity::Info,
            RULE,
            AT,
            "feature",
            "demo:gone"
        )]
    );
}

/// The game reserves the name and says nothing: a lint, left out with the lints.
#[test]
fn a_feature_nothing_defines_is_a_lint() {
    let text = rule("surface_pass", "demo:gone");
    let found = link_with(
        &[(RULE, text.as_str())],
        &[],
        LoadOptions::default(),
        LinkOptions {
            lints: false,
            ..Default::default()
        },
    );
    assert_eq!(said(&found, &["feature"]), []);
}

/// The link findings of a rule in `pass` placing `demo:placed`, a feature of the type `kind`
/// with `members`.
fn placing_in(pass: &str, kind: &str, members: &str) -> Diagnostics {
    let (text, placed) = (
        rule(pass, "demo:placed"),
        feature("1.13.0", kind, "demo:placed", members),
    );
    link(
        &[(RULE, text.as_str()), ("features/placed.json", &placed)],
        &[],
    )
}

/// The game logs at level 3 and returns false, the rule kept: a kept error.
#[test]
fn a_pregeneration_rule_placing_no_cave_carver_is_a_kept_error_with_vanilla_s_text() {
    const TEXT: &str = "\"cave_carver_feature\" is the only valid feature in \"pregeneration_pass\" placement pass.";
    let found = placing_in("pregeneration_pass", "ore_feature", r#", "count": 8"#);
    assert_eq!(
        said(&found, &["feature"]),
        [finding(
            "core/invalid_reference_worded",
            Severity::Error,
            RULE,
            AT,
            "feature",
            "demo:placed",
        )]
    );
    assert!(
        texts(&found, "feature").iter().all(|text| text == TEXT),
        "{found:#?}"
    );
    assert!(
        found
            .iter()
            .filter(|finding| finding.code.id() == "core/invalid_reference_worded")
            .all(|finding| finding.kept),
        "{found:#?}"
    );
}

#[test]
fn the_pregeneration_pass_places_the_three_cave_carvers() {
    for carver in [
        "cave_carver_feature",
        "nether_cave_carver_feature",
        "underwater_cave_carver_feature",
    ] {
        let found = placing_in("pregeneration_pass", carver, "");
        assert_eq!(said(&found, &["feature"]), [], "{carver}");
    }
}

#[test]
fn any_other_pass_places_any_feature() {
    let found = placing_in("first_pass", "ore_feature", r#", "count": 8"#);
    assert_eq!(said(&found, &["feature"]), []);
}

/// A feature nothing defines is missing, not a feature of the wrong type.
#[test]
fn a_feature_nothing_defines_in_the_pregeneration_pass_is_only_unresolved() {
    let text = rule("pregeneration_pass", "demo:gone");
    let found = link(&[(RULE, text.as_str())], &[]);
    assert_eq!(
        said(&found, &["feature"]),
        [finding(
            "core/unresolved_reference",
            Severity::Info,
            RULE,
            AT,
            "feature",
            "demo:gone"
        )]
    );
}

/// The features of a pack of the game: `minecraft:layout`, of the internal type `rect_layout`,
/// and the vein it lays out.
fn game_features() -> [(&'static str, String); 2] {
    let layout = feature(
        "1.13.0",
        "rect_layout",
        "minecraft:layout",
        r#", "feature_areas": [{"feature": "minecraft:vein", "area_dimensions": [1, 1]}]"#,
    );
    [
        ("features/layout.json", layout),
        ("features/vein.json", vein("minecraft:vein")),
    ]
}

/// The link findings of a world with `world` in a pack of the world and `game` in a pack of the
/// game, every feature loaded.
fn link_world_and_game(
    world: &[(&'static str, &str)],
    game: &[(&'static str, &str)],
) -> Diagnostics {
    let set = stacks_with_game(world, game, LoadOptions::default());
    assert_eq!(set.behavior.features().len(), 2);
    set.link()
}

/// The game logs at level 3 and skips the rule, which stays registered: a kept error.
#[test]
fn a_rule_outside_the_game_s_packs_cannot_place_a_feature_of_an_internal_type() {
    const TEXT: &str = "Feature rule demo:r can't place internal feature type.";
    let game = game_features();
    let text = rule("surface_pass", "minecraft:layout");
    let found = link_world_and_game(
        &[(RULE, text.as_str())],
        &game.each_ref().map(|(path, text)| (*path, text.as_str())),
    );
    assert_eq!(
        said(&found, &["feature"]),
        [finding(
            "core/invalid_reference_worded",
            Severity::Error,
            RULE,
            AT,
            "feature",
            "minecraft:layout"
        )]
    );
    assert_eq!(texts(&found, "feature"), [TEXT]);
    assert!(
        found
            .iter()
            .filter(|finding| finding.code.id() == "core/invalid_reference_worded")
            .all(|finding| finding.kept),
        "{found:#?}"
    );
}

#[test]
fn a_rule_of_the_game_s_own_pack_places_a_feature_of_an_internal_type() {
    let game = game_features();
    let text = rule("surface_pass", "minecraft:layout");
    let mut with_rule: Vec<_> = game
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    with_rule.push((RULE, text.as_str()));
    let found = link_world_and_game(&[], &with_rule);
    assert_eq!(said(&found, &["feature"]), []);
}

#[test]
fn a_rule_outside_the_game_s_packs_places_a_feature_of_another_type() {
    let game = game_features();
    let text = rule("surface_pass", "minecraft:vein");
    let found = link_world_and_game(
        &[(RULE, text.as_str())],
        &game.each_ref().map(|(path, text)| (*path, text.as_str())),
    );
    assert_eq!(said(&found, &["feature"]), []);
}

/// A biome filter tests tags and values when the game decorates a chunk.
#[test]
fn the_tag_of_a_biome_filter_is_not_checked() {
    let rule = r#"{"format_version": "1.13.0", "minecraft:feature_rules": {"description": {"identifier": "demo:r", "places_feature": "demo:vein"}, "conditions": {"placement_pass": "surface_pass", "minecraft:biome_filter": {"test": "has_biome_tag", "value": "no_such_tag"}}}}"#;
    let vein = vein("demo:vein");
    let set = stacks(
        &[
            ("feature_rules/r.json", rule),
            ("features/vein.json", &vein),
        ],
        &[],
        LoadOptions::default(),
    );
    assert_eq!(set.behavior.feature_rules().len(), 1);
    tells_no_reference(set.behavior.feature_rules().diagnostics(), &set.link());
}
