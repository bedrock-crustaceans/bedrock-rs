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
