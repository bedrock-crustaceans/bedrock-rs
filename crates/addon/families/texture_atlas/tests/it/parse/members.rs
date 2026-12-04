//! The members of the file's root: `texture_name` and the atlas it builds, the counts, the
//! leather colours, the members the game never reads, and a file that is refused.

use bedrock_addon_core::diagnostic::Severity::{Error, Info};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_texture_atlas::TextureAtlas;

use crate::common::{
    ITEM, NO_NAME, TERRAIN, all, finding, findings, inline, invalid, item, item_findings,
    item_fixture, load, terrain, terrain_fixture,
};

#[test]
fn without_texture_name_no_terrain_atlas_is_built() {
    let atlases = terrain_fixture("missing_texture_name");
    assert!(atlases.terrain().is_none());
    assert!(atlases.terrain_atlas.is_empty());
    assert_eq!(
        all(&atlases),
        [finding(
            "texture_atlas/no_texture_name",
            Error,
            "",
            "failed to read texture_name in atlas file textures/terrain_texture.json"
        )]
    );
}

#[test]
fn without_texture_name_no_item_atlas_is_built() {
    let atlases = item_fixture("missing_texture_name");
    assert!(atlases.item().is_none());
    assert!(atlases.item_atlas.frame_counts().is_empty());
    assert_eq!(
        all(&atlases),
        [finding("texture_atlas/no_texture_name", Error, "", NO_NAME)]
    );
}

#[test]
fn a_file_without_texture_name_is_rejected_on_its_own() {
    let path = PackPath::new(TERRAIN).unwrap();
    let rejected = TextureAtlas::parse(&path, b"{}", &LoadContext::detached()).unwrap_err();
    assert_eq!(
        rejected.diagnostics.iter().next().unwrap().code.id(),
        "texture_atlas/no_texture_name"
    );
}

#[test]
fn a_file_that_is_no_json_is_rejected_on_its_own() {
    let path = PackPath::new(TERRAIN).unwrap();
    let rejected = TextureAtlas::parse(&path, b"{", &LoadContext::detached()).unwrap_err();
    assert_eq!(
        rejected.diagnostics.iter().next().unwrap().code.id(),
        "core/syntax"
    );
}

/// A `null` member counts as present, and reads as the empty name: the atlas is built.
#[test]
fn a_null_texture_name_counts_as_present() {
    let atlases = inline(r#"{ "texture_name": null }"#);
    assert!(atlases.terrain().is_some());
}

#[test]
fn another_terrain_texture_name_loads_with_an_information() {
    let atlases = terrain_fixture("texture_name_other");
    assert_eq!(terrain(&atlases).texture_name, "atlas.items");
    assert_eq!(
        findings(&atlases),
        [finding(
            "core/invalid_value",
            Info,
            "texture_name",
            "invalid value"
        )]
    );
}

#[test]
fn another_item_texture_name_loads_with_an_information() {
    // The game accepts it: the page is registered and nothing binds it. We say so with an
    // information.
    let atlases = item_fixture("texture_name_other");
    assert_eq!(item(&atlases).texture_name, "atlas.mine");
    assert_eq!(
        item_findings(&atlases),
        [finding(
            "core/invalid_value",
            Info,
            "texture_name",
            "invalid value"
        )]
    );
}

#[test]
fn the_expected_texture_name_is_the_kind_s() {
    // `atlas.terrain` in the item file is the other atlas's name.
    let atlases = load(ITEM, br#"{ "texture_name": "atlas.terrain" }"#);
    assert_eq!(
        item_findings(&atlases),
        [finding(
            "core/invalid_value",
            Info,
            "texture_name",
            "invalid value"
        )]
    );
    let atlases = load(ITEM, br#"{ "texture_name": "atlas.items" }"#);
    assert_eq!(item_findings(&atlases), []);
}

/// The game reads both in silence: a negative count is passed on, a string reads as 0.
#[test]
fn a_negative_mip_count_is_passed_on_and_a_string_padding_reads_as_zero() {
    let atlases =
        inline(r#"{ "texture_name": "atlas.terrain", "num_mip_levels": -1, "padding": "8" }"#);
    let atlas = terrain(&atlases);
    assert_eq!(atlas.num_mip_levels, Some(-1));
    assert_eq!(atlas.effective_num_mip_levels(), -1);
    assert_eq!(atlas.padding, Some(0));
    assert_eq!(
        findings(&atlases),
        [invalid("padding"), invalid("num_mip_levels")]
    );
}

/// Mip levels of 1 and a padding of 2 are as written, without a finding.
#[test]
fn whole_mip_levels_and_padding_are_read_as_written() {
    let atlases =
        inline(r#"{ "texture_name": "atlas.terrain", "num_mip_levels": 1, "padding": 2 }"#);
    assert_eq!(terrain(&atlases).effective_num_mip_levels(), 1);
    assert_eq!(findings(&atlases), []);
}

/// A real padding is truncated, with a finding.
#[test]
fn a_real_padding_is_truncated() {
    let atlases =
        inline(r#"{ "texture_name": "atlas.terrain", "num_mip_levels": 2, "padding": 2.9 }"#);
    assert_eq!(terrain(&atlases).effective_num_mip_levels(), 2);
    assert_eq!(terrain(&atlases).padding, Some(2));
    assert_eq!(findings(&atlases), [invalid("padding")]);
}

#[test]
fn texture_data_that_is_no_object_gives_no_tile() {
    // The game ignores it in silence; we say so with an information.
    let atlases = inline(r#"{ "texture_name": "atlas.terrain", "texture_data": [1] }"#);
    assert_eq!(terrain(&atlases).texture_data, None);
    assert_eq!(
        findings(&atlases),
        [finding(
            "core/invalid_value",
            Info,
            "texture_data",
            "invalid value"
        )]
    );
}

/// An empty `texture_data` is kept as written, without a finding.
#[test]
fn an_empty_texture_data_is_kept() {
    let atlases = inline(r#"{ "texture_name": "atlas.terrain", "texture_data": {} }"#);
    let data = terrain(&atlases).texture_data.as_ref();
    assert!(data.is_some_and(indexmap::map::IndexMap::is_empty));
    assert_eq!(findings(&atlases), []);
}

#[test]
fn format_version_and_resource_pack_name_are_ignored() {
    let atlases = terrain_fixture("format_version_ignored");
    let atlas = terrain(&atlases);
    assert!(atlas.ignored.get("format_version").is_some());
    assert!(atlas.ignored.get("resource_pack_name").is_some());
    assert!(atlas.extra.is_empty());
    assert_eq!(all(&atlases), []);
}

#[test]
fn the_members_the_game_writes_and_never_reads_are_no_finding() {
    let atlases = item_fixture("known_ignored_members");
    let atlas = item(&atlases);
    assert!(atlas.ignored.get("format_version").is_some());
    assert!(atlas.ignored.get("resource_pack_name").is_some());
    assert!(atlas.extra.get("foo").is_some());
    assert_eq!(
        item_findings(&atlases),
        [finding(
            "core/unrecognized_field",
            Info,
            "foo",
            "unrecognized field"
        )]
    );
}

#[test]
fn the_leather_colours_read_as_hex() {
    let atlases = terrain_fixture("leather_colors");
    let atlas = terrain(&atlases);
    assert_eq!(atlas.default_leather_color.as_deref(), Some("#A06540"));
    assert_eq!(atlas.default_leather_color_rgb(), Some(0x00A0_6540));
    assert_eq!(atlas.default_horse_leather_color_rgb(), None);
    assert_eq!(findings(&atlases), []);
}

#[test]
fn the_game_reads_the_tiles_sorted_and_the_document_order_is_kept() {
    let atlases = terrain_fixture("sorted_node_order");
    let atlas = terrain(&atlases);
    let names = |tiles: Vec<&str>| tiles.join(",");
    assert_eq!(
        names(atlas.iter().map(|(key, _)| key.as_str()).collect()),
        "b,a,c"
    );
    assert_eq!(
        names(
            atlas
                .vanilla_order()
                .iter()
                .map(|(key, _)| key.as_str())
                .collect()
        ),
        "a,b,c"
    );
    assert_eq!(findings(&atlases), []);
}
