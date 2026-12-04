//! The pack settings a manifest defines: the shapes that read as each kind, legacy manifests,
//! and the format-3 manifests of the engine's own `ScriptPackSettingsTests`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_manifest::{DropdownOption, ManifestFormat, Setting};

use crate::common::{
    count, fill, has, multiselect_manifest, parse, script_pack_settings_manifest,
    selection_text_manifests, settings_loaded, settings_refused, template,
};

fn fruit() -> Vec<DropdownOption> {
    ["apple", "banana", "cherry"]
        .into_iter()
        .map(|name| DropdownOption {
            name: name.to_owned(),
            text: format!("{}{}", name[..1].to_uppercase(), &name[1..]),
        })
        .collect()
}

#[test]
fn a_setting_of_each_type_loads_without_a_finding() {
    let document = settings_loaded("all_types");
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        document.diagnostics()
    );
    assert_eq!(
        document.settings,
        [
            Setting::Label {
                text: "Settings".to_owned()
            },
            Setting::Slider {
                name: "banana:slider".to_owned(),
                text: "Slider".to_owned(),
                min: 1.0,
                max: 10.0,
                step: 1.0,
                default: 3.0,
            },
            Setting::Toggle {
                name: "banana:toggle".to_owned(),
                text: "Toggle".to_owned(),
                default: true,
            },
            Setting::Dropdown {
                name: "banana:dropdown".to_owned(),
                text: "Dropdown".to_owned(),
                options: fruit(),
                default: "cherry".to_owned(),
            },
        ]
    );
}

#[test]
fn fifty_settings_are_valid() {
    assert_eq!(settings_loaded("fifty_settings").settings.len(), 50);
}

#[test]
fn a_multiselect_with_no_or_two_defaults_loads() {
    let document = settings_loaded("multiselect");
    assert!(
        matches!(&document.settings[0], Setting::Multiselect { defaults, .. } if defaults.is_empty())
    );
    assert!(
        matches!(&document.settings[1], Setting::Multiselect { defaults, .. } if defaults == &["apple", "cherry"])
    );
}

#[test]
fn a_legacy_manifest_keeps_only_its_labels() {
    let document = settings_loaded("legacy_manifest_settings");
    assert_eq!(
        document.settings,
        [Setting::Label {
            text: "Settings".to_owned()
        }]
    );
    assert_eq!(
        count(document.diagnostics(), Severity::Info, "settings/1", |c| c
            .is(&core_codes::LEGACY_SETTING_IGNORED)),
        1
    );
}

#[test]
fn the_members_not_the_type_decide_a_setting_s_kind() {
    let document = settings_loaded("shape_dispatch");
    assert_eq!(
        document.settings,
        [
            Setting::Label {
                text: "x".to_owned()
            },
            Setting::Toggle {
                name: "banana:t".to_owned(),
                text: "t".to_owned(),
                default: true,
            },
        ]
    );
    for path in ["settings/0/type", "settings/1/type"] {
        assert_eq!(
            count(document.diagnostics(), Severity::Info, path, |c| c
                .is(&core_codes::SETTING_TYPE_MISMATCH)),
            1,
            "{path}"
        );
    }
}

#[test]
fn a_setting_that_fits_no_kind_rejects_the_manifest() {
    let diagnostics = settings_refused("fits_nothing");
    assert!(has(&diagnostics, Severity::Error, "settings/0/step", |c| c
        .id()
        == "core/missing_required_field"));
    assert!(has(
        &diagnostics,
        Severity::Error,
        "settings/0/default",
        |c| c.id() == "core/missing_required_field"
    ));
}

/// Each `ScriptPackSettingsTests` manifest loads in the game
/// (`srv_MultiplePacks_DefineDifferentSettings_GetCorrectSettingsForPack` asserts
/// the settings it defines), as format 3.
#[test]
fn script_pack_settings_tests_manifests_load_as_format_3() {
    let multiselect = fill(
        &template("ScriptPackSettingsTests-multiselect.json"),
        &["e:multiselect", ""],
    );
    for (setting, kind) in [
        (
            fill(
                &template("ScriptPackSettingsTests-slider.json"),
                &["a:slider"],
            ),
            "slider",
        ),
        (
            fill(
                &template("ScriptPackSettingsTests-toggle.json"),
                &["b:toggle"],
            ),
            "toggle",
        ),
        (
            fill(
                &template("ScriptPackSettingsTests-dropdown.json"),
                &["c:dropdown"],
            ),
            "dropdown",
        ),
        (multiselect, "multiselect"),
    ] {
        let text = script_pack_settings_manifest(&setting);
        let document = parse(text.as_bytes())
            .unwrap_or_else(|rejected| panic!("{kind}: {:#?}", rejected.diagnostics));
        assert_eq!(document.format, ManifestFormat::V3, "{kind}");
        assert_eq!(document.settings.len(), 1, "{kind}");
        assert_eq!(document.settings[0].type_name(), kind);
        assert!(
            document
                .diagnostics()
                .iter()
                .all(|d| d.severity < Severity::Error),
            "{kind}: {:#?}",
            document.diagnostics()
        );
    }
}

/// `MultiSelectSetting` binds an optional `selection_text` string; the engine test inserts it
/// with its two fragments.
#[test]
fn a_multiselect_s_selection_text_loads() {
    for text in selection_text_manifests() {
        let document =
            parse(text.as_bytes()).unwrap_or_else(|rejected| panic!("{:#?}", rejected.diagnostics));
        assert!(
            document
                .diagnostics()
                .iter()
                .all(|d| d.severity < Severity::Error),
            "{:#?}",
            document.diagnostics()
        );
        assert_eq!(document.settings[0].type_name(), "multiselect");
        assert!(
            matches!(
                &document.settings[0],
                Setting::Multiselect { selection_text: Some(t), defaults, .. }
                    if t == "select something" && defaults == &["one", "two", "three"]
            ),
            "{:#?}",
            document.settings
        );
    }
}

#[test]
fn a_multiselect_without_a_selection_text_reads_none() {
    let document = parse(multiselect_manifest().as_bytes()).unwrap();
    assert!(matches!(
        &document.settings[0],
        Setting::Multiselect {
            selection_text: None,
            ..
        }
    ));
}

/// Another JSON type, `null` included, fails the alternative, and no kind fits.
#[test]
fn a_selection_text_of_another_type_fits_no_kind() {
    for value in ["1", "null", "[]"] {
        let text = script_pack_settings_manifest(&fill(
            &template("ScriptPackSettingsTests-multiselect.json"),
            &["e:multiselect", &format!(r#""selection_text": {value},"#)],
        ));
        let rejected = parse(text.as_bytes()).unwrap_err();
        assert!(
            has(&rejected.diagnostics, Severity::Error, "settings/0", |c| {
                c.id() == "core/invalid_type"
            }),
            "{value}: {:#?}",
            rejected.diagnostics
        );
    }
}
