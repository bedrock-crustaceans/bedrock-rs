//! The game's own atlas files.

use bedrock_addon_family_texture_atlas::AtlasKind;

use crate::common::{findings, item, item_findings, item_fixture, terrain, terrain_fixture};

// The vanilla file is `resource_pack/textures/terrain_texture.json`,
// copied unchanged (its first line is a `//` comment).
#[test]
fn the_vanilla_terrain_atlas_reads_without_a_finding() {
    let atlases = terrain_fixture("vanilla");
    let atlas = terrain(&atlases);
    assert_eq!(atlas.len(), 1367);
    assert_eq!(atlas.padding(), 8);
    assert_eq!(atlas.num_mip_levels(), 4);
    assert_eq!(atlas.texture_name, "atlas.terrain");
    assert_eq!(atlas.kind, AtlasKind::Terrain);
    assert!(atlas.ignored.get("resource_pack_name").is_some());
    // The stack has no image, so every path is missing; nothing else is found.
    assert_eq!(findings(&atlases), []);
}

// The vanilla file is `resource_pack/textures/item_texture.json`,
// copied unchanged (its first line is a `//` comment).
#[test]
fn the_vanilla_item_atlas_reads_without_a_finding() {
    let atlases = item_fixture("vanilla");
    let atlas = item(&atlases);
    assert_eq!(atlas.kind, AtlasKind::Item);
    assert_eq!(atlas.len(), 504);
    let frames = atlas.frame_counts();
    assert_eq!(frames.len(), 504);
    assert_eq!(frames["apple"], 1);
    assert_eq!(frames["axe"], 7);
    assert_eq!(atlas.texture_name, "atlas.items");
    assert_eq!((atlas.padding, atlas.num_mip_levels), (None, None));
    assert_eq!((atlas.padding(), atlas.num_mip_levels()), (0, 1));
    assert_eq!(item_findings(&atlases), []);
    assert!(atlases.terrain().is_none());
}
