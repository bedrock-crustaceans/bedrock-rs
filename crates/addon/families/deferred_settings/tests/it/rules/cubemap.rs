//! The ranges of a cubemap file's members, at both ends and per keyframe, and a number beyond
//! `f32`.

use bedrock_addon_family_deferred_settings::CubemapSettings;

use crate::common::*;

#[test]
fn a_number_beyond_f32_is_outside_every_range() {
    const AT: &str = "minecraft:cubemap_settings/lighting/ambient_light_illuminance";
    for value in ["1e39", "-1e39", "1e999"] {
        let found = one_error::<CubemapSettings>(&illuminance(value));
        assert_eq!(
            (found.0, found.1.as_str()),
            ("core/outside_accepted_range", AT),
            "{value}"
        );
    }
}
