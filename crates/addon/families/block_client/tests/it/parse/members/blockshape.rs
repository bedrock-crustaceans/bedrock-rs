//! `blockshape`: a shape name a creator pack may set on a vanilla block, unless the block's
//! current shape refuses it; never on a custom block, never in a base-game pack.

use bedrock_addon_family_block_client::{BLOCK_SHAPES, block_shape_value, default_block_shape};

use super::obsidian;
use crate::common::{E, Found, W, file, load_base, load_one, six, vanilla};

fn bad_shape(key: &str, block: &str) -> Found {
    vanilla(
        "block_client/bad_blockshape",
        W,
        &format!("{key}/blockshape"),
        &format!("'{block}' | Invalid blockshape name."),
    )
}

/// The error of a base-game entry with a `blockshape`, at the key `key`.
fn base_game_blockshape(key: &str) -> Found {
    vanilla(
        "block_client/base_game_blockshape",
        E,
        key,
        &format!(
            "Unexpected: blocks.json in a base game pack specifies a blockshape. Json entry: '{key}'"
        ),
    )
}

/// The error of a custom block `ns:foo` with a `blockshape`.
fn custom_blockshape() -> Found {
    vanilla(
        "block_client/custom_blockshape",
        E,
        "ns:foo/blockshape",
        "'ns:foo' | Cannot set 'blockshape' on custom blocks.",
    )
}

#[test]
fn a_user_pack_sets_the_blockshape_of_a_vanilla_block() {
    let loaded = load_one(&file(r#""glass": {"blockshape": "cross_texture"}"#));
    assert_eq!(
        loaded.block("glass").blockshape.as_deref(),
        Some("cross_texture")
    );
    assert_eq!(loaded.block("glass").blockshape_value(), Some(1));
    assert_eq!(loaded.found(), []);
}

#[test]
fn a_refused_or_unknown_blockshape_leaves_the_block_without_one() {
    // `obsidian` is registered with `block` (0): `tree` is a refused conversion.
    let loaded = load_one(&file(
        r#""obsidian": {"blockshape": "tree"}, "x": {"blockshape": "nope"}"#,
    ));
    assert_eq!(loaded.block("obsidian").blockshape, None);
    assert_eq!(loaded.block("x").blockshape, None);
    assert_eq!(
        loaded.found(),
        [
            bad_shape("obsidian", "minecraft:obsidian"),
            bad_shape("x", "minecraft:x"),
        ]
    );
}

#[test]
fn a_custom_block_may_not_set_a_blockshape_and_keeps_its_other_fields() {
    let loaded = load_one(&file(
        r#""ns:foo": {"blockshape": "block", "textures": "f"}"#,
    ));
    assert_eq!(loaded.block("ns:foo").blockshape, None);
    assert_eq!(loaded.textures("ns:foo"), six("f"));
    assert_eq!(loaded.found(), [custom_blockshape()]);
}

#[test]
fn a_base_game_entry_with_a_blockshape_is_skipped_whole() {
    let loaded = load_base(&file(
        r#""dirt": {"blockshape": "block", "textures": "d"}, "stone": {"textures": "s"}"#,
    ));
    assert!(loaded.get("dirt").is_none(), "`dirt` has no textures");
    assert_eq!(loaded.textures("stone"), six("s"));
    assert_eq!(loaded.found(), [base_game_blockshape("dirt")]);
}

#[test]
fn a_null_blockshape_is_a_blockshape_in_a_base_game_pack_and_on_a_custom_block() {
    let base = load_base(&file(r#""dirt": {"blockshape": null, "textures": "d"}"#));
    assert!(base.get("dirt").is_none());
    assert_eq!(base.found(), [base_game_blockshape("dirt")]);
    let custom = load_one(&file(r#""ns:foo": {"blockshape": null}"#));
    assert_eq!(custom.found(), [custom_blockshape()]);
}

#[test]
fn a_blockshape_that_is_no_name_is_refused() {
    for shape in ["5", "true", "[]", "{}", r#""Block""#, r#""""#, r#""tree ""#] {
        let (loaded, found) = obsidian(&format!(r#""blockshape": {shape}"#));
        assert_eq!(loaded.block("obsidian").blockshape, None, "{shape}");
        assert_eq!(
            found,
            [bad_shape("obsidian", "minecraft:obsidian")],
            "{shape}"
        );
    }
}

#[test]
fn a_null_blockshape_on_a_vanilla_block_is_not_set() {
    let (loaded, found) = obsidian(r#""blockshape": null"#);
    assert_eq!(loaded.block("obsidian").blockshape, None);
    assert_eq!(found, []);
}

#[test]
fn every_shape_name_is_taken_by_a_block_whose_shape_does_not_refuse_it() {
    assert_eq!(BLOCK_SHAPES.len(), 90);
    for (name, value) in BLOCK_SHAPES {
        let loaded = load_one(&file(&format!(r#""oak_log": {{"blockshape": "{name}"}}"#)));
        assert_eq!(loaded.block("oak_log").blockshape.as_deref(), Some(*name));
        assert_eq!(loaded.block("oak_log").blockshape_value(), Some(*value));
        assert_eq!(block_shape_value(name), Some(*value));
        assert_eq!(loaded.found(), [], "{name}");
    }
}

#[test]
fn the_three_refused_conversions_compare_shape_numbers() {
    let loaded = load_one(&file(
        r#""barrier": {"blockshape": "camera_facing_sprite"},
           "white_glazed_terracotta": {"blockshape": "tree"},
           "oak_log": {"blockshape": "tree"},
           "white_shulker_box": {"blockshape": "command_block"}"#,
    ));
    // 106 → 106: a name of the same number.
    assert_eq!(
        loaded.block("barrier").blockshape.as_deref(),
        Some("camera_facing_sprite")
    );
    assert_eq!(default_block_shape("barrier"), 106);
    // 86 → 31 refused.
    assert_eq!(default_block_shape("white_glazed_terracotta"), 86);
    assert_eq!(loaded.block("white_glazed_terracotta").blockshape, None);
    // 31 → 31 applied.
    assert_eq!(loaded.block("oak_log").blockshape.as_deref(), Some("tree"));
    // 89 → 85 refused.
    assert_eq!(default_block_shape("white_shulker_box"), 89);
    assert_eq!(loaded.block("white_shulker_box").blockshape, None);
    assert_eq!(
        loaded.found(),
        [
            bad_shape(
                "white_glazed_terracotta",
                "minecraft:white_glazed_terracotta"
            ),
            bad_shape("white_shulker_box", "minecraft:white_shulker_box"),
        ]
    );
}

#[test]
fn each_refused_conversion_is_refused_only_from_its_own_shape() {
    let shape = |block: &str, requested: &str| {
        let loaded = load_one(&file(&format!(
            r#""{block}": {{"blockshape": "{requested}"}}"#
        )));
        loaded.block(block).blockshape.clone()
    };
    // `tree` (31): refused from 0 and from 86, taken from 89 and from any other shape (a
    // stained glass pane's, 87).
    assert_eq!(shape("obsidian", "tree"), None);
    assert_eq!(shape("white_glazed_terracotta", "tree"), None);
    assert_eq!(shape("white_shulker_box", "tree").as_deref(), Some("tree"));
    assert_eq!(default_block_shape("white_stained_glass_pane"), 87);
    assert_eq!(
        shape("white_stained_glass_pane", "tree").as_deref(),
        Some("tree")
    );
    // `command_block` (85): refused from 89 only.
    assert_eq!(shape("white_shulker_box", "command_block"), None);
    assert_eq!(
        shape("obsidian", "command_block").as_deref(),
        Some("command_block")
    );
    assert_eq!(
        shape("white_glazed_terracotta", "command_block").as_deref(),
        Some("command_block")
    );
    // Another shape is taken from each of the three.
    for block in ["obsidian", "white_glazed_terracotta", "white_shulker_box"] {
        assert_eq!(
            shape(block, "cross_texture").as_deref(),
            Some("cross_texture"),
            "{block}"
        );
    }
}

#[test]
fn within_one_file_the_current_shape_is_what_an_earlier_key_made_it() {
    // In key order: `Obsidian` makes it terracotta (86), then `obsidian` asks for `tree`.
    let loaded = load_one(&file(
        r#""obsidian": {"blockshape": "tree"}, "Obsidian": {"blockshape": "terracotta"}"#,
    ));
    assert_eq!(
        loaded.block("obsidian").blockshape.as_deref(),
        Some("terracotta")
    );
    assert_eq!(
        loaded.found(),
        [bad_shape("obsidian", "minecraft:obsidian")]
    );
}

#[test]
fn the_base_game_check_runs_before_the_key_is_looked_at() {
    // It fires for an unknown key, `chalkboard` and `lava_cauldron` too, and not in a user pack.
    for key in [
        "not_a_block",
        "chalkboard",
        "lava_cauldron",
        "wool",
        "demo:x",
    ] {
        let entry = format!(r#""{key}": {{"blockshape": "block"}}"#);
        let loaded = load_base(&file(&entry));
        assert_eq!(loaded.found(), [base_game_blockshape(key)], "{key}");
        assert!(loaded.registry().is_empty(), "{key}");
    }
}

#[test]
fn a_base_game_entry_without_a_blockshape_is_read_like_any_other() {
    let loaded = load_base(&file(r#""dirt": {"textures": "d"}"#));
    assert_eq!(loaded.textures("dirt"), six("d"));
    assert_eq!(loaded.found(), []);
}
