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
fn each_lighting_range_is_checked_at_both_ends() {
    let orbital = |members: &str| {
        lighting(
            "1.26.0",
            &format!(r#""directional_lights": {{"orbital": {{{members}}}}}"#),
        )
    };
    let cases: [(String, [&str; 2], [&str; 2]); 7] = [
        (
            "directional_lights/orbital/sun/illuminance".into(),
            ["110000.5", "-1"],
            ["0", "110000"],
        ),
        (
            "directional_lights/orbital/moon/illuminance".into(),
            ["110001", "-0.01"],
            ["0", "110000"],
        ),
        (
            "directional_lights/orbital/orbital_offset_degrees".into(),
            ["359.995", "-1"],
            ["0", "359.98999"],
        ),
        ("emissive/desaturation".into(), ["1.01", "-0.1"], ["0", "1"]),
        ("ambient/illuminance".into(), ["5.01", "-0.01"], ["0", "5"]),
        ("sky/intensity".into(), ["0.09", "1.01"], ["0.1", "1"]),
        ("sky/intensity/0.5".into(), ["0.05", "2"], ["0.1", "1.0"]),
    ];
    for (path, bad, good) in cases {
        let text = |value: &str| match path.as_str() {
            "directional_lights/orbital/sun/illuminance" => {
                orbital(&format!(r#""sun": {{"illuminance": {value}}}"#))
            }
            "directional_lights/orbital/moon/illuminance" => {
                orbital(&format!(r#""moon": {{"illuminance": {value}}}"#))
            }
            "directional_lights/orbital/orbital_offset_degrees" => {
                orbital(&format!(r#""orbital_offset_degrees": {value}"#))
            }
            "emissive/desaturation" => lighting(
                "1.26.0",
                &format!(r#""emissive": {{"desaturation": {value}}}"#),
            ),
            "ambient/illuminance" => lighting(
                "1.26.0",
                &format!(r#""ambient": {{"color": [1, 2, 3], "illuminance": {value}}}"#),
            ),
            "sky/intensity" => lighting("1.26.0", &format!(r#""sky": {{"intensity": {value}}}"#)),
            _ => lighting(
                "1.26.0",
                &format!(r#""sky": {{"intensity": {{"0.5": {value}}}}}"#),
            ),
        };
        for value in bad {
            out_of_range(
                &one_error::<LightingSettings>(&text(value)),
                &format!("{LIGHTING}/{path}"),
            );
        }
        for value in good {
            let document = loads::<LightingSettings>(&text(value));
            assert!(document.diagnostics().is_empty(), "{path} {value}");
        }
    }
}

#[test]
fn the_older_lighting_structs_hold_the_same_bounds() {
    // The older structs hold the same bounds.
    out_of_range(
        &one_error::<LightingSettings>(&lighting(
            "1.21.40",
            r#""ambient": {"color": [1, 2, 3], "illuminance": 5.5}"#,
        )),
        "minecraft:lighting_settings/ambient/illuminance",
    );
    out_of_range(
        &one_error::<LightingSettings>(&lighting("1.21.70", r#""sky": {"intensity": 0.05}"#)),
        "minecraft:lighting_settings/sky/intensity",
    );
    out_of_range(
        &one_error::<LightingSettings>(&lighting(
            "1.21.60",
            r#""directional_lights": {"sun": {"illuminance": 110001}}"#,
        )),
        "minecraft:lighting_settings/directional_lights/sun/illuminance",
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
