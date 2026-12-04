//! Writing back: the written shape, and a document read again from what was written.

use bedrock_addon_core::document::JsonDocument;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_aim_assist::AimAssistPreset;
use bedrock_addon_family_aim_assist::history::PresetHistory;
use bedrock_addon_json::Value;

use crate::common::*;

#[test]
fn a_preset_with_one_exclusion_list_writes_only_that_list() {
    let bare = loads(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p", "exclusion_settings": {"blocks": []}"#,
    )));
    assert_eq!(
        bare.to_json().unwrap(),
        "{\n  \"format_version\": \"1.21.120\",\n  \"minecraft:aim_assist_preset\": {\n    \"identifier\": \"test:p\",\n    \"exclusion_settings\": {\n      \"blocks\": []\n    }\n  }\n}\n"
    );
}

#[test]
fn reference_texts_are_written_as_they_were_read() {
    let document = loads(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p", "item_settings": {"minecraft:WOOL:3": "test:c"},
        "liquid_targeting_list": ["minecraft:Bucket:1"],
        "exclusion_settings": {"entities": ["minecraft:pig<minecraft:entity_born>"]}"#,
    )));
    let written = document.to_json().unwrap();
    assert!(
        written.contains(r#""minecraft:WOOL:3": "test:c""#),
        "{written}"
    );
    assert!(
        written.contains(r#""minecraft:pig<minecraft:entity_born>""#),
        "{written}"
    );
    assert_eq!(loads(preset(&written)).value(), document.value());
}

#[test]
fn categories_are_written_as_the_file_has_them_and_read_back_the_same() {
    let text = categories_json(
        "1.21.50",
        &format!(
            "{}, {}",
            category(
                "test:full",
                r#""entities": {"minecraft:pig": 60, "minecraft:cow": 0},
                "blocks": {"minecraft:stone": 100}, "block_tags": {"wood": 5},
                "entity_type_families": {"monster": 90},
                "entity_default": 30, "block_default": 20"#
            ),
            category("test:bare", "")
        ),
    );
    let document = loads(categories(&text));
    let written = document.to_json().unwrap();
    assert_eq!(json(&written), json(&text));
    assert_eq!(loads(categories(&written)).value(), document.value());
}

#[test]
fn an_upgraded_preset_is_written_at_1_21_120_without_the_old_list() {
    let document = loads(preset(&preset_json(
        "1.21.50",
        r#""identifier": "test:p", "exclusion_list": ["minecraft:stone"]"#,
    )));
    let written = document.to_json().unwrap();
    assert!(
        written.contains(r#""format_version": "1.21.120""#),
        "{written}"
    );
    assert!(!written.contains("exclusion_list"), "{written}");
}

#[test]
fn an_upgraded_preset_written_is_read_back_as_the_same_preset_and_not_upgraded() {
    let document = loads(preset(&preset_json(
        "1.21.50",
        r#""identifier": "test:p", "exclusion_list": ["minecraft:stone"]"#,
    )));
    let again = loads(preset(&document.to_json().unwrap()));
    assert!(!again.version().upgraded);
    assert_eq!(again.value(), document.value());
}

#[test]
fn a_history_value_is_written_at_the_version_it_was_read_at() {
    let later = preset_json(
        "1.21.100",
        r#""identifier": "test:p", "exclusion_list": ["minecraft:stone"]"#,
    );
    let path = PackPath::from_static("aim_assist/presets/p.json");
    let cx = LoadContext::detached();
    let read = AimAssistPreset::parse_as_written(&path, later.as_bytes(), &cx).unwrap();
    let rewritten = read.to_json().unwrap();
    assert!(
        rewritten.contains(r#""format_version": "1.21.100""#),
        "{rewritten}"
    );
    assert!(rewritten.contains("exclusion_list"), "{rewritten}");
}

#[test]
fn a_history_value_reads_back_the_same_from_what_was_written() {
    let later = preset_json(
        "1.21.100",
        r#""identifier": "test:p", "exclusion_list": ["minecraft:stone"]"#,
    );
    let path = PackPath::from_static("aim_assist/presets/p.json");
    let cx = LoadContext::detached();
    let read: bedrock_addon_core::document::Document<PresetHistory> =
        AimAssistPreset::parse_as_written(&path, later.as_bytes(), &cx).unwrap();
    let rewritten = read.to_json().unwrap();
    let again = AimAssistPreset::parse_as_written(&path, rewritten.as_bytes(), &cx).unwrap();
    assert_eq!(again.value(), read.value());
    assert_eq!(
        again.version().written,
        Some(bedrock_addon_core::version::FormatVersion::new(1, 21, 100))
    );
    assert_eq!(again.to_json().unwrap(), rewritten);
}

#[test]
fn vanillas_preset_is_written_back_member_for_member() {
    let text = fixture("vanilla/presets/aim_assist_preset.json");
    let document = loads(preset(&text));
    let written = document.to_json().unwrap();
    let again = loads(preset(&written));
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().unwrap(), written);
    // The same members with the same values (the struct's member order, not the file's).
    let member = |value: &Value, key: &str| value.as_object().unwrap().get(key).unwrap().clone();
    let (a, b) = (
        member(&json(&written), "minecraft:aim_assist_preset"),
        member(&json(&text), "minecraft:aim_assist_preset"),
    );
    let (a, b) = (a.as_object().unwrap(), b.as_object().unwrap());
    assert_eq!(a.len(), b.len());
    for (key, value) in b {
        assert_eq!(a.get(key.as_str()), Some(value), "{key:?}");
    }
}

#[test]
fn vanillas_categories_are_written_back_name_for_name() {
    let text = fixture("vanilla/categories/categories.json");
    let document = loads(categories(&text));
    let written = document.to_json().unwrap();
    let again = loads(categories(&written));
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().unwrap(), written);
    let names = |value: &Value| -> Vec<String> {
        value
            .as_object()
            .unwrap()
            .get("minecraft:aim_assist_categories")
            .unwrap()
            .as_object()
            .unwrap()
            .get("categories")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                c.as_object()
                    .unwrap()
                    .get("name")
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect()
    };
    assert_eq!(names(&json(&written)), names(&json(&text)));
    assert_eq!(names(&json(&written)).len(), document.categories.len());
}

#[test]
fn the_presets_of_the_engines_command_tests_are_written_back_and_read_again_to_the_same_value() {
    for file in ["preset.json", "vanilla_preset.json"] {
        let document = loads(preset(&fixture(&format!("engine/{file}"))));
        let written = document.to_json().unwrap();
        let again = loads(preset(&written));
        assert_eq!(again.value(), document.value(), "{file}");
        assert_eq!(again.to_json().unwrap(), written, "{file}");
    }
}
