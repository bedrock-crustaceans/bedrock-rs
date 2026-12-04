//! Reading a shadow file: the vanilla file, the game's values for an empty payload, the
//! texel size and the shadow style.

use bedrock_addon_family_deferred_settings::{ShadowSettings, ShadowStyle};

use crate::common::*;

#[test]
fn the_vanilla_shadow_file_loads_clean() {
    let document = loads::<ShadowSettings>(&fixture("shadows/vanilla_global.json"));
    assert_eq!(document.shadow_style, Some(ShadowStyle::BlockyShadows));
    assert_eq!(document.texel_size, Some(16));
    assert!(document.diagnostics().is_empty());
}

#[test]
fn an_empty_shadow_payload_takes_the_game_s_values() {
    let document = loads::<ShadowSettings>(&shadows(""));
    assert_eq!((document.shadow_style, document.texel_size), (None, None));
    assert_eq!(document.shadow_style(), ShadowStyle::SoftShadows);
    assert_eq!(document.texel_size(), 16);
}

#[test]
fn a_texel_size_with_a_fraction_or_of_another_type_is_refused() {
    assert_eq!(
        one_error::<ShadowSettings>(&shadows(r#""texel_size": 16.5"#)),
        finding(
            "core/invalid_value",
            "minecraft:shadow_settings/texel_size",
            "invalid value"
        )
    );
    assert_eq!(
        one_error::<ShadowSettings>(&shadows(r#""texel_size": "16""#)),
        finding(
            "deferred_settings/must_be_number",
            "minecraft:shadow_settings/texel_size",
            NUMBER
        )
    );
    assert_eq!(
        one_error::<ShadowSettings>(&shadows(r#""texel_size": [16]"#)).0,
        "deferred_settings/must_be_number"
    );
}

/// A real token without a fraction is the integer. Whether the game reads it so is not known.
#[test]
fn a_texel_size_written_as_a_whole_real_is_the_integer() {
    assert_eq!(
        loads::<ShadowSettings>(&shadows(r#""texel_size": 32.0"#)).texel_size,
        Some(32)
    );
}

#[test]
fn an_unknown_shadow_style_is_an_enum_error() {
    for style in ["hard_shadows", "Soft_Shadows"] {
        assert_eq!(
            at(&[one_error::<ShadowSettings>(&shadows(&format!(
                r#""shadow_style": "{style}""#
            )))]),
            [(
                "core/invalid_enum_value",
                "minecraft:shadow_settings/shadow_style"
            )],
            "{style}"
        );
    }
}

#[test]
fn a_shadow_style_that_is_no_string_is_a_type_error() {
    assert_eq!(
        at(&[one_error::<ShadowSettings>(&shadows(
            r#""shadow_style": 1"#
        ))]),
        [(
            "core/invalid_type",
            "minecraft:shadow_settings/shadow_style"
        )]
    );
}

#[test]
fn every_failing_member_of_a_shadow_file_is_reported() {
    let d = rejects::<ShadowSettings>(&shadows(r#""shadow_style": "hard", "texel_size": 0"#));
    assert_eq!(
        at(&errors(&d)),
        [
            (
                "core/invalid_enum_value",
                "minecraft:shadow_settings/shadow_style"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:shadow_settings/texel_size"
            ),
        ]
    );
}

#[test]
fn a_null_member_reads_as_absent() {
    let document = loads::<ShadowSettings>(&shadows(r#""texel_size": null"#));
    assert_eq!(document.texel_size, None);
    assert!(document.diagnostics().is_empty());
}
