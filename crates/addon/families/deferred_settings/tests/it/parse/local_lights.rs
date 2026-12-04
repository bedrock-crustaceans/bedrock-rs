//! Reading a local-light file: the documentation's example, the technical preview's file,
//! light types and colours, optional members, unknown members and two spellings of a block.

use bedrock_addon_core::id::BlockId;
use bedrock_addon_family_deferred_settings::{LightType, LocalLightSettings, Rgb8};

use crate::common::*;

fn block(name: &str) -> BlockId {
    BlockId::parse(name)
}

#[test]
fn the_local_light_documentation_example_loads_clean_in_file_order() {
    let document = loads::<LocalLightSettings>(&local_light_example());
    assert!(document.diagnostics().is_empty());
    let torch = &document.lights[&block("minecraft:torch")];
    assert_eq!(torch.light_type, Some(LightType::PointLight));
    assert_eq!(torch.light_color, Some(Rgb8::new(0xEF, 0xE3, 0x9D)));
    let lantern = &document.lights[&block("minecraft:sea_lantern")];
    assert_eq!(lantern.light_type(), LightType::StaticLight);
    assert_eq!(lantern.light_color, Some(Rgb8::new(1, 2, 3)));
    let keys: Vec<&str> = document.lights.keys().map(BlockId::as_str).collect();
    assert_eq!(keys, ["minecraft:torch", "minecraft:sea_lantern"]);
}

#[test]
fn the_technical_preview_local_light_file_loads_clean() {
    let document =
        loads::<LocalLightSettings>(&fixture("local_lighting/vanilla_technical_preview.json"));
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
    assert!(document.lights.len() > 50);
    assert_eq!(
        document.lights[&block("minecraft:torch")].light_color,
        Some(Rgb8::new(0xf3, 0x9a, 0x5e))
    );
}

#[test]
fn an_unknown_light_type_fails_the_whole_file() {
    let d = rejects::<LocalLightSettings>(&local(
        r#""minecraft:torch": {"light_type": "point_light"},
            "minecraft:lantern": {"light_type": "spot_light"}"#,
    ));
    assert_eq!(
        at(&errors(&d)),
        [(
            "core/invalid_enum_value",
            "minecraft:local_light_settings/minecraft:lantern/light_type"
        )]
    );
}

#[test]
fn a_malformed_light_colour_fails_the_whole_file() {
    for value in [
        r##""#FFFFFFFF""##,
        r#""red""#,
        "[1, 2]",
        "[1, 2, 3, 4]",
        "7",
    ] {
        assert_eq!(
            one_error::<LocalLightSettings>(&local(&format!(
                r#""minecraft:torch": {{"light_color": {value}}}"#
            ))),
            finding(
                "deferred_settings/rgb",
                "minecraft:local_light_settings/minecraft:torch/light_color",
                RGB_TEXT
            ),
            "{value}"
        );
    }
}

#[test]
fn a_light_s_colour_and_type_are_optional() {
    let document = loads::<LocalLightSettings>(&local_lights_without_colour());
    let torch = &document.lights[&block("minecraft:torch")];
    assert_eq!(torch.light_color, None);
    let fire = &document.lights[&block("minecraft:fire")];
    assert_eq!((fire.light_type, fire.light_color), (None, None));
    assert_eq!(fire.light_type(), LightType::StaticLight);
}

#[test]
fn a_light_colour_channel_outside_0_255_is_clamped_with_an_info() {
    // The game clamps silently; we say so with an information.
    let document = loads::<LocalLightSettings>(&local(
        r#""minecraft:torch": {"light_color": [300, -1, 5]}"#,
    ));
    assert_eq!(
        document.lights[&block("minecraft:torch")].light_color,
        Some(Rgb8::new(255, 0, 5))
    );
    assert_eq!(
        at(&infos(document.diagnostics())),
        [
            (
                "core/clamped_value",
                "minecraft:local_light_settings/minecraft:torch/light_color/0"
            ),
            (
                "core/clamped_value",
                "minecraft:local_light_settings/minecraft:torch/light_color/1"
            ),
        ]
    );
}

#[test]
fn a_local_light_that_is_no_object_fails_the_file() {
    assert_eq!(
        one_error::<LocalLightSettings>(&local(r##""minecraft:torch": "#FFFFFF""##)),
        finding(
            "core/expected_object",
            "minecraft:local_light_settings/minecraft:torch",
            "expected an object"
        )
    );
}

#[test]
fn a_local_light_reports_its_unknown_members() {
    let document = loads::<LocalLightSettings>(&local_light_with_radius());
    assert_eq!(
        at(&infos(document.diagnostics())),
        [(
            "core/unrecognized_field",
            "minecraft:local_light_settings/minecraft:torch/radius"
        )]
    );
}

#[test]
fn two_spellings_of_one_block_keep_the_later_entry() {
    // Ours: the map is keyed by block identifier, and `torch` is `minecraft:torch`. Vanilla
    // keeps both strings and resolves each to the same block.
    let document = loads::<LocalLightSettings>(&local(
        r#""torch": {"light_type": "point_light"}, "minecraft:lantern": {},
            "minecraft:torch": {"light_type": "static_light"}"#,
    ));
    assert_eq!(document.lights.len(), 2);
    assert_eq!(
        document.lights[&block("minecraft:torch")].light_type,
        Some(LightType::StaticLight)
    );
    assert_eq!(
        at(&infos(document.diagnostics())),
        [(
            "core/duplicate_identifier",
            "minecraft:local_light_settings/minecraft:torch"
        )]
    );
}

#[test]
fn two_thousand_local_lights_load_in_file_order() {
    // The content of a long file; its cost is measured in the family's unit tests.
    let document = loads::<LocalLightSettings>(&two_thousand_local_lights());
    assert_eq!(document.lights.len(), 2_000);
    assert!(
        document
            .lights
            .keys()
            .enumerate()
            .all(|(i, block)| block.as_str() == format!("test:block_{i}"))
    );
    // One clamp info and one unknown-member info per entry.
    assert_eq!(infos(document.diagnostics()).len(), 4_000);
    assert_eq!(warnings(document.diagnostics()).len(), 0);
    assert_eq!(document.diagnostics().len(), 4_000);
}
