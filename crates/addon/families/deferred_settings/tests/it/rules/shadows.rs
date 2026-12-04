//! The range of a shadow file's texel size and the place of its finding.

use bedrock_addon_family_deferred_settings::ShadowSettings;

use crate::common::*;

#[test]
fn the_texel_size_is_an_integer_from_1_to_1024() {
    out_of_range(
        &one_error::<ShadowSettings>(&shadows(r#""texel_size": 0"#)),
        "minecraft:shadow_settings/texel_size",
    );
    out_of_range(
        &one_error::<ShadowSettings>(&shadows(r#""texel_size": 2048"#)),
        "minecraft:shadow_settings/texel_size",
    );
    out_of_range(
        &one_error::<ShadowSettings>(&shadows(r#""texel_size": 1025"#)),
        "minecraft:shadow_settings/texel_size",
    );
    out_of_range(
        &one_error::<ShadowSettings>(&shadows(r#""texel_size": -1"#)),
        "minecraft:shadow_settings/texel_size",
    );
    assert_eq!(
        loads::<ShadowSettings>(&shadows(r#""texel_size": 1"#)).texel_size,
        Some(1)
    );
    assert_eq!(
        loads::<ShadowSettings>(&shadows(r#""texel_size": 1024"#)).texel_size,
        Some(1024)
    );
}

#[test]
fn a_range_finding_has_the_place_of_its_own_value() {
    let text = shadows(r#""shadow_style": "soft_shadows", "texel_size": 4096"#);
    let d = rejects::<ShadowSettings>(&text);
    let span = d.iter().next().unwrap().location.span.expect("a span");
    let (start, end) = (span.offset as usize, (span.offset + span.len) as usize);
    assert_eq!(&text[start..end], "4096");
}
