//! Write-back: a document that loads is written as its author wrote it (the written text
//! equals the input as JSON values, member for member) and reads back equal.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::{UiCompositionId, UiRootId};
use bedrock_addon_family_ddui::{Component, Control, UiComposition, UiRoot};
use bedrock_addon_test_support::json;

use crate::common::*;

/// The eight roots of the 1.26.20 base game, on a 1.26.20 engine.
// Source: GDK Dev-1.26.2004 `data/resource_packs/vanilla_1.21.130/ddui/root/`.
#[test]
fn the_1_26_20_vanilla_roots_write_back_as_authored() {
    let files = fixture_files("vanilla_1_26_20/root");
    assert_eq!(files.len(), 8);
    for (_, text) in &files {
        root_round_trips(text, E20, true);
    }
}

/// The 1.26.45 copies of the vanilla roots, on their own engine.
// Source: GDK Retail-1.26.4501 `data/resource_packs/vanilla_1.21.130/ddui/root/`.
#[test]
fn the_1_26_45_vanilla_roots_write_back_as_authored() {
    let files = fixture_files("vanilla_1_26_45/root");
    assert_eq!(files.len(), 8);
    for (_, text) in &files {
        root_round_trips(text, E45, true);
    }
}

/// The two script-UI roots of 1.26.60, on their own engine.
// Source: 1.26.60 `resource_packs/script_ui/ddui/root/`.
#[test]
fn the_1_26_60_script_ui_roots_write_back_as_authored() {
    let files = fixture_files("script_ui_1_26_60/root");
    assert_eq!(files.len(), 2);
    for (_, text) in &files {
        root_round_trips(text, E60, true);
    }
}

/// The functional-test root, from a shipped pack.
// Source: GDK Dev-1.26.2004 `data/test/assets/OreUIDataDrivenScreenTests/TestRP/ddui/root/`.
#[test]
fn the_test_pack_s_root_writes_back_as_authored() {
    root_round_trips(&fixture("test_pack/root/testpack_form.json"), E20, true);
}

#[test]
fn a_composition_writes_back_as_authored() {
    let markup = r#"{ "component": "Form.Button", "attribs": { "label": "x" } }, { "component": "Visibility", "attribs": null, "children": [] }"#;
    for (attribs, builtin, id) in [
        ("", false, "demo:c"),
        (r#""extension_point": "demo:slot""#, true, "minecraft:c"),
    ] {
        let text = composition_json(id, attribs, markup);
        let cx = cx(E20, builtin);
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
    let text = panel(
        r#"{ "component": "Form.Button" }, { "component": "Form.Button", "attribs": {} },
           { "component": "Form.Button", "attribs": null },
           { "component": "Visibility", "children": [] }, { "component": "Visibility", "attribs": [], "children": [ { "component": "Panel.Spacing" } ] }"#,
    );
    let written = loads(root(&text)).to_json().unwrap();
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
                 "layout": { "markup": [ { "component": "Panel", "children": [ { "component": "Panel.Text", "attribs": { "text": "hi" } } ] } ] } } }"#
        )
    );
    assert_eq!(*loads(root(&written)).value(), built);
}

/// A built composition writes its `attribs`, required even when empty, and reads back equal.
#[test]
fn a_built_composition_writes_its_empty_attribs() {
    let built = UiComposition::new(
        UiCompositionId::parse("demo:extra"),
        vec![Control::new(Component::FormDivider)],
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
    assert_eq!(*loads(composition(&written)).value(), built);
}

/// The catalogue is the engine's and `to_json` has no engine: a tree some catalogue accepts
/// whole is written.
#[test]
fn the_writer_takes_a_tree_that_one_catalogue_accepts_whole() {
    let list = |below: Vec<Control>| {
        UiRoot::new(
            UiRootId::parse("demo:screen"),
            vec![Control::with_children(
                Component::Panel,
                vec![Control::with_children(Component::ContextList, below)],
            )],
        )
    };
    let old = list(vec![Control::new(Component::ContainerItem)]);
    let written = old.to_json().expect("the 1.26.20 catalogue takes it");
    assert_eq!(*loads(root(&written)).value(), old);
    let new = list(vec![Control::new(Component::ContainerSlot)]);
    let written = new.to_json().expect("the 1.26.45 catalogue takes it");
    assert_eq!(*loads(root_in(&written, &cx(E45, false))).value(), new);
}

/// The largest double itself is written as authored.
#[test]
fn the_largest_double_in_attribs_writes_back_as_authored() {
    for token in ["1.7976931348623157e308", "-1.7976931348623157e308", "1e39"] {
        let text = slider(token);
        let written = loads(root(&text)).to_json().expect("writes");
        assert_eq!(json(&written), json(&text), "{token}");
    }
}

/// The widest integers 64 bits hold are held and written as authored, digit for digit.
#[test]
fn the_widest_64_bit_integers_in_attribs_write_back_as_authored() {
    for token in ["18446744073709551615", "-9223372036854775808"] {
        let text = slider(token);
        let document = loads(root(&text));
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
        let text = slider(token);
        let document = loads(root(&text));
        let written = document.to_json().expect("a loaded document is written");
        // The author's digits are respelt: the shortest decimal of the double, twice.
        assert!(!written.contains(token), "{token}\n{written}");
        assert_eq!(written.matches(spelt).count(), 2, "{token}\n{written}");
        assert_eq!(json(&written), json(&text), "{token}");
        let again = loads(root(&written));
        assert_eq!(found(again.diagnostics()), [], "{token}\n{written}");
        assert_eq!(again.value(), document.value(), "{token}");
        assert_eq!(again.to_json().expect("writes again"), written);
    }
}

/// A string of digits is a string: held and written as one, whatever its length, and a
/// number beside it is still read.
#[test]
fn a_long_string_of_digits_in_attribs_stays_a_string() {
    let text = panel(
        r#"{ "component": "Form.Slider", "attribs": { "id": "123456789012345678901234567890", "n": 7 } }"#,
    );
    let document = loads(root(&text));
    assert_eq!(found(document.diagnostics()), []);
    let written = document.to_json().expect("writes");
    assert_eq!(json(&written), json(&text));
}
