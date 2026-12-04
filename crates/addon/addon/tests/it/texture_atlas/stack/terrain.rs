//! The terrain atlas of a stack, `rp.texture_atlases()`: the copies merged as JSON from the top,
//! a copy that is refused, the walk of a subpack, and the variations kept by the images the
//! stack has.

use crate::texture_atlas::common::{Rendered, finding, fixture_stack, pack_index, rendered};
use bedrock_addon::diagnostic::Severity::{Error, Info};
use bedrock_addon::families::texture_atlas::{
    AtlasItem, AtlasTextures, Color, TextureAtlas, TextureElement, TextureLayer, Tint,
};
use bedrock_addon::id::AtlasKey;
use bedrock_addon::pack::{PackStack, Resource};

fn stack(name: &str) -> PackStack<Resource> {
    fixture_stack(&format!("terrain/stack/{name}"))
}

/// The terrain atlas of `stack`.
fn terrain(stack: &PackStack<Resource>) -> &TextureAtlas {
    stack.texture_atlases().terrain().expect("a terrain atlas")
}

/// The tile `x` of the terrain atlas of `stack`.
fn x(stack: &PackStack<Resource>) -> &AtlasItem {
    terrain(stack).get("x").expect("the tile x")
}

/// The findings of the terrain atlas without the missing-image warnings: the fixtures that are
/// not about images ship none.
fn findings(stack: &PackStack<Resource>) -> Vec<Rendered> {
    rendered(
        stack
            .texture_atlases()
            .terrain_atlas
            .diagnostics()
            .filter(|finding| finding.code.id() != "core/texture_not_found"),
    )
}

/// The findings of the atlases of `stack`.
fn all(stack: &PackStack<Resource>) -> Vec<Rendered> {
    rendered(stack.texture_atlases().diagnostics())
}

/// The object layers of the elements of a tile.
fn object_layers(item: &AtlasItem) -> Vec<&TextureLayer> {
    item.elements()
        .iter()
        .map(|element| match element {
            TextureElement::Layer(layer) => &**layer,
            other => panic!("not an object layer: {other:?}"),
        })
        .collect()
}

fn path(text: &str) -> TextureElement {
    TextureElement::Path(text.to_owned())
}

#[test]
fn a_string_replaces_an_array() {
    let stack = stack("merge_override_string");
    let tile = terrain(&stack).get("grass_top").unwrap();
    assert_eq!(tile.textures, AtlasTextures::One(path("mine")));
    assert_eq!(findings(&stack), []);
}

/// The tile belongs to the highest pack that wrote it.
#[test]
fn a_tile_belongs_to_the_highest_pack_that_wrote_it() {
    let stack = stack("merge_override_string");
    let origin = stack
        .texture_atlases()
        .terrain_atlas
        .origin(&AtlasKey::parse("grass_top"));
    assert_eq!(origin.unwrap().pack.index(), Some(0));
}

/// Every pack's copy is a layer, the highest first.
#[test]
fn every_copy_is_a_layer_highest_first() {
    let stack = stack("merge_override_string");
    assert_eq!(stack.texture_atlases().terrain_atlas.layers().len(), 2);
    assert_eq!(
        stack.texture_atlases().terrain_atlas.layers()[0]
            .origin
            .pack
            .index(),
        Some(0)
    );
}

#[test]
fn arrays_merge_by_index_and_keep_the_lower_tail() {
    let stack = stack("merge_array_by_index");
    let tile = terrain(&stack).get("grass_top").unwrap();
    assert_eq!(
        tile.textures,
        AtlasTextures::Many(vec![path("mine"), path("b"), path("c")])
    );
    assert_eq!(findings(&stack), []);
}

#[test]
fn an_override_of_textures_keeps_the_tile_s_other_members() {
    let stack = stack("merge_keeps_node_fields");
    let tile = terrain(&stack).get("flowing_water").unwrap();
    // Vanilla writes `"quad": 1`.
    assert_eq!(tile.quad, Some(true));
    assert_eq!(tile.textures, AtlasTextures::One(path("mine")));
    assert_eq!(findings(&stack), []);
}

#[test]
fn a_null_tile_deletes_nothing() {
    let stack = stack("merge_null_cannot_delete");
    assert_eq!(x(&stack).textures, AtlasTextures::One(path("a")));
    assert_eq!(findings(&stack), []);
    // The pack that wrote `null` wrote nothing.
    let origin = stack
        .texture_atlases()
        .terrain_atlas
        .origin(&AtlasKey::parse("x"));
    assert_eq!(origin.unwrap().pack.index(), Some(0));
}

#[test]
fn array_elements_are_not_merged() {
    let stack = stack("merge_array_elements_not_merged");
    let layers = object_layers(x(&stack));
    assert_eq!(layers.len(), 1);
    assert_eq!(layers[0].path.as_deref(), Some("mine"));
    assert_eq!(layers[0].overlay_color, None);
    assert_eq!(findings(&stack), []);
}

#[test]
fn objects_merge_deep() {
    let stack = stack("merge_objects_deep");
    let layers = object_layers(x(&stack));
    assert_eq!(layers[0].path.as_deref(), Some("mine"));
    assert_eq!(
        layers[0].tint_color,
        Some(Tint::Color(Color::Hex(0x00ff_0000)))
    );
    assert_eq!(findings(&stack), []);
}

#[test]
fn the_top_level_values_are_the_highest_pack_s() {
    let stack = stack("top_level_from_highest");
    let atlas = terrain(&stack);
    assert_eq!(atlas.padding, Some(8));
    assert_eq!(atlas.num_mip_levels, Some(0));
    assert_eq!(atlas.effective_num_mip_levels(), 1);
    assert_eq!(atlas.texture_name, "atlas.terrain");
    // 0 and 1 are no finding.
    assert_eq!(findings(&stack), []);
}

/// `TextureAtlas::loadMetaFile` skips a copy `Json::Reader::parse` refuses without a line: the finding is ours, an information.
#[test]
fn a_copy_that_is_no_json_is_skipped_with_an_information() {
    let stack = stack("bad_json_pack_skipped");
    assert_eq!(x(&stack).textures, AtlasTextures::One(path("a")));
    let atlas = &stack.texture_atlases().terrain_atlas;
    let found: Vec<_> = atlas
        .diagnostics()
        .filter(|finding| finding.code.id() == "core/syntax")
        .collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Info);
    assert_eq!(pack_index(found[0]), Some(0));
    assert_eq!(
        found[0].location.path.as_ref().unwrap().as_str(),
        "textures/terrain_texture.json"
    );
    // Only the copy that parsed is a layer.
    assert_eq!(atlas.layers().len(), 1);
    assert_eq!(atlas.layers()[0].origin.pack.index(), Some(1));
}

#[test]
fn variations_keep_the_images_of_the_highest_pack() {
    // p0 has `v1`; p1 has `v1` and `v2`.
    let stack = stack("variations_pack_filter");
    let tile = x(&stack);
    // The typed model keeps both (vanilla drops at load).
    assert_eq!(tile.layers(0).len(), 2);
    let kept = stack.texture_atlases().effective_variations(tile, 0);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].path, Some("textures/v1"));
    assert_eq!(kept[0].weight.to_bits(), 1.0f32.to_bits());
    assert_eq!(
        all(&stack),
        [finding(
            "core/dropped_field",
            Info,
            "texture_data/x/textures/variations/1",
            "field dropped"
        )]
    );
}

#[test]
fn one_missing_variation_drops_every_found_one() {
    let stack = stack("variations_one_missing");
    let kept = stack.texture_atlases().effective_variations(x(&stack), 0);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].path, Some("textures/b"));
    assert_eq!(kept[0].weight.to_bits(), 1.0f32.to_bits());
    assert_eq!(
        all(&stack),
        [
            finding(
                "core/dropped_field",
                Info,
                "texture_data/x/textures/variations/0",
                "field dropped"
            ),
            finding(
                "core/texture_not_found",
                Info,
                "texture_data/x/textures/variations/1",
                "texture not found"
            ),
        ]
    );
}

#[test]
fn content_after_the_root_is_ignored() {
    let stack = stack("trailing_content_ignored");
    assert_eq!(x(&stack).textures, AtlasTextures::One(path("mine")));
    let atlas = &stack.texture_atlases().terrain_atlas;
    let found: Vec<_> = atlas
        .diagnostics()
        .filter(|finding| finding.code.id() != "core/texture_not_found")
        .collect();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].code.id(), found[0].severity),
        ("core/syntax", Info)
    );
    assert_eq!(pack_index(found[0]), Some(0));
    assert_eq!(atlas.layers().len(), 2);
}

#[test]
fn a_root_that_is_no_object_wipes_the_lower_packs() {
    let stack = stack("non_object_root_wipes");
    assert!(stack.texture_atlases().terrain().is_none());
    let atlas = &stack.texture_atlases().terrain_atlas;
    assert_eq!(
        rendered(atlas.diagnostics()),
        [
            finding("core/invalid_value", Info, "", "invalid value"),
            finding(
                "texture_atlas/no_texture_name",
                Error,
                "",
                "failed to read texture_name in atlas file textures/terrain_texture.json"
            ),
        ]
    );
    assert_eq!(pack_index(atlas.diagnostics().next().unwrap()), Some(0));
}

#[test]
fn a_null_root_contributes_nothing() {
    let stack = stack("null_root_ignored");
    assert_eq!(x(&stack).textures, AtlasTextures::One(path("a")));
    assert_eq!(findings(&stack), []);
}

#[test]
fn a_variation_without_a_path_drops_every_found_one() {
    let stack = stack("variations_pathless_entry");
    let tile = x(&stack);
    assert_eq!(tile.layers(0).len(), 2);
    let kept = stack.texture_atlases().effective_variations(tile, 0);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].path, None);
    assert_eq!(kept[0].weight.to_bits(), 1.0f32.to_bits());
    assert_eq!(
        all(&stack),
        [finding(
            "core/dropped_field",
            Info,
            "texture_data/x/textures/variations/0",
            "field dropped"
        )]
    );
}

#[test]
fn without_an_active_subpack_the_subpack_s_copy_is_not_read() {
    // the walk reads the active subpack's file at the pack's path, and no file of a
    // subpack that is not active.
    let files: &[(&str, &[u8])] = &[
        (
            "textures/terrain_texture.json",
            br#"{ "texture_name": "atlas.terrain" }"#,
        ),
        (
            "subpacks/hi/textures/terrain_texture.json",
            br#"{ "texture_name": "atlas.other" }"#,
        ),
    ];
    let origin = bedrock_addon::pack::PackOrigin::User;
    let pack = crate::texture_atlas::common::pack_with(1, "resources", &["hi"], files, origin);
    let stack = crate::texture_atlas::common::stack_of(vec![pack]);
    assert_eq!(terrain(&stack).texture_name, "atlas.terrain");
    assert_eq!(stack.texture_atlases().terrain_atlas.layers().len(), 1);
}

/// A three-pack stack whose atlas `file` named `name` gives the tile `x` as an array of three
/// in the lowest pack, a string in the middle pack and an array of one in the top pack.
fn three_packs(file: &str, name: &str) -> PackStack<Resource> {
    let copy = |textures: &str| {
        format!(
            r#"{{ "texture_name": "{name}", "texture_data": {{ "x": {{ "textures": {textures} }} }} }}"#
        )
    };
    let (top, mid, low) = (
        copy(r#"["t0"]"#),
        copy(r#""m""#),
        copy(r#"["l0", "l1", "l2"]"#),
    );
    let top: &[(&str, &[u8])] = &[(file, top.as_bytes())];
    let mid: &[(&str, &[u8])] = &[(file, mid.as_bytes())];
    let low: &[(&str, &[u8])] = &[(file, low.as_bytes())];
    crate::texture_atlas::common::stack_of_files(&[top, mid, low])
}

// the copies are folded highest first, `patchJson(base = the lower copy, patch = what
// the higher copies gave)`. The top array over the middle string is `["t0"]`, and that over
// the low array keeps the low tail. Folding from the bottom, the middle string would replace
// the low array first and the result would be `["t0"]`.
#[test]
fn three_copies_are_folded_from_the_top_so_the_lowest_tail_survives() {
    let stack = three_packs("textures/terrain_texture.json", "atlas.terrain");
    assert_eq!(
        x(&stack).textures,
        AtlasTextures::Many(vec![path("t0"), path("l1"), path("l2")])
    );
    let stack = three_packs("textures/item_texture.json", "atlas.items");
    let item = stack.texture_atlases().item().expect("an item atlas");
    assert_eq!(
        item.get("x").unwrap().textures,
        AtlasTextures::Many(vec![path("t0"), path("l1"), path("l2")])
    );
}
