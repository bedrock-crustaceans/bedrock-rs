//! The layers: the colour forms each takes (hex, array, texture name), the channels they read
//! as, and the values that are refused.

use bedrock_addon_core::diagnostic::Severity::{Error, Info};
use bedrock_addon_family_texture_set::{LayerKind, LayerValue, TextureName, TextureSet};

use crate::common::{
    A, B, CLAMPED, COLOUR_TYPES, STONE, UNKNOWN, doc, error, finding, layer, load_fixture,
    load_stone, parse, rgb, rgba, schema_failed, unknown_option,
};

#[test]
fn mer_at_1_16_100_is_read_without_a_finding() {
    let loaded = load_fixture("mer_at_1_16_100");
    let document = loaded.set(STONE);
    assert_eq!(document.color, Some(LayerValue::Array(rgba(1, 2, 3, 4))));
    assert_eq!(
        document.metalness_emissive_roughness,
        Some(LayerValue::Array(rgb(5, 6, 7)))
    );
    assert_eq!(document.metalness_emissive_roughness_subsurface, None);
    assert_eq!(loaded.findings(), []);
}

#[test]
fn a_uniform_three_channel_layer_has_full_alpha() {
    let loaded = load_fixture("mer_at_1_16_100");
    assert_eq!(
        loaded.set(STONE).uniform(LayerKind::Mer),
        Some(rgba(5, 6, 7, 255))
    );
}

#[test]
fn mer_is_still_a_layer_at_1_21_30() {
    let loaded = load_fixture("mer_at_1_21_30");
    assert_eq!(
        loaded.set(STONE).metalness_emissive_roughness,
        Some(LayerValue::Array(rgb(5, 6, 7)))
    );
    assert_eq!(loaded.findings(), []);
}

#[test]
fn mers_is_read_at_1_21_30() {
    let loaded = load_fixture("mers_at_1_21_30");
    let document = loaded.set(STONE);
    assert_eq!(
        document.metalness_emissive_roughness_subsurface,
        Some(LayerValue::Array(rgba(5, 6, 7, 8)))
    );
    assert_eq!(document.uniform(LayerKind::Mers), Some(rgba(5, 6, 7, 8)));
    assert_eq!(loaded.findings(), []);
}

#[test]
fn hex_colours_are_alpha_first() {
    let loaded = load_fixture("hex_colours");
    for texture in [A, B] {
        let document = loaded.set(texture);
        assert_eq!(
            document.color,
            Some(LayerValue::Hex(rgba(0xBB, 0xCC, 0xDD, 0xAA))),
            "{texture}"
        );
        assert_eq!(
            document.metalness_emissive_roughness,
            Some(LayerValue::Hex(rgb(0xAA, 0xBB, 0xCC)))
        );
    }
    assert_eq!(loaded.findings(), []);
}

#[test]
fn hex_digits_are_read_in_any_case() {
    let loaded = load_fixture("hex_case");
    assert_eq!(loaded.set(A).value(), loaded.set(B).value());
    assert_eq!(
        loaded.set(A).color,
        Some(LayerValue::Hex(rgba(0xBB, 0xCC, 0xDD, 0xAA)))
    );
}

const HEX_8: &str = "Color Value was not in the correct format. Please use a hex value with 8 characters. EX. #FFFFFFFF";
const HEX_6: &str = "Color Value was not in the correct format as Alpha is ignored for these colors. Please use a hex value with 6 characters. EX. #FFFFFF";

#[test]
fn six_hex_digits_on_color_are_refused() {
    let loaded = load_fixture("six_digit_color");
    assert_eq!(
        loaded.rejected(STONE),
        [
            error("texture_set/set_hex_8", &layer("color"), HEX_8),
            schema_failed()
        ]
    );
}

#[test]
fn eight_hex_digits_on_mer_are_refused() {
    let loaded = load_fixture("eight_digit_mer");
    assert_eq!(
        loaded.rejected(STONE),
        [
            error(
                "texture_set/set_hex_6",
                &layer("metalness_emissive_roughness"),
                HEX_6
            ),
            schema_failed()
        ]
    );
}

#[test]
fn the_first_byte_of_a_mers_hex_is_the_fourth_channel() {
    let loaded = load_fixture("eight_digit_mers");
    let document = loaded.set(STONE);
    assert_eq!(
        document.color,
        Some(LayerValue::Hex(rgba(0x22, 0x33, 0x44, 0x11)))
    );
    assert_eq!(
        document.metalness_emissive_roughness_subsurface,
        Some(LayerValue::Hex(rgba(0xBB, 0xCC, 0xDD, 0xAA)))
    );
}

#[test]
fn three_elements_on_color_are_refused() {
    let loaded = load_fixture("three_element_color");
    assert_eq!(
        loaded.rejected(STONE),
        [
            unknown_option(&layer("color"), COLOUR_TYPES),
            schema_failed()
        ]
    );
}

#[test]
fn four_elements_on_mer_are_refused() {
    let loaded = load_fixture("four_element_mer");
    assert_eq!(
        loaded.rejected(STONE),
        [
            unknown_option(&layer("metalness_emissive_roughness"), COLOUR_TYPES),
            schema_failed()
        ]
    );
}

// `parseValue<mce::Color>` logs it at the content log's error level and the set loads, so it is
// a kept error.
#[test]
fn a_fractional_element_reads_as_255_with_a_kept_error() {
    let loaded = load_fixture("fractional_and_out_of_range_color");
    let document = loaded.set(STONE);
    let Some(LayerValue::Array(color)) = &document.color else {
        panic!("{:?}", document.color);
    };
    assert_eq!(color.r, 255.0);
    assert!(
        document
            .diagnostics()
            .iter()
            .filter(|finding| finding.code.id() == "texture_set/not_integral")
            .all(|finding| finding.kept && finding.severity == Error)
    );
    let not_clamped: Vec<_> = loaded
        .findings()
        .into_iter()
        .filter(|found| found.0 != "core/clamped_value")
        .collect();
    assert_eq!(
        not_clamped,
        [finding(
            "texture_set/not_integral",
            Error,
            &format!("{}/0", layer("color")),
            "Expected Integral Number."
        )]
    );
}

#[test]
fn elements_outside_the_range_are_clamped_with_an_info() {
    let loaded = load_fixture("fractional_and_out_of_range_color");
    assert_eq!(
        loaded.set(STONE).color,
        Some(LayerValue::Array(rgba(255, 255, 0, 255)))
    );
    let clamped: Vec<_> = loaded
        .findings()
        .into_iter()
        .filter(|found| found.0 != "texture_set/not_integral")
        .collect();
    assert_eq!(
        clamped,
        [
            finding(
                "core/clamped_value",
                Info,
                &format!("{}/1", layer("color")),
                CLAMPED
            ),
            finding(
                "core/clamped_value",
                Info,
                &format!("{}/2", layer("color")),
                CLAMPED
            ),
        ]
    );
}

#[test]
fn the_ends_of_the_range_are_kept_and_one_past_them_is_clamped() {
    let loaded = load_stone(
        r#"{ "format_version": "1.21.30", "minecraft:texture_set": { "color": [255, 256, 0, -1] } }"#,
    );
    assert_eq!(
        loaded.set(STONE).color,
        Some(LayerValue::Array(rgba(255, 255, 0, 0)))
    );
    assert_eq!(
        loaded.findings(),
        [
            finding(
                "core/clamped_value",
                Info,
                &format!("{}/1", layer("color")),
                CLAMPED
            ),
            finding(
                "core/clamped_value",
                Info,
                &format!("{}/3", layer("color")),
                CLAMPED
            ),
        ]
    );
}

#[test]
fn an_element_that_is_no_number_is_refused() {
    let loaded = load_fixture("string_element");
    assert_eq!(
        loaded.rejected(STONE),
        [
            error(
                "core/invalid_type",
                &format!("{}/0", layer("color")),
                "wrong JSON type"
            ),
            schema_failed()
        ]
    );
}

#[test]
fn a_hex_string_on_normal_is_refused() {
    let loaded = load_fixture("hex_normal");
    assert_eq!(
        loaded.rejected(STONE),
        [
            unknown_option(&layer("normal"), " 'string'"),
            schema_failed()
        ]
    );
}

#[test]
fn a_uniform_heightmap_is_refused() {
    let loaded = load_fixture("uniform_heightmap");
    for texture in [A, B] {
        assert_eq!(
            loaded.rejected(texture),
            [
                unknown_option(&layer("heightmap"), " 'string'"),
                schema_failed()
            ],
            "{texture}"
        );
    }
}

// The game loads the set with the colour (0, 0, 0, 0) and logs `Expected [ r, g, b ] or
// [r, g, b, a] or "#RRGGBB".`; we refuse the object form with that text.
#[test]
fn an_object_colour_is_refused() {
    let loaded = load_fixture("object_color");
    assert_eq!(
        loaded.rejected(STONE),
        [
            error(
                "texture_set/bad_color",
                &layer("color"),
                "Expected [ r, g, b ] or [r, g, b, a] or \"#RRGGBB\"."
            ),
            schema_failed()
        ]
    );
}

#[test]
fn the_single_channel_keys_are_unknown_members() {
    let loaded = load_fixture("single_channel_keys");
    assert_eq!(
        loaded.rejected(STONE),
        [
            error("core/unrecognized_field", &layer("metalness"), UNKNOWN),
            error("core/unrecognized_field", &layer("emissive"), UNKNOWN),
            error("core/unrecognized_field", &layer("roughness"), UNKNOWN),
            schema_failed()
        ]
    );
}

#[test]
fn a_null_layer_fails_the_schema() {
    let loaded = load_fixture("null_layer");
    assert_eq!(
        loaded.rejected(STONE),
        [
            unknown_option(&layer("normal"), " 'string'"),
            schema_failed()
        ]
    );
}

#[test]
fn the_image_layers_are_listed_in_the_schema_s_order() {
    let set = parse(&doc(
        "1.21.30",
        r#""metalness_emissive_roughness_subsurface": "s", "normal": "n", "color": "c""#,
    ));
    let listed: Vec<(LayerKind, &str)> = set
        .textures()
        .map(|(layer, name)| (layer, name.as_str()))
        .collect();
    assert_eq!(
        listed,
        [
            (LayerKind::Color, "c"),
            (LayerKind::Normal, "n"),
            (LayerKind::Mers, "s")
        ]
    );
}

#[test]
fn uniform_layers_name_no_image() {
    let set = TextureSet {
        color: Some(LayerValue::Hex(rgba(0xBB, 0xCC, 0xDD, 0xAA))),
        metalness_emissive_roughness: Some(LayerValue::Array(rgb(0, 255, 0))),
        ..TextureSet::default()
    };
    assert_eq!(set.texture(LayerKind::Color), None);
    assert_eq!(set.textures().count(), 0);
}

#[test]
fn a_1_26_60_set_reads_colour_hex_mer_and_normal() {
    let document = parse(&doc(
        "1.26.60",
        r##""color": "#FF112233", "metalness_emissive_roughness": "#BBCCDD", "normal": "stone_n""##,
    ));
    assert_eq!(
        document.color,
        Some(LayerValue::Hex(rgba(0x11, 0x22, 0x33, 0xFF)))
    );
    assert_eq!(
        document.metalness_emissive_roughness,
        Some(LayerValue::Hex(rgb(0xBB, 0xCC, 0xDD)))
    );
    assert_eq!(
        document.normal.as_ref().map(TextureName::as_str),
        Some("stone_n")
    );
}

#[test]
fn the_same_body_reads_alike_at_1_21_30_and_1_26_60() {
    // Mojang's `TextureSetParser_Cereal_And_Legacy_Parity_*` tests.
    for body in [
        r#""color": [1, 2, 3, 4], "metalness_emissive_roughness": [5, 6, 7]"#,
        r##""color": "#11223344", "metalness_emissive_roughness_subsurface": "#AABBCCDD""##,
        r#""color": "stone", "normal": "stone_n""#,
    ] {
        assert_eq!(
            parse(&doc("1.26.60", body)),
            parse(&doc("1.21.30", body)),
            "{body}"
        );
    }
}
