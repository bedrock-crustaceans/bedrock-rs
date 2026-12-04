//! Reading a lighting file: its colour forms, the ambient light, a lighting file without a
//! name, keys outside the day and the game's values for the members left out.

use bedrock_addon_family_deferred_settings::{Keyframe, Keyframes, LightingSettings, Rgb8};

use crate::common::*;

#[test]
fn the_eight_digit_hex_lighting_colour_is_argb() {
    let document = loads::<LightingSettings>(&lighting(
        "1.21.40",
        r##""directional_lights": {"sun": {"color": "#80FFC864"}, "moon": {"color": "#FF010203"}}"##,
    ));
    let orbital = document
        .directional_lights
        .clone()
        .unwrap()
        .orbital
        .unwrap();
    assert_eq!(
        orbital.sun.unwrap().color,
        Some(Keyframes::Single(Rgb8::new(255, 200, 100)))
    );
    assert_eq!(
        orbital.moon.unwrap().color,
        Some(Keyframes::Single(Rgb8::new(1, 2, 3)))
    );
    assert_eq!(
        at(&infos(document.diagnostics())),
        [(
            "core/dropped_field",
            "minecraft:lighting_settings/directional_lights/sun/color"
        )]
    );
}

#[test]
fn keyframed_ambient_light_loads_at_1_26_0() {
    let document = loads::<LightingSettings>(&lighting("1.26.0", KEYFRAMED_AMBIENT));
    assert!(document.diagnostics().is_empty());
    assert!(!document.version().upgraded);
    let ambient = document.ambient.clone().unwrap();
    assert_eq!(ambient.illuminance.frames().len(), 2);
    assert_eq!(ambient.color.frames()[1].value, Rgb8::new(1, 2, 3));
}

#[test]
fn an_ambient_light_needs_both_members() {
    for version in ["1.21.40", "1.21.60", "1.21.70", "1.21.80", "1.26.0"] {
        assert_eq!(
            at(&[one_error::<LightingSettings>(&lighting(
                version,
                r##""ambient": {"color": "#FFFFFF"}"##
            ))]),
            [(
                "core/missing_required_field",
                "minecraft:lighting_settings/ambient/illuminance"
            )],
            "{version}"
        );
        assert_eq!(
            at(&[one_error::<LightingSettings>(&lighting(
                version,
                r#""ambient": {"illuminance": 0.02}"#
            ))]),
            [(
                "core/missing_required_field",
                "minecraft:lighting_settings/ambient/color"
            )],
            "{version}"
        );
        let d = rejects::<LightingSettings>(&lighting(version, r#""ambient": {}"#));
        assert_eq!(errors(&d).len(), 2, "{version}");
    }
}

#[test]
fn a_lighting_colour_in_the_other_form_is_a_type_error() {
    // The documentation's 1.21.40 example: an eight-digit ambient colour.
    assert_eq!(
        one_error::<LightingSettings>(&lighting(
            "1.21.40",
            r##""ambient": {"color": "#ffffffff", "illuminance": 0.02}"##
        )),
        finding(
            "deferred_settings/rgb",
            "minecraft:lighting_settings/ambient/color",
            RGB_TEXT
        )
    );
    // 1.21.40 sun and moon colours have alpha: three channels are refused, at their key.
    assert_eq!(
        one_error::<LightingSettings>(&lighting(
            "1.21.40",
            r#""directional_lights": {"sun": {"color": {"0.5": [1, 2, 3]}}}"#
        )),
        finding(
            "deferred_settings/rgba",
            "minecraft:lighting_settings/directional_lights/sun/color/0.5",
            RGBA_TEXT
        )
    );
    assert_eq!(
        one_error::<LightingSettings>(&lighting(
            "1.21.40",
            r##""directional_lights": {"moon": {"color": {"0.5": "#010203"}}}"##
        )),
        finding(
            "deferred_settings/rgba",
            "minecraft:lighting_settings/directional_lights/moon/color/0.5",
            RGBA_TEXT
        )
    );
    // From 1.21.60 they have none.
    for version in ["1.21.60", "1.21.70"] {
        assert_eq!(
            one_error::<LightingSettings>(&lighting(
                version,
                r#""directional_lights": {"sun": {"color": {"0.5": [1, 2, 3, 4]}}}"#
            )),
            finding(
                "deferred_settings/rgb",
                "minecraft:lighting_settings/directional_lights/sun/color/0.5",
                RGB_TEXT
            ),
            "{version}"
        );
    }
    assert_eq!(
        one_error::<LightingSettings>(&lighting(
            "1.26.0",
            r##""directional_lights": {"flash": {"color": "#FF010203"}}"##
        )),
        finding(
            "deferred_settings/rgb",
            "minecraft:lighting_settings/directional_lights/flash/color",
            RGB_TEXT
        )
    );
}

#[test]
fn a_lighting_file_without_description_loads_unnamed() {
    // The game keys such a file by the empty identifier; we load it unnamed, with an information.
    for version in ["1.21.40", "1.21.60", "1.21.70", "1.21.80", "1.26.0"] {
        let document = loads::<LightingSettings>(&doc(version, LIGHTING, ""));
        assert!(document.description.is_none());
        assert_eq!(
            infos(document.diagnostics()),
            [finding(
                "core/missing_identifier",
                LIGHTING,
                "no usable identifier"
            )],
            "{version}"
        );
    }
}

#[test]
fn a_lighting_description_without_an_identifier_is_refused() {
    for version in ["1.21.40", "1.21.60", "1.21.70", "1.21.80", "1.26.0"] {
        assert_eq!(
            at(&[one_error::<LightingSettings>(&doc(
                version,
                LIGHTING,
                r#""description": {}"#
            ))]),
            [(
                "core/missing_required_field",
                "minecraft:lighting_settings/description/identifier"
            )],
            "{version}"
        );
    }
}

#[test]
fn a_sun_key_outside_the_day_is_dropped_with_an_info() {
    let document = loads::<LightingSettings>(&lighting(
        "1.26.0",
        r#""directional_lights": {"orbital": {"sun": {"illuminance": {"0.0": 1, "1.5": 5, "-0.1": 7}}}}"#,
    ));
    assert_eq!(
        document
            .directional_lights
            .clone()
            .unwrap()
            .orbital
            .unwrap()
            .sun
            .unwrap()
            .illuminance,
        Some(Keyframes::Keys(vec![Keyframe {
            time: 0.0,
            value: 1.0
        }]))
    );
    assert_eq!(
        at(&infos(document.diagnostics())),
        [
            (
                "core/keyframe_out_of_domain",
                "minecraft:lighting_settings/directional_lights/orbital/sun/illuminance/1.5"
            ),
            (
                "core/keyframe_out_of_domain",
                "minecraft:lighting_settings/directional_lights/orbital/sun/illuminance/-0.1"
            ),
        ]
    );
}

#[test]
fn the_game_s_lighting_values_stand_in_for_absent_members() {
    let document = loads::<LightingSettings>(&lighting("1.26.0", ""));
    let lights = document.directional_lights();
    let orbital = lights.orbital();
    assert_eq!(orbital.sun_illuminance().frames().len(), 7);
    assert_eq!(orbital.sun_illuminance().frames()[0].value, 109_880.0);
    assert_eq!(
        orbital.sun_illuminance().frames()[3],
        Keyframe {
            time: 0.5,
            value: 1.0
        }
    );
    assert_eq!(orbital.moon_illuminance(), Keyframes::Single(0.27));
    assert_eq!(orbital.sun_color(), Keyframes::Single(Rgb8::WHITE));
    assert_eq!(orbital.moon_color(), Keyframes::Single(Rgb8::WHITE));
    assert_eq!(orbital.orbital_offset_degrees(), Keyframes::Single(0.0));
    assert_eq!(lights.flash().color(), Rgb8::WHITE);
    assert_eq!(lights.flash().illuminance(), 1.0);
    assert_eq!(document.emissive().desaturation(), 0.1);
    assert_eq!(document.ambient().color, Keyframes::at_noon(Rgb8::WHITE));
    assert_eq!(document.ambient().illuminance, Keyframes::at_noon(0.02));
    assert_eq!(document.sky().intensity(), Keyframes::Single(1.0));
}
