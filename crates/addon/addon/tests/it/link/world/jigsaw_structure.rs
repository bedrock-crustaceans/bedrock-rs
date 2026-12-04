//! The structure template a pool element places: a `.mcstructure` of a pack, or a legacy
//! `.nbt` of a pack the game ships.

use bedrock_addon::families::structure::Structure;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::Pack;

use super::super::common::{behavior_pack_of, hosted, leak, stacks_of};
use super::common::{said, stacks_with_game, texts};
use super::jigsaw::{POOL, pool, structure_missing_info};

/// A pack with the template `structures/ruin/hall.mcstructure` and a pool whose elements place
/// `demo:ruin/hall`, `ruin/hall` and `demo:ruin/gone`.
fn pool_and_hall() -> Pack {
    let template: &'static [u8] = Box::leak(
        Structure::new([1, 1, 1])
            .to_bytes()
            .expect("a structure encodes")
            .into_boxed_slice(),
    );
    let elements = r#"{"element": {"element_type": "minecraft:single_pool_element", "location": "demo:ruin/hall"}}, {"element": {"element_type": "minecraft:single_pool_element", "location": "ruin/hall"}}, {"element": {"element_type": "minecraft:single_pool_element", "location": "demo:ruin/gone"}}"#;
    let text = pool("demo:start", "", elements);
    behavior_pack_of(
        1,
        &[
            ("structures/ruin/hall.mcstructure", template),
            (POOL, leak(&text)),
        ],
    )
}

#[test]
fn a_template_a_pack_has_resolves_with_or_without_its_namespace() {
    // The game's validator line beside each miss is `linked_asset_validator.rs`'s.
    let found = crate::link::common::family_findings(
        &stacks_of(vec![pool_and_hall()], Vec::new(), LoadOptions::default()).link(),
    );
    assert_eq!(
        said(&found, &["structure"]),
        [structure_missing_info(
            POOL,
            "minecraft:template_pool/elements/2/element/location",
            "structure",
            "demo:ruin/gone"
        )]
    );
    assert_eq!(
        texts(&found, "structure"),
        [
            "[JIGSAW GENERATION FAILURE] Structure name [demo:ruin/gone] referenced in template pool [demo:start] does not exist."
        ]
    );
}

#[test]
fn a_host_answers_for_a_template_of_the_game() {
    let found = stacks_of(
        vec![pool_and_hall()],
        Vec::new(),
        hosted(&[("structure", "demo:ruin/gone")]),
    )
    .link();
    assert_eq!(said(&found, &["structure"]), []);
}

/// A legacy template of the game; its bytes are never read: the listing answers.
const TOWER: (&str, &str) = ("structures/trail_ruins/tower/tower_1.nbt", "not read");

/// A pool whose elements place `trail_ruins/tower/tower_1`, the same with `minecraft:` in
/// front (the namespace is no part of the file's name), and `trail_ruins/tower/tower_2`.
fn pool_of_towers() -> String {
    let element = |location: &str| {
        format!(
            r#"{{"element": {{"element_type": "minecraft:single_pool_element", "location": "{location}"}}}}"#
        )
    };
    let elements = [
        element("trail_ruins/tower/tower_1"),
        element("minecraft:trail_ruins/tower/tower_1"),
        element("trail_ruins/tower/tower_2"),
    ]
    .join(", ");
    pool("demo:start", "", &elements)
}

/// The game's own templates are `structures/<location>.nbt` files of the packs it ships: the
/// game reads such a file when no pack has the `.mcstructure`.
#[test]
fn a_legacy_template_of_a_pack_of_the_game_resolves_with_or_without_its_namespace() {
    let text = pool_of_towers();
    let set = stacks_with_game(&[(POOL, text.as_str())], &[TOWER], LoadOptions::default());
    // The game's validator line beside each miss is `linked_asset_validator.rs`'s.
    assert_eq!(
        said(
            &crate::link::common::family_findings(&set.link()),
            &["structure"]
        ),
        [structure_missing_info(
            POOL,
            "minecraft:template_pool/elements/2/element/location",
            "structure",
            "trail_ruins/tower/tower_2"
        )]
    );
}

/// The game reads a legacy template only from its own packs: the same file in a pack of the
/// world is no template.
#[test]
fn a_legacy_template_in_a_pack_of_the_world_is_no_template() {
    let text = pool_of_towers();
    let set = stacks_with_game(&[(POOL, text.as_str()), TOWER], &[], LoadOptions::default());
    assert_eq!(
        said(
            &crate::link::common::family_findings(&set.link()),
            &["structure"]
        ),
        [
            "trail_ruins/tower/tower_1",
            "minecraft:trail_ruins/tower/tower_1",
            "trail_ruins/tower/tower_2"
        ]
        .iter()
        .enumerate()
        .map(|(index, location)| structure_missing_info(
            POOL,
            &format!("minecraft:template_pool/elements/{index}/element/location"),
            "structure",
            location
        ))
        .collect::<Vec<_>>()
    );
}

/// The game's validator finds the legacy file in the world's pack: it has no line for the first
/// template, only for the missing one.
#[test]
fn the_game_s_validator_finds_a_legacy_template_in_a_pack_of_the_world() {
    let text = pool_of_towers();
    let set = stacks_with_game(&[(POOL, text.as_str()), TOWER], &[], LoadOptions::default());
    let lines: Vec<String> = set
        .link()
        .iter()
        .map(|f| f.code.to_string())
        .filter(|t| t.contains(":  Invalid asset path "))
        .collect();
    assert_eq!(
        lines,
        ["-> elements[2] -> element -> location:  Invalid asset path trail_ruins/tower/tower_2"]
    );
}
