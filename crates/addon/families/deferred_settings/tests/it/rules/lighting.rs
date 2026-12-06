//! The ranges of a lighting file's members, at both ends, in every struct; the one member
//! without a bound.

use bedrock_addon_family_deferred_settings::LightingSettings;

use crate::common::*;

#[test]
fn one_lighting_file_reports_each_of_its_range_violations() {
    // One file, five violations: each is reported.
    let d = rejects::<LightingSettings>(&lighting(
        "1.26.0",
        r##""directional_lights": {"orbital": {"sun": {"illuminance": 110001}, "orbital_offset_degrees": 360}},
            "emissive": {"desaturation": 1.5},
            "ambient": {"color": "#FFFFFF", "illuminance": 5.5},
            "sky": {"intensity": 0.05}"##,
    ));
    assert_eq!(
        at(&errors(&d)),
        [
            (
                "core/outside_accepted_range",
                "minecraft:lighting_settings/directional_lights/orbital/sun/illuminance"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:lighting_settings/directional_lights/orbital/orbital_offset_degrees"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:lighting_settings/emissive/desaturation"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:lighting_settings/ambient/illuminance"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:lighting_settings/sky/intensity"
            ),
        ]
    );
}

#[test]
fn the_flash_illuminance_has_no_bound() {
    let document = loads::<LightingSettings>(&lighting(
        "1.26.0",
        r#""directional_lights": {"flash": {"illuminance": 1000000, "color": [1, 2, 3]}}"#,
    ));
    assert!(document.diagnostics().is_empty());
    let negative = loads::<LightingSettings>(&lighting(
        "1.21.80",
        r#""directional_lights": {"flash": {"illuminance": -5}}"#,
    ));
    assert!(negative.diagnostics().is_empty());
}
