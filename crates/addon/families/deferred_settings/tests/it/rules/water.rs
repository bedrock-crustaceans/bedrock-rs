//! The ranges of a water file's members, at both ends, and the range of `sampleWidth` while
//! a struct has it.

use bedrock_addon_family_deferred_settings::WaterSettings;

use crate::common::*;

#[test]
fn one_water_file_reports_each_of_its_range_violations() {
    let d = rejects::<WaterSettings>(&water(
        "1.26.20",
        r#""waves": {"octaves": 31, "pull": -1.5}, "caustics": {"frame_length": 0, "power": 7},
           "particle_concentrations": {"cdom": 16}"#,
    ));
    let found = errors(&d);
    assert_eq!(
        at(&found),
        [
            (
                "core/outside_accepted_range",
                "minecraft:water_settings/particle_concentrations/cdom"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:water_settings/caustics/frame_length"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:water_settings/caustics/power"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:water_settings/waves/octaves"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:water_settings/waves/pull"
            ),
        ]
    );
    for (_, _, text) in &found {
        assert!(
            text.starts_with("the input is outside of the accepted range"),
            "{text}"
        );
    }
}

#[test]
fn each_water_range_is_checked_at_both_ends() {
    let cases: [(&str, &str, [&str; 2], [&str; 2]); 20] = [
        (
            "particle_concentrations",
            "chlorophyll",
            ["-0.1", "10.5"],
            ["0", "10"],
        ),
        (
            "particle_concentrations",
            "suspended_sediment",
            ["-1", "301"],
            ["0", "300"],
        ),
        (
            "particle_concentrations",
            "cdom",
            ["-1", "15.5"],
            ["0", "15"],
        ),
        ("waves", "frequency", ["0.009", "3.5"], ["0.01", "3"]),
        ("waves", "octaves", ["0", "31"], ["1", "30"]),
        ("waves", "depth", ["-0.1", "3.1"], ["0", "3"]),
        ("waves", "speed", ["0.009", "10.5"], ["0.01", "10"]),
        ("waves", "pull", ["-1.1", "1.1"], ["-1", "1"]),
        ("waves", "mix", ["-0.1", "1.1"], ["0", "1"]),
        ("waves", "frequency_scaling", ["-0.1", "2.1"], ["0", "2"]),
        ("waves", "speed_scaling", ["-0.1", "2.1"], ["0", "2"]),
        ("waves", "direction_increment", ["-1", "361"], ["0", "360"]),
        ("waves", "shape", ["0.9", "10.1"], ["1", "10"]),
        ("caustics", "frame_length", ["0.009", "5.1"], ["0.01", "5"]),
        ("caustics", "scale", ["0.09", "5.1"], ["0.1", "5"]),
        ("caustics", "power", ["0.9", "6.1"], ["1", "6"]),
        (
            "",
            "biome_water_color_contribution",
            ["-0.1", "1.1"],
            ["0", "1"],
        ),
        ("waves", "octaves", ["1.5", "30.5"], ["1.0", "30.0"]),
        ("waves", "mix", ["1e39", "-1e39"], ["0.5", "0.25"]),
        ("caustics", "power", ["100", "-100"], ["2", "3"]),
    ];
    for (group, member, bad, good) in cases {
        let text = |value: &str| {
            if group.is_empty() {
                water("1.26.20", &format!(r#""{member}": {value}"#))
            } else {
                water("1.26.20", &format!(r#""{group}": {{"{member}": {value}}}"#))
            }
        };
        let path = if group.is_empty() {
            format!("{WATER}/{member}")
        } else {
            format!("{WATER}/{group}/{member}")
        };
        for value in bad {
            let found = one_error::<WaterSettings>(&text(value));
            // A fraction where the member is an integer is the plain invalid value.
            let code = if member == "octaves" && value.contains('.') {
                "core/invalid_value"
            } else {
                "core/outside_accepted_range"
            };
            assert_eq!(
                (found.0, found.1.as_str()),
                (code, path.as_str()),
                "{member} {value}"
            );
        }
        for value in good {
            let document = loads::<WaterSettings>(&text(value));
            assert!(document.diagnostics().is_empty(), "{member} {value}");
        }
    }
}

#[test]
fn the_water_sample_width_has_its_own_range() {
    for value in ["0.009", "1.1"] {
        out_of_range(
            &one_error::<WaterSettings>(&water(
                "1.21.40",
                &format!(r#""waves": {{"sampleWidth": {value}}}"#),
            )),
            "minecraft:water_settings/waves/sampleWidth",
        );
    }
}
