//! The controls of a markup on the 1.26.20 catalogue: `component`, `attribs` and `children`,
//! and which control may stand where. Every finding is an error and the file is not loaded.

use bedrock_addon_family_ddui::{Component, McMembers};

use crate::common::*;

#[test]
fn attribs_are_held_opaque() {
    let text = panel(
        r#"{ "component": "Form.Button", "attribs": { "label": 5, "anything": { "$path": "$.x" }, "nested": [1, {}] } }"#,
    );
    let document = loads(root(&text));
    assert!(document.diagnostics().is_empty());
    let button = &document.layout[0].children()[0];
    assert_eq!(button.component, Component::FormButton);
    let attribs = button.attribs.as_ref().unwrap().as_object().unwrap();
    assert_eq!(attribs.len(), 3);
    assert!(attribs.get("nested").unwrap().as_array().is_some());
    assert_eq!(button.children, None);
}

/// Any JSON value is an `attribs`, not only an object.
#[test]
fn attribs_of_any_json_type_load() {
    for attribs in ["null", "5", r#""text""#, "[]", "true", "{}"] {
        let text = panel(&format!(
            r#"{{ "component": "Form.Button", "attribs": {attribs} }}"#
        ));
        let document = loads(root(&text));
        assert!(
            document.layout[0].children()[0].attribs.is_some(),
            "{attribs}"
        );
    }
}

#[test]
fn attribs_on_a_type_that_binds_none_is_an_unknown_member() {
    for name in ["Panel.Spacing", "Panel.Decoration", "Form.Divider"] {
        let text = panel(&format!(r#"{{ "component": "{name}", "attribs": {{}} }}"#));
        let d = rejects(root(&text));
        assert_eq!(
            code_paths(&d),
            [error_at(
                "core/unrecognized_field",
                &format!("{}/attribs", child(0))
            )],
            "{name}"
        );
        assert_eq!(spanned(&text, d.iter().next().unwrap()), "{}");
        loads(root(&panel(&format!(r#"{{ "component": "{name}" }}"#))));
    }
    // `Container.Layout` binds `children` and no `attribs`.
    let text = root_json(
        "demo:screen",
        r#"{ "component": "Container.Layout", "attribs": {}, "children": [] }"#,
    );
    assert_eq!(
        refused(&text),
        [error_at(
            "core/unrecognized_field",
            "minecraft:ui-root/layout/markup/0/attribs"
        )]
    );
}

#[test]
fn children_on_a_leaf_is_an_unknown_member() {
    for name in [
        "Form.Button",
        "ExtensionPoint",
        "Panel.Text",
        "Panel.CloseButton",
        "Form.Dropdown",
        "Form.Slider",
        "Form.Switch",
        "Form.TextField",
        "Form.Divider",
    ] {
        let text = panel(&format!(
            r#"{{ "component": "{name}", "attribs": {{ "name": "x" }}, "children": [] }}"#
        ));
        let got = refused(&text);
        assert!(
            got.contains(&error_at(
                "core/unrecognized_field",
                &format!("{}/children", child(0))
            )),
            "{name}: {got:?}"
        );
    }
    assert_eq!(
        refused(&panel(r#"{ "component": "Form.Button", "children": [] }"#)),
        [error_at(
            "core/unrecognized_field",
            &format!("{}/children", child(0))
        )]
    );
}

/// A member named `extra` is as unknown as any other.
#[test]
fn a_member_named_extra_is_an_unknown_member() {
    let text = panel(r#"{ "component": "Form.Button", "extra": {} }"#);
    assert_eq!(
        refused(&text),
        [error_at(
            "core/unrecognized_field",
            &format!("{}/extra", child(0))
        )]
    );
}

#[test]
fn a_container_without_children_is_refused() {
    assert_eq!(
        refused(&root_json("demo:screen", r#"{ "component": "Panel" }"#)),
        [error_at(
            "core/missing_required_field",
            "minecraft:ui-root/layout/markup/0/children"
        )]
    );
    for name in [
        "Context.List",
        "Container.FixedGridLayout",
        "Form.ScrollView",
        "Visibility",
    ] {
        let text = panel(&format!(r#"{{ "component": "{name}" }}"#));
        assert_eq!(
            refused(&text),
            [error_at(
                "core/missing_required_field",
                &format!("{}/children", child(0))
            )],
            "{name}"
        );
    }
    for name in ["Context", "Container.Layout"] {
        let text = root_json("demo:screen", &format!(r#"{{ "component": "{name}" }}"#));
        assert_eq!(
            refused(&text),
            [error_at(
                "core/missing_required_field",
                "minecraft:ui-root/layout/markup/0/children"
            )],
            "{name}"
        );
    }
}

#[test]
fn empty_children_load() {
    let document = loads(root(&root_json(
        "demo:screen",
        r#"{ "component": "Panel", "children": [] }"#,
    )));
    assert_eq!(document.layout[0].children, Some(Vec::new()));
}

#[test]
fn panel_text_without_attribs_is_refused() {
    let d = rejects(root(&panel(r#"{ "component": "Panel.Text" }"#)));
    assert_eq!(
        code_paths(&d),
        [error_at(
            "core/missing_required_field",
            &format!("{}/attribs", child(0))
        )]
    );
}

#[test]
fn a_control_must_write_its_component() {
    let text = panel(r#"{ "attribs": {} }, {}"#);
    assert_eq!(
        refused(&text),
        [
            error_at(
                "core/missing_required_field",
                &format!("{}/component", child(0))
            ),
            error_at(
                "core/missing_required_field",
                &format!("{}/component", child(1))
            ),
        ]
    );
}

/// A wrong JSON type for a control, its `component` and its `children`.
#[test]
fn a_wrong_type_for_a_member_of_a_control_is_refused() {
    assert_eq!(
        refused(&panel("5")),
        [error_at("core/invalid_type", &child(0))]
    );
    assert_eq!(
        refused(&panel(
            r#"{ "component": 5 }, { "component": ["Panel.Text"] }"#
        )),
        [
            error_at("core/invalid_type", &format!("{}/component", child(0))),
            error_at("core/invalid_type", &format!("{}/component", child(1))),
        ]
    );
    assert_eq!(
        refused(&panel(r#"{ "component": "Visibility", "children": {} }"#)),
        [error_at(
            "core/invalid_type",
            &format!("{}/children", child(0))
        )]
    );
    assert_eq!(
        refused(&panel(r#"{ "component": "Visibility", "children": null }"#)),
        [error_at(
            "core/invalid_type",
            &format!("{}/children", child(0))
        )]
    );
}

#[test]
fn an_unknown_component_is_refused() {
    let text = panel(r#"{ "component": "Form.Label" }"#);
    let d = rejects(root(&text));
    assert_eq!(
        code_paths(&d),
        [error_at(
            "core/invalid_value",
            &format!("{}/component", child(0))
        )]
    );
    assert_eq!(spanned(&text, d.iter().next().unwrap()), r#""Form.Label""#);
}

#[test]
fn a_component_outside_its_parent_s_set_is_refused() {
    // `Container.Item` directly under `Panel`.
    assert_eq!(
        refused(&panel(r#"{ "component": "Container.Item" }"#)),
        [error_at(
            "core/invalid_value",
            &format!("{}/component", child(0))
        )]
    );
    // `Panel.CloseButton` under `Context.List`.
    assert_eq!(
        refused(&panel(
            r#"{ "component": "Context.List", "children": [ { "component": "Panel.CloseButton" } ] }"#
        )),
        [error_at(
            "core/invalid_value",
            &format!("{}/children/0/component", child(0))
        )]
    );
    // `ExtensionPoint` under `Context.List`.
    assert_eq!(
        refused(&panel(
            r#"{ "component": "Context.List", "children": [ { "component": "ExtensionPoint", "attribs": { "name": "x" } } ] }"#
        )),
        [error_at(
            "core/invalid_value",
            &format!("{}/children/0/component", child(0))
        )]
    );
    // `Panel` under `Panel`.
    assert_eq!(
        refused(&panel(r#"{ "component": "Panel", "children": [] }"#)),
        [error_at(
            "core/invalid_value",
            &format!("{}/component", child(0))
        )]
    );
    // `Form.Button` at the top of a root's markup.
    assert_eq!(
        refused(&root_json(
            "demo:screen",
            r#"{ "component": "Form.Button" }"#
        )),
        [error_at(
            "core/invalid_value",
            "minecraft:ui-root/layout/markup/0/component"
        )]
    );
}

/// A composition's markup is panel content: no `Panel`, no `Container.Item`, no `Context`.
#[test]
fn a_composition_s_markup_takes_panel_content_only() {
    for misplaced in [
        r#"{ "component": "Panel", "children": [] }"#,
        r#"{ "component": "Container.Item" }"#,
        r#"{ "component": "Context", "children": [] }"#,
    ] {
        let d = rejects(composition(&composition_json("demo:c", "", misplaced)));
        assert_eq!(
            code_paths(&d),
            [error_at(
                "core/invalid_value",
                "minecraft:ui-composition/layout/markup/0/component"
            )],
            "{misplaced}"
        );
    }
}

/// Several misplaced controls in one file, and a good one between them: each is reported and
/// what stands below a misplaced control is still read.
#[test]
fn every_misplaced_control_of_a_file_is_reported() {
    let text = panel(
        r#"{ "component": "Container.Item" }, { "component": "Form.Divider" },
           { "component": "Panel", "children": [ { "component": "Panel.Text" } ] },
           { "component": "Form.Label", "children": [ { "component": "Nope" } ] }"#,
    );
    assert_eq!(
        refused(&text),
        [
            error_at("core/invalid_value", &format!("{}/component", child(0))),
            error_at("core/invalid_value", &format!("{}/component", child(2))),
            error_at(
                "core/missing_required_field",
                &format!("{}/children/0/attribs", child(2))
            ),
            error_at("core/invalid_value", &format!("{}/component", child(3))),
        ]
    );
}

#[test]
fn a_grid_takes_items_and_lists() {
    let text = panel(
        r#"{ "component": "Container.FixedGridLayout", "children": [
              { "component": "Context.List", "children": [ { "component": "Container.Item" } ] },
              { "component": "Container.Item", "attribs": { "item": 1 } } ] }"#,
    );
    let document = loads(root(&text));
    let grid = &document.layout[0].children()[0];
    assert_eq!(grid.component, Component::ContainerFixedGridLayout);
    assert_eq!(grid.children().len(), 2);
    assert_eq!(
        grid.children()[0].children()[0].component,
        Component::ContainerItem
    );
}

/// Nothing but items and lists stands directly in a grid.
#[test]
fn a_grid_refuses_any_other_control() {
    let text = panel(
        r#"{ "component": "Container.FixedGridLayout", "children": [ { "component": "Form.Button" } ] }"#,
    );
    assert_eq!(
        refused(&text),
        [error_at(
            "core/invalid_value",
            &format!("{}/children/0/component", child(0))
        )]
    );
}

#[test]
fn contexts_and_layouts_nest() {
    let text = root_json(
        "demo:screen",
        r#"{ "component": "Container.Layout", "children": [ { "component": "Context", "children": [
             { "component": "Context", "attribs": { "data": { "$path": "$.x" } }, "children": [ { "component": "Panel", "children": [] } ] } ] } ] }"#,
    );
    let document = loads(root(&text));
    let mut control = &document.layout[0];
    let mut seen = vec![control.component];
    while let Some(next) = control.children().first() {
        seen.push(next.component);
        control = next;
    }
    assert_eq!(
        seen,
        [
            Component::ContainerLayout,
            Component::Context,
            Component::Context,
            Component::Panel
        ]
    );
}

#[test]
fn a_component_name_is_compared_with_case() {
    assert_eq!(
        refused(&root_json(
            "demo:screen",
            r#"{ "component": "panel", "children": [] }"#
        )),
        [error_at(
            "core/invalid_value",
            "minecraft:ui-root/layout/markup/0/component"
        )]
    );
}

/// A member written twice in a control: a span after the blanked copy is where the file has
/// it.
#[test]
fn a_finding_after_a_member_written_twice_keeps_its_place_in_the_file() {
    let text = panel(
        r#"{ "component": "Form.Button", "component": "Form.Divider" }, { "component": "Nope" }"#,
    );
    let d = rejects(root(&text));
    assert_eq!(
        code_paths(&d),
        [error_at(
            "core/invalid_value",
            &format!("{}/component", child(1))
        )]
    );
    assert_eq!(spanned(&text, d.iter().next().unwrap()), r#""Nope""#);
}

/// Of a member written twice in a control the last stands.
#[test]
fn of_a_component_written_twice_the_last_stands() {
    let text = panel(r#"{ "component": "Nope", "component": "Form.Divider" }"#);
    assert_eq!(
        loads(root(&text)).layout[0].children()[0].component,
        Component::FormDivider
    );
}

/// Mojang's `FormControls_Load_AllNewFormControlNames`: the four controls that bind `attribs`
/// only, in a `minecraft:form_panel`.
#[test]
fn the_form_controls_of_1_26_70_keep_their_attribs() {
    let text = root_json70(
        "demo:screen",
        r#"{ "component": "minecraft:form_panel", "children": [
            { "component": "minecraft:form_dropdown", "attribs": { "options": [] } },
            { "component": "minecraft:form_slider", "attribs": {} },
            { "component": "minecraft:form_switch", "attribs": {} },
            { "component": "minecraft:form_textfield", "attribs": {} } ] }"#,
    );
    let document = loads(root70(&text));
    let panel = &document.layout[0];
    let kept: Vec<(Component, bool)> = panel
        .children()
        .iter()
        .map(|control| (control.component, control.attribs.is_some()))
        .collect();
    assert_eq!(
        kept,
        [
            (Component::MinecraftFormDropdown, true),
            (Component::MinecraftFormSlider, true),
            (Component::MinecraftFormSwitch, true),
            (Component::MinecraftFormTextField, true),
        ]
    );
}

/// An `McForm` control has no `attribs`: its members are at the top of the control.
#[test]
fn an_mc_form_text_refuses_attribs() {
    let text = root_json70(
        "demo:screen",
        r#"{ "component": "minecraft:form.panel", "children": [ { "component": "minecraft:form.text", "attribs": {} } ] }"#,
    );
    assert_eq!(
        refused_on(&text, E70),
        [error_at(
            "core/unrecognized_field",
            &format!("{ROOT_KEY}/layout/0/children/0/attribs")
        )]
    );
}

/// Mojang's `McComponents_LoadWithoutProperties_TypedAttributesRemainAbsent`: a member that is
/// not written is absent, not defaulted.
#[test]
fn mc_controls_without_members_read_absent() {
    let text = root_json70(
        "demo:screen",
        r#"{ "component": "minecraft:form.panel", "children": [
            { "component": "minecraft:form.text" },
            { "component": "minecraft:primitive_checkbox" },
            { "component": "minecraft:form.textfield" } ] }"#,
    );
    let document = loads(root70(&text));
    let panel = &document.layout[0];
    assert_eq!(panel.mc, McMembers::default());
    let below: Vec<(Component, &McMembers)> = panel
        .children()
        .iter()
        .map(|control| (control.component, &control.mc))
        .collect();
    assert_eq!(
        below,
        [
            (Component::McFormText, &McMembers::default()),
            (Component::McFormCheckbox, &McMembers::default()),
            (Component::McFormTextField, &McMembers::default()),
        ]
    );
}

/// The vanilla `mc_custom_form.json`: an explicit `false` and an empty string are present.
// Source: 1.26.70 `resource_packs/script_ui/ddui/root/mc_custom_form.json`.
#[test]
fn an_mc_form_panel_keeps_false_and_empty_members() {
    let files = fixture_files("script_ui_1_26_70/root");
    let document = loads(root_in(
        fixture_text(&files, "mc_custom_form.json"),
        &cx(E70, true),
    ));
    let panel = &document.layout[0];
    assert_eq!(panel.mc.style_id.as_deref(), Some("modalForm"));
    let below = panel.children();
    assert_eq!(below[4].mc.checked, Some(true));
    assert_eq!(below[6].mc.checked, Some(false));
    let field = &below[8];
    assert_eq!(field.component, Component::McFormTextField);
    assert_eq!(field.mc.value.as_deref(), Some(""));
    assert_eq!(field.mc.label.as_deref(), Some("Enter text"));
    assert_eq!(field.mc.max_length, Some(32));
    assert_eq!(below[3].mc.text.as_deref(), Some("Checkbox 1"));
    assert_eq!(below[3].attribs, None);
}
