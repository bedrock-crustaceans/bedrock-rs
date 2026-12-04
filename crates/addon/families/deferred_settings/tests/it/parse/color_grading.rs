//! Reading a colour-grading file: the vanilla file, the tone-mapping operators and temperature
//! types, an optional description and the game's values for the members left out.

use bedrock_addon_family_deferred_settings::{
    ColorGradingSettings, TemperatureType, ToneMappingOperator, Vec3,
};

use crate::common::*;

#[test]
fn the_vanilla_colour_grading_file_loads_clean_without_an_upgrade() {
    let document = loads::<ColorGradingSettings>(&fixture("color_grading/vanilla_1_21_90.json"));
    assert!(!document.version().upgraded);
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
    let grading = document.color_grading.clone().unwrap();
    assert_eq!(
        grading.midtones.clone().unwrap().contrast,
        Some(Vec3::splat(1.15))
    );
    let temperature = grading.temperature.unwrap();
    assert_eq!(temperature.enabled, Some(true));
    assert_eq!(temperature.kind, Some(TemperatureType::ColorTemperature));
    assert_eq!(
        document.tone_mapping.clone().unwrap().operator,
        Some(ToneMappingOperator::Generic)
    );
}

#[test]
fn an_unknown_operator_or_temperature_type_is_an_enum_error() {
    assert_eq!(
        at(&[one_error::<ColorGradingSettings>(&grading(
            "1.21.90",
            r#""tone_mapping": {"operator": "filmic"}"#
        ))]),
        [(
            "core/invalid_enum_value",
            "minecraft:color_grading_settings/tone_mapping/operator"
        )]
    );
    assert_eq!(
        at(&[one_error::<ColorGradingSettings>(&tones(
            "temperature",
            r#""type": "kelvin""#
        ))]),
        [(
            "core/invalid_enum_value",
            "minecraft:color_grading_settings/color_grading/temperature/type"
        )]
    );
}

#[test]
fn every_tone_mapping_operator_is_read() {
    for (name, operator) in OPERATORS {
        let document = loads::<ColorGradingSettings>(&operator_text(name));
        assert_eq!(
            document.tone_mapping.clone().unwrap().operator,
            Some(operator)
        );
    }
}

#[test]
fn every_temperature_type_is_read() {
    for (name, kind) in TEMPERATURE_TYPES {
        let document = loads::<ColorGradingSettings>(&temperature_type_text(name));
        assert_eq!(
            document
                .color_grading
                .clone()
                .unwrap()
                .temperature
                .unwrap()
                .kind,
            Some(kind)
        );
    }
}

#[test]
fn a_grading_description_and_its_identifier_are_optional() {
    // The game keys such a file by the empty identifier; we load it unnamed, with an information.
    for members in ["", r#""description": {}"#] {
        for version in ["1.21.40", "1.21.90"] {
            let text = doc(version, GRADING, members);
            let document = loads::<ColorGradingSettings>(&text);
            assert_eq!(
                infos(document.diagnostics()),
                [finding(
                    "core/missing_identifier",
                    GRADING,
                    "no usable identifier"
                )],
                "{version} {members}"
            );
            assert!(errors(document.diagnostics()).is_empty());
        }
    }
}

#[test]
fn the_game_s_grading_values_stand_in_for_absent_members() {
    let document = loads::<ColorGradingSettings>(&grading("1.21.90", r#""color_grading": {}"#));
    let grading = document.color_grading.clone().unwrap();
    let midtones = grading.midtones.clone().unwrap_or_default();
    assert_eq!(midtones.contrast(), Vec3::splat(1.0));
    assert_eq!(midtones.gain(), Vec3::splat(1.0));
    assert_eq!(midtones.gamma(), Vec3::splat(2.2));
    assert_eq!(midtones.offset(), Vec3::splat(0.0));
    assert_eq!(midtones.saturation(), Vec3::splat(1.0));
    let highlights = grading.highlights.clone().unwrap_or_default();
    assert!(!highlights.enabled());
    assert_eq!(highlights.highlights_min(), 1.0);
    assert_eq!(highlights.gamma(), Vec3::splat(2.2));
    let shadows = grading.shadows.clone().unwrap_or_default();
    assert!(!shadows.enabled());
    assert_eq!(shadows.shadows_max(), 1.0);
    let temperature = grading.temperature.clone().unwrap_or_default();
    assert!(!temperature.enabled());
    assert_eq!(temperature.temperature(), 6500.0);
    assert_eq!(temperature.kind(), TemperatureType::WhiteBalance);
    assert_eq!(
        document.tone_mapping.clone().unwrap_or_default().operator(),
        ToneMappingOperator::Reinhard
    );
}
