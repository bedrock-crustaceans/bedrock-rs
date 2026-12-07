//! Write-back: a document that loads is written as its author wrote it (the written text
//! equals the input as JSON values, member for member) and reads back equal.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::{UiCompositionId, UiRootId};
use bedrock_addon_family_ddui::{Component, Control, UiComposition, UiRoot};
use bedrock_addon_test_support::json;

use crate::common::*;

/// The six chest-like roots of the 1.26.70 base game, on their own engine.
// Source: 1.26.70 `resource_packs/vanilla_1.21.130/ddui/root/`.
#[test]
fn the_1_26_70_vanilla_roots_write_back_as_authored() {
    let files = fixture_files("vanilla_1_26_70/root");
    assert_eq!(files.len(), 6);
    for (_, text) in &files {
        root_round_trips(text, E70, true);
    }
}

/// The script-UI roots of 1.26.70, on their own engine: the form and the message box with the
/// renamed controls, and `mc_custom_form` with the top-level members of the `McForm*` ones.
// Source: 1.26.70 `resource_packs/script_ui/ddui/root/`.
#[test]
fn the_1_26_70_script_ui_roots_write_back_as_authored() {
    let files = fixture_files("script_ui_1_26_70/root");
    assert_eq!(files.len(), 3);
    for (_, text) in &files {
        root_round_trips(text, E70, true);
    }
}

#[test]
fn a_composition_writes_back_as_authored() {
    let markup = r#"{ "component": "minecraft:form_button", "attribs": { "label": "x" } }, { "component": "minecraft:visibility", "attribs": null, "children": [] }"#;
    for (attribs, builtin, id) in [
        ("", false, "demo:c"),
        (r#""extension_point": "demo:slot""#, true, "minecraft:c"),
    ] {
        let text = composition_json70(id, attribs, markup);
        let cx = cx(E70, builtin);
        let document = loads(composition_in(&text, &cx));
        let written = document.to_json().expect("writes");
        assert_eq!(json(&written), json(&text));
        assert_eq!(
            loads(composition_in(&written, &cx)).value(),
            document.value()
        );
    }
}

/// Nothing is invented: an absent `attribs` and an absent `children` stay absent, an empty or
/// `null` one stays written.
#[test]
fn absent_members_stay_absent_and_empty_ones_stay_written() {
    let text = panel70(
        r#"{ "component": "minecraft:form_button" }, { "component": "minecraft:form_button", "attribs": {} },
           { "component": "minecraft:form_button", "attribs": null },
           { "component": "minecraft:visibility", "children": [] }, { "component": "minecraft:visibility", "attribs": [], "children": [ { "component": "Panel.Spacing" } ] }"#,
    );
    let written = loads(root70(&text)).to_json().unwrap();
    assert_eq!(json(&written), json(&text));
    assert_eq!(written.matches("attribs").count(), 4, "{written}");
    assert_eq!(written.matches("children").count(), 3, "{written}");
}

/// A built root writes what the reader takes.
#[test]
fn a_built_document_writes_text_that_loads_equal() {
    let mut text_control = Control::new(Component::PanelText);
    text_control.attribs = Some(json(r#"{ "text": "hi" }"#));
    let built = UiRoot::new(
        UiRootId::parse("demo:built"),
        vec![Control::with_children(Component::Panel, vec![text_control])],
    );
    let written = built.to_json().expect("writes");
    assert_eq!(
        json(&written),
        json(
            r#"{ "format_version": "1.21.130", "minecraft:ui-root": {
                 "description": { "identifier": "demo:built" },
                 "attribs": { "root_point": "minecraft:screen" },
                 "layout": [ { "component": "Panel", "children": [ { "component": "Panel.Text", "attribs": { "text": "hi" } } ] } ] } }"#
        )
    );
    assert_eq!(*loads(root70(&written)).value(), built);
}

/// A built composition writes its `attribs`, required even when empty, and reads back equal.
#[test]
fn a_built_composition_writes_its_empty_attribs() {
    let built = UiComposition::new(
        UiCompositionId::parse("demo:extra"),
        vec![Control::new(Component::MinecraftFormDivider)],
    );
    let written = built.to_json().expect("writes");
    assert!(
        json(&written)
            .as_object()
            .unwrap()
            .get("minecraft:ui-composition")
            .unwrap()
            .as_object()
            .unwrap()
            .get("attribs")
            .is_some()
    );
    assert_eq!(*loads(composition70(&written)).value(), built);
}

/// `to_json` has no engine: it writes for the newest catalogue, whose `Container.Slot` is
/// there and whose `Container.Item` is not.
#[test]
fn the_writer_takes_a_tree_of_the_newest_catalogue() {
    let tree = UiRoot::new(
        UiRootId::parse("demo:screen"),
        vec![Control::with_children(
            Component::Panel,
            vec![Control::with_children(
                Component::MinecraftContextList,
                vec![Control::new(Component::ContainerSlot)],
            )],
        )],
    );
    let written = tree.to_json().expect("the newest catalogue takes it");
    assert_eq!(*loads(root70(&written)).value(), tree);
}

/// The largest double itself is written as authored.
#[test]
fn the_largest_double_in_attribs_writes_back_as_authored() {
    for token in ["1.7976931348623157e308", "-1.7976931348623157e308", "1e39"] {
        let text = slider70(token);
        let written = loads(root70(&text)).to_json().expect("writes");
        assert_eq!(json(&written), json(&text), "{token}");
    }
}

/// The widest integers 64 bits hold are held and written as authored, digit for digit.
#[test]
fn the_widest_64_bit_integers_in_attribs_write_back_as_authored() {
    for token in ["18446744073709551615", "-9223372036854775808"] {
        let text = slider70(token);
        let document = loads(root70(&text));
        assert_eq!(found(document.diagnostics()), [], "{token}");
        let written = document.to_json().expect("writes");
        assert_eq!(json(&written), json(&text), "{token}");
        assert_eq!(written.matches(token).count(), 2, "{token}\n{written}");
    }
}

/// An integer beyond 64 bits is held as the nearest double, so it is written as the shortest
/// decimal of that double, and that text reads back to the same value.
#[test]
fn an_integer_beyond_64_bits_in_attribs_is_written_as_the_shortest_decimal_of_its_double() {
    for (token, _, spelt) in BEYOND_64_BITS {
        let text = slider70(token);
        let document = loads(root70(&text));
        let written = document.to_json().expect("a loaded document is written");
        // The author's digits are respelt: the shortest decimal of the double, twice.
        assert!(!written.contains(token), "{token}\n{written}");
        assert_eq!(written.matches(spelt).count(), 2, "{token}\n{written}");
        assert_eq!(json(&written), json(&text), "{token}");
        let again = loads(root70(&written));
        assert_eq!(found(again.diagnostics()), [], "{token}\n{written}");
        assert_eq!(again.value(), document.value(), "{token}");
        assert_eq!(again.to_json().expect("writes again"), written);
    }
}

/// A string of digits is a string: held and written as one, whatever its length, and a
/// number beside it is still read.
#[test]
fn a_long_string_of_digits_in_attribs_stays_a_string() {
    let text = panel70(
        r#"{ "component": "minecraft:form_slider", "attribs": { "id": "123456789012345678901234567890", "n": 7 } }"#,
    );
    let document = loads(root70(&text));
    assert_eq!(found(document.diagnostics()), []);
    let written = document.to_json().expect("writes");
    assert_eq!(json(&written), json(&text));
}

/// Mojang's `McFormTextField_LoadAndSave` control, written back with its members at the top.
#[test]
fn an_mc_text_field_writes_back_as_authored() {
    let text = root_json70(
        "demo:screen",
        r#"{ "component": "minecraft:form.panel", "children": [
            { "component": "minecraft:form.textfield", "value": "Player name", "label": "Enter a name", "max_length": 32 } ] }"#,
    );
    let written = loads(root70(&text)).to_json().expect("writes");
    assert_eq!(json(&written), json(&text));
}

/// A built `McForm` control writes its members at the top of the control, and what is written
/// reads back equal.
#[test]
fn a_built_mc_form_panel_writes_its_members_beside_its_component() {
    let mut checkbox = Control::new(Component::McFormCheckbox);
    checkbox.mc.checked = Some(false);
    let mut panel = Control::with_children(Component::McFormPanel, vec![checkbox]);
    panel.mc.style_id = Some("modalForm".to_owned());
    let built = UiRoot::new(UiRootId::parse("demo:built"), vec![panel]);
    let written = built.to_json().expect("writes");
    assert_eq!(
        json(&written),
        json(
            r#"{ "format_version": "1.21.130", "minecraft:ui-root": {
                 "description": { "identifier": "demo:built" },
                 "attribs": { "root_point": "minecraft:screen" },
                 "layout": [ { "component": "minecraft:form.panel", "style_id": "modalForm",
                               "children": [ { "component": "minecraft:primitive_checkbox", "checked": false } ] } ] } }"#
        )
    );
    assert_eq!(*loads(root70(&written)).value(), built);
}
