//! The findings about the values of a control's members: their JSON types, enums, focus,
//! factories, renderers and sounds.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::*;

#[test]
fn ignored_takes_a_bool_an_integer_or_a_binding() {
    for value in [
        "true",
        "0",
        "1",
        r##""#bound""##,
        r#""$var""#,
        r#""(not $x)""#,
    ] {
        clean(&format!(
            r#""k": {{ "type": "panel", "ignored": {value} }}"#
        ));
    }
    for value in ["0.5", r#""yes""#, "[]", "{}"] {
        expect(
            &format!(r#""k": {{ "type": "panel", "ignored": {value} }}"#),
            "json_ui/ignored_invalid",
            "An invalid value was provided for \"ignored\" field.",
            "k/ignored",
        );
    }
}

#[test]
fn a_factory_needs_a_name() {
    let factory =
        |members: &str| format!(r#""k": {{ "type": "panel", "factory": {{ {members} }} }}"#);
    clean(&factory(
        r#""name": "f", "control_name": "a.k", "factory_variables": [ "$a", "$b" ], "insert_location": "front""#,
    ));
    for members in [r#""control_name": "a.k""#, r#""name": """#] {
        expect(
            &factory(members),
            "json_ui/empty_factory_name",
            "JSON UI parse failure: The factory name should not be empty!",
            "k/factory/name",
        );
    }
}

#[test]
fn factory_variables_must_be_variable_names() {
    let factory =
        |members: &str| format!(r#""k": {{ "type": "panel", "factory": {{ {members} }} }}"#);
    for variables in [r#"[ "$a", "b" ]"#, r"[ 5 ]", r#""$a""#] {
        expect(
            &factory(&format!(r#""name": "f", "factory_variables": {variables}"#)),
            "json_ui/factory_variables_not_variables",
            "JSON UI parse failure: factory_variables should all be strings of json variables created higher up the tree.",
            "k/factory/factory_variables",
        );
    }
}

#[test]
fn a_factory_that_is_no_object_is_reported() {
    expect(
        r#""k": { "type": "panel", "factory": [] }"#,
        "json_ui/expected_object",
        "JSON UI parse failure - expected an object.",
        "k/factory",
    );
}

#[test]
fn a_focus_mapping_must_be_an_array() {
    let mapping = |value: &str| format!(r#""k": {{ "type": "button", "focus_mapping": {value} }}"#);
    clean(&mapping(
        r#"[ { "focus_identifier": "a", "focus_change_up": "b" } ]"#,
    ));
    expect(
        &mapping("{}"),
        "json_ui/focus_mapping_not_array",
        "JSON UI parse failure: Expected an array for property 'focus_mapping'.",
        "k/focus_mapping",
    );
}

#[test]
fn a_focus_mapping_entry_must_be_an_object() {
    let mapping = |value: &str| format!(r#""k": {{ "type": "button", "focus_mapping": {value} }}"#);
    expect(
        &mapping("[ 5 ]"),
        "json_ui/focus_mapping_entry_not_object",
        "JSON UI parse failure: Expected an object inside array for property 'focus_mapping'.",
        "k/focus_mapping/0",
    );
}

#[test]
fn a_focus_mapping_entry_needs_an_identifier() {
    let mapping = |value: &str| format!(r#""k": {{ "type": "button", "focus_mapping": {value} }}"#);
    expect(
        &mapping(r#"[ { "focus_change_down": "b" } ]"#),
        "json_ui/no_focus_identifier",
        "JSON UI parse failure: Expected a focus identifier.",
        "k/focus_mapping/0/focus_identifier",
    );
}

/// Each direction alone satisfies the override rule; none is a finding, and so is a blank one.
#[test]
fn a_focus_mapping_entry_needs_an_override_that_is_not_blank() {
    let mapping = |value: &str| format!(r#""k": {{ "type": "button", "focus_mapping": {value} }}"#);
    expect(
        &mapping(r#"[ { "focus_identifier": "a" } ]"#),
        "json_ui/no_focus_direction",
        "JSON UI parse failure: Expected a focus direction override.",
        "k/focus_mapping/0",
    );
    for (key, direction) in [
        ("up", "Up"),
        ("down", "Down"),
        ("left", "Left"),
        ("right", "Right"),
    ] {
        clean(&mapping(&format!(
            r#"[ {{ "focus_identifier": "a", "focus_change_{key}": "b" }} ]"#
        )));
        expect(
            &mapping(&format!(
                r#"[ {{ "focus_identifier": "a", "focus_change_{key}": "" }} ]"#
            )),
            &format!("json_ui/{key}_override_blank"),
            &format!(
                "JSON UI parse failure: {direction} Override set to blank string. This is redundant as blank strings imply no override."
            ),
            &format!("k/focus_mapping/0/focus_change_{key}"),
        );
    }
}

#[test]
fn only_the_four_mapping_types_are_known() {
    let mapping = |members: &str| {
        format!(
            r#""k": {{ "type": "button", "button_mappings": [ {{ "from_button_id": "a", "to_button_id": "b", {members} }} ] }}"#
        )
    };
    for mapping_type in ["global", "pressed", "focused", "double_pressed", "$dynamic"] {
        clean(&mapping(&format!(r#""mapping_type": "{mapping_type}""#)));
    }
    for (written, shown) in [(r#""released""#, "released"), (r#""""#, ""), ("5", "")] {
        expect(
            &mapping(&format!(r#""mapping_type": {written}"#)),
            "json_ui/mapping_type_unrecognized",
            &format!("Unrecognized mapping type String: {shown}"),
            "k/button_mappings/0/mapping_type",
        );
    }
}

/// The game compares one or two strings and maps everything else to a fixed value,
/// silently; we report the value it does not know.
#[test]
fn the_game_s_silent_fallbacks_are_reported() {
    for (definition, at) in [
        (
            r#""k": { "type": "custom", "renderer": "gradient_renderer", "gradient_direction": "diagonal" }"#,
            "k/gradient_direction",
        ),
        (
            r#""k": { "type": "custom", "renderer": "paper_doll_renderer", "rotation": "spin" }"#,
            "k/rotation",
        ),
        (
            r#""k": { "type": "panel", "factory": { "name": "f", "insert_location": "middle" } }"#,
            "k/factory/insert_location",
        ),
        (r#""k": { "anim_type": "spin" }"#, "k/anim_type"),
    ] {
        expect(
            definition,
            "core/invalid_enum_value",
            "invalid enum value",
            at,
        );
    }
    for definition in [
        r#""k": { "type": "custom", "renderer": "gradient_renderer", "gradient_direction": "horizontal" }"#,
        r#""k": { "type": "custom", "renderer": "paper_doll_renderer", "rotation": "custom_y" }"#,
        r#""k": { "type": "panel", "factory": { "name": "f", "insert_location": "back" } }"#,
    ] {
        clean(definition);
    }
}

#[test]
fn a_focus_navigation_mode_must_be_one_the_game_has() {
    for mode in ["", "none", "stop", "contained", "custom"] {
        clean(&format!(
            r#""k": {{ "type": "panel", "focus_navigation_mode_up": "{mode}" }}"#
        ));
    }
    for direction in ["up", "down", "left", "right"] {
        expect(
            &format!(r#""k": {{ "type": "panel", "focus_navigation_mode_{direction}": "wrap" }}"#),
            "json_ui/focus_navigation_invalid",
            "Invalid Input for Focus Navigation",
            &format!("k/focus_navigation_mode_{direction}"),
        );
    }
}

#[test]
fn only_button_event_is_a_sound_event_type() {
    let sounds = |event: &str| {
        format!(
            r#""k": {{ "type": "button", "sounds": [ {{ "sound_name": "random.click"{event} }} ] }}"#
        )
    };
    clean(&sounds(""));
    clean(&sounds(r#", "event_type": "button_event""#));
    expect(
        &sounds(r#", "event_type": "hover""#),
        "json_ui/sound_event_unrecognized",
        "Unrecognized sound event type.\n",
        "k/sounds/0/event_type",
    );
}

#[test]
fn a_renderer_must_be_one_the_game_has() {
    clean(r#""k": { "type": "custom", "renderer": "hud_player_renderer" }"#);
    clean(r#""k": { "type": "custom", "renderer": "$renderer" }"#);
    expect(
        r#""k": { "type": "custom", "renderer": "my_renderer" }"#,
        "json_ui/renderer_unrecognized",
        "Unrecognized renderer: 'my_renderer'",
        "k/renderer",
    );
}

/// The 1.26.70 paper doll reads `coco_presentation` (a string) and `use_live_player` (a bool).
#[test]
fn the_paper_dolls_presentation_members_are_typed() {
    let doll = |members: &str| {
        format!(r#""k": {{ "type": "custom", "renderer": "paper_doll_renderer", {members} }}"#)
    };
    clean(&doll(
        r#""coco_presentation": "ambient", "use_live_player": true"#,
    ));
    expect(
        &doll(r#""coco_presentation": 1"#),
        "json_ui/expected_string",
        "JSON UI parse failure - expected a string.",
        "k/coco_presentation",
    );
    expect(
        &doll(r#""use_live_player": "yes""#),
        "json_ui/expected_bool",
        "JSON UI parse failure - expected a bool.",
        "k/use_live_player",
    );
}

/// The Android 1.26.20 binary logs "Unrecognized renderer" for it; we accept it, because
/// vanilla's own `hud_screen.json` uses it and the Windows retail build has it.
#[test]
fn the_editor_gizmo_renderer_is_accepted() {
    clean(r#""k": { "type": "custom", "renderer": "editor_gizmo_renderer" }"#);
}

#[test]
fn a_debug_colour_must_be_one_the_game_has() {
    check("debug_colours");
    for colour in ["red", "gray", "blue", "green", "yellow", "purple"] {
        clean(&format!(
            r#""k": {{ "type": "panel", "debug": "{colour}" }}"#
        ));
    }
}

#[test]
fn state_controls_must_be_an_array() {
    expect(
        r#""k": { "type": "selection_wheel", "state_controls": {} }"#,
        "json_ui/state_controls_not_array",
        "JSON UI parse failure: Must define state_controls as an array!",
        "k/state_controls",
    );
    clean(r#""k": { "type": "selection_wheel", "state_controls": [ { "control_name": "c" } ] }"#);
}

#[test]
fn images_must_be_an_array() {
    expect(
        r#""k": { "type": "image_cycler", "images": {} }"#,
        "json_ui/images_not_array",
        "JSON UI parse failure: Must define 'images' as an array!",
        "k/images",
    );
    clean(r#""k": { "type": "image_cycler", "images": [ { "texture_path": "t" } ] }"#);
}

#[test]
fn a_font_type_must_be_a_string() {
    clean(
        r#""k": { "type": "label", "text": "t", "font_type": "MinecraftTen", "backup_font_type": "UIFont" }"#,
    );
    expect(
        r#""k": { "type": "label", "text": "t", "font_type": 5 }"#,
        "json_ui/font_type_not_string",
        "JSON UI parse failure: Expected a string for 'font_type'.",
        "k/font_type",
    );
    expect(
        r#""k": { "type": "label", "text": "t", "backup_font_type": [] }"#,
        "json_ui/backup_font_type_not_string",
        "JSON UI parse failure: Expected a string for 'backup_font_type'.",
        "k/backup_font_type",
    );
}

#[test]
fn each_getter_reports_its_type() {
    for (member, text) in [
        (r#""text": 5"#, "JSON UI parse failure - expected a string."),
        (
            r#""shadow": "yes""#,
            "JSON UI parse failure - expected a bool.",
        ),
        (
            r#""layer": "top""#,
            "JSON UI parse failure - expected a number.",
        ),
        (
            r#""layer": true"#,
            "JSON UI parse failure - expected a number.",
        ),
        (
            r#""notify_on_ellipses": "x""#,
            "JSON UI parse failure - expected an array.",
        ),
        (
            r#""color": 5"#,
            "JSON UI parse failure - expected an array or a string.",
        ),
        (
            r#""property_bag": []"#,
            "JSON UI parse failure - expected an object.",
        ),
        (
            r#""anchor_from": 4"#,
            "JSON UI parse failure - expected a string.",
        ),
        (r#""size": 5"#, "JSON UI parse failure - expected an array."),
    ] {
        let found = one(&format!(r#""k": {{ "type": "label", {member} }}"#));
        assert_eq!(
            (found.0, found.1.as_str()),
            (
                if text.ends_with("expected a string.") {
                    "json_ui/expected_string"
                } else if text.ends_with("expected a bool.") {
                    "json_ui/expected_bool"
                } else if text.ends_with("expected a number.") {
                    "json_ui/expected_number"
                } else if text.ends_with("expected an array.") {
                    "json_ui/expected_array"
                } else if text.ends_with("expected an array or a string.") {
                    "json_ui/expected_array_or_string"
                } else {
                    "json_ui/expected_object"
                },
                text
            ),
            "{member}"
        );
    }
    expect(
        r#""k": { "type": "image", "nineslice_size": "4" }"#,
        "json_ui/expected_array_or_number",
        "JSON UI parse failure - expected an array or a number.",
        "k/nineslice_size",
    );
    // the right types, and values the game resolves itself
    clean(
        r##""k": { "type": "label", "text": "t", "shadow": true, "layer": 2, "color": [1, 1, 1], "locked_color": "red",
            "notify_on_ellipses": [], "property_bag": {}, "visible": "#bound", "enabled": "$var", "alpha": "(1 - $x)",
            "line_padding": { "__string": true, "value": "2" } }"##,
    );
    clean(
        r#""k": { "type": "image", "nineslice_size": 4 }, "j": { "type": "image", "nineslice_size": [1, 2, 3, 4] }"#,
    );
}

/// A typeless definition is checked by the key alone.
#[test]
fn a_typeless_definition_is_checked_by_its_keys() {
    assert_eq!(
        one(r#""mixin": { "layer": "top" }"#).1,
        "JSON UI parse failure - expected a number."
    );
}

#[test]
fn an_anchor_must_be_one_the_game_has() {
    check("unknown_anchor");
    for anchor in [
        "top_left",
        "top_middle",
        "top_right",
        "left_middle",
        "center",
        "right_middle",
        "bottom_left",
        "bottom_middle",
        "bottom_right",
    ] {
        clean(&format!(
            r#""k": {{ "type": "panel", "anchor_to": "{anchor}" }}"#
        ));
    }
}

#[test]
fn each_unknown_enum_value_has_its_text() {
    for (definition, text) in [
        (
            r#""k": { "type": "panel", "anchor_to": "middle" }"#,
            "JSON UI unrecognized anchor or alignment value: 'middle'",
        ),
        (
            r#""k": { "type": "label", "text": "t", "text_alignment": "justify" }"#,
            "JSON UI parse failure - Text Alignment value invalid.",
        ),
        (
            r#""k": { "type": "stack_panel", "orientation": "diagonal" }"#,
            "Unknown Orientation value: diagonal",
        ),
        (
            r#""k": { "type": "grid", "grid_rescaling_type": "both" }"#,
            "Unknown Orientation value: both",
        ),
        (
            r#""k": { "type": "slider", "slider_direction": "up" }"#,
            "Unknown Orientation value: up",
        ),
        (
            r#""k": { "type": "panel", "draggable": "yes" }"#,
            "Unknown draggable value: yes",
        ),
        (
            r#""k": { "type": "panel", "priority_rule": "always" }"#,
            "Unknown priority rule value: always",
        ),
        (
            r#""k": { "type": "panel", "toggle_manager_behavior": "toggle" }"#,
            "Unknown toggle manager behavior type value: toggle",
        ),
        // the slider manager logs the toggle manager's text
        (
            r#""k": { "type": "panel", "slider_manager_behavior": "select" }"#,
            "Unknown toggle manager behavior type value: select",
        ),
        (
            r#""k": { "anim_type": "flip_book", "initial_uv": [0, 0], "orientation": "up" }"#,
            "Unknown Orientation value: up",
        ),
    ] {
        let found = one(definition);
        assert_eq!(
            (found.0, found.1.as_str()),
            (
                if text.starts_with("JSON UI unrecognized anchor") {
                    "json_ui/anchor_unrecognized"
                } else if text.starts_with("JSON UI parse failure - Text Alignment") {
                    "json_ui/text_alignment_invalid"
                } else if text.starts_with("Unknown Orientation") {
                    "json_ui/orientation_unknown"
                } else if text.starts_with("Unknown draggable") {
                    "json_ui/draggable_unknown"
                } else if text.starts_with("Unknown priority rule") {
                    "json_ui/priority_rule_unknown"
                } else {
                    "json_ui/toggle_manager_unknown"
                },
                text
            ),
            "{definition}"
        );
    }
    for definition in [
        r#""k": { "type": "label", "text": "t", "text_alignment": "center" }"#,
        r#""k": { "type": "stack_panel", "orientation": "none" }"#,
        r#""k": { "type": "panel", "draggable": "both", "priority_rule": "show_when_controls_are_hidden" }"#,
        r#""k": { "type": "panel", "toggle_manager_behavior": "clear", "slider_manager_behavior": "gather" }"#,
    ] {
        clean(definition);
    }
}

#[test]
fn enums_the_game_ignores_silently_are_not_reported() {
    clean(
        r#""k": { "type": "image", "texture": "t", "clip_direction": "sideways", "color": "mauve" }"#,
    );
    clean(r#""k": { "anim_type": "alpha", "from": 0, "to": 1, "easing": "wobbly" }"#);
}

/// Of the scopes and input modes a mapping compares, only the scope the game does not know is
/// reported.
#[test]
fn only_an_unknown_mapping_scope_is_reported() {
    let stack = one_file(
        r#"{ "k": { "type": "button", "button_mappings": [
            { "mapping_type": "pressed", "scope": "view", "input_mode_condition": "gamepad" },
            { "mapping_type": "pressed", "scope": "global", "input_mode_condition": "not_gamepad" },
            { "mapping_type": "pressed", "scope": "screen" } ] } }"#,
    );
    assert_eq!(
        findings(&stack),
        vec![(
            "core/invalid_enum_value",
            Severity::Info,
            "invalid enum value".to_owned()
        )]
    );
}
