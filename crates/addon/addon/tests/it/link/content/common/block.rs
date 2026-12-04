//! The world of a block: one behaviour pack with the block file, linked.

#![allow(dead_code, reason = "each feature set uses part of the helpers")]

use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::{NO_LINTS, said};

/// A terrain atlas with the tile `demo_lamp`.
pub const TERRAIN: (&str, &str) = (
    "textures/terrain_texture.json",
    r#"{"texture_name": "atlas.terrain", "texture_data": {"demo_lamp": {"textures": "textures/blocks/lamp"}}}"#,
);

pub const FILE: &str = "blocks/lamp.json";

/// The link findings of a world whose behaviour pack must load `blocks` blocks: a fixture
/// the load rejects would make a test of "no finding" pass for nothing.
pub fn linked(
    blocks: usize,
    behavior: &[(&'static str, &str)],
    resource: &[(&'static str, &str)],
    load: LoadOptions,
    options: LinkOptions,
) -> bedrock_addon::diagnostic::Diagnostics {
    // The terrain atlas of these worlds is a pack the game ships: the tiles are tested at
    // their own severity. `tests/it/link/partial_view.rs` has the other views.
    let set = crate::link::common::game_stacks(behavior, resource, load);
    let loaded = set.behavior.blocks_server();
    assert_eq!(
        loaded.len(),
        blocks,
        "{:#?}",
        loaded
            .diagnostics()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    );
    set.link_with(&options)
}

/// [`linked`] with one block, no host and every rule.
pub fn link(
    behavior: &[(&'static str, &str)],
    resource: &[(&'static str, &str)],
) -> bedrock_addon::diagnostic::Diagnostics {
    let blocks = behavior
        .iter()
        .filter(|(path, _)| path.starts_with("blocks/"))
        .count();
    linked(
        blocks,
        behavior,
        resource,
        LoadOptions::default(),
        LinkOptions::default(),
    )
}

/// [`linked`] with the load options `load` and the link options `options`.
pub fn link_with(
    behavior: &[(&'static str, &str)],
    resource: &[(&'static str, &str)],
    load: LoadOptions,
    options: LinkOptions,
) -> bedrock_addon::diagnostic::Diagnostics {
    let blocks = behavior
        .iter()
        .filter(|(path, _)| path.starts_with("blocks/"))
        .count();
    linked(blocks, behavior, resource, load, options)
}

/// The paths of the findings about a reference of one of `kinds`, in order.
pub fn paths(found: &bedrock_addon::diagnostic::Diagnostics, kinds: &[&str]) -> Vec<String> {
    said(found, kinds).into_iter().map(|said| said.3).collect()
}

/// The options of a load that compiles Molang: a block of a format below 1.19.70 drops a
/// permutation whose condition the block-state rule rejects and the default rule compiles
/// (`q.is_baby`; the game's retry). A `minecraft:sound`
/// below its release does not take a permutation out: it refuses the block.
#[cfg(feature = "molang")]
pub fn molang_options() -> LoadOptions {
    LoadOptions {
        molang: Some(std::sync::Arc::new(
            bedrock_addon::molang::MolangCheck::new(),
        )),
        ..LoadOptions::default()
    }
}

/// One of the packs allowed the legacy creator features: a component released after the
/// file's format with `requires = [LCF]` loads in it.
pub const LEGACY_ALLOWED: u128 = 0xda09_e399_6f5e_4287_a013_4cf1_3de3_2166;

/// The link findings of the 1.18.0 block `file` in an allow-listed pack, which must load with
/// one permutation.
#[cfg(feature = "molang")]
pub fn linked_allow_listed(file: &str) -> bedrock_addon::diagnostic::Diagnostics {
    let pack = crate::link::common::behavior_pack(LEGACY_ALLOWED, &[(FILE, file)]);
    let set = crate::link::common::stacks_of(vec![pack], Vec::new(), molang_options());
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
    assert_eq!(block.permutations.len(), 1, "{:#?}", block.diagnostics());
    set.link_with(&LinkOptions::default())
}

/// A 1.18.0 block whose own components and permutation 1 (behind one the load takes out)
/// hold `components`.
#[cfg(feature = "molang")]
pub fn allow_listed_block(components: &str) -> String {
    format!(
        r#"{{"format_version": "1.18.0", "minecraft:block": {{
        "description": {{"identifier": "demo:lamp", "properties": {{"demo:lit": [false, true]}}}},
        "components": {{{components}}},
        "permutations": [
            {{"condition": "q.is_baby", "components": {{"minecraft:friction": 0.4}}}},
            {{"condition": "q.block_property('demo:lit') == true", "components": {{{components}}}}}
        ]}}}}"#
    )
}

/// The link findings of the one block `file` in an allow-listed pack.
pub fn linked_allow_listed_stack(file: &str) -> bedrock_addon::diagnostic::Diagnostics {
    let pack = crate::link::common::behavior_pack(LEGACY_ALLOWED, &[(FILE, file)]);
    let set = crate::link::common::stacks_of(vec![pack], Vec::new(), LoadOptions::default());
    set.link_with(&NO_LINTS)
}

/// The permutations of [`rebuilt_block`], and the member of each that names a block.
pub const REBUILT: &str = "minecraft:block/permutations";
pub const REBUILT_FILTER: &str =
    "components/minecraft:placement_filter/conditions/0/block_filter/0";

/// A 1.18.0 block for a pack in [`LEGACY_ALLOWED`] whose permutations an upgrade step rebuilds
/// (the legacy components move to `deprecated`, a `queued_ticking` with them) and the retry of
/// the load leaves some out of (a condition the block-state rule rejects and the default rule
/// compiles): permutations 1 and 3 each name a block nothing defines, 0 and 2 are left out.
pub fn rebuilt_block() -> String {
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
