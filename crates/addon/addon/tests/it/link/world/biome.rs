//! The biomes a biome names: the biomes it turns into and the biomes it replaces. A finding is
//! an error: the game does not register such a biome. The pass tells it and leaves the
//! registry as loaded.

#![allow(unused_imports, reason = "which tests compile depends on the features")]

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::id::BiomeId;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{LinkOptions, StackSet};

use super::super::common::{hosted, link, link_with, stacks};
use super::common::{Said, finding, said, stacks_with_game, texts};

pub(super) const MOOR: &str = "biomes/moor.json";

/// A biome `id` with the members `components`.
pub(super) fn biome(id: &str, components: &str) -> String {
    format!(
        r#"{{"format_version": "1.26.30", "minecraft:biome": {{"description": {{"identifier": "{id}"}}, "components": {{{components}}}}}}}"#
    )
}

pub(super) fn error(code: &'static str, member: &str, kind: &'static str, id: &str) -> Said {
    finding(
        code,
        Severity::Error,
        MOOR,
        &format!("minecraft:biome/components/{member}"),
        kind,
        id,
    )
}

/// `minecraft:overworld_generation_rules` naming `name` in every form of a transformation: one
/// name, a list of names, a list of `[name, weight]` pairs.
fn transformations(name: &str) -> String {
    format!(
        r#""minecraft:overworld_generation_rules": {{"hills_transformation": "{name}", "mutate_transformation": ["minecraft:plains", "{name}"], "river_transformation": [["minecraft:plains", 1], ["{name}", 2]], "shore_transformation": "{name}"}}"#
    )
}

#[test]
fn a_biome_a_pack_defines_or_the_game_has_resolves() {
    let fen = biome("demo:fen", "");
    for name in ["demo:fen", "minecraft:forest", "forest"] {
        let moor = biome("demo:moor", &transformations(name));
        let found = link(&[(MOOR, moor.as_str()), ("biomes/fen.json", &fen)], &[]);
        assert_eq!(said(&found, &["biome"]), [], "{name}");
    }
}

#[test]
fn a_host_answers_for_a_biome_of_the_game() {
    let moor = biome("demo:moor", &transformations("demo:far"));
    let found = link_with(
        &[(MOOR, moor.as_str())],
        &[],
        hosted(&[("biome", "demo:far"), ("biome", "minecraft:plains")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["biome"]), []);
}

/// A world whose biome `demo:moor` turns into `demo:gone` in every form of a transformation.
fn moor_turning_into_a_biome_nothing_defines() -> StackSet {
    let moor = biome("demo:moor", &transformations("demo:gone"));
    stacks(&[(MOOR, moor.as_str())], &[], LoadOptions::default())
}

/// The findings of the transformations of [`moor_turning_into_a_biome_nothing_defines`].
fn transformations_to_a_biome_nothing_defines() -> Vec<Said> {
    let rules = "minecraft:overworld_generation_rules";
    [
        "hills_transformation",
        "mutate_transformation/1",
        "river_transformation/1/0",
        "shore_transformation",
    ]
    .iter()
    .map(|member| {
        error(
            "core/unresolved_reference_worded",
            &format!("{rules}/{member}"),
            "biome",
            "demo:gone",
        )
    })
    .collect()
}

#[test]
fn a_transformation_to_a_biome_nothing_defines_is_an_error_with_vanilla_s_text() {
    let found =
        crate::link::common::family_findings(&moor_turning_into_a_biome_nothing_defines().link());
    assert_eq!(
        said(&found, &["biome"]),
        transformations_to_a_biome_nothing_defines()
    );
    assert_eq!(
        texts(&found, "biome")[0],
        "No biome found with name 'demo:gone'"
    );
}

/// Beside each finding, the game's validator line, a content-log error.
#[test]
fn beside_each_transformation_to_a_biome_nothing_defines_is_the_game_s_validator_line() {
    let all = moor_turning_into_a_biome_nothing_defines().link();
    let lines: Vec<String> = all
        .iter()
        .filter(|f| crate::link::common::is_second_validator_line(f, &all))
        .map(|f| format!("{:?} {}", f.severity, f.code))
        .collect();
    let rules = "Error -> components -> minecraft:overworld_generation_rules";
    assert_eq!(
        lines,
        [
            format!("{rules} -> hills_transformation:  Missing referenced asset demo:gone"),
            format!("{rules} -> mutate_transformation[1]:  Missing referenced asset demo:gone"),
            format!("{rules} -> river_transformation[1][0]:  Missing referenced asset demo:gone"),
            format!("{rules} -> shore_transformation:  Missing referenced asset demo:gone"),
        ]
    );
}

/// The pass tells and prunes nothing: the biome is in the registry as it was loaded.
#[test]
fn a_biome_whose_transformation_does_not_resolve_stays_in_the_registry() {
    let set = moor_turning_into_a_biome_nothing_defines();
    let _ = set.link();
    assert!(
        set.behavior
            .biomes_server()
            .contains(&BiomeId::parse("demo:moor"))
    );
}

/// An error is no lint: it stays with the lints off.
#[test]
fn a_transformation_to_a_biome_nothing_defines_is_no_lint() {
    let found = moor_turning_into_a_biome_nothing_defines().link_with(&LinkOptions {
        lints: false,
        ..Default::default()
    });
    assert_eq!(
        said(&crate::link::common::family_findings(&found), &["biome"]),
        transformations_to_a_biome_nothing_defines()
    );
}

/// A biome that replaces `targets` (the elements of the JSON array) in the overworld.
fn replacing(targets: &str) -> String {
    biome(
        "demo:moor",
        &format!(
            r#""minecraft:replace_biomes": {{"replacements": [{{"dimension": "minecraft:overworld", "targets": [{targets}], "amount": 0.5, "noise_frequency_scale": 1.0}}]}}"#
        ),
    )
}

const TARGETS: &str = "minecraft:replace_biomes/replacements/0/targets";

/// The game writes a target without a namespace; the same biome with `minecraft:` in front is
/// the same biome, and neither spelling is a finding.
#[test]
fn a_target_names_a_biome_of_the_game_with_or_without_its_namespace() {
    let moor = replacing(r#""plains", "minecraft:plains", "forest""#);
    let found = link(&[(MOOR, moor.as_str())], &[]);
    assert_eq!(said(&found, &["biome"]), []);
}

/// A host is asked for the same canonical name for both spellings of a target.
#[test]
fn a_host_is_asked_for_a_target_by_its_name_with_the_namespace() {
    let moor = replacing(r#""far_lands", "minecraft:far_lands""#);
    let found = link_with(
        &[(MOOR, moor.as_str())],
        &[],
        hosted(&[("biome", "minecraft:far_lands")]),
        LinkOptions::default(),
    );
    assert_eq!(said(&found, &["biome"]), []);
}

#[test]
fn a_target_nothing_defines_is_an_error_whatever_its_spelling() {
    let moor = replacing(r#""plains", "nowhere", "minecraft:nowhere", "demo:gone""#);
    // The game's validator line beside each is `linked_asset_validator.rs`'s.
    let found = crate::link::common::family_findings(&link(&[(MOOR, moor.as_str())], &[]));
    assert_eq!(
        said(&found, &["biome"]),
        [
            error(
                "core/unresolved_reference_worded",
                &format!("{TARGETS}/1"),
                "biome",
                "nowhere"
            ),
            error(
                "core/unresolved_reference_worded",
                &format!("{TARGETS}/2"),
                "biome",
                "minecraft:nowhere"
            ),
            error(
                "core/unresolved_reference_worded",
                &format!("{TARGETS}/3"),
                "biome",
                "demo:gone"
            ),
        ]
    );
    assert_eq!(
        texts(&found, "biome")[0],
        "No biome found with name: 'nowhere'"
    );
}

/// Only a biome of the game can be replaced: a biome a pack of the world adds cannot, while a
/// biome of the game that a pack of the world redefines, and a biome a pack of the game
/// defines, can.
#[test]
fn a_target_that_is_no_biome_of_the_game_is_an_error() {
    let (fen, plains, deep) = (
        biome("demo:fen", ""),
        biome("minecraft:plains", ""),
        biome("minecraft:deep", ""),
    );
    let moor = replacing(r#""demo:fen", "plains", "deep""#);
    let set = stacks_with_game(
        &[
            (MOOR, moor.as_str()),
            ("biomes/fen.json", fen.as_str()),
            ("biomes/plains.json", plains.as_str()),
        ],
        &[("biomes/deep.json", deep.as_str())],
        LoadOptions::default(),
    );
    assert_eq!(set.behavior.biomes_server().len(), 4);
    let found = set.link();
    assert_eq!(
        said(&found, &["biome"]),
        [error(
            "core/invalid_reference_worded",
            &format!("{TARGETS}/0"),
            "biome",
            "demo:fen"
        )]
    );
    assert_eq!(
        texts(&found, "biome"),
        ["Must replace vanilla biomes only. Attempting to use biome: 'demo:fen'"]
    );
}

/// Without the `block_server` module nobody knows a pack's blocks.
#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_module_no_block_of_a_biome_is_told() {
    let moor = biome(
        "demo:moor",
        r#""minecraft:mountain_parameters": {"steep_material_adjustment": {"material": "demo:lamp"}}"#,
    );
    let found = link(&[(MOOR, moor.as_str())], &[]);
    assert_eq!(said(&found, &["block"]), []);
}
