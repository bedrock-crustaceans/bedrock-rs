//! The textures of `blocks.json` against the terrain atlas: a tile the atlas lacks, a tile
//! without elements, an element beyond its tile, and the entry a tile of the mushroom stem is
//! told at.

use bedrock_addon::diagnostic::{Diagnostic, Diagnostics, Kind, Phase, ReferenceHint, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::block_client::{BLOCKS, block, file, of, of_kind};
use super::common::{Told, hint, told};
// The material and atlas files of these worlds are a pack the game ships: each rule is
// tested at its own severity. `tests/it/link/partial_view.rs` has the other views.
use crate::link::common::{
    game_link as link, game_link_with as link_with, hosted, resource_pack, stacks_of,
};

const ATLAS: &str = "textures/terrain_texture.json";
/// A terrain atlas: `one` has one element, `two` two, `none` none, `plain` is no array.
const TERRAIN: &str = r#"{"resource_pack_name": "t", "texture_name": "atlas.terrain", "texture_data": {
    "one": {"textures": ["textures/a"]}, "two": {"textures": ["textures/a", "textures/b"]},
    "none": {"textures": []}, "plain": {"textures": "textures/p"}}}"#;

fn no_elements(name: &str) -> String {
    format!("Terrain texture <{name}> doesn't have any elements. Using the missing texture.")
}

/// The atlas's developer-log line for a tile it lacks.
fn no_such_item(tile: &str) -> String {
    format!("This texture item doesn't exist: Texture [{tile}]")
}

/// The findings about a tile of the terrain atlas.
fn tiles(found: &Diagnostics) -> Vec<&Diagnostic> {
    of_kind(found, Kind::UnresolvedReference)
        .into_iter()
        .filter(|finding| told(finding).6 == "atlas key")
        .collect()
}

/// The custom blocks the entries of these tests are written for: a `blocks.json` entry of
/// a block the registry lacks is dropped before its textures are read.
const DEMO_BLOCKS: [(&str, &str); 6] = [
    ("blocks/a.json", "demo:a"),
    ("blocks/b.json", "demo:b"),
    ("blocks/c.json", "demo:c"),
    ("blocks/in.json", "demo:in"),
    ("blocks/out.json", "demo:out"),
    ("blocks/far.json", "demo:far"),
];

/// The behaviour files of [`DEMO_BLOCKS`].
fn demo_blocks() -> Vec<(&'static str, String)> {
    DEMO_BLOCKS
        .iter()
        .map(|(path, id)| (*path, block(id, "")))
        .collect()
}

fn linked(entries: &str) -> Diagnostics {
    let behavior = demo_blocks();
    let behavior: Vec<(&'static str, &str)> = behavior
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    link(&behavior, &[(BLOCKS, &file(entries)), (ATLAS, TERRAIN)])
}

#[test]
fn an_entry_of_a_block_the_registry_lacks_has_no_texture_finding() {
    // The game drops the entry with its message for a key of no block, before any texture is
    // looked up (1.26.60): that message alone is told.
    let found = link(
        &[],
        &[
            (BLOCKS, &file(r#""demo:nowhere": {"textures": "ghost"}"#)),
            (ATLAS, TERRAIN),
        ],
    );
    assert!(tiles(&found).is_empty(), "{found:#?}");
    let told: Vec<(Severity, String, &str)> = of(&found, "core/unresolved_reference_worded")
        .into_iter()
        .map(told)
        .map(|told| (told.1, told.5, told.6))
        .collect();
    assert_eq!(
        told,
        [(Severity::Warning, "demo:nowhere".to_owned(), "block")],
        "{found:#?}"
    );
}

#[test]
fn a_miss_is_graded_by_its_kind_whatever_the_block() {
    // Loading a block's graphics resolves its textures: a tile the
    // atlas lacks is the atlas's developer-log line, an information; a tile without
    // elements is the content-log warning, for a
    // game block as for a block of the stack.
    for (entries, behavior) in [
        (
            r#""minecraft:stone": {"textures": "ghost"}, "minecraft:dirt": {"textures": "none"}"#,
            false,
        ),
        (
            r#""demo:a": {"textures": "ghost"}, "demo:b": {"textures": "none"}"#,
            true,
        ),
    ] {
        let found = if behavior {
            linked(entries)
        } else {
            link(&[], &[(BLOCKS, &file(entries)), (ATLAS, TERRAIN)])
        };
        let mut told: Vec<(String, Severity)> = tiles(&found)
            .iter()
            .map(|f| (f.code.to_string(), f.severity))
            .collect();
        told.sort();
        assert_eq!(
            told,
            [
                (no_elements("none"), Severity::Warning),
                (no_such_item("ghost"), Severity::Info),
            ],
            "{entries}"
        );
    }
}

#[test]
fn a_tile_of_the_atlas_is_no_finding() {
    let found = linked(
        r#""demo:a": {"textures": "one", "carried_textures": "plain"},
           "demo:b": {"textures": {"up": "two:1", "down": "two:0", "side": "one:0"}},
           "demo:c": {"textures": "plain:0"}"#,
    );
    let told: Vec<Told> = found
        .iter()
        .filter(|f| f.location.json_path.to_string().contains("textures"))
        .map(told)
        .collect();
    assert!(told.is_empty(), "{told:#?}");
}

#[test]
fn a_tile_the_atlas_lacks_is_an_information_at_the_member() {
    // The game logs it to the developer log and hands back the
    // `missing` item.
    let found = linked(r#""demo:a": {"textures": "ghost"}"#);
    let missing = tiles(&found);
    assert_eq!(missing.len(), 1, "{found:#?}");
    assert_eq!(
        told(missing[0]),
        (
            "core/unresolved_reference_worded",
            Severity::Info,
            Phase::Link,
            "rp 2".to_owned(),
            BLOCKS.to_owned(),
            "demo:a/textures".to_owned(),
            "atlas key",
            "ghost".to_owned()
        )
    );
    assert_eq!(missing[0].code.to_string(), no_such_item("ghost"));
}

#[test]
fn carried_textures_are_checked_too_and_each_tile_is_told_once_per_member() {
    let found = linked(
        r#""demo:a": {"textures": {"up": "ghost", "down": "ghost", "side": "one"},
                      "carried_textures": {"up": "one", "down": "none", "north": "ghost",
                                           "south": "ghost", "west": "one", "east": "one"}}"#,
    );
    let told: Vec<(String, String)> = tiles(&found)
        .iter()
        .map(|f| (told(f).5, f.code.to_string()))
        .collect();
    assert_eq!(
        told,
        [
            ("demo:a/textures".to_owned(), no_such_item("ghost")),
            ("demo:a/carried_textures".to_owned(), no_elements("none")),
            ("demo:a/carried_textures".to_owned(), no_such_item("ghost")),
        ],
        "{found:#?}"
    );
}

#[test]
fn an_element_is_inside_its_tile_or_the_first_is_drawn() {
    // `two` has the elements 0 and 1: `two:1` is the last one inside, `two:2` the first
    // one beyond. The finding is ours, an information: the client draws element 0
    // without a word.
    let found = linked(
        r#""demo:in": {"textures": "two:1"}, "demo:out": {"textures": "two:2"},
           "demo:far": {"textures": "one:99999999999999999999999999"}"#,
    );
    let told: Vec<Told> = tiles(&found).iter().map(|f| told(f)).collect();
    let paths: Vec<(&str, &str)> = told
        .iter()
        .map(|said| (said.5.as_str(), said.7.as_str()))
        .collect();
    assert_eq!(
        paths,
        [
            ("demo:far/textures", "one:99999999999999999999999999"),
            ("demo:out/textures", "two:2")
        ],
        "{found:#?}"
    );
    for finding in tiles(&found) {
        assert_eq!(finding.severity, Severity::Info, "{finding:#?}");
        // Ours: no text of vanilla's.
        assert!(
            finding.is(&bedrock_addon::diagnostic::codes::UNRESOLVED_REFERENCE),
            "{finding:#?}"
        );
    }
    // An element of a tile without elements, or of no tile, is the tile's miss.
    let found = linked(r#""demo:a": {"textures": "none:0"}, "demo:b": {"textures": "ghost:1"}"#);
    let texts: Vec<String> = tiles(&found).iter().map(|f| f.code.to_string()).collect();
    assert_eq!(
        texts,
        [no_elements("none:0"), no_such_item("ghost")],
        "{found:#?}"
    );
}

#[test]
fn a_name_is_compared_as_written_and_only_a_number_selects_an_element() {
    // The atlas key is exact: another case misses, with the tile it nearly is. A name
    // with a `:` that is not `<tile>:<digits>` is a tile's name whole.
    let found = linked(r#""demo:a": {"textures": "One"}, "demo:b": {"textures": "one:x"}"#);
    let missing = tiles(&found);
    assert_eq!(missing.len(), 2, "{found:#?}");
    assert_eq!(told(missing[0]).7, "One");
    assert_eq!(
        hint(missing[0]),
        Some(&ReferenceHint::CaseMismatch("one".to_owned()))
    );
    assert_eq!(missing[1].code.to_string(), no_such_item("one:x"));
}

#[test]
fn a_tile_of_the_game_is_a_host_s_to_know() {
    let entries = file(r#""demo:a": {"textures": "stone"}"#);
    let demo = block("demo:a", "");
    let behavior = [("blocks/a.json", demo.as_str())];
    // A host that has the tile: no finding, with the stack's own atlas or without one.
    let host = || hosted(&[("atlas key", "stone")]);
    for resource in [
        vec![(BLOCKS, entries.as_str()), (ATLAS, TERRAIN)],
        vec![(BLOCKS, entries.as_str())],
    ] {
        let found = link_with(&behavior, &resource, host(), LinkOptions::default());
        assert!(tiles(&found).is_empty(), "{found:#?}");
    }
    // A host that lacks it is believed.
    let found = link_with(
        &behavior,
        &[(BLOCKS, &entries)],
        hosted(&[]),
        LinkOptions::default(),
    );
    assert_eq!(tiles(&found).len(), 1, "{found:#?}");
    // Without a host the stack's atlas is all there is: the tile misses.
    let found = link(&behavior, &[(BLOCKS, &entries), (ATLAS, TERRAIN)]);
    assert_eq!(tiles(&found).len(), 1, "{found:#?}");
}

#[test]
fn without_a_terrain_atlas_and_without_a_host_nothing_is_compared() {
    let found = link(
        &[],
        &[(BLOCKS, &file(r#""demo:a": {"textures": "ghost"}"#))],
    );
    assert!(tiles(&found).is_empty(), "{found:#?}");
}

#[test]
fn a_legacy_key_split_onto_its_blocks_is_told_once_per_tile() {
    // Read as 1.1.0, `wool` is sixteen blocks with the textures `ghost:0` to `ghost:15`.
    let found = link(
        &[],
        &[
            (BLOCKS, r#"{"wool": {"textures": "ghost"}}"#),
            (ATLAS, TERRAIN),
        ],
    );
    let missing = tiles(&found);
    assert_eq!(missing.len(), 1, "{found:#?}");
    assert_eq!(told(missing[0]).5, "wool/textures");
}

// ---- the tiles of the mushroom stem -----------------------------------------------------------

/// The tiles the atlas lacks, told at `blocks.json`, as `(member, tile)`: a pack whose
/// `blocks.json` holds `entries` beside an atlas of one other tile.
fn mushroom_tiles_told(entries: &str) -> Vec<(String, String)> {
    const TERRAIN: (&str, &str) = (
        "textures/terrain_texture.json",
        r#"{"resource_pack_name": "t", "texture_name": "atlas.terrain", "texture_data": {"one": {"textures": ["textures/a"]}}}"#,
    );
    let set = stacks_of(
        Vec::new(),
        vec![resource_pack(2, &[(BLOCKS, &file(entries)), TERRAIN])],
        LoadOptions::default(),
    );
    let found = set.link();
    let mut told: Vec<(String, String)> = found
        .iter()
        .filter(|finding| finding.code.id() == "core/unresolved_reference_worded")
        .map(told)
        .filter(|said| said.4 == BLOCKS && said.7.starts_with("ghost_"))
        .map(|said| (said.5, said.7))
        .collect();
    told.sort();
    told
}

/// `(member, tile)` pairs as [`mushroom_tiles_told`] gives them.
fn member_tiles(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(member, tile)| ((*member).to_owned(), (*tile).to_owned()))
        .collect()
}

/// Both mushroom blocks' entries also go to the stem, the later entry over the earlier: the
/// stem's tiles are the red block's. A tile of the stem that the atlas lacks is told at the
/// entry that gave it, where the red block's own finding already stands, and never at the
/// brown block's entry with the red block's tile.
#[test]
fn a_tile_of_the_mushroom_stem_is_told_at_the_entry_that_gave_it() {
    assert_eq!(
        mushroom_tiles_told(
            r#""brown_mushroom_block": {"textures": "ghost_brown"}, "red_mushroom_block": {"textures": "ghost_red"}"#
        ),
        member_tiles(&[
            ("brown_mushroom_block/textures", "ghost_brown"),
            ("red_mushroom_block/textures", "ghost_red"),
        ])
    );
}

/// "Later" is the order the client applies the entries in (bytewise by key), not the order
/// the file writes them in: the red block's entry written first still gives the stem its
/// tiles.
#[test]
fn the_stem_s_tiles_are_the_red_block_s_whatever_order_the_file_writes() {
    assert_eq!(
        mushroom_tiles_told(
            r#""red_mushroom_block": {"textures": "ghost_red"}, "brown_mushroom_block": {"textures": "ghost_brown"}"#
        ),
        member_tiles(&[
            ("brown_mushroom_block/textures", "ghost_brown"),
            ("red_mushroom_block/textures", "ghost_red"),
        ])
    );
}

/// The stem's own entry comes after the brown block's (`mushroom_stem` sorts after
/// `brown_mushroom_block`) and over it: the stem's tile is its own and is told at its own
/// entry.
#[test]
fn the_stem_s_own_entry_is_the_place_over_the_brown_block_s() {
    assert_eq!(
        mushroom_tiles_told(
            r#""brown_mushroom_block": {"textures": "ghost_brown"}, "mushroom_stem": {"textures": "ghost_stem"}"#
        ),
        member_tiles(&[
            ("brown_mushroom_block/textures", "ghost_brown"),
            ("mushroom_stem/textures", "ghost_stem"),
        ])
    );
}

/// The red block's entry comes after the stem's own (`red_mushroom_block` sorts after
/// `mushroom_stem`) and over it: the stem's tile is the red block's, told once, at the red
/// block's entry; the stem's own tile is never used and not told.
#[test]
fn the_red_block_s_entry_is_the_place_over_the_stem_s_own() {
    assert_eq!(
        mushroom_tiles_told(
            r#""mushroom_stem": {"textures": "ghost_stem"}, "red_mushroom_block": {"textures": "ghost_red"}"#
        ),
        member_tiles(&[("red_mushroom_block/textures", "ghost_red")])
    );
}

/// A red block's entry without `textures` gives the stem no tile: the brown block's entry
/// stays the place of the stem's tiles, and they are the brown block's.
#[test]
fn a_red_block_entry_without_textures_leaves_the_brown_block_s_the_place() {
    assert_eq!(
        mushroom_tiles_told(
            r#""brown_mushroom_block": {"textures": "ghost_brown"}, "red_mushroom_block": {"ambient_occlusion_exponent": 0.5}"#
        ),
        member_tiles(&[("brown_mushroom_block/textures", "ghost_brown")])
    );
}
