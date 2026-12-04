//! Values the writer refuses, with the path of the member: what the loader would refuse or
//! read as something else.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::{BlockId, CubemapSettingsId, WaterSettingsId};
use bedrock_addon_family_deferred_settings::{
    AtmosphereSettings, Caustics, ColorGrading, ColorGradingSettings, CubemapLighting,
    CubemapSettings, DirectionalLights, Flash, Keyframe, Keyframes, LightingSettings, LocalLight,
    LocalLightSettings, Midtones, ShadowSettings, ShadowStyle, Temperature, Vec3, WaterSettings,
    Waves,
};
use bedrock_addon_json::{EncodeError, UnknownMembers, Value};

use crate::common::*;

/// The path of the member `value`'s writer refuses.
#[track_caller]
fn refused<T: Content>(value: &T) -> String {
    match value.to_json() {
        Err(EncodeError::NotRepresentable { at, .. }) => at.to_string(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_value_outside_its_range_is_refused_with_its_path() {
    let mut shadows = ShadowSettings {
        texel_size: Some(0),
        ..ShadowSettings::default()
    };
    assert_eq!(refused(&shadows), "minecraft:shadow_settings/texel_size");
    shadows.texel_size = Some(1025);
    assert_eq!(refused(&shadows), "minecraft:shadow_settings/texel_size");
    shadows.texel_size = Some(1024);
    shadows.shadow_style = Some(ShadowStyle::BlockyShadows);
    round_trip(&shadows);

    let water = |waves: Waves| WaterSettings {
        waves: Some(waves),
        ..WaterSettings::new(WaterSettingsId::parse("t:w"))
    };
    assert_eq!(
        refused(&water(Waves {
            octaves: Some(31),
            ..Waves::default()
        })),
        "minecraft:water_settings/waves/octaves"
    );
    assert_eq!(
        refused(&water(Waves {
            pull: Some(-1.5),
            ..Waves::default()
        })),
        "minecraft:water_settings/waves/pull"
    );
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            refused(&water(Waves {
                mix: Some(bad),
                ..Waves::default()
            })),
            "minecraft:water_settings/waves/mix"
        );
    }
    round_trip(&water(Waves {
        octaves: Some(30),
        pull: Some(-1.0),
        mix: Some(1.0),
        ..Waves::default()
    }));
    let caustics = WaterSettings {
        caustics: Some(Caustics {
            power: Some(7.0),
            ..Caustics::default()
        }),
        ..WaterSettings::new(WaterSettingsId::parse("t:w"))
    };
    assert_eq!(
        refused(&caustics),
        "minecraft:water_settings/caustics/power"
    );

    let grading = ColorGradingSettings {
        color_grading: Some(ColorGrading {
            midtones: Some(Midtones {
                gain: Some(Vec3::new(1.0, 11.0, 1.0)),
                ..Midtones::default()
            }),
            temperature: Some(Temperature {
                temperature: Some(999.0),
                ..Temperature::default()
            }),
            ..ColorGrading::default()
        }),
        ..ColorGradingSettings::default()
    };
    assert_eq!(
        refused(&grading),
        "minecraft:color_grading_settings/color_grading/midtones/gain/1"
    );

    let cubemap = CubemapSettings {
        lighting: Some(CubemapLighting {
            ambient_light_illuminance: Some(Keyframes::Keys(vec![
                Keyframe {
                    time: 0.0,
                    value: 1.0,
                },
                Keyframe {
                    time: 0.5,
                    value: 100_001.0,
                },
            ])),
            ..CubemapLighting::default()
        }),
        ..CubemapSettings::default()
    };
    assert_eq!(
        refused(&cubemap),
        "minecraft:cubemap_settings/lighting/ambient_light_illuminance/0.5"
    );
}

#[test]
fn an_unbounded_number_that_is_not_finite_is_refused() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let lighting = LightingSettings {
            directional_lights: Some(DirectionalLights {
                flash: Some(Flash {
                    illuminance: Some(bad),
                    ..Flash::default()
                }),
                ..DirectionalLights::default()
            }),
            ..LightingSettings::default()
        };
        assert_eq!(
            refused(&lighting),
            "minecraft:lighting_settings/directional_lights/flash/illuminance"
        );
    }
}

/// Cubemap settings whose `ambient_light_illuminance` is `keyframes`.
fn keyframed(keyframes: Keyframes<f32>) -> CubemapSettings {
    CubemapSettings {
        lighting: Some(CubemapLighting {
            ambient_light_illuminance: Some(keyframes),
            ..CubemapLighting::default()
        }),
        ..CubemapSettings::new(CubemapSettingsId::parse("t:c"))
    }
}

#[test]
fn keyframes_the_loader_refuses_are_not_written() {
    const AT: &str = "minecraft:cubemap_settings/lighting/ambient_light_illuminance";
    let frame = |time: f32| Keyframe { time, value: 1.0 };
    // No keyframe at all: the loader refuses an empty object.
    assert_eq!(refused(&keyframed(Keyframes::Keys(Vec::new()))), AT);
    // A time outside the day would be dropped on load.
    for time in [1.5, -0.25, f32::NAN, f32::INFINITY] {
        assert_eq!(
            refused(&keyframed(Keyframes::Keys(vec![frame(0.0), frame(time)]))),
            AT,
            "{time}"
        );
    }
    // Two keyframes of one time would be one member.
    assert_eq!(
        refused(&keyframed(Keyframes::Keys(vec![
            frame(0.5),
            frame(0.25),
            frame(0.5)
        ]))),
        AT
    );
}

#[test]
fn a_value_without_the_description_its_newest_format_requires_is_refused() {
    assert_eq!(
        refused(&WaterSettings::default()),
        "minecraft:water_settings/description"
    );
    assert_eq!(
        refused(&AtmosphereSettings::default()),
        "minecraft:atmosphere_settings/description"
    );
}

#[test]
fn an_unknown_member_named_like_a_known_one_is_refused() {
    let mut extra = UnknownMembers::default();
    extra.insert("texel_size".to_owned(), Value::from(4_i64));
    let shadows = ShadowSettings {
        extra,
        ..ShadowSettings::default()
    };
    assert_eq!(refused(&shadows), "minecraft:shadow_settings/texel_size");
    let mut extra = UnknownMembers::default();
    extra.insert("light_color".to_owned(), Value::from("red"));
    let mut lights = LocalLightSettings::default();
    lights.lights.insert(
        BlockId::parse("minecraft:torch"),
        LocalLight {
            extra,
            ..LocalLight::default()
        },
    );
    assert_eq!(
        refused(&lights),
        "minecraft:local_light_settings/minecraft:torch/light_color"
    );
}
