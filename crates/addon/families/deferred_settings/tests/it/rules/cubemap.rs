//! The ranges of a cubemap file's members, at both ends and per keyframe, and a number beyond
//! `f32`.

use bedrock_addon_family_deferred_settings::CubemapSettings;

use crate::common::*;

#[test]
fn each_cubemap_range_includes_both_ends() {
    let lighting = |members: &str| cubemap(&named("t:c", &format!(r#""lighting": {{{members}}}"#)));
    for (member, bad, good) in [
        ("sky_light_contribution", ["1.5", "-0.1"], ["0", "1"]),
        (
            "directional_light_contribution",
            ["1.01", "-1"],
            ["0.0", "1.0"],
        ),
        (
            "ambient_light_illuminance",
            ["100001", "-0.5"],
            ["0", "100000"],
        ),
    ] {
        for value in bad {
            out_of_range(
                &one_error::<CubemapSettings>(&lighting(&format!(r#""{member}": {value}"#))),
                &format!("{CUBEMAP}/lighting/{member}"),
            );
        }
        for value in good {
            let document = loads::<CubemapSettings>(&lighting(&format!(r#""{member}": {value}"#)));
            assert!(document.diagnostics().is_empty(), "{member} {value}");
        }
    }
    // The range applies to each keyframe value; the finding names the key.
    out_of_range(
        &one_error::<CubemapSettings>(&lighting(
            r#""ambient_light_illuminance": {"0.0": 5, "0.5": 100001}"#,
        )),
        &format!("{CUBEMAP}/lighting/ambient_light_illuminance/0.5"),
    );
}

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
