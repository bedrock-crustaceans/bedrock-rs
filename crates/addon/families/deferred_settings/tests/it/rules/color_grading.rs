//! The ranges of a colour-grading file's members, at both ends and per component, and where
//! they are wider than the documentation's.

use bedrock_addon_family_deferred_settings::ColorGradingSettings;

use crate::common::*;

#[test]
fn one_grading_file_reports_each_of_its_range_violations() {
    let d = rejects::<ColorGradingSettings>(&grading(
        "1.21.90",
        r#""color_grading": {"midtones": {"contrast": [1, 5, 1]}, "highlights": {"highlightsMin": 21},
           "shadows": {"shadowsMax": 1.1}, "temperature": {"temperature": 900}}"#,
    ));
    assert_eq!(
        at(&errors(&d)),
        [
            (
                "core/outside_accepted_range",
                "minecraft:color_grading_settings/color_grading/midtones/contrast/1"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:color_grading_settings/color_grading/highlights/highlightsMin"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:color_grading_settings/color_grading/shadows/shadowsMax"
            ),
            (
                "core/outside_accepted_range",
                "minecraft:color_grading_settings/color_grading/temperature/temperature"
            ),
        ]
    );
}

#[test]
fn each_grading_range_is_checked_at_both_ends() {
    for range in ["midtones", "highlights", "shadows"] {
        for (member, bad, good) in [
            ("contrast", ["4.1", "-0.1"], ["0", "4"]),
            ("gain", ["10.1", "-0.1"], ["0", "10"]),
            ("gamma", ["4.1", "-0.1"], ["0", "4"]),
            ("offset", ["1.1", "-1.1"], ["-1", "1"]),
            ("saturation", ["10.1", "-0.1"], ["0", "10"]),
        ] {
            // Per component: each index is checked.
            for index in 0..3 {
                for value in bad {
                    let mut components = ["1", "1", "1"];
                    components[index] = value;
                    out_of_range(
                        &one_error::<ColorGradingSettings>(&tones(
                            range,
                            &format!(r#""{member}": [{}]"#, components.join(", ")),
                        )),
                        &format!("{GRADING}/color_grading/{range}/{member}/{index}"),
                    );
                }
            }
            for value in good {
                let document = loads::<ColorGradingSettings>(&tones(
                    range,
                    &format!(r#""{member}": [{value}, {value}, {value}]"#),
                ));
                assert!(
                    document.diagnostics().is_empty(),
                    "{range} {member} {value}"
                );
            }
        }
    }
    for (range, member, bad, good) in [
        ("highlights", "highlightsMin", ["0.9", "20.1"], ["1", "20"]),
        ("shadows", "shadowsMax", ["-0.1", "1.1"], ["0", "1"]),
        (
            "temperature",
            "temperature",
            ["999", "15001"],
            ["1000", "15000"],
        ),
    ] {
        for value in bad {
            out_of_range(
                &one_error::<ColorGradingSettings>(&tones(
                    range,
                    &format!(r#""{member}": {value}"#),
                )),
                &format!("{GRADING}/color_grading/{range}/{member}"),
            );
        }
        for value in good {
            let document =
                loads::<ColorGradingSettings>(&tones(range, &format!(r#""{member}": {value}"#)));
            assert!(document.diagnostics().is_empty(), "{member} {value}");
        }
    }
    // The 1.21.40 struct holds the same bounds.
    out_of_range(
        &one_error::<ColorGradingSettings>(&grading(
            "1.21.40",
            r#""color_grading": {"highlights": {"highlightsMin": 21}}"#,
        )),
        "minecraft:color_grading_settings/color_grading/highlights/highlightsMin",
    );
}

#[test]
fn a_component_of_three_numbers_outside_its_range_is_refused_at_its_name() {
    out_of_range(
        &one_error::<ColorGradingSettings>(&contrast(r#"{"x": 1, "y": 5}"#)),
        "minecraft:color_grading_settings/color_grading/midtones/contrast/y",
    );
}

#[test]
fn the_game_s_grading_bounds_are_wider_than_the_documentation_s() {
    let document = loads::<ColorGradingSettings>(&grading(
        "1.21.90",
        r#""color_grading": {"highlights": {"highlightsMin": 10}, "shadows": {"shadowsMax": 0.05}}"#,
    ));
    assert!(document.diagnostics().is_empty());
    let grading = document.color_grading.clone().unwrap();
    assert_eq!(grading.highlights.unwrap().highlights_min, Some(10.0));
    assert_eq!(grading.shadows.unwrap().shadows_max, Some(0.05));
}
