//! Writing an atlas back: round trips, the members written, and the file's place.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_family_texture_atlas::AtlasKind;

use crate::common::{
    ITEM, MIP_FADE_BEYOND_A_FLOAT, TERRAIN, findings, fixture, load, parse, terrain,
};

#[test]
fn an_atlas_is_written_back_to_the_same_atlas() {
    for (name, file) in [
        ("terrain/vanilla", TERRAIN),
        ("item/vanilla", ITEM),
        ("terrain/element_kinds", TERRAIN),
        ("terrain/tint_map_object", TERRAIN),
        ("terrain/isotropic", TERRAIN),
        ("terrain/colours", TERRAIN),
        ("terrain/format_version_ignored", TERRAIN),
    ] {
        let first = parse(file, &fixture(name));
        let written = first.to_json().unwrap();
        let second = parse(file, written.as_bytes());
        assert_eq!(first, second, "{name}");
        assert_eq!(
            second.to_json().unwrap(),
            written,
            "{name}: the rewrite differs"
        );
    }
}

#[test]
fn a_member_the_document_does_not_write_is_not_written() {
    let atlas = parse(
        "textures/terrain_texture.json",
        br#"{ "texture_name": "atlas.terrain", "texture_data": { "x": { "textures": { "path": "p" } } } }"#,
    );
    assert_eq!(
        atlas.to_json().unwrap(),
        "{\n  \"texture_name\": \"atlas.terrain\",\n  \"texture_data\": {\n    \"x\": {\n      \"textures\": {\n        \"path\": \"p\"\n      }\n    }\n  }\n}\n"
    );
    let bare = parse(
        "textures/terrain_texture.json",
        br#"{ "texture_name": "n" }"#,
    );
    assert_eq!(bare.to_json().unwrap(), "{\n  \"texture_name\": \"n\"\n}\n");
}

#[test]
fn an_atlas_is_placed_by_its_kind() {
    let terrain = parse(
        "textures/terrain_texture.json",
        br#"{ "texture_name": "atlas.terrain" }"#,
    );
    assert_eq!(
        terrain.default_path().as_str(),
        "textures/terrain_texture.json"
    );
    let item = parse(
        "textures/item_texture.json",
        br#"{ "texture_name": "atlas.items" }"#,
    );
    assert_eq!(item.kind, AtlasKind::Item);
    assert_eq!(item.default_path().as_str(), "textures/item_texture.json");
}

/// An atlas whose numbers beyond a float were read as the largest finite float is written, and
/// reads back to the same atlas without a finding.
#[test]
fn an_atlas_with_a_mip_fade_amount_beyond_a_float_is_written_and_reads_back() {
    let atlases = load(TERRAIN, MIP_FADE_BEYOND_A_FLOAT);
    let atlas = terrain(&atlases);
    let written = atlas.to_json().expect("every number is finite");
    let again = load(TERRAIN, written.as_bytes());
    assert_eq!(terrain(&again), atlas);
    assert_eq!(findings(&again), []);
}
