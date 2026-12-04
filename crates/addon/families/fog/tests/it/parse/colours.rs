//! The colours of the distance settings and the media coefficients, in each era: integer
//! arrays, hex strings, float triples, and what is clamped, dropped or refused.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_fog::{ColorNorm, FogColor, Keyframed};

use crate::common::{
    AIR, air, air_color, air_of, clean, count, doc, expect, expect_at, latest,
    legacy_colours_of_four_elements, lines, loaded, pack, parse, refused, rejected,
};

const ALPHA: &str = "Color Value was not in the correct format as Alpha is ignored for these colors. Please use a hex value with 6 characters. EX. #FFFFFF";

/// A 1.26.20 document whose `distance.air` has `members`.
fn air_at_1_26_20(members: &str) -> String {
    latest(&air(members))
}

/// A 1.16.100 document whose air `fog_color` is `color` (raw JSON).
fn colour_at_1_16_100(color: &str) -> String {
    doc("1.16.100", &air(&AIR.replace("\"#ABD2FF\"", color)))
}

/// A 1.21.90 document whose air `fog_color` is `color` (raw JSON).
fn colour_at_1_21_90(color: &str) -> String {
    doc("1.21.90", &air(&AIR.replace("\"#ABD2FF\"", color)))
}

/// A 1.21.90 document whose air `scattering` is `color` (raw JSON).
fn scattering_at_1_21_90(color: &str) -> String {
    doc(
        "1.21.90",
        &format!(
            r#""volumetric": {{"media_coefficients": {{"air": {{"scattering": {color}, "absorption": [0, 0, 0]}}}}}}"#
        ),
    )
}

// The newest format.

#[test]
fn an_integer_colour_array_reads_as_its_components() {
    let document = loaded(parse(
        &air_at_1_26_20(r#""fog_color": [255, 128, 0]"#),
        &pack(),
    ));
    assert!(document.diagnostics().is_empty());
    let color = air_color(&document);
    assert_eq!(color, FogColor::Array([255, 128, 0]));
    assert_eq!(color.unit_rgb(), [1.0, 128.0 / 255.0, 0.0]);
}

/// The game clamps a component outside 0 to 255 in silence; we clamp it too and note each
/// clamped component with an information.
#[test]
fn colour_components_outside_0_to_255_are_clamped_with_an_info() {
    let document = loaded(parse(
        &air_at_1_26_20(r#""fog_color": [300, -5, 0]"#),
        &pack(),
    ));
    assert_eq!(
        air_of(&document).fog_color,
        Some(FogColor::Array([255, 0, 0]))
    );
    assert_eq!(
        count(document.diagnostics(), "core/clamped_value", Severity::Info),
        2
    );
    assert_eq!(document.diagnostics().len(), 2);
}

#[test]
fn colour_components_at_0_and_255_are_not_clamped() {
    let document = loaded(parse(
        &air_at_1_26_20(r#""fog_color": [0, 255, 254]"#),
        &pack(),
    ));
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_hex_colour_takes_digits_of_either_case() {
    let document = loaded(parse(
        &air_at_1_26_20(r##""fog_color": "#44aFF5""##),
        &pack(),
    ));
    assert_eq!(
        air_of(&document).fog_color,
        Some(FogColor::Hex("#44aFF5".to_owned()))
    );
}

#[test]
fn a_hex_colour_that_is_not_six_digits_is_refused() {
    for color in [
        r##""#FFF""##,
        r##""#44AFF5FF""##,
        r#""44AFF5""#,
        r##""#44AFFG""##,
    ] {
        let d = rejected(parse(
            &air_at_1_26_20(&format!(r#""fog_color": {color}"#)),
            &pack(),
        ));
        assert_eq!(
            count(&d, "core/invalid_value", Severity::Error),
            1,
            "{color}"
        );
        refused(&d);
    }
}

#[test]
fn a_coefficient_outside_0_to_1_is_read_as_written_and_clamped_when_used() {
    let media = r##""volumetric": {"media_coefficients": {"air": {"scattering": [1.5, -0.2, 0.5], "absorption": "#FF8000"}}}"##;
    let document = loaded(parse(&latest(media), &pack()));
    assert!(document.diagnostics().is_empty());
    let air = document
        .volumetric
        .as_ref()
        .unwrap()
        .media_coefficients
        .as_ref()
        .unwrap()
        .air
        .clone()
        .unwrap();
    let scattering = air.scattering.unwrap();
    assert_eq!(
        scattering,
        Keyframed::Single(ColorNorm::Array([1.5, -0.2, 0.5]))
    );
    assert_eq!(scattering.single().unwrap().unit_rgb(), [1.0, 0.0, 0.5]);
    assert_eq!(
        air.absorption.unwrap().single().unwrap().unit_rgb(),
        [1.0, 128.0 / 255.0, 0.0]
    );
}

#[test]
fn a_coefficient_that_is_not_three_numbers_or_a_hex_is_refused() {
    for color in [
        "[0.5, 0.5]",
        "[0.5, 0.5, 0.5, 1]",
        r#"[0.5, "0.5", 0.5]"#,
        "7",
    ] {
        let media = format!(
            r#""volumetric": {{"media_coefficients": {{"air": {{"scattering": {color}}}}}}}"#
        );
        refused(&rejected(parse(&latest(&media), &pack())));
    }
}

/// The 1.26.20 parser reads a colour array as three integers: floats, strings, bools and
/// another length are refused, where the older era reads them.
#[test]
fn a_colour_array_of_floats_or_of_another_length_is_refused_at_1_26_20() {
    for color in [
        "[0.5, 0.5, 0.5]",
        "[1.0, 0, 0]",
        r#"["1", 0, 0]"#,
        "[1, 0]",
        "[1, 0, 0, 0]",
        "[true, 0, 0]",
    ] {
        let d = rejected(parse(
            &air_at_1_26_20(&format!(r#""fog_color": {color}"#)),
            &pack(),
        ));
        assert!(
            count(&d, "core/invalid_value", Severity::Error) >= 1,
            "{color}: {:?}",
            lines(&d)
        );
        refused(&d);
    }
}

#[test]
fn a_colour_that_is_a_number_is_a_type_error_at_1_26_20() {
    let d = rejected(parse(&air_at_1_26_20(r#""fog_color": 7"#), &pack()));
    assert_eq!(count(&d, "core/invalid_type", Severity::Error), 1);
}

// Below 1.26.20.

/// The game clamps a component outside 0 to 255 in silence; we note each clamped component.
#[test]
fn colour_components_outside_0_to_255_are_clamped_with_an_info_below_1_26_20() {
    let document = loaded(parse(&colour_at_1_16_100("[300, -5, 128]"), &pack()));
    assert_eq!(air_color(&document), FogColor::Array([255, 0, 128]));
    assert_eq!(air_color(&document).unit_rgb(), [1.0, 0.0, 128.0 / 255.0]);
    assert_eq!(
        count(document.diagnostics(), "core/clamped_value", Severity::Info),
        2
    );
    clean(document.diagnostics());
}

#[test]
fn colour_components_at_0_and_255_are_not_clamped_below_1_26_20() {
    let document = loaded(parse(&colour_at_1_16_100("[0, 255, 1]"), &pack()));
    assert!(document.diagnostics().is_empty());
}

/// A real is no integral number: the game reads it as 255 and logs vanilla's text at level 3
/// for each such element, and the file loads: a kept error.
#[test]
fn a_real_colour_component_is_255_with_a_kept_error_below_1_26_20() {
    let document = loaded(parse(&colour_at_1_16_100("[0.5, 1.0, 0]"), &pack()));
    assert_eq!(air_color(&document), FogColor::Array([255, 255, 0]));
    assert_eq!(air_color(&document).unit_rgb(), [1.0, 1.0, 0.0]);
    assert_eq!(
        count(document.diagnostics(), "fog/integral", Severity::Error),
        2
    );
    assert!(document.diagnostics().iter().all(|f| f.kept));
    expect(
        document.diagnostics(),
        "fog/integral",
        Severity::Error,
        "Expected Integral Number.",
    );
}

/// The game reads a bool component as a number in silence; we note each at its element with an
/// information, and note a fourth element as dropped.
#[test]
fn a_bool_colour_component_is_read_as_a_number_with_an_info_below_1_26_20() {
    let document = loaded(parse(&colour_at_1_16_100("[true, 7, false, 9]"), &pack()));
    assert_eq!(air_color(&document), FogColor::Array([1, 7, 0]));
    let told: Vec<_> = document
        .diagnostics()
        .iter()
        .map(|f| (f.code.id(), f.severity, f.location.json_path.to_string()))
        .collect();
    let at = |index: usize| format!("minecraft:fog_settings/distance/air/fog_color/{index}");
    assert_eq!(
        told,
        [
            ("core/dropped_field", Severity::Info, at(3)),
            ("core/invalid_type", Severity::Info, at(0)),
            ("core/invalid_type", Severity::Info, at(2)),
        ]
    );
}

/// The schema's colour validator reads each element as a float, which fails a `null` in
/// silence: the failed validation refuses the file with its closing line alone.
#[test]
fn a_null_colour_component_is_refused_without_expected_number_below_1_26_20() {
    let d = rejected(parse(&colour_at_1_16_100("[0, null, 0]"), &pack()));
    refused(&d);
    assert!(
        d.iter().all(|f| f.code.to_string() != "Expected Number."),
        "{:?}",
        lines(&d)
    );
}

/// The schema's colour validator fails a string with "Expected Number." at level 3, and the
/// failed validation refuses the file.
#[test]
fn a_string_colour_component_is_refused_as_expected_number_below_1_26_20() {
    let d = rejected(parse(&colour_at_1_16_100(r#"[0, "1", 0]"#), &pack()));
    refused(&d);
    expect(
        &d,
        "fog/expected_number",
        Severity::Error,
        "Expected Number.",
    );
}

#[test]
fn a_coefficient_is_read_as_written_and_clamped_when_used_below_1_26_20() {
    let media = r#""volumetric": {"media_coefficients": {"air": {"scattering": [2.0, -1.0, 0.5], "absorption": [0, 0, 0]}}}"#;
    let document = loaded(parse(&doc("1.16.100", media), &pack()));
    assert!(document.diagnostics().is_empty());
    let media = document
        .volumetric
        .as_ref()
        .unwrap()
        .media_coefficients
        .as_ref()
        .unwrap();
    let scattering = media.air.as_ref().unwrap().scattering.as_ref().unwrap();
    assert_eq!(
        scattering,
        &Keyframed::Single(ColorNorm::Array([2.0, -1.0, 0.5]))
    );
    assert_eq!(scattering.single().unwrap().unit_rgb(), [1.0, 0.0, 0.5]);
}

#[test]
fn a_hex_colour_that_is_not_six_digits_is_refused_with_the_alpha_text_below_1_26_20() {
    let with = |color: &str| doc("1.21.90", &air(&AIR.replace("#ABD2FF", color)));
    for color in ["#FF44AFF5", "#FFF", "red", "44AFF5", "#44AFFG", ""] {
        let d = rejected(parse(&with(color), &pack()));
        expect_at(
            &d,
            "fog/color_format",
            Severity::Error,
            ALPHA,
            "minecraft:fog_settings/distance/air/fog_color",
        );
        refused(&d);
    }
}

#[test]
fn a_hex_colour_takes_digits_of_either_case_below_1_26_20() {
    loaded(parse(
        &doc("1.21.90", &air(&AIR.replace("#ABD2FF", "#abCDef"))),
        &pack(),
    ));
}

#[test]
fn a_coefficient_hex_obeys_the_colour_format_below_1_26_20() {
    let d = rejected(parse(&scattering_at_1_21_90("\"#FFF\""), &pack()));
    expect(&d, "fog/color_format", Severity::Error, ALPHA);
    loaded(parse(&scattering_at_1_21_90("\"#0a0B0c\""), &pack()));
}

#[test]
fn a_colour_of_the_wrong_shape_is_refused_at_the_colour_below_1_26_20() {
    for color in [
        r#"{"r": 1}"#,
        "[1, 0]",
        "[]",
        "7",
        "true",
        r#"[1, "2", 3]"#,
        "[1, [], 3]",
    ] {
        let d = rejected(parse(&colour_at_1_21_90(color), &pack()));
        refused(&d);
        assert!(
            d.iter().any(|f| f.severity == Severity::Error
                && f.location
                    .json_path
                    .to_string()
                    .starts_with("minecraft:fog_settings/distance/air/fog_color")),
            "{color}: {:?}",
            lines(&d)
        );
    }
    let d = rejected(parse(&colour_at_1_21_90("[1, 0]"), &pack()));
    expect(
        &d,
        "fog/color_shape",
        Severity::Error,
        "Expected [ r, g, b ] or \"#RRGGBB\".",
    );
}

#[test]
fn a_coefficient_of_the_wrong_shape_is_refused_below_1_26_20() {
    for color in ["[0.5, 0.5]", "{}", "[0.5, true, 0]", "null"] {
        refused(&rejected(parse(&scattering_at_1_21_90(color), &pack())));
    }
}

#[test]
fn a_coefficient_of_more_than_three_elements_is_read_as_three_below_1_26_20() {
    loaded(parse(&scattering_at_1_21_90("[0.5, 0.5, 0.5, 1]"), &pack()));
}

/// The legacy colour array is read by its first three elements; an element behind them is
/// noted where it is, not dropped without a word.
#[test]
fn an_element_of_a_legacy_colour_behind_the_third_is_noted_as_dropped() {
    let fog = loaded(parse(&legacy_colours_of_four_elements(), &pack()));
    for at in [
        "minecraft:fog_settings/distance/air/fog_color/3",
        "minecraft:fog_settings/volumetric/media_coefficients/air/scattering/3",
    ] {
        let told: Vec<String> = fog
            .diagnostics()
            .iter()
            .filter(|f| f.location.json_path.to_string() == at)
            .map(|f| format!("{} {:?}", f.code.id(), f.severity))
            .collect();
        assert_eq!(told, ["core/dropped_field Info"], "{at}");
    }
}
