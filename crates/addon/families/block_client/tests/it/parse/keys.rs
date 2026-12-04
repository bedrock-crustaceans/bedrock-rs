//! How a root key
//! becomes the blocks its entry applies to.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::{E, Found, I, file, file_at, load_base, load_one, ours, six, vanilla};
use std::fmt::Write as _;

/// The legacy-name warning for the lower-cased legacy name `name` with its post-split `blocks`.
fn old_name(key: &str, name: &str, blocks: &[&str]) -> Found {
    let names: String = blocks.iter().fold(String::new(), |mut out, block| {
        write!(out, "\n - minecraft:{block}").unwrap();
        out
    });
    vanilla(
        "block_client/old_name",
        E,
        key,
        &format!(
            "blocks.json file contains a block using an old name that was used for multiple blocks: minecraft:{name}. \nPlease use their new names instead: {names}"
        ),
    )
}

const SKULLS: [&str; 7] = [
    "skeleton_skull",
    "wither_skeleton_skull",
    "zombie_head",
    "player_head",
    "creeper_head",
    "dragon_head",
    "piglin_head",
];

/// (key, the last version below the gate, the gate, the first and last post-split block, the
/// last block's variant).
const GATES: [(&str, &str, &str, &str, &str, usize); 4] = [
    ("wool", "1.21.29", "1.21.30", "white_wool", "black_wool", 15),
    (
        "skull",
        "1.21.39",
        "1.21.40",
        "skeleton_skull",
        "piglin_head",
        6,
    ),
    (
        "prismarine",
        "1.21.9",
        "1.21.10",
        "prismarine",
        "prismarine_bricks",
        2,
    ),
    ("log", "1.21.29", "1.21.30", "oak_log", "jungle_log", 3),
];

#[test]
fn a_legacy_name_is_split_below_its_gate() {
    for (key, below, _, first, last, last_variant) in GATES {
        let entry = format!(r#""{key}": {{"textures": "t"}}"#);
        let split = load_one(&file_at(&format!("\"{below}\""), &entry));
        assert_eq!(split.textures(first), six("t:0"), "{key} at {below}");
        assert_eq!(
            split.textures(last),
            six(&format!("t:{last_variant}")),
            "{key} at {below}"
        );
        assert_eq!(
            split.problems(),
            [],
            "a version of its own: no legacy-name finding"
        );
    }
}

#[test]
fn a_legacy_name_is_an_old_name_from_its_gate() {
    for (key, _, gate, ..) in GATES {
        if key == "prismarine" {
            continue;
        }
        let entry = format!(r#""{key}": {{"textures": "t"}}"#);
        let flattened = load_one(&file_at(&format!("\"{gate}\""), &entry));
        assert!(flattened.registry().is_empty(), "{key} at {gate}");
        let found = flattened.problems();
        assert_eq!(found.len(), 1, "{key} at {gate}");
        assert_eq!(
            (found[0].code, found[0].severity),
            ("block_client/old_name", E)
        );
    }
}

#[test]
fn a_legacy_name_that_is_still_a_block_is_read_directly_from_its_gate() {
    let flattened = load_one(&file_at(
        r#""1.21.10""#,
        r#""prismarine": {"textures": "t"}"#,
    ));
    assert_eq!(flattened.textures("prismarine"), six("t"));
    assert_eq!(flattened.registry().len(), 1);
    assert_eq!(flattened.found(), []);
}

/// An entry of `key` with one texture `t`.
fn entry(key: &str) -> String {
    format!(r#""{key}": {{"textures": "t"}}"#)
}

#[test]
fn sand_is_split_at_1_21_10_and_read_directly_at_1_21_20() {
    // `sand` is still a block: from its gate it is read directly.
    let split = load_one(&file_at(r#""1.21.10""#, &entry("sand")));
    assert_eq!(split.textures("sand"), six("t:0"));
    assert_eq!(split.textures("red_sand"), six("t:1"));
    let direct = load_one(&file_at(r#""1.21.20""#, &entry("sand")));
    assert_eq!(direct.textures("sand"), six("t"));
    assert!(direct.get("red_sand").is_none());
    assert_eq!(direct.found(), []);
}

#[test]
fn stone_is_split_at_1_20_40_and_read_directly_at_1_20_50() {
    let split = load_one(&file_at(r#""1.20.40""#, &entry("stone")));
    assert_eq!(split.registry().len(), 7);
    let direct = load_one(&file_at(r#""1.20.50""#, &entry("stone")));
    assert_eq!(direct.registry().len(), 1);
    assert_eq!(direct.found(), []);
}

#[test]
fn the_old_name_text_of_wool_lists_the_sixteen_colours() {
    let wool = load_one(&file_at(r#""1.21.30""#, &entry("wool")));
    let found = wool.found();
    assert_eq!(found.len(), 1);
    assert!(found[0].text.starts_with("blocks.json file contains a block using an old name that was used for multiple blocks: minecraft:wool. \nPlease use their new names instead: \n - minecraft:white_wool\n - minecraft:orange_wool"));
    assert!(
        found[0]
            .text
            .ends_with("\n - minecraft:red_wool\n - minecraft:black_wool")
    );
}

#[test]
fn skull_is_split_at_1_21_30_and_an_old_name_at_1_21_40() {
    let split = load_one(&file_at(r#""1.21.30""#, &entry("skull")));
    assert_eq!(split.registry().len(), 7);
    let skull = load_one(&file_at(r#""1.21.40""#, &entry("skull")));
    assert_eq!(skull.found(), [old_name("skull", "skull", &SKULLS)]);
}

#[test]
fn a_legacy_key_is_looked_up_lower_cased_and_told_at_the_key_as_written() {
    // `Wool` at 1.21.30: the text prints the lower case.
    let upper = load_one(&file_at(r#""1.21.30""#, &entry("Wool")));
    let found = upper.found();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].at, "Wool", "the finding is at the key as written");
    assert!(
        found[0]
            .text
            .contains("multiple blocks: minecraft:wool. \n")
    );
    // And below the gate `WOOL` splits like `wool`.
    let split = load_one(&file_at(r#""1.21.29""#, &entry("WOOL")));
    assert_eq!(split.textures("white_wool"), six("t:0"));
}

#[test]
fn the_old_name_text_lists_a_block_once() {
    // The client names `short_grass` and `fern` twice each for `tallgrass`; the text names each
    // once.
    let loaded = load_one(&file(r#""tallgrass": {"textures": "t"}"#));
    assert_eq!(
        loaded.found(),
        [old_name("tallgrass", "tallgrass", &["short_grass", "fern"])]
    );
}

#[test]
fn the_split_gives_each_block_its_variant() {
    // The variant is the block's position in the client's list, from the alias's first variant.
    let loaded = load_one(&file_at(
        "[1, 1, 0]",
        r#""tallgrass": {"textures": "g"}, "tnt": {"textures": "t"}, "monster_egg": {"textures": "m"}, "wood": {"textures": "w"}, "coral": {"textures": "c"}, "structure_void": {"textures": "v"}"#,
    ));
    // The client names `short_grass` at 0 and 1 and `fern` at 2 and 3: the first one counts,
    // as vanilla's flattened `structure_void` shows (element 0, not 1).
    assert_eq!(loaded.textures("short_grass"), six("g:0"));
    assert_eq!(loaded.textures("fern"), six("g:2"));
    assert_eq!(loaded.textures("structure_void"), six("v:0"));
    // `tnt` starts at variant 0, as vanilla's chemistry data shows.
    assert_eq!(loaded.textures("tnt"), six("t:0"));
    assert_eq!(loaded.textures("underwater_tnt"), six("t:1"));
    // The order the client lists the names in (vanilla's atlas order), not data-value order:
    // infested cobblestone first, the stripped wood next to the plain one.
    assert_eq!(loaded.textures("infested_cobblestone"), six("m:0"));
    assert_eq!(loaded.textures("infested_stone_bricks"), six("m:1"));
    assert_eq!(
        loaded.textures("infested_chiseled_stone_bricks"),
        six("m:4")
    );
    assert_eq!(loaded.textures("infested_stone"), six("m:5"));
    assert_eq!(loaded.textures("oak_wood"), six("w:0"));
    assert_eq!(loaded.textures("stripped_oak_wood"), six("w:1"));
    assert_eq!(loaded.textures("spruce_wood"), six("w:2"));
    assert_eq!(loaded.textures("dark_oak_wood"), six("w:10"));
    assert_eq!(loaded.textures("stripped_dark_oak_wood"), six("w:11"));
    assert_eq!(loaded.textures("horn_coral"), six("c:4"));
    assert_eq!(loaded.textures("dead_tube_coral"), six("c:5"));
    assert_eq!(loaded.problems(), []);
}

#[test]
fn the_split_rewrites_texture_names_and_keeps_every_other_field() {
    let loaded = load_one(&file_at(
        "[1, 1, 0]",
        r#""dirt": {
            "textures": {"up": "top", "down": "bottom", "side": "side"},
            "carried_textures": "held",
            "sound": "gravel", "isotropic": true, "ambient_occlusion_exponent": 0.5
        }"#,
    ));
    for (block, variant) in [("dirt", 0), ("coarse_dirt", 1)] {
        let document = loaded.block(block);
        let v = variant;
        assert_eq!(
            document.face_textures().map(str::to_owned),
            [
                format!("top:{v}"),
                format!("bottom:{v}"),
                format!("side:{v}"),
                format!("side:{v}"),
                format!("side:{v}"),
                format!("side:{v}")
            ]
        );
        assert_eq!(
            document.carried_face_textures(),
            [format!("held:{v}").as_str(); 6]
        );
        assert_eq!(document.sound(), "gravel");
        assert_eq!(document.isotropic_mask(), 0xff);
        assert_eq!(document.ambient_occlusion_exponent, Some(0.5));
    }
}

#[test]
fn a_split_texture_list_with_a_face_that_is_no_string_is_refused_for_every_block() {
    // The face is left alone, and the list is then refused once per post-split block, as the
    // client logs it.
    let loaded = load_one(&file_at(
        "[1, 1, 0]",
        r#""sand": {"textures": {"up": "a", "down": 5, "side": "b"}, "carried_textures": ""}"#,
    ));
    assert_eq!(loaded.block("sand").textures, None);
    assert_eq!(loaded.block("red_sand").carried_face_textures(), [":1"; 6]);
    let found = loaded.problems();
    let texts: Vec<&str> = found.iter().map(|f| f.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "'minecraft:sand' | Invalid or incomplete texture list.",
            "'minecraft:red_sand' | Invalid or incomplete texture list."
        ]
    );
}

#[test]
fn null_and_absent_textures_are_not_rewritten_by_the_split() {
    let loaded = load_one(&file_at(
        "[1, 1, 0]",
        r#""sponge": {"textures": null, "sound": "x"}"#,
    ));
    assert_eq!(loaded.block("wet_sponge").textures, None);
    assert_eq!(loaded.block("wet_sponge").sound(), "x");
    assert_eq!(loaded.found(), []);
}

#[test]
fn lava_cauldron_is_dropped_at_every_version() {
    // Never flattened, and removed, so the entry applies to nothing. The game says nothing; we
    // tell an information.
    for version in [r#""1.1.0""#, r#""1.21.40""#, "[1, 1, 0]", r#""1.20.0""#] {
        for key in ["lava_cauldron", "Lava_Cauldron"] {
            let loaded = load_one(&file_at(
                version,
                &format!(r#""{key}": {{"textures": "c"}}"#),
            ));
            assert!(loaded.registry().is_empty(), "{version}");
            assert_eq!(
                loaded.found(),
                [ours("core/ignored_member", I, key)],
                "{version}"
            );
        }
    }
}

#[test]
fn a_namespaced_lava_cauldron_is_an_ordinary_name() {
    // The namespaced key bypasses the legacy handling.
    let loaded = load_one(&file(r#""minecraft:lava_cauldron": {"textures": "d"}"#));
    assert_eq!(loaded.textures("lava_cauldron"), six("d"));
    assert_eq!(loaded.found(), []);
}

#[test]
fn chalkboard_is_skipped_with_an_information() {
    let loaded = load_one(&file(r#""chalkboard": {"textures": "c"}"#));
    assert!(loaded.registry().is_empty());
    assert_eq!(
        loaded.found(),
        [ours("core/ignored_member", I, "chalkboard")]
    );
}

#[test]
fn the_red_mushroom_block_also_feeds_the_stem() {
    let loaded = load_one(&file(r#""red_mushroom_block": {"textures": "r"}"#));
    assert_eq!(loaded.registry().len(), 2);
    assert_eq!(loaded.textures("red_mushroom_block"), six("r"));
    assert_eq!(loaded.textures("mushroom_stem"), six("r"));
    assert_eq!(
        loaded.found(),
        [ours("core/shadowed_definition", I, "red_mushroom_block")]
    );
}

#[test]
fn a_namespaced_legacy_key_at_1_21_40_names_only_its_data_0_block() {
    let loaded = load_one(&file(r#""minecraft:wool": {"textures": "w"}"#));
    assert_eq!(loaded.registry().len(), 1);
    assert_eq!(loaded.textures("white_wool"), six("w"));
    assert!(loaded.get("orange_wool").is_none());
    assert_eq!(
        loaded.found(),
        [ours("core/identifier_namespaced", I, "minecraft:wool")]
    );
}

#[test]
fn an_entry_that_is_not_an_object_is_skipped() {
    // For every JSON type but an object. The game says nothing; we tell an information.
    for value in ["3", r#""stone""#, "true", "null", "[]", "[{}]", "1.5"] {
        let loaded = load_one(&file(&format!(r#""obsidian": {value}"#)));
        assert!(loaded.registry().is_empty(), "{value}");
        assert_eq!(
            loaded.found(),
            [ours("core/invalid_type", I, "obsidian")],
            "{value}"
        );
    }
}

#[test]
fn an_empty_object_is_an_entry_with_nothing_set() {
    let loaded = load_one(&file(r#""obsidian": {}"#));
    assert_eq!(loaded.block("obsidian").textures, None);
    assert_eq!(
        loaded.block("obsidian").face_textures(),
        ["missing_tile"; 6]
    );
    assert_eq!(loaded.found(), []);
}

#[test]
fn both_mushroom_blocks_feed_the_stem_in_key_order() {
    // The game applies them in silence; we tell an information. `brown…` < `mushroom_stem` < `red…`: the stem's own
    // entry is overridden by the red block's.
    let loaded = load_one(&file(
        r#""red_mushroom_block": {"textures": "r", "sound": "red"},
           "mushroom_stem": {"textures": "s", "carried_textures": "stem"},
           "brown_mushroom_block": {"textures": "b", "isotropic": true}"#,
    ));
    let stem = loaded.block("mushroom_stem");
    assert_eq!(stem.face_textures(), ["r"; 6]);
    assert_eq!(
        stem.carried_face_textures(),
        ["stem"; 6],
        "a field only the stem sets"
    );
    assert_eq!(stem.isotropic_mask(), 0xff, "from the brown block");
    assert_eq!(stem.sound(), "red");
    assert_eq!(loaded.textures("brown_mushroom_block"), six("b"));
    assert_eq!(loaded.block("brown_mushroom_block").sound(), "normal");
    assert_eq!(
        loaded.found(),
        [
            ours("core/shadowed_definition", I, "brown_mushroom_block"),
            ours("core/shadowed_definition", I, "red_mushroom_block"),
        ]
    );
}

#[test]
fn a_mushroom_block_feeds_the_stem_whatever_the_case_of_its_key() {
    // At 1.1.0 too, where a legacy key would be split.
    let loaded = load_one(&file_at(
        "[1, 1, 0]",
        r#""Brown_Mushroom_Block": {"textures": "b"}"#,
    ));
    assert_eq!(loaded.textures("mushroom_stem"), six("b"));
}

#[test]
fn the_entries_of_a_file_are_applied_in_bytewise_key_order() {
    // `Stone` < `minecraft:stone` < `stone` (upper case sorts first): the last one wins.
    let loaded = load_one(&file(
        r#""stone": {"textures": "lower"},
           "Stone": {"textures": "upper", "sound": "upper"},
           "minecraft:stone": {"textures": "namespaced", "carried_textures": "ns"}"#,
    ));
    let stone = loaded.block("stone");
    assert_eq!(stone.face_textures(), ["lower"; 6]);
    assert_eq!(stone.sound(), "upper");
    assert_eq!(stone.carried_face_textures(), ["ns"; 6]);
    assert_eq!(loaded.registry().len(), 1);
    assert_eq!(
        stone.origin().key.as_deref(),
        Some("stone"),
        "the last key applied"
    );
    assert_eq!(loaded.found(), [], "two keys of one block are no duplicate");
    // `_` sorts between the upper and the lower case: `aAb` < `a_b` < `aab`, and the two
    // spellings of `aab` are one block, the lower-case key applied last.
    let loaded = load_one(&file(
        r#""a_b": {"textures": "underscore"}, "aab": {"textures": "lower"}, "aAb": {"textures": "upper", "sound": "upper"}"#,
    ));
    assert_eq!(loaded.registry().len(), 2);
    assert_eq!(loaded.textures("aab"), six("lower"));
    assert_eq!(loaded.block("aab").sound(), "upper");
}

/// Four keys: a bare one in mixed case, two custom ones that differ in case, and a namespaced
/// vanilla one in mixed case.
const KEYS: &str = r#""seaLantern": {"textures": "a"},
           "demo:Lamp": {"textures": "b"},
           "demo:lamp": {"textures": "c"},
           "Minecraft:Glass": {"textures": "d"}"#;

#[test]
fn a_bare_key_is_lower_cased_into_the_vanilla_namespace() {
    let loaded = load_one(&file(KEYS));
    assert_eq!(loaded.textures("minecraft:sealantern"), six("a"));
    assert_eq!(
        loaded.block("minecraft:sealantern").origin().key.as_deref(),
        Some("seaLantern"),
        "the key as written"
    );
    assert_eq!(loaded.textures("minecraft:glass"), six("d"));
    assert_eq!(loaded.found(), []);
}

#[test]
fn a_custom_block_s_name_keeps_its_case() {
    let loaded = load_one(&file(KEYS));
    assert_eq!(loaded.textures("demo:Lamp"), six("b"));
    assert_eq!(loaded.textures("demo:lamp"), six("c"));
    assert_eq!(loaded.registry().len(), 4);
}

#[test]
fn a_namespaced_legacy_key_names_the_data_0_block() {
    // The game applies it in silence (the block is inferred); we tell an information.
    let loaded = load_one(&file(
        r#""minecraft:monster_egg": {"textures": "m"}, "MINECRAFT:Log": {"textures": "l"}, "minecraft:stone": {"textures": "s"}, "demo:wool": {"textures": "w"}"#,
    ));
    // Data value 0, which is not always the first name the client lists.
    assert_eq!(loaded.textures("infested_stone"), six("m"));
    assert_eq!(loaded.textures("oak_log"), six("l"));
    // A legacy name that is still a block, and another namespace, are ordinary names.
    assert_eq!(loaded.textures("stone"), six("s"));
    assert_eq!(loaded.textures("demo:wool"), six("w"));
    assert_eq!(loaded.registry().len(), 4);
    assert_eq!(
        loaded.found(),
        [
            ours("core/identifier_namespaced", I, "MINECRAFT:Log"),
            ours("core/identifier_namespaced", I, "minecraft:monster_egg"),
        ]
    );
}

#[test]
fn a_namespaced_legacy_key_is_not_split_at_1_1_0() {
    let loaded = load_one(&file_at(
        "[1, 1, 0]",
        r#""minecraft:wool": {"textures": "w"}"#,
    ));
    assert_eq!(loaded.registry().len(), 1);
    assert_eq!(loaded.textures("white_wool"), six("w"));
}

#[test]
fn a_repeated_key_keeps_its_last_value_with_an_information_per_earlier_one() {
    let loaded = load_one(
        r#"{"format_version": "1.21.40",
            "dirt": {"textures": "a", "sound": "first"},
            "glass": {"textures": "g"},
            "dirt": {"textures": "b"}}"#,
    );
    // The last value whole: the first one's `sound` is gone with it.
    assert_eq!(loaded.textures("dirt"), six("b"));
    assert_eq!(loaded.block("dirt").sound(), "normal");
    assert_eq!(
        loaded.found(),
        [ours("core/duplicate_identifier", I, "dirt")]
    );
}

#[test]
fn a_key_repeated_three_times_is_told_twice() {
    let loaded = load_one(
        r#"{"format_version": "1.21.40", "dirt": {"textures": "a"}, "dirt": {"textures": "b"},
            "glass": {"textures": "g"}, "glass": 5, "dirt": {"textures": "c"}}"#,
    );
    assert_eq!(loaded.textures("dirt"), six("c"));
    assert!(
        loaded.get("glass").is_none(),
        "the last `glass` is not an object"
    );
    assert_eq!(
        loaded.found(),
        [
            ours("core/duplicate_identifier", I, "dirt"),
            ours("core/duplicate_identifier", I, "dirt"),
            ours("core/duplicate_identifier", I, "glass"),
            ours("core/invalid_type", I, "glass"),
        ]
    );
}

#[test]
fn a_repeated_format_version_keeps_its_last_value() {
    let loaded = load_one(
        r#"{"format_version": "1.26.0", "wool": {"textures": "w"}, "format_version": "1.21.29"}"#,
    );
    assert_eq!(loaded.textures("white_wool"), six("w:0"));
    assert_eq!(
        loaded.found(),
        [ours("core/duplicate_identifier", I, "format_version")]
    );
}

#[test]
fn a_member_repeated_inside_an_entry_is_not_a_repeated_key() {
    let loaded = load_one(&file(r#""dirt": {"textures": "a", "textures": "b"}"#));
    assert_eq!(loaded.textures("dirt"), six("b"));
    assert_eq!(loaded.found(), []);
}

#[test]
fn an_old_name_in_a_base_game_pack_is_told_at_debug_level() {
    // The game logs the legacy-name warning for its own files too; there it is noise, so we
    // keep it at debug level. The entry is skipped either way.
    let entry = file(r#""wool": {"textures": "w"}"#);
    let in_base = load_base(&entry);
    assert!(in_base.registry().is_empty());
    let found = in_base.found();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].code, found[0].severity),
        ("block_client/old_name", Severity::Debug)
    );
    assert!(
        found[0]
            .text
            .starts_with("blocks.json file contains a block using an old name")
    );
    assert_eq!(in_base.problems(), []);
    let in_user = load_one(&entry);
    assert!(in_user.registry().is_empty());
    let found = in_user.found();
    assert_eq!(
        (found[0].code, found[0].severity),
        ("block_client/old_name", E)
    );
    assert_eq!(found[0].text, in_base.found()[0].text);
}
