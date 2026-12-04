//! Reading an atmosphere file: single values, keyframes sorted by time, the game's keyframes
//! for the members left out and a description without an identifier.

use bedrock_addon_family_deferred_settings::{AtmosphereSettings, Keyframe, Keyframes, Rgb8};

use crate::common::*;

#[test]
fn the_vanilla_atmosphere_file_s_keys_are_sorted_by_time() {
    let document = loads::<AtmosphereSettings>(&fixture("atmosphere/vanilla_default.json"));
    let Some(Keyframes::Keys(start)) = document.horizon_blend_stops.clone().unwrap().start else {
        panic!("frames")
    };
    let times: Vec<f32> = start.iter().map(|frame| frame.time).collect();
    assert_eq!(times, [0.0, 0.25, 0.300_912, 0.75, 0.827_004, 1.0]);
}

#[test]
fn every_atmosphere_member_takes_a_single_value() {
    let document = loads::<AtmosphereSettings>(&atmosphere("1.26.20", SINGLE_VALUES));
    assert!(document.diagnostics().is_empty());
    assert_eq!(document.rayleigh_strength, Some(Keyframes::Single(50.0)));
    assert_eq!(
        document.sky_zenith_color,
        Some(Keyframes::Single(Rgb8::new(1, 2, 3)))
    );
    assert_eq!(
        document.sky_horizon_color.clone().unwrap().frames(),
        [Keyframe {
            time: 0.0,
            value: Rgb8::new(4, 5, 6)
        }]
    );
    assert_eq!(
        document.horizon_blend_stops.clone().unwrap().mie_start,
        Some(Keyframes::Single(1.2))
    );
}

#[test]
fn an_absent_atmosphere_member_alone_takes_the_game_s_keyframes() {
    let document =
        loads::<AtmosphereSettings>(&atmosphere("1.26.20", r#""sky_zenith_color": [9, 9, 9]"#));
    assert_eq!(
        document.sky_zenith_color(),
        Keyframes::Single(Rgb8::new(9, 9, 9))
    );
    let horizon = document.sky_horizon_color().frames();
    assert_eq!(horizon.len(), 11);
    assert_eq!(horizon[0].value, Rgb8::new(255, 255, 254));
    assert_eq!(
        horizon[10],
        Keyframe {
            time: 0.84,
            value: Rgb8::new(242, 168, 152)
        }
    );
    let value = |keyframes: Keyframes<f32>| -> Vec<f32> {
        keyframes.frames().iter().map(|frame| frame.value).collect()
    };
    let time = |keyframes: Keyframes<f32>| -> Vec<f32> {
        keyframes.frames().iter().map(|frame| frame.time).collect()
    };
    assert_eq!(
        value(document.rayleigh_strength()),
        [10.26125, 1.625, 1.625, 1.625, 1.625, 5.0, 1.98254, 1.25]
    );
    assert_eq!(
        time(document.rayleigh_strength()),
        [0.0, 0.25, 0.3, 0.30375, 0.325, 0.6, 0.7075, 0.75]
    );
    assert_eq!(
        value(document.sun_mie_strength()),
        [20.0, 60.0, 60.0, 57.57, 20.0, 20.0, 20.0, 20.0]
    );
    assert_eq!(
        value(document.moon_mie_strength()),
        [0.0, 0.0, 0.0, 2.28, 20.0, 20.0, 0.0, 0.0]
    );
    assert_eq!(
        value(document.sun_glare_shape()),
        [15.899, 15.899, 15.899, 15.8444, 15.0, 4.0, 4.0, 4.0]
    );
    let stops = document.horizon_blend_stops();
    assert_eq!(
        time(stops.min()),
        [0.0, 0.19625, 0.25, 0.34, 0.6, 0.675, 0.74875, 0.8175]
    );
    assert_eq!(
        value(stops.min()),
        [0.0, 0.008, 0.0, 0.11, 0.027, 0.01333, 0.0, 0.0]
    );
    assert_eq!(
        value(stops.start()),
        [0.25, 0.41791, 0.213, 0.401, 0.23, 0.21431, 0.19901, 0.618]
    );
    assert_eq!(
        value(stops.mie_start()),
        [0.5, 1.172, 0.5, 0.501, 0.167, 0.15, 0.55, 0.79]
    );
    assert_eq!(
        value(stops.max()),
        [0.25, 0.137, 0.0, 0.467, 0.2, 0.1919, 0.214, 0.0]
    );
    let zenith = loads::<AtmosphereSettings>(&atmosphere("1.26.20", ""))
        .sky_zenith_color()
        .frames();
    assert_eq!(
        zenith,
        [
            Keyframe {
                time: 0.0,
                value: Rgb8::new(0, 125, 164)
            },
            Keyframe {
                time: 0.25,
                value: Rgb8::new(11, 55, 97)
            },
            Keyframe {
                time: 0.5,
                value: Rgb8::new(7, 10, 36)
            },
            Keyframe {
                time: 0.75,
                value: Rgb8::new(50, 88, 170)
            },
        ]
    );
}

#[test]
fn an_atmosphere_description_without_an_identifier_is_refused() {
    for version in ["1.21.40", "1.26.20"] {
        assert_eq!(
            at(&[one_error::<AtmosphereSettings>(&doc(
                version,
                ATMOSPHERE,
                r#""description": {}"#
            ))]),
            [(
                "core/missing_required_field",
                "minecraft:atmosphere_settings/description/identifier"
            )]
        );
    }
}
