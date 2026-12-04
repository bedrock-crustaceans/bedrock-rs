//! The shapes a document is refused for: members the schema lacks, members of the wrong type,
//! members that are missing, and a payload that is not the one expected.

use crate::common::*;

#[test]
fn an_unknown_preset_member_fails_the_file() {
    let d = rejects(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p", "foo": 1"#,
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            &at_preset("foo"),
            NOT_IN_SCHEMA
        )]
    );
}

#[test]
fn an_unknown_exclusion_settings_member_fails_the_file() {
    let d = rejects(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p", "exclusion_settings": {"items": []}"#,
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            &at_preset("exclusion_settings/items"),
            NOT_IN_SCHEMA
        )]
    );
}

#[test]
fn an_unknown_priorities_member_fails_the_file() {
    let d = rejects(categories(&categories_json(
        "1.21.50",
        &category("test:c", r#""items": {}"#),
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            &at_category("0/priorities/items"),
            NOT_IN_SCHEMA
        )]
    );
}

#[test]
fn an_unknown_categories_payload_member_fails_the_file() {
    let text = categories_json("1.21.50", "")
        .replace(r#""categories": []"#, r#""categories": [], "foo": 1"#);
    let d = rejects(categories(&text));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            "minecraft:aim_assist_categories/foo",
            NOT_IN_SCHEMA
        )]
    );
}

#[test]
fn a_third_root_member_of_a_preset_is_an_unknown_member() {
    // No "exactly two members" rule: the extra one is an unknown member of the root struct.
    let text = preset_json("1.21.120", r#""identifier": "test:p""#);
    let d = rejects(preset(&text.replacen('{', r#"{"extra": 1, "#, 1)));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            "extra",
            NOT_IN_SCHEMA
        )]
    );
}

#[test]
fn a_third_root_member_of_a_categories_file_is_an_unknown_member() {
    let text = categories_json("1.21.50", "");
    let d = rejects(categories(&text.replacen('{', r#"{"extra": 1, "#, 1)));
    assert_eq!(
        errors(&d),
        [finding(
            "core/unrecognized_field_worded",
            "extra",
            NOT_IN_SCHEMA
        )]
    );
}

#[test]
fn the_docs_object_form_of_a_list_is_a_type_error() {
    for (members, path) in [
        (r#""exclusion_list": {}"#, "exclusion_list"),
        // The input of the game's unit test `InvalidPresetV1HavingFormatOfV2_LoadPreset_ThrowError`.
        (
            r#""exclusion_list": {"blocks": ["minecraft:grass_block"], "entities": ["minecraft:arrow"]}"#,
            "exclusion_list",
        ),
        (r#""liquid_targeting_list": {}"#, "liquid_targeting_list"),
    ] {
        let d = rejects(preset(&preset_json(
            "1.21.50",
            &format!(r#""identifier": "test:p", {members}"#),
        )));
        assert_eq!(
            errors(&d),
            [finding(
                "core/invalid_type_worded",
                &at_preset(path),
                "expected an array"
            )],
            "{members}"
        );
    }
}

#[test]
fn a_map_member_written_as_the_wrong_container_is_refused_in_1_21_120() {
    // A typed reader would read `[]` as an empty map: the game expects an object.
    for (members, path, id) in [
        (
            r#""item_settings": []"#,
            "item_settings",
            "core/expected_object",
        ),
        (
            r#""exclusion_settings": {"blocks": {}}"#,
            "exclusion_settings/blocks",
            "core/invalid_type_worded",
        ),
    ] {
        let d = rejects(preset(&preset_json(
            "1.21.120",
            &format!(r#""identifier": "test:p", {members}"#),
        )));
        let found = errors(&d);
        assert_eq!(found.len(), 1, "{members}: {found:?}");
        assert_eq!((found[0].0, found[0].1.clone()), (id, at_preset(path)));
    }
}

#[test]
fn a_preset_member_of_the_wrong_scalar_type_is_an_invalid_type() {
    for members in [
        r#""identifier": 5"#,
        r#""identifier": "test:p", "hand_settings": null"#,
        r#""identifier": "test:p", "item_settings": {"minecraft:stick": 1}"#,
        r#""identifier": "test:p", "liquid_targeting_list": [1]"#,
    ] {
        let d = rejects(preset(&preset_json("1.21.120", members)));
        assert_eq!(errors(&d).len(), 1, "{members}");
        assert_eq!(errors(&d)[0].0, "core/invalid_type", "{members}");
    }
}

#[test]
fn an_exclusion_settings_array_is_a_type_error_in_1_21_120() {
    // The input of the game's unit test `InvalidPresetV2HavingFormatOfV1_LoadPreset_ThrowError`.
    let d = rejects(preset(&preset_json(
        "1.21.120",
        r#""identifier": "test:p", "exclusion_settings": ["minecraft:grass_block", "minecraft:arrow"]"#,
    )));
    assert_eq!(
        errors(&d),
        [finding(
            "core/expected_object",
            &at_preset("exclusion_settings"),
            "expected an object"
        )]
    );
}

#[test]
fn a_priority_that_is_not_an_integer_is_a_type_error() {
    for (priorities, id) in [
        (r#""entities": {"minecraft:pig": 1.5}"#, "core/invalid_type"),
        (r#""entities": {"minecraft:pig": "1"}"#, "core/invalid_type"),
        // A typed reader reads `[]` as an empty map: the game expects an object.
        (r#""entities": []"#, "core/expected_object"),
        (r#""entity_default": null"#, "core/invalid_type"),
    ] {
        let d = rejects(categories(&categories_json(
            "1.21.50",
            &category("test:c", priorities),
        )));
        assert_eq!(errors(&d).len(), 1, "{priorities}");
        assert_eq!(errors(&d)[0].0, id, "{priorities}");
    }
}

#[test]
fn a_preset_without_an_identifier_misses_a_required_field() {
    // The input of the game's unit test.
    let d = rejects(preset(
        r#"{"format_version": "1.21.120", "minecraft:aim_assist_preset": {}}"#,
    ));
    assert_eq!(
        errors(&d),
        [finding(
            "core/missing_required_field_worded",
            &at_preset("identifier"),
            "missing required field"
        )]
    );
}

#[test]
fn a_category_without_a_name_or_priorities_misses_a_required_field() {
    let d = rejects(categories(&categories_json(
        "1.21.50",
        r#"{"name": "test:c"}, {"priorities": {}}"#,
    )));
    assert_eq!(
        errors(&d),
        [
            finding(
                "core/missing_required_field_worded",
                &at_category("0/priorities"),
                "missing required field"
            ),
            finding(
                "core/missing_required_field_worded",
                &at_category("1/name"),
                "missing required field"
            )
        ]
    );
}

#[test]
fn a_categories_payload_without_categories_misses_a_required_field() {
    let d = rejects(categories(
        r#"{"format_version": "1.21.50", "minecraft:aim_assist_categories": {}}"#,
    ));
    assert_eq!(
        errors(&d),
        [finding(
            "core/missing_required_field_worded",
            "minecraft:aim_assist_categories/categories",
            "missing required field"
        )]
    );
}

#[test]
fn a_preset_file_without_its_payload_misses_a_required_field() {
    let d = rejects(preset(r#"{"format_version": "1.21.120"}"#));
    assert_eq!(
        errors(&d),
        [finding(
            "core/missing_required_field_worded",
            "minecraft:aim_assist_preset",
            "missing required field"
        )]
    );
}

#[test]
fn a_categories_file_without_its_payload_misses_a_required_field() {
    let d = rejects(categories(r#"{"format_version": "1.21.120"}"#));
    assert_eq!(
        errors(&d),
        [finding(
            "core/missing_required_field_worded",
            "minecraft:aim_assist_categories",
            "missing required field"
        )]
    );
}

#[test]
fn the_docs_categories_example_is_refused_for_its_unknown_members() {
    // The example of learn.microsoft.com (camerasystem/aimassistpresets), with the missing comma
    // restored: `entity_default` sits beside `priorities` and `block_dafault` is misspelt.
    let d = rejects(categories(
        r#"{
  "format_version": "1.21.50",
  "minecraft:aim_assist_categories": {
    "categories": [
      {
        "name": "test:bucket",
        "entity_default": 30,
        "block_dafault": 20,
        "priorities": {
          "blocks": { "minecraft:cauldron": 60 }
        }
      },
      {
        "name": "default",
        "priorities": {
          "entities": { "minecraft:pig": 100 }
        }
      }
    ]
  }
}"#,
    ));
    assert_eq!(
        errors(&d),
        [
            finding(
                "core/unrecognized_field_worded",
                &at_category("0/entity_default"),
                NOT_IN_SCHEMA
            ),
            finding(
                "core/unrecognized_field_worded",
                &at_category("0/block_dafault"),
                NOT_IN_SCHEMA
            )
        ]
    );
}
