//! The values of one pack (`PackSettings`): saved values taken or set aside, defaults, clamping,
//! and the admin API that sets a value.

use bedrock_addon::diagnostic::{Diagnostics, Severity};
use bedrock_addon::manifest::Setting;
use bedrock_addon::pack::settings::{PackSettings, SavedSettings, SetError, SettingValue};
use bedrock_addon_core::diagnostic::codes as core_codes;

use crate::pack::settings::common::*;

/// The slider's value and the infos for a saved number.
fn saved_slider(x: f32) -> (SettingValue, Vec<&'static str>) {
    let mut d = Diagnostics::default();
    let saved = entry_of(vec![("banana:slider", SettingValue::Float(x))]);
    let settings = PackSettings::new(PACK, &[slider(1.0, 10.0, 3.0)], Some(&saved), &mut d);
    assert!(names(&d, Severity::Warning).is_empty());
    (
        settings.value("banana:slider").unwrap().clone(),
        names(&d, Severity::Info),
    )
}

#[test]
fn a_saved_file_without_values_gives_every_default() {
    let case = "defaults_only";
    let (settings, d) = global_values(case, &saved(case));
    assert_eq!(current(&settings), values_of(&expected(case)));
    assert!(d.is_empty(), "{d:#?}");
    for entry in settings.values().values() {
        assert_eq!(entry.value, entry.default);
    }
    assert_eq!(settings.pack_id(), PACK);
}

#[test]
fn a_pack_of_labels_only_has_no_values() {
    let case = "label_only";
    let (settings, _) = global_values(case, &saved(case));
    assert!(settings.values().is_empty());
    assert_eq!(current(&settings), values_of(&expected(case)));
}

#[test]
fn invalid_saved_values_fall_back_to_the_defaults_with_one_finding_each() {
    let case = "invalid_saved_values";
    let (settings, d) = global_values(case, &saved(case));
    assert_eq!(current(&settings), values_of(&expected(case)));
    // In manifest order: slider ("x"), toggle (1), dropdown ("balloon").
    // All three are ours: vanilla uses the default in silence.
    assert_eq!(
        names(&d, Severity::Info),
        [
            "core/setting_type_mismatch",
            "core/setting_type_mismatch",
            "core/setting_unknown_option"
        ]
    );
    // The second run of the vanilla test: "grapes".
    let grapes = text(case, "saved.json").replace("balloon", "grapes");
    let grapes = SavedSettings::parse(grapes.as_bytes())
        .unwrap()
        .into_value();
    let (settings, d) = global_values(case, &grapes);
    assert_eq!(
        settings.value("banana:dropdown"),
        Some(&SettingValue::String("cherry".to_owned()))
    );
    assert_eq!(
        names(&d, Severity::Info),
        [
            "core/setting_type_mismatch",
            "core/setting_type_mismatch",
            "core/setting_unknown_option"
        ]
    );
}

#[test]
fn a_saved_slider_value_is_clamped_and_not_snapped_to_the_step() {
    let case = "slider_clamp";
    let (settings, d) = global_values(case, &saved(case));
    assert_eq!(current(&settings), values_of(&expected(case)));
    assert_eq!(names(&d, Severity::Info), ["core/setting_clamped"]);
    for (saved_value, value) in [("-3", 1.0), ("2.5", 2.5)] {
        let text = text(case, "saved.json").replace(": 42", &format!(": {saved_value}"));
        let document = SavedSettings::parse(text.as_bytes()).unwrap().into_value();
        let (settings, _) = global_values(case, &document);
        assert_eq!(
            settings.value("banana:slider"),
            Some(&SettingValue::Float(value)),
            "{saved_value}"
        );
    }
}

#[test]
fn saved_slider_values_at_the_bounds_are_kept() {
    let case = "slider_bounds_inclusive";
    let (settings, d) = global_values(case, &saved(case));
    assert_eq!(current(&settings), values_of(&expected(case)));
    assert!(d.is_empty());
    for (bound, value) in [("1", 1.0), ("10", 10.0)] {
        let text = text(case, "saved.json").replace(": 3", &format!(": {bound}"));
        let document = SavedSettings::parse(text.as_bytes()).unwrap().into_value();
        let (settings, d) = global_values(case, &document);
        assert_eq!(
            settings.value("banana:slider"),
            Some(&SettingValue::Float(value))
        );
        assert!(d.is_empty(), "{bound}: {d:#?}");
    }
}

#[test]
fn a_saved_slider_value_is_clamped_only_outside_the_closed_range() {
    assert_eq!(
        saved_slider(0.999),
        (SettingValue::Float(1.0), vec!["core/setting_clamped"])
    );
    assert_eq!(saved_slider(1.0), (SettingValue::Float(1.0), vec![]));
    assert_eq!(saved_slider(1.001), (SettingValue::Float(1.001), vec![]));
    assert_eq!(saved_slider(9.999), (SettingValue::Float(9.999), vec![]));
    assert_eq!(saved_slider(10.0), (SettingValue::Float(10.0), vec![]));
    assert_eq!(
        saved_slider(10.001),
        (SettingValue::Float(10.0), vec!["core/setting_clamped"])
    );
}

#[test]
fn a_slider_default_outside_its_range_is_clamped_like_a_saved_value() {
    // The manifest check of the slider default rejects such a definition; vanilla's constructor clamps whichever
    // number it starts from.
    for (default, value) in [(11.0, 10.0), (0.0, 1.0)] {
        let mut d = Diagnostics::default();
        let settings = PackSettings::new(PACK, &[slider(1.0, 10.0, default)], None, &mut d);
        let entry = &settings.values()["banana:slider"];
        assert_eq!(entry.value, SettingValue::Float(value));
        assert_eq!(entry.default, SettingValue::Float(default));
        assert!(d.is_empty());
        // The same when a saved value of another kind is set aside for the default.
        let saved = entry_of(vec![("banana:slider", SettingValue::Bool(true))]);
        let settings = PackSettings::new(PACK, &[slider(1.0, 10.0, default)], Some(&saved), &mut d);
        assert_eq!(
            settings.value("banana:slider"),
            Some(&SettingValue::Float(value))
        );
        assert_eq!(names(&d, Severity::Info), ["core/setting_type_mismatch"]);
    }
}

/// A slider, a toggle, a dropdown and a multiselect; a value of each kind; their names.
fn one_of_each_kind() -> ([Setting; 4], [SettingValue; 4], [&'static str; 4]) {
    let definitions = [
        slider(1.0, 10.0, 3.0),
        Setting::Toggle {
            name: "banana:toggle".to_owned(),
            text: "Toggle".to_owned(),
            default: false,
        },
        Setting::Dropdown {
            name: "banana:dropdown".to_owned(),
            text: "Dropdown".to_owned(),
            options: options(),
            default: "apple".to_owned(),
        },
        Setting::Multiselect {
            name: "banana:fruits".to_owned(),
            text: "Fruits".to_owned(),
            options: options(),
            defaults: Vec::new(),
            selection_text: None,
        },
    ];
    let kinds = [
        SettingValue::Float(5.0),
        SettingValue::Bool(true),
        SettingValue::String("banana".to_owned()),
        SettingValue::StringList(vec!["banana".to_owned()]),
    ];
    let names_of = [
        "banana:slider",
        "banana:toggle",
        "banana:dropdown",
        "banana:fruits",
    ];
    (definitions, kinds, names_of)
}

#[test]
fn each_kind_takes_only_its_own_kind_of_saved_value() {
    let (definitions, kinds, names_of) = one_of_each_kind();
    for (definition_index, name) in names_of.iter().enumerate() {
        for (kind_index, value) in kinds.iter().enumerate() {
            let mut d = Diagnostics::default();
            let saved = entry_of(vec![(name, value.clone())]);
            let settings = PackSettings::new(PACK, &definitions, Some(&saved), &mut d);
            let entry = &settings.values()[*name];
            if definition_index == kind_index {
                assert_eq!(&entry.value, value, "{name}");
                assert!(d.is_empty(), "{name}: {d:#?}");
            } else {
                assert_eq!(entry.value, entry.default, "{name} with {value:?}");
                assert_eq!(names(&d, Severity::Info), ["core/setting_type_mismatch"]);
                assert_eq!(d.len(), 1);
            }
        }
    }
}

/// The admin API refuses the values of another kind that a saved file's are set aside for.
#[test]
fn the_admin_api_takes_only_each_kind_s_own_kind_of_value() {
    let (definitions, kinds, names_of) = one_of_each_kind();
    for (definition_index, name) in names_of.iter().enumerate() {
        for (kind_index, value) in kinds.iter().enumerate() {
            let mut fresh =
                PackSettings::new(PACK, &definitions, None, &mut Diagnostics::default());
            let outcome = fresh.set(name, value.clone());
            if definition_index == kind_index {
                assert_eq!(outcome, Ok(true), "{name}");
            } else {
                assert_eq!(
                    outcome,
                    Err(SetError::TypeMismatch),
                    "{name} with {value:?}"
                );
            }
        }
    }
}

#[test]
fn a_saved_multiselect_value_needs_every_entry_to_be_an_option() {
    let case = "multiselect_values";
    let (settings, d) = global_values(case, &saved(case));
    assert_eq!(current(&settings), values_of(&expected(case)));
    assert!(d.is_empty());
    let text = text(case, "saved.json").replace("\"banana\"", "\"durian\"");
    let document = SavedSettings::parse(text.as_bytes()).unwrap().into_value();
    let (settings, d) = global_values(case, &document);
    assert_eq!(
        settings.value("banana:fruits"),
        Some(&SettingValue::StringList(vec!["cherry".to_owned()]))
    );
    assert_eq!(names(&d, Severity::Info), ["core/setting_unknown_option"]);
}

/// A string where a list belongs is a type mismatch.
#[test]
fn a_saved_string_for_a_multiselect_is_a_type_mismatch() {
    let case = "multiselect_values";
    let text = text_of_value("banana:fruits", "\"apple\"");
    let document = SavedSettings::parse(text.as_bytes()).unwrap().into_value();
    let (_, d) = global_values(case, &document);
    assert_eq!(names(&d, Severity::Info), ["core/setting_type_mismatch"]);
}

#[test]
fn an_empty_multiselect_list_is_a_valid_value_and_one_unknown_entry_spoils_the_list() {
    let definitions = [Setting::Multiselect {
        name: "banana:fruits".to_owned(),
        text: "Fruits".to_owned(),
        options: options(),
        defaults: vec!["apple".to_owned()],
        selection_text: None,
    }];
    let list =
        |names: &[&str]| SettingValue::StringList(names.iter().map(|n| (*n).to_owned()).collect());
    for (saved_value, value, warnings) in [
        (list(&[]), list(&[]), 0),
        (list(&["banana", "apple"]), list(&["banana", "apple"]), 0),
        (list(&["durian"]), list(&["apple"]), 1),
        (list(&["banana", "durian"]), list(&["apple"]), 1),
        (list(&["durian", "banana"]), list(&["apple"]), 1),
    ] {
        let mut d = Diagnostics::default();
        let saved = entry_of(vec![("banana:fruits", saved_value.clone())]);
        let settings = PackSettings::new(PACK, &definitions, Some(&saved), &mut d);
        assert_eq!(
            settings.value("banana:fruits"),
            Some(&value),
            "{saved_value:?}"
        );
        assert_eq!(names(&d, Severity::Info).len(), warnings, "{saved_value:?}");
    }
}

#[test]
fn a_dropdown_value_is_compared_with_the_option_names_byte_for_byte() {
    let definitions = [Setting::Dropdown {
        name: "banana:dropdown".to_owned(),
        text: "Dropdown".to_owned(),
        options: options(),
        default: "apple".to_owned(),
    }];
    for (saved_value, taken) in [
        ("banana", true),
        ("Banana", false),
        ("banana ", false),
        ("", false),
    ] {
        let mut d = Diagnostics::default();
        let saved = entry_of(vec![(
            "banana:dropdown",
            SettingValue::String(saved_value.to_owned()),
        )]);
        let settings = PackSettings::new(PACK, &definitions, Some(&saved), &mut d);
        let expected = if taken { saved_value } else { "apple" };
        assert_eq!(
            settings.value("banana:dropdown"),
            Some(&SettingValue::String(expected.to_owned()))
        );
        assert_eq!(names(&d, Severity::Info).len(), usize::from(!taken));
    }
}

#[test]
fn an_unknown_saved_name_is_ignored() {
    let case = "unknown_saved_name";
    let world = saved(case);
    let mut d = Diagnostics::default();
    let settings = PackSettings::for_pack(
        &manifest(case),
        Some(&world),
        &SavedSettings::default(),
        &mut d,
    )
    .unwrap();
    assert!(settings.value("banana:gone").is_none());
    assert_eq!(names(&d, Severity::Info), ["core/setting_unknown_name"]);
    let found = d
        .iter()
        .find(|f| f.is(&core_codes::SETTING_UNKNOWN_NAME))
        .unwrap();
    assert_eq!(found.location.json_path.to_string(), "values/banana:gone");
}

#[test]
fn a_saved_value_named_like_a_label_text_has_no_definition() {
    let definitions = [Setting::Label {
        text: "banana:label".to_owned(),
    }];
    let mut d = Diagnostics::default();
    let saved = entry_of(vec![("banana:label", SettingValue::Bool(true))]);
    let settings = PackSettings::new(PACK, &definitions, Some(&saved), &mut d);
    assert!(settings.values().is_empty());
    assert_eq!(names(&d, Severity::Info), ["core/setting_unknown_name"]);
}

#[test]
fn a_repeated_name_keeps_its_first_definition() {
    use bedrock_addon::manifest::Setting;
    let mut definitions = manifest("defaults_only").settings;
    let first = definitions
        .iter()
        .find(|s| s.name() == Some("banana:slider"))
        .cloned()
        .unwrap();
    let mut second = first.clone();
    if let Setting::Slider { default, .. } = &mut second {
        *default = 9.0;
    }
    definitions.push(second);
    let mut d = Diagnostics::default();
    let settings = PackSettings::new(PACK, &definitions, None, &mut d);
    assert_eq!(
        settings.value("banana:slider"),
        Some(&SettingValue::Float(3.0))
    );
    assert_eq!(settings.values().len(), 3);
}

#[test]
fn a_behavior_pack_has_no_values_without_a_world() {
    let case = "behavior_needs_world";
    let manifest = manifest(case);
    let mut d = Diagnostics::default();
    assert!(PackSettings::for_pack(&manifest, None, &saved(case), &mut d).is_none());
    // With a world (even one without a file) it has values.
    assert!(
        PackSettings::for_pack(
            &manifest,
            Some(&SavedSettings::default()),
            &saved(case),
            &mut d
        )
        .is_some()
    );
}

#[test]
fn a_manifest_with_an_empty_settings_list_has_no_pack_settings() {
    // Vanilla tests only that the manifest's `settings` optional is engaged; ours has a list,
    // and an empty one (a legacy manifest whose every element was dropped) is "no settings".
    let mut plain = manifest("label_only_pack");
    assert!(
        PackSettings::for_pack(
            &plain,
            Some(&SavedSettings::default()),
            &SavedSettings::default(),
            &mut Diagnostics::default()
        )
        .is_some()
    );
    plain.settings.clear();
    assert!(
        PackSettings::for_pack(
            &plain,
            Some(&SavedSettings::default()),
            &SavedSettings::default(),
            &mut Diagnostics::default()
        )
        .is_none()
    );
}

/// The game sets what it is given; we refuse a value the definition does not allow, and nothing
/// changes.
#[test]
fn the_admin_api_refuses_what_the_definition_does_not_allow() {
    let case = "set_value_checks";
    let (mut settings, _) = global_values(case, &SavedSettings::default());
    let before = current(&settings);
    assert_eq!(before, values_of(&expected(case)));
    assert_eq!(
        settings.set("banana:slider", SettingValue::Bool(true)),
        Err(SetError::TypeMismatch)
    );
    assert_eq!(
        settings.set("banana:dropdown", SettingValue::String("durian".to_owned())),
        Err(SetError::UnknownOption)
    );
    assert_eq!(
        settings.set(
            "banana:fruits",
            SettingValue::StringList(vec!["apple".to_owned(), "durian".to_owned()])
        ),
        Err(SetError::UnknownOption)
    );
    assert_eq!(
        settings.set("banana:gone", SettingValue::Bool(true)),
        Err(SetError::UnknownName)
    );
    assert_eq!(current(&settings), before, "nothing changed");
}

/// A slider value is clamped; an equal value is no change; an option of the dropdown is taken.
#[test]
fn a_set_value_the_definition_allows_is_taken() {
    let case = "set_value_checks";
    let (mut settings, _) = global_values(case, &SavedSettings::default());
    assert_eq!(
        settings.set("banana:slider", SettingValue::Float(99.0)),
        Ok(true)
    );
    assert_eq!(
        settings.value("banana:slider"),
        Some(&SettingValue::Float(10.0))
    );
    assert_eq!(
        settings.set("banana:slider", SettingValue::Float(10.0)),
        Ok(false)
    );
    assert_eq!(
        settings.set("banana:dropdown", SettingValue::String("apple".to_owned())),
        Ok(true)
    );
}

#[test]
fn a_set_slider_value_is_clamped_at_both_ends() {
    let mut settings = PackSettings::new(
        PACK,
        &[slider(1.0, 10.0, 3.0)],
        None,
        &mut Diagnostics::default(),
    );
    assert_eq!(
        settings.set("banana:slider", SettingValue::Float(-5.0)),
        Ok(true)
    );
    assert_eq!(
        settings.value("banana:slider"),
        Some(&SettingValue::Float(1.0))
    );
    assert_eq!(
        settings.set("banana:slider", SettingValue::Float(0.5)),
        Ok(false)
    );
    assert_eq!(
        settings.set("banana:slider", SettingValue::Float(10.5)),
        Ok(true)
    );
    assert_eq!(
        settings.value("banana:slider"),
        Some(&SettingValue::Float(10.0))
    );
}

/// The values of a slider from 1 to 10 (default 3) and a toggle.
fn slider_and_toggle() -> PackSettings {
    let definitions = [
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
            default: false,
        },
    ];
    PackSettings::new(
        uuid::Uuid::nil(),
        &definitions,
        None,
        &mut Diagnostics::default(),
    )
}

/// The game takes a number that is not finite; we refuse it, since no JSON can hold it.
#[test]
fn a_slider_cannot_be_set_to_a_number_that_is_not_finite() {
    let mut settings = slider_and_toggle();
    for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            settings.set("banana:slider", SettingValue::Float(x)),
            Err(SetError::NotFinite),
            "{x}"
        );
        assert_eq!(
            settings.value("banana:slider"),
            Some(&SettingValue::Float(3.0)),
            "{x}"
        );
    }
}

/// For a setting of another kind the kind is what is wrong.
#[test]
fn a_toggle_set_to_a_number_that_is_not_finite_is_a_type_mismatch() {
    let mut settings = slider_and_toggle();
    for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            settings.set("banana:toggle", SettingValue::Float(x)),
            Err(SetError::TypeMismatch)
        );
    }
}

#[test]
fn the_refusal_of_a_number_that_is_not_finite_is_an_invalid_value() {
    assert!(SetError::NotFinite.code().is(&core_codes::INVALID_VALUE));
}

/// The largest finite numbers are clamped like any other.
#[test]
fn the_largest_finite_numbers_set_on_a_slider_are_clamped() {
    let mut settings = slider_and_toggle();
    assert_eq!(
        settings.set("banana:slider", SettingValue::Float(f32::MAX)),
        Ok(true)
    );
    assert_eq!(
        settings.value("banana:slider"),
        Some(&SettingValue::Float(10.0))
    );
    assert_eq!(
        settings.set("banana:slider", SettingValue::Float(f32::MIN)),
        Ok(true)
    );
    assert_eq!(
        settings.value("banana:slider"),
        Some(&SettingValue::Float(1.0))
    );
}

#[test]
fn changed_lists_only_the_non_default_values_sorted_by_name() {
    let definitions = [
        Setting::Toggle {
            name: "zebra:on".to_owned(),
            text: "Z".to_owned(),
            default: false,
        },
        slider(1.0, 10.0, 3.0),
        Setting::Toggle {
            name: "apple:on".to_owned(),
            text: "A".to_owned(),
            default: false,
        },
    ];
    let mut settings = PackSettings::new(PACK, &definitions, None, &mut Diagnostics::default());
    assert!(settings.changed().is_empty());
    settings.set("zebra:on", SettingValue::Bool(true)).unwrap();
    settings.set("apple:on", SettingValue::Bool(true)).unwrap();
    assert_eq!(
        settings
            .changed()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["apple:on", "zebra:on"]
    );
}
