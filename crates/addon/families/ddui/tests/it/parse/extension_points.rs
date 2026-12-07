//! The extension points a root declares: collected from its whole tree, and the
//! `ExtensionPoint` without a string `attribs.name`. What a composition spliced in at a point
//! does across files is the stack's, in `bedrock_addon`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_ddui::{Component, Control, UiRoot};

use crate::common::*;

#[test]
fn extension_points_are_collected_from_the_whole_tree() {
    let text = panel(&format!(
        r#"{{ "component": "Visibility", "children": [ {} ] }},
           {{ "component": "Form.ScrollView", "children": [ {{ "component": "Form.Divider" }}, {} ] }}"#,
        point("demo:slot"),
        point("demo:other")
    ));
    let document = loads(root(&text));
    assert_eq!(document.extension_points(), ["demo:slot", "demo:other"]);
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_name_declared_twice_is_one_extension_point() {
    let text = panel(&format!(
        "{}, {}, {}",
        point("demo:slot"),
        point("demo:other"),
        point("demo:slot")
    ));
    let document = loads(root(&text));
    assert_eq!(document.extension_points(), ["demo:slot", "demo:other"]);
}

#[test]
fn a_root_without_an_extension_point_declares_none() {
    assert!(loads(root(&demo_screen())).extension_points().is_empty());
}

/// From 1.26.60 `ExtensionPoint` is an alternative of `ListContent`, so a point below
/// `Context.List` (or `ScrollableGridLayout`) is read and declared.
#[test]
fn a_point_below_a_context_list_is_declared_from_1_26_60() {
    let text = panel(&format!(
        r#"{{ "component": "Context.List", "children": [ {} ] }},
           {{ "component": "ScrollableGridLayout", "children": [ {} ] }}"#,
        point("demo:listed"),
        point("demo:grid")
    ));
    let document = loads(root_in(&text, &cx(E60, false)));
    assert!(document.diagnostics().is_empty());
    assert_eq!(document.extension_points(), ["demo:listed", "demo:grid"]);
}

/// From 1.26.70 the extension point is `minecraft:extension_point`: declared by its name, and
/// refused without a string one, as `ExtensionPoint` was.
#[test]
fn the_renamed_extension_point_declares_its_name_and_needs_one() {
    let named =
        r#"{ "component": "minecraft:extension_point", "attribs": { "name": "demo:slot" } }"#;
    let document = loads(root70(&panel70(named)));
    assert_eq!(document.extension_points(), ["demo:slot"]);
    let nameless = r#"{ "component": "minecraft:extension_point", "attribs": {} }"#;
    let d = rejects(root70(&panel70(nameless)));
    assert_eq!(
        code_paths(&d),
        [error_at("core/invalid_value", &child70(0))]
    );
}

/// The game's collector throws out of its whole load here and loads no composition at all,
/// with no line. We refuse only the root, with an error at the control: the refusal is one a
/// player sees, and the rest of the load is still worth reading.
#[test]
fn an_extension_point_without_a_string_name_refuses_the_root() {
    let text = panel(
        r#"{ "component": "ExtensionPoint" },
           { "component": "ExtensionPoint", "attribs": {} },
           { "component": "ExtensionPoint", "attribs": { "name": 5 } }"#,
    );
    let d = rejects(root(&text));
    let path = |index: usize| format!("minecraft:ui-root/layout/markup/0/children/{index}");
    assert_eq!(
        code_paths(&d),
        [
            (Severity::Error, "core/invalid_value", path(0)),
            (Severity::Error, "core/invalid_value", path(1)),
            (Severity::Error, "core/invalid_value", path(2)),
        ]
    );
    let spans: Vec<&str> = d
        .iter()
        .filter(|f| f.code.id() == "core/invalid_value")
        .map(|f| spanned(&text, f))
        .collect();
    assert_eq!(spans[0], r#"{ "component": "ExtensionPoint" }"#);
    assert_eq!(
        spans[2],
        r#"{ "component": "ExtensionPoint", "attribs": { "name": 5 } }"#
    );
}

/// Every `attribs` that is no object with a string `name`, beside two that are: each bad one
/// is an error that refuses the root.
#[test]
fn every_attribs_that_is_no_object_with_a_string_name_refuses_the_root() {
    let bad = [
        "null",
        "5",
        r#""demo:slot""#,
        r#"["name"]"#,
        r#"{ "name": null }"#,
        r#"{ "name": ["x"] }"#,
        r#"{ "Name": "x" }"#,
    ];
    let mut controls: Vec<String> = bad
        .iter()
        .map(|attribs| format!(r#"{{ "component": "ExtensionPoint", "attribs": {attribs} }}"#))
        .collect();
    controls.push(point("demo:slot"));
    controls.push(point(""));
    let d = rejects(root(&panel(&controls.join(", "))));
    let refusing: Vec<Coded> = (0..bad.len())
        .map(|index| error_at("core/invalid_value", &child(index)))
        .collect();
    assert_eq!(code_paths(&d), refusing);
}

/// An empty string is a string: the client registers the name `""`.
#[test]
fn a_string_name_declares_a_point_even_empty() {
    let good = [point("demo:slot"), point("")];
    let document = loads(root(&panel(&good.join(", "))));
    assert_eq!(document.extension_points(), ["demo:slot", ""]);
}

#[test]
fn a_nameless_extension_point_in_a_composition_loads() {
    let text = composition_json(
        "demo:c",
        "",
        r#"{ "component": "ExtensionPoint" }, { "component": "ExtensionPoint", "attribs": {} },
           { "component": "ExtensionPoint", "attribs": { "name": 5 } }"#,
    );
    let document = loads(composition(&text));
    assert!(document.diagnostics().is_empty());
    assert_eq!(document.layout.len(), 3);
}

/// Only an `ExtensionPoint` declares a name: `attribs.name` of any other control is that
/// control's own business.
#[test]
fn a_control_that_is_no_extension_point_declares_nothing_with_its_name() {
    let text = panel(&format!(
        r#"{{ "component": "Form.Button", "attribs": {{ "name": "demo:button" }} }},
           {{ "component": "Visibility", "attribs": {{ "name": "demo:shown" }}, "children": [ {} ] }}"#,
        point("demo:slot")
    ));
    let document = loads(root(&text));
    assert!(document.diagnostics().is_empty());
    assert_eq!(document.extension_points(), ["demo:slot"]);
    let named: Vec<(Component, Option<&str>)> = document.layout[0]
        .children()
        .iter()
        .map(|control| (control.component, control.extension_point_name()))
        .collect();
    assert_eq!(
        named,
        [(Component::FormButton, None), (Component::Visibility, None)]
    );
}

/// In a control built by hand, too, only an `ExtensionPoint` has an extension point name.
#[test]
fn only_an_extension_point_built_by_hand_has_an_extension_point_name() {
    let attribs = bedrock_addon_json::from_str_jsonc(r#"{"name": "demo:built"}"#).ok();
    for component in Component::ALL {
        let mut control = Control::new(component);
        control.attribs.clone_from(&attribs);
        assert_eq!(
            control.extension_point_name(),
            matches!(
                component,
                Component::ExtensionPoint | Component::MinecraftExtensionPoint
            )
            .then_some("demo:built"),
            "{component:?}"
        );
    }
}

/// The names are read from the value as it stands, so an edited root answers for its edit.
#[test]
fn extension_points_follow_the_tree_as_built() {
    let mut named = Control::new(Component::ExtensionPoint);
    named.attribs = bedrock_addon_json::from_str_jsonc(r#"{"name": "demo:built"}"#).ok();
    assert!(named.attribs.is_some());
    let root = UiRoot::new(
        bedrock_addon_core::id::UiRootId::parse("demo:built"),
        vec![Control::with_children(
            Component::Panel,
            vec![Control::new(Component::ExtensionPoint), named],
        )],
    );
    assert_eq!(root.extension_points(), ["demo:built"]);
}

/// A root built by hand stands at the screen.
#[test]
fn a_built_root_s_root_point_is_the_screen() {
    let root = UiRoot::new(
        bedrock_addon_core::id::UiRootId::parse("demo:built"),
        Vec::new(),
    );
    assert_eq!(root.attribs.root_point, "minecraft:screen");
}
