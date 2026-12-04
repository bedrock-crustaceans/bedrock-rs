//! The ranges of an atmosphere file's members, at both ends, in both structs.

use bedrock_addon_family_deferred_settings::AtmosphereSettings;

use crate::common::*;

#[test]
fn each_atmosphere_range_is_checked_at_both_ends() {
    let cases: [(&str, [&str; 2], [&str; 2]); 8] = [
        ("rayleigh_strength", ["50.5", "-0.1"], ["0", "50"]),
        ("sun_mie_strength", ["61", "-1"], ["0", "60"]),
        ("moon_mie_strength", ["20.5", "-1"], ["0", "20"]),
        ("sun_glare_shape", ["50.5", "-1"], ["0", "50"]),
        ("horizon_blend_stops/min", ["1.1", "-0.1"], ["0", "1"]),
        ("horizon_blend_stops/start", ["1.1", "-0.1"], ["0", "1"]),
        (
            "horizon_blend_stops/mie_start",
            ["1.3", "-0.1"],
            ["0", "1.2"],
        ),
        ("horizon_blend_stops/max", ["1.1", "-0.1"], ["0", "1"]),
    ];
    for (member, bad, good) in cases {
        let text = |value: &str| match member.strip_prefix("horizon_blend_stops/") {
            Some(stop) => atmosphere(
                "1.26.20",
                &format!(r#""horizon_blend_stops": {{"{stop}": {{"0.5": {value}}}}}"#),
            ),
            None => atmosphere("1.26.20", &format!(r#""{member}": {{"0.5": {value}}}"#)),
        };
        for value in bad {
            // The finding's context is the key.
            out_of_range(
                &one_error::<AtmosphereSettings>(&text(value)),
                &format!("{ATMOSPHERE}/{member}/0.5"),
            );
        }
        for value in good {
            let document = loads::<AtmosphereSettings>(&text(value));
            assert!(document.diagnostics().is_empty(), "{member} {value}");
        }
    }
    // The same at 1.21.40.
    out_of_range(
        &one_error::<AtmosphereSettings>(&atmosphere("1.21.40", r#""sun_mie_strength": 61"#)),
        "minecraft:atmosphere_settings/sun_mie_strength",
    );
}
