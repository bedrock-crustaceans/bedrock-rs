//! Writing back: a document read from a file, or a value built in code, is written as text
//! this loader reads back to an equal value and rewrites identically, in the shape it was
//! authored in where the value keeps it.

use bedrock_addon_core::document::{Content, Document, JsonDocument};
use bedrock_addon_core::id::{
    AtmosphereSettingsId, BlockId, ColorGradingSettingsId, CubemapSettingsId, LightingSettingsId,
    WaterSettingsId,
};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_deferred_settings::{
    AmbientLight, AtmosphereSettings, ColorGradingSettings, CubemapSettings, DirectionalLights,
    Emissive, Flash, Keyframe, Keyframes, LightType, LightingSettings, LocalLight,
    LocalLightSettings, Mer, OrbitalLight, OrbitalLights, PbrFallback, PbrFallbackSettings,
    PbrValue, Rgb8, ShadowSettings, Sky, WaterSettings,
};
use bedrock_addon_json::{UnknownMembers, Value};

use crate::common::*;

// ---- documents read from a file ----------------------------------------------------------

#[test]
fn each_upgraded_fixture_is_written_in_the_newest_shape_and_reads_back() {
    for name in [
        "lighting/rgba_to_rgb_from_1_21_40",
        "lighting/sky_inserted_from_1_21_60",
        "lighting/nether_from_1_21_70",
        "lighting/global_from_1_21_80",
        "lighting/no_ambient_from_1_21_80",
    ] {
        round_trip(loads::<LightingSettings>(&fixture(&format!("{name}.before.json"))).value());
    }
    round_trip(
        loads::<WaterSettings>(&fixture("water/from_1_21_40_to_latest.before.json")).value(),
    );
    round_trip(
        loads::<ColorGradingSettings>(&fixture(
            "color_grading/temperature_inserted_from_1_21_40.before.json",
        ))
        .value(),
    );
}

#[test]
fn the_game_s_files_round_trip() {
    round_trip(loads::<ShadowSettings>(&fixture("shadows/vanilla_global.json")).value());
    round_trip(loads::<PbrFallbackSettings>(&fixture("pbr_fallback/vanilla_global.json")).value());
    round_trip(
        loads::<LocalLightSettings>(&fixture("local_lighting/vanilla_technical_preview.json"))
            .value(),
    );
    round_trip(loads::<WaterSettings>(&fixture("water/vanilla_1_21_120.json")).value());
    round_trip(loads::<AtmosphereSettings>(&fixture("atmosphere/vanilla_default.json")).value());
    round_trip(
        loads::<ColorGradingSettings>(&fixture("color_grading/vanilla_1_21_90.json")).value(),
    );
}

#[test]
fn the_ice_caves_files_round_trip() {
    round_trip(loads::<LightingSettings>(&fixture("ice_caves/lighting.json")).value());
    round_trip(loads::<AtmosphereSettings>(&fixture("ice_caves/atmospherics.json")).value());
    round_trip(loads::<ColorGradingSettings>(&fixture("ice_caves/color_grading.json")).value());
}

#[test]
fn the_documentation_examples_round_trip() {
    round_trip(loads::<CubemapSettings>(CUBEMAP_EXAMPLE).value());
    round_trip(loads::<LocalLightSettings>(&local_light_example()).value());
}

/// `text` read as `T` is written as the same JSON value.
#[track_caller]
fn written_as_authored<T: Content + std::fmt::Debug>(text: &str) {
    let document: Document<T> = loads::<T>(text);
    assert_eq!(json(&document.to_json().unwrap()), json(text));
}

/// `text` read as `T` is written as the same JSON value, which reads back without a finding
/// and rewrites identically.
#[track_caller]
fn round_trips_as_authored<T: Content + std::fmt::Debug + PartialEq>(text: &str) {
    let document: Document<T> = loads::<T>(text);
    assert_eq!(json(&round_trip(document.value())), json(text));
}

#[test]
fn an_empty_shadow_payload_writes_no_member_back() {
    round_trips_as_authored::<ShadowSettings>(&shadows(""));
}

#[test]
fn a_shadow_style_is_written_back_as_authored() {
    let text = shadows(r#""shadow_style": "soft_shadows""#);
    assert_eq!(
        loads::<ShadowSettings>(&text).shadow_style,
        Some(bedrock_addon_family_deferred_settings::ShadowStyle::SoftShadows)
    );
    round_trips_as_authored::<ShadowSettings>(&text);
}

#[test]
fn the_three_value_pbr_form_is_written_back_as_authored() {
    round_trips_as_authored::<PbrFallbackSettings>(&pbr_three_values());
}

#[test]
fn an_empty_pbr_kind_is_written_back_empty() {
    round_trips_as_authored::<PbrFallbackSettings>(&pbr(r#""blocks": {}"#));
}

#[test]
fn a_pbr_kind_left_out_is_not_written() {
    round_trips_as_authored::<PbrFallbackSettings>(&pbr_items_alone());
}

#[test]
fn the_eight_digit_hex_pbr_form_round_trips() {
    round_trip(loads::<PbrFallbackSettings>(&pbr_hex_forms()).value());
}

#[test]
fn an_empty_cubemap_lighting_is_written_back_empty() {
    round_trips_as_authored::<CubemapSettings>(&cubemap(&named("t:c", r#""lighting": {}"#)));
}

#[test]
fn the_two_scattering_flags_are_written_back_either_way() {
    for (atmospheric, volumetric) in SCATTERING_FLAGS {
        round_trips_as_authored::<CubemapSettings>(&scattering(atmospheric, volumetric));
    }
}

#[test]
fn local_lights_without_colour_or_type_are_written_back_as_authored() {
    round_trips_as_authored::<LocalLightSettings>(&local_lights_without_colour());
}

#[test]
fn every_tone_mapping_operator_is_written_back_as_authored() {
    for (name, _) in OPERATORS {
        round_trips_as_authored::<ColorGradingSettings>(&operator_text(name));
    }
}

#[test]
fn every_temperature_type_is_written_back_as_authored() {
    for (name, _) in TEMPERATURE_TYPES {
        round_trips_as_authored::<ColorGradingSettings>(&temperature_type_text(name));
    }
}

#[test]
fn keyframed_ambient_round_trips() {
    round_trip(loads::<LightingSettings>(&lighting("1.26.0", KEYFRAMED_AMBIENT)).value());
}

#[test]
fn single_atmosphere_values_round_trip() {
    round_trip(loads::<AtmosphereSettings>(&atmosphere("1.26.20", SINGLE_VALUES)).value());
}

#[test]
fn a_single_keyframe_value_is_written_back_as_authored() {
    round_trips_as_authored::<CubemapSettings>(&illuminance("7.5"));
}

#[test]
fn keys_of_minus_zero_and_zero_round_trip() {
    round_trip(&loads::<CubemapSettings>(&illuminance(r#"{"0.0": 1, "-0": 2}"#)).into_value());
}

#[test]
fn a_dropped_keyframe_key_is_not_written_back() {
    let text = illuminance(r#"{"0.0": 10, "1.5": 20, "-0.1": 7, "nan": 3, "inf": 4, "1.0": 30}"#);
    assert_eq!(
        json(&loads::<CubemapSettings>(&text).to_json().unwrap()),
        json(&illuminance(r#"{"0.0": 10.0, "1.0": 30.0}"#))
    );
}

#[test]
fn keyframes_of_one_time_written_once_round_trip() {
    let document = loads::<CubemapSettings>(&illuminance(
        r#"{"0.5": 1, "0.25": 9, "0.50": 2, "0.5x": 3}"#,
    ));
    round_trip(&loads::<CubemapSettings>(&document.to_json().unwrap()).into_value());
}

#[test]
fn two_thousand_keyframes_are_written_back() {
    let document = loads::<CubemapSettings>(&two_thousand_keyframes());
    let written = document.to_json().unwrap();
    assert_eq!(loads::<CubemapSettings>(&written).value(), document.value());
}

#[test]
fn an_unbounded_number_beyond_f32_round_trips_as_the_largest_finite_float() {
    for value in ["1e39", "-1e39", "1e999"] {
        round_trip(loads::<LightingSettings>(&flash(value)).value());
    }
}

#[test]
fn three_numbers_are_written_back_as_an_array() {
    let document = loads::<ColorGradingSettings>(&contrast(r#"{"z": 3}"#));
    assert_eq!(
        json(&document.to_json().unwrap()),
        json(&contrast("[0.0, 0.0, 3.0]"))
    );
}

#[test]
fn an_unknown_member_is_written_back() {
    let text = doc(
        "1.21.80",
        SHADOWS,
        r#""shadow_style": "soft_shadows", "mystery": {"a": [1, 2]}, "extra": 3"#,
    );
    assert_eq!(
        json(&loads::<ShadowSettings>(&text).to_json().unwrap()),
        json(&text)
    );
}

#[test]
fn unknown_members_are_written_back_at_their_level() {
    let text = cubemap_with_unknown_members();
    let document = loads::<CubemapSettings>(&text);
    let written = document.to_json().unwrap();
    assert_eq!(json(&written), json(&text));
    // Written again from the re-read value: the same text.
    let again = loads::<CubemapSettings>(&written);
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn the_unknown_members_of_a_local_light_are_written_back() {
    let text = local_light_with_radius();
    assert_eq!(
        json(&loads::<LocalLightSettings>(&text).to_json().unwrap()),
        json(&text)
    );
}

#[test]
fn two_thousand_local_lights_are_written_back() {
    let document = loads::<LocalLightSettings>(&two_thousand_local_lights());
    let written = document.to_json().unwrap();
    assert_eq!(
        loads::<LocalLightSettings>(&written).value(),
        document.value()
    );
}

#[test]
fn an_empty_identifier_is_written_back() {
    written_as_authored::<CubemapSettings>(&cubemap(&named("", r#""lighting": {}"#)));
}

#[test]
fn an_unknown_number_beyond_a_double_is_written_as_the_largest_finite_one() {
    let key = "minecraft:shadow_settings";
    let document = loads::<ShadowSettings>(&doc("1.21.80", SHADOWS, BEYOND_A_DOUBLE));
    // The document is written, and what is written reads back equal without a replacement.
    let written = document.to_json().unwrap();
    let again = loads::<ShadowSettings>(&written);
    assert_eq!(again.value(), document.value());
    assert_eq!(
        at(&infos(again.diagnostics())),
        [
            ("core/unrecognized_field", format!("{key}/zz").as_str()),
            ("core/unrecognized_field", format!("{key}/yy").as_str()),
            ("core/unrecognized_field", format!("{key}/ok").as_str()),
        ]
    );
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn the_game_s_lighting_values_are_not_written_back() {
    written_as_authored::<LightingSettings>(&lighting("1.26.0", ""));
}

#[test]
fn the_game_s_water_values_are_not_written_back() {
    written_as_authored::<WaterSettings>(&water("1.26.20", ""));
}

#[test]
fn only_the_atmosphere_member_written_is_written_back() {
    let text = atmosphere("1.26.20", r#""sky_zenith_color": [9, 9, 9]"#);
    assert_eq!(
        json(&loads::<AtmosphereSettings>(&text).to_json().unwrap()),
        json(&text)
    );
}

#[test]
fn a_grading_description_without_an_identifier_is_written_back_as_it_was() {
    // No identifier is invented.
    let text = doc("1.21.90", GRADING, r#""description": {}"#);
    assert_eq!(
        json(&loads::<ColorGradingSettings>(&text).to_json().unwrap()),
        json(&text)
    );
}

#[test]
fn flash_below_1_21_80_is_not_written_back() {
    let document = loads::<LightingSettings>(&lighting("1.21.70", FLASH_AT_1_21_70));
    // The member a newer struct declares is gone; the other unknown member stays.
    let written = document.to_json().unwrap();
    assert!(!written.contains("flash"), "{written}");
    assert!(written.contains("\"note\""), "{written}");
    // The unknown member is reported again on the re-read; the value and the text are the
    // same.
    let again = loads::<LightingSettings>(&written);
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().unwrap(), written);
    assert_eq!(
        at(&infos(again.diagnostics())),
        [(
            "core/unrecognized_field",
            "minecraft:lighting_settings/directional_lights/note"
        )]
    );
}

#[test]
fn a_lighting_member_of_a_newer_struct_is_not_written_back() {
    for (version, members, _, _) in NEWER_LIGHTING_MEMBERS {
        let document = loads::<LightingSettings>(&lighting(version, members));
        round_trip(&loads::<LightingSettings>(&document.to_json().unwrap()).into_value());
    }
}

#[test]
fn a_water_member_of_a_newer_struct_is_not_written_back() {
    for (version, members, _, _) in NEWER_WATER_MEMBERS {
        let document = loads::<WaterSettings>(&water(version, members));
        round_trip(&loads::<WaterSettings>(&document.to_json().unwrap()).into_value());
    }
}

#[test]
fn a_grading_temperature_at_1_21_40_is_not_written_back() {
    let document = loads::<ColorGradingSettings>(&grading("1.21.40", TEMPERATURE_AT_1_21_40));
    round_trip(&loads::<ColorGradingSettings>(&document.to_json().unwrap()).into_value());
}

// ---- the older structs, as read ------------------------------------------------------------

#[test]
fn every_lighting_struct_writes_what_it_read() {
    for (version, members) in [
        (
            "1.21.40",
            r#""directional_lights": {"sun": {"illuminance": 5.0, "color": [1, 2, 3, 4]}, "orbital_offset_degrees": 10.0}, "emissive": {"desaturation": 0.5}, "ambient": {"color": [1, 2, 3], "illuminance": 1.0}"#,
        ),
        (
            "1.21.60",
            r#""directional_lights": {"moon": {"illuminance": {"0.5": 5.0}, "color": [1, 2, 3]}}"#,
        ),
        (
            "1.21.70",
            r#""directional_lights": {"sun": {"color": {"0.0": [1, 2, 3]}}}, "sky": {"intensity": 0.5}"#,
        ),
        (
            "1.21.80",
            r#""directional_lights": {"orbital": {"sun": {"illuminance": 5.0}}, "flash": {"illuminance": 3.0, "color": [1, 2, 3]}}, "ambient": {"color": [1, 2, 3], "illuminance": 1.0}, "sky": {"intensity": 0.5}"#,
        ),
        (
            "1.26.0",
            r#""ambient": {"color": {"0.0": [1, 2, 3]}, "illuminance": 1.0}, "sky": {"intensity": {"0.5": 0.5}}"#,
        ),
    ] {
        let text = lighting(version, members);
        let document = LightingSettings::parse_as_written(
            &PackPath::from_static("lighting/x.json"),
            text.as_bytes(),
            &LoadContext::detached(),
        )
        .unwrap();
        assert!(document.diagnostics().is_empty(), "{version}");
        assert_eq!(json(&document.to_json().unwrap()), json(&text), "{version}");
    }
}

#[test]
fn the_1_21_40_lighting_struct_writes_the_alpha_back() {
    let text = lighting(
        "1.21.40",
        r#""directional_lights": {"sun": {"color": {"0.0": [1, 2, 3, 4], "0.5": [5, 6, 7, 8]}}}"#,
    );
    assert_eq!(
        json(&lighting_as_written(&text).to_json().unwrap()),
        json(&text)
    );
}

#[test]
fn every_water_struct_writes_what_it_read() {
    for (version, members) in water_of_every_struct() {
        let text = water(version, &members);
        let document = WaterSettings::parse_as_written(
            &PackPath::from_static("water/x.json"),
            text.as_bytes(),
            &LoadContext::detached(),
        )
        .unwrap();
        assert!(document.diagnostics().is_empty(), "{version}");
        assert_eq!(json(&document.to_json().unwrap()), json(&text), "{version}");
    }
}

#[test]
fn the_1_21_40_atmosphere_struct_writes_what_it_read() {
    let text = atmosphere_1_21_40();
    let document = AtmosphereSettings::parse_as_written(
        &PackPath::from_static("atmospherics/x.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap();
    assert!(matches!(
        document.value(),
        bedrock_addon_family_deferred_settings::history::atmosphere::AtmosphereHistory::V1_21_40(_)
    ));
    assert_eq!(json(&document.to_json().unwrap()), json(&text));
}

#[test]
fn the_1_21_40_grading_struct_writes_what_it_read() {
    let text = grading_1_21_40();
    let document = ColorGradingSettings::parse_as_written(
        &PackPath::from_static("color_grading/x.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap();
    assert!(matches!(
        document.value(),
        bedrock_addon_family_deferred_settings::history::color_grading::ColorGradingHistory::V1_21_40(_)
    ));
    assert_eq!(json(&document.to_json().unwrap()), json(&text));
}

// ---- values built in code ------------------------------------------------------------------

#[test]
fn the_constructors_write_documents_that_read_back() {
    round_trip(&LightingSettings::new(LightingSettingsId::parse("t:l")));
    round_trip(&WaterSettings::new(WaterSettingsId::parse("t:w")));
    round_trip(&AtmosphereSettings::new(AtmosphereSettingsId::parse("t:a")));
    round_trip(&ColorGradingSettings::new(ColorGradingSettingsId::parse(
        "t:g",
    )));
    round_trip(&CubemapSettings::new(CubemapSettingsId::parse("t:c")));
    round_trip(&ShadowSettings::default());
    round_trip(&PbrFallbackSettings::default());
    round_trip(&LocalLightSettings::default());
}

#[test]
fn a_new_water_value_is_written_at_the_newest_version_with_its_identifier_alone() {
    assert_eq!(
        json(
            &WaterSettings::new(WaterSettingsId::parse("t:w"))
                .to_json()
                .unwrap()
        ),
        json(&doc("1.26.20", WATER, &named("t:w", "")))
    );
}

#[test]
fn a_full_lighting_value_round_trips() {
    let frames = |values: &[(f32, f32)]| {
        Keyframes::Keys(
            values
                .iter()
                .map(|&(time, value)| Keyframe { time, value })
                .collect(),
        )
    };
    let lighting = LightingSettings {
        directional_lights: Some(DirectionalLights {
            orbital: Some(OrbitalLights {
                sun: Some(OrbitalLight {
                    illuminance: Some(frames(&[(0.0, 110_000.0), (0.5, 0.0), (1.0, 0.25)])),
                    color: Some(Keyframes::Single(Rgb8::new(1, 2, 3))),
                    extra: UnknownMembers::default(),
                }),
                moon: Some(OrbitalLight::default()),
                orbital_offset_degrees: Some(Keyframes::Single(359.99)),
                extra: UnknownMembers::default(),
            }),
            flash: Some(Flash {
                color: Some(Rgb8::WHITE),
                illuminance: Some(-3.5),
                extra: UnknownMembers::default(),
            }),
            extra: UnknownMembers::default(),
        }),
        emissive: Some(Emissive {
            desaturation: Some(1.0),
            extra: UnknownMembers::default(),
        }),
        ambient: Some(AmbientLight::default()),
        sky: Some(Sky {
            intensity: Some(frames(&[(0.25, 0.1), (0.75, 1.0)])),
            extra: UnknownMembers::default(),
        }),
        ..LightingSettings::new(LightingSettingsId::parse("t:l"))
    };
    let written = round_trip(&lighting);
    // Numbers are written as the shortest text that reads back to the same `f32`.
    assert!(written.contains("359.99"), "{written}");
    assert!(!written.contains("359.989"), "{written}");
    assert!(written.contains("0.02"), "{written}");
    assert!(!written.contains("0.0199"), "{written}");
}

#[test]
fn unsorted_keyframes_are_written_and_read_back_sorted() {
    let frame = |time: f32| Keyframe { time, value: 1.0 };
    // Both ends of the day are written; unsorted keyframes read back sorted.
    let written = CubemapSettings {
        lighting: Some(bedrock_addon_family_deferred_settings::CubemapLighting {
            ambient_light_illuminance: Some(Keyframes::Keys(vec![frame(1.0), frame(0.0)])),
            ..Default::default()
        }),
        ..CubemapSettings::new(CubemapSettingsId::parse("t:c"))
    }
    .to_json()
    .unwrap();
    let read = loads::<CubemapSettings>(&written);
    assert!(read.diagnostics().is_empty());
    assert_eq!(
        read.lighting.clone().unwrap().ambient_light_illuminance,
        Some(Keyframes::Keys(vec![frame(0.0), frame(1.0)]))
    );
}

/// `value` is written and reads back equal, with the one `MissingIdentifier` information
/// (ours).
#[track_caller]
fn round_trip_unnamed<T: Content + std::fmt::Debug + PartialEq>(value: &T) {
    let written = value.to_json().unwrap();
    let read = loads::<T>(&written);
    assert_eq!(read.value(), value);
    assert_eq!(at(&infos(read.diagnostics())).len(), 1);
    assert_eq!(read.to_json().unwrap(), written);
}

/// The three payloads whose newest format has an optional description are written without
/// one.
#[test]
fn a_value_without_an_optional_description_round_trips_unnamed() {
    round_trip_unnamed(&LightingSettings::default());
    round_trip_unnamed(&ColorGradingSettings::default());
    round_trip_unnamed(&CubemapSettings::default());
}

#[test]
fn an_unknown_member_is_written_after_the_known_ones() {
    let mut extra = UnknownMembers::default();
    extra.insert("note".to_owned(), Value::from("x"));
    let shadows = ShadowSettings {
        texel_size: Some(8),
        extra,
        ..ShadowSettings::default()
    };
    let written = shadows.to_json().unwrap();
    assert_eq!(
        json(&written),
        json(&doc("1.21.80", SHADOWS, r#""texel_size": 8, "note": "x""#))
    );
    assert_eq!(loads::<ShadowSettings>(&written).value(), &shadows);
}

#[test]
fn both_pbr_forms_built_by_hand_round_trip() {
    let pbr = PbrFallbackSettings {
        blocks: Some(PbrFallback {
            value: Some(PbrValue::Mer(Mer {
                metalness: 1,
                emissive: 2,
                roughness: 3,
            })),
            ..PbrFallback::default()
        }),
        items: Some(PbrFallback::default()),
        ..PbrFallbackSettings::default()
    };
    round_trip(&pbr);
}

#[test]
fn local_lights_built_by_hand_round_trip() {
    let mut lights = LocalLightSettings::default();
    lights.lights.insert(
        BlockId::parse("demo:lamp"),
        LocalLight {
            light_type: Some(LightType::PointLight),
            light_color: Some(Rgb8::new(1, 2, 3)),
            ..LocalLight::default()
        },
    );
    lights
        .lights
        .insert(BlockId::parse("demo:other"), LocalLight::default());
    assert_eq!(
        json(&round_trip(&lights)),
        json(&doc(
            "1.21.120",
            LOCAL,
            r#""demo:lamp": {"light_type": "point_light", "light_color": [1, 2, 3]}, "demo:other": {}"#
        ))
    );
}
