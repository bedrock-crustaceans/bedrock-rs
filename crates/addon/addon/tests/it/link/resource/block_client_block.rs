//! The `blocks.json` entries against the blocks: a key that names no block, an
//! `ambient_occlusion_exponent` the block's `minecraft:material_instances` makes unused, and the
//! drawing members of a custom block under Upcoming Creator Features.

use bedrock_addon::diagnostic::{Kind, Phase, ReferenceHint, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

#[cfg(not(feature = "sound_bindings"))]
use super::block_client::of_sounds;
use super::block_client::{BLOCKS, DRAWN, block, file, of, of_kind};
use super::common::{Told, hint, told};
// The material and atlas files of these worlds are a pack the game ships: each rule is
// tested at its own severity. `tests/it/link/partial_view.rs` has the other views.
use crate::link::common::{
    behavior_pack, game_link as link, game_link_with as link_with, hosted, resource_pack, stacks_of,
};

/// The game's text for a key that names no block.
fn no_such_block(key: &str) -> String {
    format!("The block named {key} used in a \"blocks.json\" file does not exist in the registry")
}

// ---- the keys ---------------------------------------------------------------------------------

#[test]
fn a_key_of_a_block_a_pack_defines_is_no_finding() {
    let found = link(
        &[("blocks/lamp.json", &block("demo:lamp", DRAWN))],
        &[(BLOCKS, &file(r#""demo:lamp": {"sound": "glass"}"#))],
    );
    assert!(
        of_kind(&found, Kind::UnresolvedReference).is_empty(),
        "{found:#?}"
    );
}

#[test]
fn a_key_of_a_block_of_the_game_is_no_finding_with_a_host_and_without() {
    let files = [(BLOCKS, file(r#""dirt": {"sound": "gravel"}"#))];
    let files: Vec<(&'static str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    // Without a host the crate's own list of the game's blocks answers.
    let found = link(&[], &files);
    assert!(
        of_kind(&found, Kind::UnresolvedReference).is_empty(),
        "{found:#?}"
    );
    // A host is asked by the block's full name.
    let found = link_with(
        &[],
        &files,
        hosted(&[("block", "minecraft:dirt")]),
        LinkOptions::default(),
    );
    assert!(
        of_kind(&found, Kind::UnresolvedReference).is_empty(),
        "{found:#?}"
    );
    // And it is believed when it says no.
    let found = link_with(&[], &files, hosted(&[]), LinkOptions::default());
    let missing = of(&found, "core/unresolved_reference_worded");
    assert_eq!(missing.len(), 1, "{found:#?}");
    assert_eq!(missing[0].code.to_string(), no_such_block("dirt"));
}

#[test]
fn a_key_nothing_defines_is_a_warning_at_the_key() {
    let found = link(
        &[("blocks/lamp.json", &block("demo:lamp", DRAWN))],
        &[(BLOCKS, &file(r#""demo:ghost": {}, "demo:lamp": {}"#))],
    );
    let missing = of(&found, "core/unresolved_reference_worded");
    assert_eq!(missing.len(), 1, "{found:#?}");
    assert_eq!(
        told(missing[0]),
        (
            "core/unresolved_reference_worded",
            Severity::Warning,
            Phase::Link,
            "rp 2".to_owned(),
            BLOCKS.to_owned(),
            "demo:ghost".to_owned(),
            "block",
            "demo:ghost".to_owned()
        )
    );
    assert_eq!(missing[0].code.to_string(), no_such_block("demo:ghost"));
    assert_eq!(hint(missing[0]), None);
    // A warning is no lint: it stays without the lints.
    let found = link_with(
        &[],
        &[(BLOCKS, &file(r#""demo:ghost": {}"#))],
        LoadOptions::default(),
        LinkOptions {
            lints: false,
            ..Default::default()
        },
    );
    assert_eq!(
        of(&found, "core/unresolved_reference_worded").len(),
        1,
        "{found:#?}"
    );
}

#[test]
fn a_bare_key_is_a_block_of_the_game_in_lower_case() {
    // `minecraft:` is added to a key without a namespace, and the key is lower-cased; a key
    // in the `minecraft` namespace is lower-cased whole.
    let found = link(
        &[],
        &[(
            BLOCKS,
            &file(r#""Dirt": {}, "minecraft:Gravel": {}, "minecraft:sand": {}, "Nope": {}"#),
        )],
    );
    let missing = of(&found, "core/unresolved_reference_worded");
    assert_eq!(missing.len(), 1, "{found:#?}");
    // The key is told as the file has it.
    assert_eq!(missing[0].location.json_path.to_string(), "Nope");
    assert_eq!(missing[0].code.to_string(), no_such_block("Nope"));
    assert_eq!(told(missing[0]).6, "block");
    assert_eq!(told(missing[0]).7, "Nope");
}

#[test]
fn a_key_of_another_namespace_is_compared_as_written() {
    // A pack's block is found by its name as written: another case misses, with the hint;
    // and a bare key is the game's, never the pack's.
    let found = link(
        &[("blocks/lamp.json", &block("demo:lamp", DRAWN))],
        &[(
            BLOCKS,
            &file(r#""demo:Lamp": {}, "lamp": {}, "demo:lamp": {}"#),
        )],
    );
    let missing = of(&found, "core/unresolved_reference_worded");
    let paths: Vec<String> = missing
        .iter()
        .map(|finding| finding.location.json_path.to_string())
        .collect();
    assert_eq!(paths, ["demo:Lamp", "lamp"], "{found:#?}");
    assert_eq!(
        hint(missing[0]),
        Some(&ReferenceHint::CaseMismatch("demo:lamp".to_owned()))
    );
    assert_eq!(hint(missing[1]), None);
}

#[test]
fn a_name_the_client_still_answers_to_is_a_block_with_any_host() {
    // `seaLantern` is a key of the game's own file: the client resolves it, the list of the
    // game's blocks has `sea_lantern` alone.
    let entries = file(r#""seaLantern": {"sound": "glass"}"#);
    let found = link(&[], &[(BLOCKS, &entries)]);
    assert!(
        of_kind(&found, Kind::UnresolvedReference).is_empty(),
        "{found:#?}"
    );
    let found = link_with(
        &[],
        &[(BLOCKS, &entries)],
        hosted(&[]),
        LinkOptions::default(),
    );
    assert!(
        of_kind(&found, Kind::UnresolvedReference).is_empty(),
        "{found:#?}"
    );
    // The name is the game's alone.
    let found = link(&[], &[(BLOCKS, &file(r#""demo:seaLantern": {}"#))]);
    let missing: Vec<(Severity, String, &str, String)> =
        of(&found, "core/unresolved_reference_worded")
            .into_iter()
            .map(told)
            .map(|told| (told.1, told.5, told.6, told.7))
            .collect();
    assert_eq!(
        missing,
        [(
            Severity::Warning,
            "demo:seaLantern".to_owned(),
            "block",
            "demo:seaLantern".to_owned()
        )],
        "{found:#?}"
    );
}

#[test]
fn a_key_two_packs_write_is_told_once_at_the_higher_pack() {
    let entries = file(r#""demo:ghost": {"sound": "glass"}"#);
    let set = stacks_of(
        Vec::new(),
        vec![
            resource_pack(3, &[(BLOCKS, &entries)]),
            resource_pack(2, &[(BLOCKS, &entries)]),
        ],
        LoadOptions::default(),
    );
    let found = set.link();
    let missing = of(&found, "core/unresolved_reference_worded");
    assert_eq!(missing.len(), 1, "{found:#?}");
    assert_eq!(told(missing[0]).3, "rp 3");
}

/// Without the `texture` feature there is no atlas in view and the rule does not run.
#[cfg(not(feature = "texture_atlas"))]
#[test]
fn without_the_texture_atlas_family_no_block_texture_is_looked_up() {
    let found = link(
        &[],
        &[
            (BLOCKS, &file(r#""dirt": {"textures": "ghost"}"#)),
            (
                "textures/terrain_texture.json",
                r#"{"texture_name": "atlas.terrain", "texture_data": {}}"#,
            ),
        ],
    );
    let tiles = of_kind(&found, Kind::UnresolvedReference)
        .into_iter()
        .filter(|finding| told(finding).6 == "atlas key")
        .count();
    assert_eq!(tiles, 0, "{found:#?}");
}

/// Without the `sound` feature there is no `sounds.json` in view and the rule does not run.
#[cfg(not(feature = "sound_bindings"))]
#[test]
fn without_the_sound_bindings_family_no_block_sound_is_looked_up() {
    let found = link(
        &[],
        &[
            (BLOCKS, &file(r#""dirt": {"sound": "squeaky"}"#)),
            (
                "sounds.json",
                r#"{"block_sounds": {"normal": {"events": {}}}}"#,
            ),
        ],
    );
    assert!(of_sounds(&found).is_empty(), "{found:#?}");
}

// ---- the ambient occlusion exponent ----------------------------------------------------------

#[test]
fn an_unused_exponent_is_told_at_the_member_of_the_entry() {
    let found = link(
        &[("blocks/lamp.json", &block("demo:lamp", DRAWN))],
        &[(
            BLOCKS,
            &file(r#""demo:lamp": {"ambient_occlusion_exponent": 0.5}"#),
        )],
    );
    let unused = of(&found, "core/no_effect_worded");
    assert_eq!(unused.len(), 1, "{found:#?}");
    assert_eq!(
        told(unused[0]),
        (
            "core/no_effect_worded",
            Severity::Warning,
            Phase::Link,
            "rp 2".to_owned(),
            BLOCKS.to_owned(),
            "demo:lamp/ambient_occlusion_exponent".to_owned(),
            "",
            String::new()
        )
    );
    assert_eq!(
        unused[0].code.to_string(),
        "Block demo:lamp has an \"ambient_occlusion_exponent\" in 'blocks.json' file, this value is unused because the value in \"minecraft:material_instances\" component is used instead"
    );
}

#[test]
fn the_exponent_is_the_merged_one_and_the_component_a_base_component() {
    // The higher pack's 1.0 replaces the lower pack's 0.5: nothing is unused.
    let set = stacks_of(
        vec![behavior_pack(
            1,
            &[("blocks/lamp.json", &block("demo:lamp", DRAWN))],
        )],
        vec![
            resource_pack(
                3,
                &[(
                    BLOCKS,
                    &file(r#""demo:lamp": {"ambient_occlusion_exponent": 1.0}"#),
                )],
            ),
            resource_pack(
                2,
                &[(
                    BLOCKS,
                    &file(r#""demo:lamp": {"ambient_occlusion_exponent": 0.5}"#),
                )],
            ),
        ],
        LoadOptions::default(),
    );
    let found = set.link();
    assert!(of_kind(&found, Kind::NeverApplies).is_empty(), "{found:#?}");
    // A block without the component, and a block of the game no pack defines: nothing.
    let found = link(
        &[(
            "blocks/lamp.json",
            &block("demo:lamp", r#""minecraft:friction": 0.4"#),
        )],
        &[(
            BLOCKS,
            &file(
                r#""demo:lamp": {"ambient_occlusion_exponent": 0.5}, "dirt": {"ambient_occlusion_exponent": 0.5}"#,
            ),
        )],
    );
    assert!(of_kind(&found, Kind::NeverApplies).is_empty(), "{found:#?}");
}

// ---- the drawing members of a custom block under Upcoming Creator Features -------------------

fn creator_features() -> LoadOptions {
    LoadOptions {
        upcoming_creator_features: true,
        ..LoadOptions::default()
    }
}

const CUSTOM: &str = "demo:lamp: trying to override the Geometry component with blocks.json settings for a custom block. This isn't supported. Please remove any legacy texture definition or block shape specification for this block.";

#[test]
fn each_of_the_four_drawing_members_of_a_custom_block_is_a_warning_and_no_other_member() {
    let lamp = block("demo:lamp", DRAWN);
    let told = |entry: &str| -> Vec<Told> {
        let found = link_with(
            &[("blocks/lamp.json", &lamp)],
            &[(BLOCKS, &file(&format!(r#""demo:lamp": {entry}"#)))],
            creator_features(),
            LinkOptions::default(),
        );
        found
            .iter()
            .filter(|finding| finding.code.to_string() == CUSTOM)
            .map(told)
            .collect()
    };
    for entry in [
        r#"{"textures": "lamp"}"#,
        r#"{"isotropic": true}"#,
        r#"{"ambient_occlusion_exponent": 0.5}"#,
        // A member counts whatever its value.
        r#"{"textures": null}"#,
    ] {
        assert_eq!(
            told(entry),
            [(
                "core/no_effect_worded",
                Severity::Warning,
                Phase::Link,
                "rp 2".to_owned(),
                BLOCKS.to_owned(),
                "demo:lamp".to_owned(),
                "",
                String::new()
            )],
            "{entry}"
        );
    }
    assert_eq!(
        told(r#"{"sound": "glass"}"#),
        [],
        "a member of another kind"
    );
    assert_eq!(told("{}"), []);
}

#[test]
fn only_a_custom_block_drawn_from_its_geometry_is_told_its_drawing_members() {
    let found = link_with(
        &[(
            "blocks/lamp.json",
            &block("demo:lamp", r#""minecraft:friction": 0.4"#),
        )],
        &[(BLOCKS, &file(r#""demo:lamp": {"textures": "lamp"}"#))],
        creator_features(),
        LinkOptions::default(),
    );
    assert!(
        found
            .iter()
            .all(|finding| finding.code.to_string() != CUSTOM),
        "{found:#?}"
    );
}

#[test]
fn the_drawing_members_of_a_custom_block_are_told_at_the_highest_pack_that_sets_one() {
    let lamp = block("demo:lamp", DRAWN);
    let set = stacks_of(
        vec![behavior_pack(1, &[("blocks/lamp.json", &lamp)])],
        vec![
            resource_pack(4, &[(BLOCKS, &file(r#""demo:lamp": {"sound": "glass"}"#))]),
            resource_pack(3, &[(BLOCKS, &file(r#""demo:lamp": {"isotropic": true}"#))]),
            resource_pack(
                2,
                &[(BLOCKS, &file(r#""demo:lamp": {"textures": "lamp"}"#))],
            ),
        ],
        creator_features(),
    );
    let found = set.link();
    let told: Vec<Told> = found
        .iter()
        .filter(|finding| finding.code.to_string() == CUSTOM)
        .map(told)
        .collect();
    assert_eq!(told.len(), 1, "{found:#?}");
    assert_eq!(told[0].3, "rp 3");
}

#[test]
fn without_upcoming_creator_features_the_textures_of_a_custom_block_are_not_told() {
    let found = link(
        &[("blocks/lamp.json", &block("demo:lamp", DRAWN))],
        &[(BLOCKS, &file(r#""demo:lamp": {"textures": "lamp"}"#))],
    );
    assert!(of(&found, "core/no_effect_worded").is_empty(), "{found:#?}");
    assert!(
        found.iter().all(|f| !f
            .code
            .to_string()
            .contains("textures are missing to be able to override Geometry component")),
        "{found:#?}"
    );
}
