//! Reading a water file: the vanilla file, the game's values for the members left out, a
//! description without an identifier and members of the wrong type.

use bedrock_addon_family_deferred_settings::{DEFAULT_CAUSTICS_TEXTURE, WaterSettings};

use crate::common::*;

#[test]
fn the_vanilla_water_file_loads_clean_with_the_game_s_values() {
    let document = loads::<WaterSettings>(&fixture("water/vanilla_1_21_120.json"));
    assert_eq!(document.version().parsed_as, version(1, 21, 120));
    assert!(document.version().upgraded);
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
    assert_eq!(
        document.description.as_ref().unwrap().identifier.as_str(),
        "minecraft:default_water"
    );
    let caustics = document.caustics();
    assert_eq!(caustics.texture, None);
    assert_eq!(caustics.texture(), DEFAULT_CAUSTICS_TEXTURE);
    assert_eq!(DEFAULT_CAUSTICS_TEXTURE, "renderer/caustics");
    assert_eq!(caustics.power, Some(1.0));
    let waves = document.waves();
    assert_eq!(waves.direction_increment, None);
    assert_eq!(waves.direction_increment(), 80.0);
    assert_eq!(waves.pull, Some(0.38));
    assert_eq!(waves.octaves, Some(28));
    assert_eq!(document.biome_water_color_contribution(), 0.0);
}

#[test]
fn the_game_s_water_values_stand_in_for_absent_members() {
    let document = loads::<WaterSettings>(&water("1.26.20", ""));
    let particles = document.particle_concentrations();
    assert_eq!(
        (
            particles.chlorophyll(),
            particles.suspended_sediment(),
            particles.cdom()
        ),
        (0.5, 1.0, 0.5)
    );
    let waves = document.waves();
    assert!(!waves.enabled());
    assert_eq!(
        (
            waves.frequency(),
            waves.octaves(),
            waves.depth(),
            waves.speed(),
            waves.pull(),
            waves.mix()
        ),
        (1.0, 28, 1.0, 2.0, 0.38, 0.2)
    );
    assert_eq!(
        (
            waves.frequency_scaling(),
            waves.speed_scaling(),
            waves.direction_increment(),
            waves.shape()
        ),
        (1.2, 1.03, 80.0, 1.5)
    );
    let caustics = document.caustics();
    assert!(caustics.enabled());
    assert_eq!(
        (caustics.frame_length(), caustics.scale(), caustics.power()),
        (0.09, 0.5, 1.0)
    );
}

#[test]
fn a_water_description_without_an_identifier_is_refused() {
    for version in ["1.21.40", "1.21.80", "1.21.120", "1.26.0", "1.26.20"] {
        assert_eq!(
            at(&[one_error::<WaterSettings>(&doc(
                version,
                WATER,
                r#""description": {}"#
            ))]),
            [(
                "core/missing_required_field",
                "minecraft:water_settings/description/identifier"
            )],
            "{version}"
        );
    }
}

#[test]
fn a_ranged_water_member_takes_only_a_number() {
    assert_eq!(
        one_error::<WaterSettings>(&water("1.26.20", r#""waves": {"depth": "1"}"#)),
        finding(
            "deferred_settings/must_be_number",
            "minecraft:water_settings/waves/depth",
            "the input must be a number"
        )
    );
}

#[test]
fn a_water_member_of_the_wrong_type_is_a_type_error() {
    assert_eq!(
        at(&[one_error::<WaterSettings>(&water(
            "1.26.20",
            r#""waves": {"enabled": 1}"#
        ))]),
        [(
            "core/invalid_type",
            "minecraft:water_settings/waves/enabled"
        )]
    );
    assert_eq!(
        at(&[one_error::<WaterSettings>(&water(
            "1.26.20",
            r#""caustics": {"texture": 5}"#
        ))]),
        [(
            "core/invalid_type",
            "minecraft:water_settings/caustics/texture"
        )]
    );
}
