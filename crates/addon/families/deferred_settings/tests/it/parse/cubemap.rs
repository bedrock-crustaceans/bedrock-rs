//! Reading a cubemap file: the documentation's example, the game's values for the members
//! left out, a cubemap without a name, unknown members and the scattering flags.

use bedrock_addon_family_deferred_settings::{CubemapSettings, Keyframe, Keyframes};

use crate::common::*;

#[test]
fn the_cubemap_documentation_example_loads_clean_with_the_game_s_values() {
    let document = loads::<CubemapSettings>(CUBEMAP_EXAMPLE);
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
    assert_eq!(
        document.description.as_ref().unwrap().identifier.as_str(),
        "my_pack:default_cubemap"
    );
    let written = document.lighting.clone().unwrap();
    assert_eq!(written.sky_light_contribution, Some(1.0));
    assert_eq!(written.affected_by_volumetric_scattering, Some(true));
    // A file that sets nothing resolves to the same values.
    let bare = loads::<CubemapSettings>(&cubemap(&named("t:c", r#""lighting": {}"#)));
    let lighting = bare.lighting.clone().unwrap();
    assert_eq!(
        written.ambient_light_illuminance(),
        lighting.ambient_light_illuminance()
    );
    assert_eq!(
        written.sky_light_contribution(),
        lighting.sky_light_contribution()
    );
    assert_eq!(
        written.directional_light_contribution(),
        lighting.directional_light_contribution()
    );
    assert_eq!(
        written.affected_by_atmospheric_scattering(),
        lighting.affected_by_atmospheric_scattering()
    );
    assert_eq!(
        written.affected_by_volumetric_scattering(),
        lighting.affected_by_volumetric_scattering()
    );
}

#[test]
fn an_empty_cubemap_lighting_takes_the_game_s_values() {
    let bare = loads::<CubemapSettings>(&cubemap(&named("t:c", r#""lighting": {}"#)));
    let lighting = bare.lighting.clone().unwrap();
    assert_eq!(lighting.ambient_light_illuminance, None);
    assert_eq!(
        lighting.ambient_light_illuminance(),
        Keyframes::Keys(vec![
            Keyframe {
                time: 0.0,
                value: 5.625
            },
            Keyframe {
                time: 1.0,
                value: 5.625
            }
        ])
    );
    assert_eq!(lighting.sky_light_contribution(), 1.0);
    assert_eq!(lighting.directional_light_contribution(), 0.0);
    assert!(!lighting.affected_by_atmospheric_scattering());
    assert!(lighting.affected_by_volumetric_scattering());
}

#[test]
fn a_cubemap_without_description_loads_unnamed() {
    // The game keys the file by the empty identifier; we load it unnamed, with an information.
    let document = loads::<CubemapSettings>(&cubemap(r#""lighting": {}"#));
    assert!(document.description.is_none());
    assert_eq!(
        infos(document.diagnostics()),
        [finding(
            "core/missing_identifier",
            CUBEMAP,
            "no usable identifier"
        )]
    );
}

#[test]
fn a_cubemap_description_without_an_identifier_is_refused() {
    assert_eq!(
        at(&[one_error::<CubemapSettings>(&cubemap(
            r#""description": {}"#
        ))]),
        [(
            "core/missing_required_field",
            "minecraft:cubemap_settings/description/identifier"
        )]
    );
}

#[test]
fn a_cubemap_identifier_that_is_no_string_is_a_type_error() {
    assert_eq!(
        at(&[one_error::<CubemapSettings>(&cubemap(
            r#""description": {"identifier": 5}"#
        ))]),
        [(
            "core/invalid_type",
            "minecraft:cubemap_settings/description/identifier"
        )]
    );
}

#[test]
fn unknown_cubemap_members_are_reported_at_their_level() {
    let document = loads::<CubemapSettings>(&cubemap_with_unknown_members());
    assert_eq!(
        at(&infos(document.diagnostics())),
        [
            (
                "core/unrecognized_field",
                "minecraft:cubemap_settings/description/author"
            ),
            (
                "core/unrecognized_field",
                "minecraft:cubemap_settings/lighting/glow"
            ),
            (
                "core/unrecognized_field",
                "minecraft:cubemap_settings/other"
            ),
        ]
    );
}

#[test]
fn the_two_scattering_flags_are_read_either_way() {
    for (atmospheric, volumetric) in SCATTERING_FLAGS {
        let document = loads::<CubemapSettings>(&scattering(atmospheric, volumetric));
        let lighting = document.lighting.clone().unwrap();
        assert_eq!(
            lighting.affected_by_atmospheric_scattering,
            Some(atmospheric)
        );
        assert_eq!(lighting.affected_by_volumetric_scattering, Some(volumetric));
        assert_eq!(lighting.affected_by_atmospheric_scattering(), atmospheric);
        assert_eq!(lighting.affected_by_volumetric_scattering(), volumetric);
    }
}

#[test]
fn a_scattering_flag_that_is_no_bool_is_a_type_error() {
    assert_eq!(
        at(&[one_error::<CubemapSettings>(&cubemap(
            r#""lighting": {"affected_by_atmospheric_scattering": "true"}"#
        ))]),
        [(
            "core/invalid_type",
            "minecraft:cubemap_settings/lighting/affected_by_atmospheric_scattering"
        )]
    );
}
