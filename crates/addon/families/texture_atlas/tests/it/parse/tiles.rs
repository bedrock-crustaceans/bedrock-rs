//! The tiles of `texture_data`: the entries that are dropped, the kinds of element of
//! `textures`, the variations, `quad`, `mip_fade_amount`, and a name compared ignoring case.

use bedrock_addon_core::diagnostic::Severity::{Error, Info};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_texture_atlas::{
    AtlasTextures, TextureAtlas, TextureElement, VariationEntry,
};

use crate::common::{
    ITEM, MIP_FADE_BEYOND_A_FLOAT, TERRAIN, all, finding, findings, item, item_findings,
    item_fixture, load, object_layers, path, terrain, terrain_fixture, x,
};

#[test]
fn a_terrain_entry_that_is_no_object_is_dropped() {
    let atlases = terrain_fixture("entry_not_object");
    assert!(terrain(&atlases).get("x").is_none());
    assert_eq!(
        findings(&atlases),
        [finding(
            "texture_atlas/entry_not_object",
            Error,
            "texture_data/x",
            "Expecting \"x\" to be a JSON object."
        )]
    );
}

#[test]
fn an_item_entry_that_is_no_object_is_dropped() {
    let atlases = item_fixture("non_object_entry");
    assert!(item(&atlases).get("a").is_none());
    assert_eq!(
        item_findings(&atlases),
        [finding(
            "texture_atlas/entry_not_object",
            Error,
            "texture_data/a",
            "Expecting \"a\" to be a JSON object."
        )]
    );
}

#[test]
fn a_terrain_entry_without_textures_is_dropped() {
    let atlases = terrain_fixture("missing_textures");
    assert!(terrain(&atlases).get("x").is_none());
    assert_eq!(
        findings(&atlases),
        [finding(
            "texture_atlas/missing_textures",
            Error,
            "texture_data/x",
            "Missing textures \"x\"."
        )]
    );
}

#[test]
fn an_item_entry_without_textures_is_dropped() {
    let atlases = item_fixture("missing_textures");
    assert!(item(&atlases).frame_counts().is_empty());
    assert_eq!(
        item_findings(&atlases),
        [finding(
            "texture_atlas/missing_textures",
            Error,
            "texture_data/a",
            "Missing textures \"a\"."
        )]
    );
}

#[test]
fn an_element_is_a_path_a_layer_variations_or_invalid() {
    let atlases = terrain_fixture("element_kinds");
    let tile = x(&atlases);
    let elements = tile.elements();
    assert_eq!(tile.frame_count(), 4);
    assert_eq!(elements[0], path("p"));
    assert!(
        matches!(&elements[1], TextureElement::Layer(layer) if layer.path.as_deref() == Some("q"))
    );
    let TextureElement::Variations { variations, .. } = &elements[2] else {
        panic!("not variations: {:?}", elements[2]);
    };
    assert_eq!(variations.len(), 2);
    assert_eq!(variations[0], VariationEntry::Path("r".to_owned()));
    assert!(matches!(&variations[1], VariationEntry::Layer(layer) if layer.weight == Some(3.0)));
    assert!(matches!(&elements[3], TextureElement::Invalid(value) if value.is_number()));
    // The fourth index has no layer.
    assert_eq!(tile.layers(2).len(), 2);
    assert!(tile.layers(3).is_empty());
    assert_eq!(
        findings(&atlases),
        [finding(
            "core/invalid_value",
            Info,
            "texture_data/x/textures/3",
            "invalid value"
        )]
    );
}

#[test]
fn an_element_of_the_wrong_type_is_a_frame_without_a_layer() {
    let atlases = item_fixture("element_wrong_type");
    let a = item(&atlases).get("a").unwrap();
    assert_eq!(item(&atlases).frame_counts()["a"], 2);
    assert_eq!(a.layers(0).len(), 1);
    assert!(a.layers(1).is_empty());
    assert_eq!(
        item_findings(&atlases),
        [finding(
            "core/invalid_value",
            Info,
            "texture_data/a/textures/1",
            "invalid value"
        )]
    );
}

#[test]
fn an_empty_textures_array_keeps_the_entry() {
    let atlases = terrain_fixture("empty_textures_array");
    assert_eq!(x(&atlases).textures, AtlasTextures::Many(Vec::new()));
    assert_eq!(x(&atlases).frame_count(), 0);
    assert_eq!(
        all(&atlases),
        [finding(
            "core/invalid_value",
            Info,
            "texture_data/x/textures",
            "invalid value"
        )]
    );
}

#[test]
fn variations_that_is_no_array_is_ignored_with_an_information() {
    let atlases = terrain_fixture("variations_not_array");
    let layers = object_layers(x(&atlases));
    assert_eq!(layers.len(), 1);
    assert_eq!(layers[0].path.as_deref(), Some("p"));
    assert_eq!(
        findings(&atlases),
        [finding(
            "core/unrecognized_field",
            Info,
            "texture_data/x/textures/variations",
            "unrecognized field"
        )]
    );
}

/// An element whose `variations` is no array still goes through the variations filter, which
/// leaves its one layer with weight 1.
#[test]
fn an_element_whose_variations_is_no_array_keeps_its_one_layer() {
    let atlases = terrain_fixture("variations_not_array");
    let kept = atlases.effective_variations(x(&atlases), 0);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].weight.to_bits(), 1.0f32.to_bits());
}

#[test]
fn an_invalid_variation_does_not_get_the_tile_s_values() {
    let atlases = terrain_fixture("invalid_variation_no_node_values");
    let layers = x(&atlases).layers(0);
    assert_eq!(layers.len(), 2);
    assert_eq!((layers[0].path, layers[0].additive), (None, false));
    assert_eq!(layers[0].mip_fade_amount.to_bits(), 0.0f32.to_bits());
    assert_eq!(layers[0].weight.to_bits(), 1.0f32.to_bits());
    assert_eq!((layers[1].path, layers[1].additive), (Some("v1"), true));
    assert_eq!(layers[1].mip_fade_amount.to_bits(), 0.5f32.to_bits());
    assert_eq!(
        findings(&atlases),
        [finding(
            "core/invalid_value",
            Info,
            "texture_data/x/textures/variations/0",
            "invalid value"
        )]
    );
}

#[test]
fn quad_inside_an_element_is_not_read() {
    let atlases = terrain_fixture("quad_in_element");
    assert!(!x(&atlases).quad());
    assert_eq!(x(&atlases).quad, None);
    assert_eq!(
        findings(&atlases),
        [finding(
            "core/unrecognized_field",
            Info,
            "texture_data/x/textures/0/quad",
            "unrecognized field"
        )]
    );
}

#[test]
fn a_quad_string_is_true() {
    let atlases = terrain_fixture("quad_string");
    assert!(x(&atlases).quad());
    assert_eq!(
        findings(&atlases),
        [finding(
            "core/invalid_value",
            Info,
            "texture_data/x/quad",
            "invalid value"
        )]
    );
}

/// The game stores the infinity its `asFloat` makes of a double beyond a float; we read the
/// largest finite float of its sign, with an information, so the atlas can be written back.
#[test]
fn a_mip_fade_amount_beyond_a_float_reads_as_the_largest_finite_float() {
    let atlases = load(TERRAIN, MIP_FADE_BEYOND_A_FLOAT);
    let atlas = terrain(&atlases);
    assert_eq!(atlas.get("x").unwrap().mip_fade_amount(), f32::MAX);
    assert_eq!(
        object_layers(atlas.get("x").unwrap())[0].mip_fade_amount,
        Some(f32::MIN)
    );
    assert_eq!(atlas.get("y").unwrap().mip_fade_amount(), f32::MAX);
    // The largest values a float holds are themselves.
    assert_eq!(atlas.get("z").unwrap().mip_fade_amount(), 3.0e38);
    assert_eq!(
        findings(&atlases),
        [
            finding(
                "core/invalid_value",
                Info,
                "texture_data/x/mip_fade_amount",
                "invalid value"
            ),
            finding(
                "core/invalid_value",
                Info,
                "texture_data/x/textures/mip_fade_amount",
                "invalid value"
            ),
            finding(
                "core/invalid_value",
                Info,
                "texture_data/y/mip_fade_amount",
                "invalid value"
            ),
        ]
    );
}

/// The file read on its own says the same of each number as the loader does.
#[test]
fn the_file_read_alone_reports_each_mip_fade_amount_beyond_a_float() {
    let alone = TextureAtlas::parse(
        &PackPath::from_static(TERRAIN),
        MIP_FADE_BEYOND_A_FLOAT,
        &LoadContext::detached(),
    )
    .expect("the atlas loads");
    let mut told: Vec<String> = alone
        .diagnostics()
        .iter()
        .map(|finding| finding.location.json_path.to_string())
        .collect();
    told.sort();
    assert_eq!(
        told,
        [
            "texture_data/x/mip_fade_amount",
            "texture_data/x/textures/mip_fade_amount",
            "texture_data/y/mip_fade_amount",
        ]
    );
}

#[test]
fn a_reference_that_misses_by_case_has_a_hint() {
    let atlases = load(ITEM, br#"{ "texture_name": "atlas.items", "texture_data": { "Demo_Gem": { "textures": "g" } } }"#);
    let atlas = item(&atlases);
    assert!(atlas.get("demo_gem").is_none());
    assert_eq!(atlas.name_ignoring_case("demo_gem"), Some("Demo_Gem"));
    assert_eq!(atlas.name_ignoring_case("gem"), None);
}
