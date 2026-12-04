//! The checks of the pack settings a manifest defines: names, slider ranges, dropdown and
//! multiselect options and defaults, and the size of the list.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, CodeMeta, Diagnostics, Severity};

use crate::common::{count, has, parse, script_pack_settings_manifest, settings_refused};

/// The codes of the pack settings definitions of core among the findings, in order.
fn texts(diagnostics: &Diagnostics) -> Vec<Code> {
    let settings: [&CodeMeta; 6] = [
        core_codes::DUPLICATE_PACK_SETTING_NAME.meta(),
        core_codes::SLIDER_MAX_NOT_ABOVE_MIN.meta(),
        core_codes::SLIDER_STEP_TOO_LARGE.meta(),
        core_codes::SLIDER_DEFAULT_OUT_OF_RANGE.meta(),
        core_codes::DROPDOWN_DEFAULT_NOT_IN_OPTIONS.meta(),
        core_codes::MULTISELECT_DEFAULT_NOT_IN_OPTIONS.meta(),
    ];
    diagnostics
        .iter()
        .filter_map(|d| match &d.code {
            code if settings.iter().any(|meta| meta.id() == code.id()) => Some(code.clone()),
            _ => None,
        })
        .collect()
}

fn invalid_at(diagnostics: &Diagnostics, path: &str) -> bool {
    has(diagnostics, Severity::Error, path, |c| {
        c.id() == "core/invalid_value"
    })
}

#[test]
fn fifty_one_settings_are_refused() {
    assert!(invalid_at(
        &settings_refused("fifty_one_settings"),
        "settings"
    ));
}

#[test]
fn a_setting_name_without_a_namespace_is_refused() {
    assert!(invalid_at(
        &settings_refused("no_namespace"),
        "settings/0/name"
    ));
}

#[test]
fn a_setting_name_in_the_minecraft_namespace_is_refused() {
    assert!(invalid_at(
        &settings_refused("minecraft_namespace"),
        "settings/0/name"
    ));
}

#[test]
fn a_setting_name_in_the_minecraft_namespace_in_upper_case_is_refused() {
    assert!(invalid_at(
        &settings_refused("minecraft_namespace_upper"),
        "settings/0/name"
    ));
}

#[test]
fn two_settings_of_one_name_are_refused() {
    assert_eq!(
        texts(&settings_refused("duplicate_names")),
        [core_codes::DUPLICATE_PACK_SETTING_NAME.with(["banana:slider".to_owned()])]
    );
}

#[test]
fn a_slider_whose_max_is_not_above_its_min_is_refused() {
    let texts = texts(&settings_refused("slider_min_max"));
    assert_eq!(
        texts[0],
        core_codes::SLIDER_MAX_NOT_ABOVE_MIN.with(["banana:slider".to_owned()])
    );
}

#[test]
fn a_slider_step_larger_than_its_range_is_refused() {
    assert_eq!(
        texts(&settings_refused("slider_step")),
        [core_codes::SLIDER_STEP_TOO_LARGE.with(["banana:slider".to_owned(), "5".to_owned()])]
    );
}

#[test]
fn a_slider_default_outside_its_range_is_refused() {
    assert_eq!(
        texts(&settings_refused("slider_default")),
        [core_codes::SLIDER_DEFAULT_OUT_OF_RANGE
            .with(["banana:slider".to_owned(), "11".to_owned()])]
    );
}

#[test]
fn a_slider_step_of_zero_is_refused() {
    assert_eq!(
        count(
            &settings_refused("slider_step_zero"),
            Severity::Error,
            "settings/0/step",
            |c| c.is(&core_codes::INVALID_VALUE)
        ),
        1
    );
}

#[test]
fn a_dropdown_default_that_is_no_option_is_refused() {
    assert_eq!(
        texts(&settings_refused("dropdown_default")),
        [core_codes::DROPDOWN_DEFAULT_NOT_IN_OPTIONS
            .with(["banana:dropdown".to_owned(), "durian".to_owned()])]
    );
}

#[test]
fn a_dropdown_with_one_option_is_refused() {
    assert!(invalid_at(
        &settings_refused("dropdown_one_option"),
        "settings/0/options"
    ));
}

#[test]
fn a_dropdown_with_21_options_is_refused() {
    assert!(invalid_at(
        &settings_refused("dropdown_21_options"),
        "settings/0/options"
    ));
}

#[test]
fn a_multiselect_default_that_is_no_option_is_refused() {
    assert_eq!(
        texts(&settings_refused("multiselect_bad_default")),
        [core_codes::MULTISELECT_DEFAULT_NOT_IN_OPTIONS
            .with(["banana:fruits".to_owned(), "durian".to_owned()])]
    );
}

#[test]
fn one_slider_can_fail_all_three_checks_in_order() {
    let name = || "banana:slider".to_owned();
    assert_eq!(
        texts(&settings_refused("slider_all_three")),
        [
            core_codes::SLIDER_MAX_NOT_ABOVE_MIN.with([name()]),
            core_codes::SLIDER_STEP_TOO_LARGE.with([name(), "2".to_owned()]),
            core_codes::SLIDER_DEFAULT_OUT_OF_RANGE.with([name(), "6".to_owned()]),
        ]
    );
}

/// The numbers print as `{}` prints an `f32` (`5`, not `5.0`).
#[test]
fn a_slider_finding_prints_its_numbers_as_an_f32_prints() {
    let rendered: Vec<String> = texts(&settings_refused("slider_all_three"))
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        rendered,
        [
            "slider banana:slider max must be greater than min",
            "slider banana:slider step 2 must be <= to max - min",
            "slider banana:slider default 6 is out of range",
        ]
    );
}

/// `rejectEmpty` on `DropdownOption.name` fails the cereal read
/// first, so the validator's "… has an option with an empty name" is never reached; the
/// finding is the constraint's, at the name.
#[test]
fn an_option_with_an_empty_name_is_the_constraint_s_error_not_the_validator_s() {
    for (setting, kind) in [
        (
            r#"{ "type": "dropdown", "name": "c:d", "text": "t", "default": "a",
                 "options": [{ "name": "", "text": "x" }, { "name": "a", "text": "y" }] }"#,
            "dropdown",
        ),
        (
            r#"{ "type": "multiselect", "name": "e:m", "text": "t", "defaults": [],
                 "options": [{ "name": "", "text": "x" }, { "name": "a", "text": "y" }] }"#,
            "multiselect",
        ),
    ] {
        let rejected = parse(script_pack_settings_manifest(setting).as_bytes()).unwrap_err();
        assert!(
            invalid_at(&rejected.diagnostics, "settings/0/options/0/name"),
            "{kind}: {:#?}",
            rejected.diagnostics
        );
        // Every error is the constraint's text-less `InvalidValue`: no validator text.
        assert!(
            rejected
                .diagnostics
                .iter()
                .filter(|d| d.severity == Severity::Error)
                .all(|d| d.is(&core_codes::INVALID_VALUE)),
            "{kind}: {:#?}",
            rejected.diagnostics
        );
    }
}
