//! The typed views of a resolved definition: its variables, bindings, button mappings and the
//! defaults of its members.

use bedrock_addon_family_json_ui::{
    AnimationType, BindingCondition, BindingType, ButtonMappingType, ControlKind, ControlType,
    ENGINE_VARIABLES, FontSize, InputModeCondition, MappingScope, Orientation, TextAlignment,
    TileDirection, Variables,
};
use bedrock_addon_json::Value;

use crate::common::*;

#[test]
fn a_requires_frame_applies_on_its_platform() {
    let stack = check("requires");
    let k = control(&stack, "a", "k");
    let pocket = Variables::platform(&["$pocket_edition"]);
    assert_eq!(k.variables(&pocket).get("$x"), Some(&Value::from(1_i64)));
    let desktop = Variables::platform(&[]);
    assert_eq!(k.variables(&desktop).get("$x"), Some(&Value::from(2_i64)));
}

#[test]
fn the_game_has_88_engine_variables() {
    assert_eq!(ENGINE_VARIABLES.len(), 88);
}

/// Numeric and not 0, a non-empty string, a non-empty other value.
#[test]
fn a_value_is_true_when_it_is_not_zero_or_empty() {
    let truthy = |text: &str| Variables::default().is_truthy(&json(text));
    for (value, holds) in [
        ("1", true),
        ("0", false),
        ("0.5", true),
        (r#""x""#, true),
        (r#""""#, false),
        ("true", true),
        ("false", false),
        ("null", false),
        ("[1]", true),
        ("[]", false),
        (r#"{ "a": 1 }"#, true),
        ("{}", false),
    ] {
        assert_eq!(truthy(value), holds, "{value}");
    }
}

#[test]
fn a_requires_frame_may_set_a_member() {
    let stack = check("member_in_variables");
    let k = control(&stack, "a", "k");
    let touch = Variables::platform(&["$touch"]);
    assert_eq!(k.value("offset", &touch), Some(json("[0, 5]")));
    assert_eq!(k.value("offset", &Variables::platform(&[])), None);
    // the definition's own member is read before the frame
    assert_eq!(k.value("type", &touch), Some(Value::from("panel")));
}

#[test]
fn a_frame_holds_own_variables_defaults_and_entries() {
    let stack = one_file(
        r#"{ "k": { "type": "panel", "$own": 1, "$fallback|default": 2, "$set|default": 3,
            "$copy": "$outer", "size": "$own",
            "variables": { "$from_object": 4 } } }"#,
    );
    let k = control(&stack, "_root", "k");
    let mut outer = Variables::default();
    outer.set("$set", 9_i64);
    outer.set("$outer", "o");
    let frame = k.variables(&outer);
    assert_eq!(frame.get("$own"), Some(&Value::from(1_i64)));
    assert_eq!(frame.get("$fallback"), Some(&Value::from(2_i64)));
    // a default does not replace a value the enclosing frames define
    assert_eq!(frame.get("$set"), None);
    assert_eq!(frame.get("$copy"), Some(&Value::from("o")));
    assert_eq!(frame.get("$from_object"), Some(&Value::from(4_i64)));
    assert_eq!(k.value("size", &outer), Some(Value::from(1_i64)));
}

#[test]
fn bindings_take_their_defaults() {
    let stack = check("binding_defaults");
    let bindings = control(&stack, "a", "k").bindings();
    assert_eq!(bindings.len(), 3);
    assert_eq!(bindings[0].binding_type, BindingType::Global);
    assert_eq!(bindings[0].condition, BindingCondition::None);
    assert_eq!(bindings[0].name.as_deref(), Some("#x"));
    assert_eq!(bindings[1].binding_type, BindingType::CollectionDetails);
    // an unknown type is treated as `global`
    assert_eq!(bindings[2].binding_type, BindingType::Global);
}

#[test]
fn a_button_mapping_without_type_is_pressed() {
    let stack = check("mapping_without_type");
    let mapping = &control(&stack, "a", "k").button_mappings()[0];
    assert_eq!(mapping.mapping_type, ButtonMappingType::Pressed);
    assert_eq!(mapping.from_button_id, "button.menu_select");
    assert_eq!(mapping.to_button_id, "button.x");
}

/// The game falls back silently for every string it does not compare; we report the
/// unknown scope.
#[test]
fn an_unknown_scope_and_input_mode_fall_back() {
    let stack = check("unknown_scope_and_input_mode");
    let mapping = &control(&stack, "a", "k").button_mappings()[0];
    assert_eq!(mapping.scope, MappingScope::Controller);
    assert_eq!(mapping.input_mode_condition, InputModeCondition::None);
}

#[test]
fn the_compared_scopes_and_input_modes_are_read() {
    let stack = one_file(
        r#"{ "k": { "type": "button", "button_mappings": [
            { "mapping_type": "pressed", "scope": "view", "input_mode_condition": "gamepad" },
            { "mapping_type": "pressed", "scope": "global", "input_mode_condition": "not_gamepad" },
            { "mapping_type": "pressed", "scope": "screen" } ] } }"#,
    );
    let mappings = control(&stack, "_root", "k").button_mappings();
    assert_eq!(mappings[0].scope, MappingScope::View);
    assert_eq!(
        mappings[0].input_mode_condition,
        InputModeCondition::Gamepad
    );
    assert_eq!(mappings[1].scope, MappingScope::Global);
    assert_eq!(
        mappings[1].input_mode_condition,
        InputModeCondition::NotGamepad
    );
    assert_eq!(mappings[2].scope, MappingScope::Controller);
}

#[test]
fn font_size_medium_is_normal() {
    let stack = check("font_size_medium");
    assert_eq!(control(&stack, "a", "k").font_size(), FontSize::Normal);
}

#[test]
fn a_label_s_text_defaults() {
    let stack = check("text_defaults");
    let label = control(&stack, "a", "k");
    assert_eq!(label.font_size(), FontSize::Normal);
    assert!(label.line_padding().abs() < f64::EPSILON);
    assert_eq!(label.text_alignment(), TextAlignment::Left);
    assert_eq!(label.kind(), ControlKind::Control(ControlType::Label));
}

#[test]
fn a_label_reads_its_text_members() {
    let stack = one_file(
        r#"{ "k": { "type": "label", "text": "t", "font_size": "extra_large", "line_padding": 2.5, "text_alignment": "right" } }"#,
    );
    let label = control(&stack, "_root", "k");
    assert_eq!(label.font_size(), FontSize::ExtraLarge);
    assert!((label.line_padding() - 2.5).abs() < f64::EPSILON);
    assert_eq!(label.text_alignment(), TextAlignment::Right);
}

#[test]
fn each_type_s_orientation_defaults() {
    let stack = check("orientation_defaults");
    assert_eq!(
        control(&stack, "a", "stack").orientation(),
        Orientation::Vertical
    );
    assert_eq!(
        control(&stack, "a", "grid").grid_rescaling_type(),
        Orientation::None
    );
    assert_eq!(
        control(&stack, "a", "grid").grid_fill_direction(),
        Orientation::None
    );
    assert_eq!(
        control(&stack, "a", "slider").slider_direction(),
        Orientation::Horizontal
    );
    let book = control(&stack, "a", "book");
    assert_eq!(book.orientation(), Orientation::Horizontal);
    assert_eq!(book.kind(), ControlKind::Animation(AnimationType::FlipBook));
}

#[test]
fn an_orientation_is_read() {
    let stack = one_file(
        r#"{ "s": { "type": "stack_panel", "orientation": "horizontal" }, "g": { "type": "grid", "grid_rescaling_type": "vertical" },
            "l": { "type": "slider", "slider_direction": "vertical" } }"#,
    );
    assert_eq!(
        control(&stack, "_root", "s").orientation(),
        Orientation::Horizontal
    );
    assert_eq!(
        control(&stack, "_root", "g").grid_rescaling_type(),
        Orientation::Vertical
    );
    assert_eq!(
        control(&stack, "_root", "l").slider_direction(),
        Orientation::Vertical
    );
}

#[test]
fn the_initial_alpha_of_each_animated_form() {
    let stack = check("animated_property_forms");
    let ui = stack.ui();
    let alpha = |name: &str| control(&stack, "a", name).initial_alpha(ui);
    assert!(alpha("c1").abs() < f64::EPSILON);
    assert!(alpha("c2").abs() < f64::EPSILON);
    assert!((alpha("c3") - 0.5).abs() < f64::EPSILON);
    assert!((alpha("c4") - 1.0).abs() < f64::EPSILON);
}

#[test]
fn tiled_is_read_in_its_bool_and_axis_forms() {
    let stack = check("tiled_forms");
    let tiled = |name: &str| control(&stack, "a", name).tiled();
    assert_eq!(tiled("t1"), TileDirection::Both);
    assert_eq!(tiled("t2"), TileDirection::X);
    assert_eq!(tiled("t3"), TileDirection::Both);
    assert_eq!(tiled("t4"), TileDirection::None);
    assert_eq!(tiled("t5"), TileDirection::None);
}

#[test]
fn the_other_tiled_forms_are_read() {
    let stack = one_file(
        r#"{ "y": { "type": "image", "tiled": "y" }, "xy": { "type": "image", "tiled": "xy" }, "off": { "type": "image", "tiled": false }, "none": { "type": "image" } }"#,
    );
    assert!(findings(&stack).is_empty());
    assert_eq!(control(&stack, "_root", "y").tiled(), TileDirection::Y);
    assert_eq!(control(&stack, "_root", "xy").tiled(), TileDirection::Both);
    assert_eq!(control(&stack, "_root", "off").tiled(), TileDirection::None);
    assert_eq!(
        control(&stack, "_root", "none").tiled(),
        TileDirection::None
    );
}

#[test]
fn a_negative_number_holds_and_a_comparison_is_strict() {
    let variables = Variables::default();
    assert!(variables.is_truthy(&json("-1")));
    assert!(!variables.is_truthy(&Value::from("(2 > 2)")));
    assert!(variables.is_truthy(&Value::from("(3 > 2)")));
    assert!(!variables.is_truthy(&Value::from("(2 < 2)")));
    assert!(variables.is_truthy(&Value::from("(1 < 2)")));
}

#[test]
fn an_ignored_binding_is_not_registered() {
    let stack = one_file(
        r##"{ "k": { "type": "panel", "bindings": [
            { "binding_name": "#a", "ignored": true },
            { "binding_name": "#b", "ignored": false },
            { "binding_name": "#c" } ] } }"##,
    );
    let names: Vec<_> = control(&stack, "_root", "k")
        .bindings()
        .into_iter()
        .map(|binding| binding.name.unwrap())
        .collect();
    assert_eq!(names, ["#b", "#c"]);
}

#[test]
fn a_binding_condition_is_read() {
    let stack = one_file(
        r##"{ "k": { "type": "panel", "bindings": [ { "binding_name": "#n", "binding_condition": "always_when_visible" } ] } }"##,
    );
    assert_eq!(
        control(&stack, "_root", "k").bindings()[0].condition,
        BindingCondition::AlwaysWhenVisible
    );
}

#[test]
fn a_mapping_type_is_read() {
    let stack = one_file(
        r#"{ "k": { "type": "button", "button_mappings": [ { "mapping_type": "double_pressed" }, { "mapping_type": "focused" }, { "mapping_type": "global" } ] } }"#,
    );
    let types: Vec<_> = control(&stack, "_root", "k")
        .button_mappings()
        .iter()
        .map(|mapping| mapping.mapping_type)
        .collect();
    assert_eq!(
        types,
        [
            ButtonMappingType::DoublePressed,
            ButtonMappingType::Focused,
            ButtonMappingType::Global
        ]
    );
}
