//! Writing a set back: the document it writes and the members of its payload.

use bedrock_addon_core::document::Content;
use bedrock_addon_family_texture_set::{LayerValue, Rgb, Rgba, TextureName, TextureSet};
use bedrock_addon_json::Value;

use crate::common::{doc, fixture_text, parse};

/// Sets of each version and value form: the vanilla file with a uniform layer, hex and array
/// colours, image names, channels the reader had to correct.
fn texts() -> [String; 6] {
    [
        fixture_text(
            "vanilla_flame_atlas",
            "textures/flame_atlas.texture_set.json",
        ),
        doc(
            "1.21.30",
            r##""color": "#11223344", "normal": "n", "metalness_emissive_roughness": "#0a0B0c""##,
        ),
        doc(
            "1.21.30",
            r#""color": [1, 2, 3, 4], "heightmap": "h", "metalness_emissive_roughness": [5, 6, 7]"#,
        ),
        doc(
            "1.16.100",
            r#""color": "stone", "metalness_emissive_roughness": "stone_mer""#,
        ),
        doc(
            "1.26.60",
            r##""color": "#FF112233", "metalness_emissive_roughness": "#BBCCDD", "normal": "stone_n""##,
        ),
        // A fractional and two out-of-range channels, which the 1.21.30 reader keeps with a
        // finding: written at 1.26.60 they must read again.
        doc("1.21.30", r#""color": [0.5, 300, -1, 255]"#),
    ]
}

/// The written text is plain JSON with two members: `format_version` 1.26.60 and the payload.
#[test]
fn a_set_is_written_at_1_26_60_with_its_payload() {
    for text in texts() {
        let set = parse(&text);
        let written = set.to_json().unwrap();
        // The strict re-read: the written text is plain JSON.
        let value: Value = bedrock_addon_json::from_str_jsonc(&written).unwrap();
        let root = value.as_object().unwrap();
        assert_eq!(
            root.get("format_version").and_then(Value::as_str).unwrap(),
            "1.26.60",
            "{text}"
        );
        assert_eq!(root.len(), 2, "{text}");
        assert_eq!(root.get("minecraft:texture_set"), Some(&set.to_value()));
    }
}

#[test]
fn a_written_set_reads_back_to_the_same_set_and_rewrites_identically() {
    for text in texts() {
        let first = parse(&text);
        let written = first.to_json().unwrap();
        let second = parse(&written);
        assert_eq!(second, first, "{text}");
        assert_eq!(second.to_json().unwrap(), written, "an identical rewrite");
    }
}

#[test]
fn a_layer_the_set_does_not_hold_is_not_written() {
    let set = TextureSet {
        color: Some(LayerValue::Texture(TextureName("stone".to_owned()))),
        ..TextureSet::default()
    };
    assert_eq!(
        set.to_json()
            .unwrap()
            .split_whitespace()
            .collect::<String>(),
        r#"{"format_version":"1.26.60","minecraft:texture_set":{"color":"stone"}}"#
    );
}

/// A set with a hex colour and an array `metalness_emissive_roughness` whose channels are
/// fractional and outside the range.
fn hex_and_array() -> TextureSet {
    TextureSet {
        color: Some(LayerValue::Hex(Rgba {
            r: 187.0,
            g: 204.0,
            b: 221.0,
            a: 170.0,
        })),
        metalness_emissive_roughness: Some(LayerValue::Array(Rgb {
            r: 0.4,
            g: 300.0,
            b: -2.0,
        })),
        ..TextureSet::default()
    }
}

#[test]
fn a_hex_colour_is_written_alpha_first_in_upper_case() {
    let payload = hex_and_array().to_value();
    let payload = payload.as_object().unwrap();
    assert_eq!(
        payload.get("color").and_then(Value::as_str).unwrap(),
        "#AABBCCDD"
    );
}

#[test]
fn an_array_is_written_as_integers_in_the_range() {
    let payload = hex_and_array().to_value();
    let payload = payload.as_object().unwrap();
    let mer: Value = bedrock_addon_json::from_str_jsonc("[0, 255, 0]").unwrap();
    assert_eq!(payload.get("metalness_emissive_roughness"), Some(&mer));
}

#[test]
fn the_layers_are_written_in_the_schema_s_order() {
    let payload = hex_and_array().to_value();
    let payload = payload.as_object().unwrap();
    let keys: Vec<&str> = payload.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys, ["color", "metalness_emissive_roughness"]);
}
