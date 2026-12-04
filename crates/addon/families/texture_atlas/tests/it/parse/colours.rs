//! Colours as the game reads them: tints and tint maps, overlay colours, and the colour errors
//! after which the tile loads.

use bedrock_addon_core::diagnostic::Severity::{Error, Info};
use bedrock_addon_family_texture_atlas::{Color, Tint};

use crate::common::{
    BAD_COLOR, NOT_INTEGRAL, finding, findings, inline, invalid, item, item_findings, item_fixture,
    object_layers, terrain_fixture, tints, x,
};

#[test]
fn each_colour_shape_reads_as_the_game_reads_it() {
    let atlases = terrain_fixture("colours");
    let tints = tints(&atlases);
    // A hex string of six digits has alpha 0: the high byte is the alpha.
    assert_eq!(tints[0], Some(Color::Hex(0x00ff_8000)));
    assert_eq!(tints[0].unwrap().bytes(), [0xff, 0x80, 0x00, 0x00]);
    assert_eq!(tints[1], Some(Color::Rgb([255, 128, 0])));
    assert_eq!(tints[1].unwrap().bytes(), [255, 128, 0, 255]);
    assert_eq!(tints[2], Some(Color::Rgba([255, 128, 0, 64])));
    // A component that is no integer is 255.
    assert_eq!(tints[3], Some(Color::Rgb([255, 0, 0])));
    // `"red"`: the first character is dropped and `ed` is hex.
    assert_eq!(tints[4], Some(Color::Hex(0xed)));
    assert_eq!(tints[4].unwrap().bytes(), [0, 0, 0xed, 0]);
    // `{}` is no colour: the tint stays white.
    assert_eq!(tints[5], None);
    assert_eq!(x(&atlases).layers(5)[0].tint_color, [1.0; 4]);
    assert_eq!(
        x(&atlases).layers(0)[0].tint_color,
        [1.0, 128.0 / 255.0, 0.0, 0.0]
    );
    assert_eq!(
        findings(&atlases),
        [
            finding(
                "texture_atlas/not_integral",
                Error,
                "texture_data/x/textures/3/tint_color/0",
                NOT_INTEGRAL
            ),
            finding(
                "texture_atlas/bad_color",
                Error,
                "texture_data/x/textures/5/tint_color",
                BAD_COLOR
            ),
        ]
    );
}

#[test]
fn the_edge_cases_of_a_colour_read_as_the_game_reads_them() {
    let atlases = terrain_fixture("colour_edge_cases");
    let tints = tints(&atlases);
    // `""`: vanilla throws from `substr(1)`; ours refuses the colour and the tint stays white.
    assert_eq!(tints[0], None);
    // `255.0` is a real, never integral.
    assert_eq!(tints[1], Some(Color::Rgb([255, 0, 0])));
    // A bool counts as 1 or 0.
    assert_eq!(tints[2], Some(Color::Rgba([1, 0, 0, 0])));
    assert_eq!(tints[3], Some(Color::Hex(0x01ff_8000)));
    assert_eq!(tints[3].unwrap().bytes(), [0xff, 0x80, 0x00, 0x01]);
    assert_eq!(
        findings(&atlases),
        [
            finding(
                "texture_atlas/bad_color",
                Error,
                "texture_data/x/textures/0/tint_color",
                BAD_COLOR
            ),
            finding(
                "texture_atlas/not_integral",
                Error,
                "texture_data/x/textures/1/tint_color/0",
                NOT_INTEGRAL
            ),
        ]
    );
}

#[test]
fn a_bad_colour_keeps_the_tile() {
    let atlases = item_fixture("colour_error");
    let a = item(&atlases).get("a").unwrap();
    assert_eq!(a.mip_fade_color, None);
    assert_eq!(
        item_findings(&atlases),
        [finding(
            "texture_atlas/bad_color",
            Error,
            "texture_data/a/mip_fade_color",
            "Expected [ r, g, b ] or [r, g, b, a] or \"#RRGGBB\"."
        )]
    );
}

#[test]
fn a_tint_map_reads_each_channel_s_colour() {
    let atlases = terrain_fixture("tint_map_object");
    let layer = object_layers(x(&atlases))[0];
    let Some(Tint::Map(map)) = &layer.tint_color else {
        panic!("no tint map: {:?}", layer.tint_color);
    };
    assert_eq!(map.r_color, Some(Color::Hex(0x00ff_0000)));
    assert_eq!(map.g_color, Some(Color::Rgb([0, 255, 0])));
    assert_eq!((map.b_color, map.a_color), (None, None));
    let base = layer.tint_base_color.unwrap();
    assert_eq!(base.a_color.unwrap().bytes(), [0xff, 0xff, 0xff, 0x80]);
    assert_eq!(findings(&atlases), []);
}

#[test]
fn a_tint_base_color_that_is_no_object_is_ignored() {
    let atlases = inline(
        r##"{ "texture_name": "atlas.terrain", "texture_data": { "x": { "textures": [
            { "tint_base_color": "#ff0000" }, { "tint_base_color": {} } ] } } }"##,
    );
    let layers = object_layers(x(&atlases));
    assert_eq!(layers[0].tint_base_color, None);
    assert_eq!(layers[1].tint_base_color, None);
    assert_eq!(
        findings(&atlases),
        [invalid("texture_data/x/textures/0/tint_base_color")]
    );
}

#[test]
fn an_unknown_member_of_a_tint_map_is_reported() {
    let atlases = inline(
        r#"{ "texture_name": "atlas.terrain", "texture_data": { "x": { "textures": [
            { "tint_color": { "x_color": 1 } } ] } } }"#,
    );
    assert!(matches!(
        object_layers(x(&atlases))[0].tint_color,
        Some(Tint::Map(_))
    ));
    assert_eq!(
        findings(&atlases),
        [finding(
            "core/unrecognized_field",
            Info,
            "texture_data/x/textures/0/tint_color/x_color",
            "unrecognized field"
        )]
    );
}

#[test]
fn an_overlay_colour_drops_its_first_character() {
    let atlases = terrain_fixture("overlay_color");
    let overlays: Vec<_> = object_layers(x(&atlases))
        .iter()
        .map(|l| l.overlay_rgb())
        .collect();
    // The first character is dropped, whatever it is; an empty string sets nothing.
    assert_eq!(
        overlays,
        [Some([0xdf, 0x68, 0x27]), Some([0xdf, 0x68, 0x27]), None]
    );
    assert_eq!(findings(&atlases), []);
}
