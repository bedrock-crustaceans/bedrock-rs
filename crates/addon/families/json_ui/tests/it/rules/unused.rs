//! The keys no component of a control's type reads, and the keys that are exempt.

use crate::common::*;

#[test]
fn an_animation_key_its_type_does_not_read_is_unused() {
    let unused = |definition: &str| -> Vec<String> {
        lint(definition)
            .into_iter()
            .filter(|f| f.0 == "core/unused_property")
            .map(|f| f.2)
            .collect()
    };
    for key in [
        "fps",
        "frame_count",
        "frame_step",
        "reversible",
        "orientation",
        "looping",
    ] {
        assert_eq!(
            unused(&format!(r#""k": {{ "anim_type": "alpha", "{key}": 1 }}"#)),
            [format!("k/{key}")]
        );
    }
    assert_eq!(
        unused(r#""k": { "anim_type": "alpha", "initial_uv": [0, 0] }"#),
        ["k/initial_uv"]
    );
    assert_eq!(
        unused(r#""k": { "anim_type": "uv", "scale_from_starting_alpha": true }"#),
        ["k/scale_from_starting_alpha"]
    );
    assert!(unused(r#""k": { "anim_type": "alpha", "scale_from_starting_alpha": true, "duration": 1, "next": "@a.k" }"#).is_empty());
    assert!(
        unused(r#""k": { "anim_type": "aseprite_flip_book", "initial_uv": [0, 0] }"#).is_empty()
    );
    // dead keys vanilla files carry
    assert_eq!(
        unused(r#""k": { "anim_type": "alpha", "activated": true, "start_event": "e" }"#),
        ["k/activated", "k/start_event"]
    );
}

/// The game ignores a key no component of the type reads, silently; we report it.
#[test]
fn a_key_no_component_of_a_panel_reads_is_unused() {
    check("unused_property_on_panel");
    for key in ["focus_enabled", "sound_name", "texture", "text"] {
        assert_eq!(
            one(
                &format!(r#""k": {{ "type": "panel", "{key}": null, "layer": 1 }}"#)
                    .replace("null", "\"$v\"")
            )
            .2,
            format!("k/{key}")
        );
    }
}

#[test]
fn renderer_keys_the_game_never_reads_are_unused() {
    check("dead_renderer_keys");
}

#[test]
fn keys_the_game_never_reads_are_unused_on_every_type() {
    for key in [
        "always_rotate",
        "rotate_speed",
        "hover_color",
        "hover_alpha",
        "pressed_color",
        "pressed_alpha",
        "nine_slice_buttom",
        "nine_slice_left",
        "nine_slice_right",
        "nine_slice_top",
        "place_holder_text",
        "slider_range",
    ] {
        expect(
            &format!(r#""k": {{ "type": "panel", "{key}": 1 }}"#),
            "core/unused_property",
            "property not read by this control type",
            &format!("k/{key}"),
        );
    }
}

#[test]
fn exempt_and_unknown_keys_are_not_reported() {
    // variables, their defaults, the keys every type has, the merge's `texture:<n>`, and
    // keys no table names (a renderer's own)
    clean(
        r#""leaf": { "type": "label", "text": "t" },
           "k": { "type": "image", "$var": 1, "$other|default": 2, "variables": [], "modifications": [], "controls": [], "bindings": [],
                  "anims": [], "texture:1": "t", "some_future_key": 1, "focus_wrap_enabled": true, "tts_section_header": "h" },
           "c": { "type": "custom", "renderer": "paper_doll_renderer", "renderer_private": 1, "use_uuid": true }"#,
    );
}

/// A typeless definition, or one whose type is a variable, may hold any key.
#[test]
fn a_definition_of_no_known_type_reads_every_key() {
    clean(
        r#""k": { "button_mappings": [], "texture": "t" }, "j": { "type": "$t", "button_mappings": [] }"#,
    );
}

/// A key of a component the type has is read; the same key on a type without that component
/// is not.
#[test]
fn a_type_reads_the_keys_of_its_components() {
    clean(
        r#""k": { "type": "button", "button_mappings": [], "sound_name": "s", "focus_enabled": true, "default_control": "d" }"#,
    );
    clean(r#""k": { "type": "scroll_view", "scroll_speed": 2, "scrollbar_box": "b" }"#);
    assert_eq!(
        one(r#""k": { "type": "panel", "scroll_speed": 2 }"#).0,
        "core/unused_property"
    );
    assert_eq!(
        one(r#""k": { "type": "collection_panel", "orientation": "vertical" }"#).0,
        "core/unused_property"
    );
    clean(r#""k": { "type": "collection_panel", "collection_name": "c" }"#);
}

#[test]
fn a_control_of_an_unknown_type_is_not_checked_for_unused_keys() {
    expect(
        r#""k": { "type": "nope", "button_mappings": [], "texture": "t" }"#,
        "json_ui/type_not_recognized",
        "Type 'nope' not recognized for control: k",
        "k/type",
    );
}

#[test]
fn a_renderers_own_key_is_not_unused_on_another_type() {
    // a renderer's own keys are exempt
    clean(r#""k": { "type": "panel", "rotation": "auto", "text_color": "red", "use_uuid": true }"#);
    // `renderer` itself is read by a custom control only
    assert_eq!(
        one(r#""k": { "type": "panel", "renderer": "hud_player_renderer" }"#).0,
        "core/unused_property"
    );
}

#[test]
fn a_null_type_hides_the_inherited_one_where_it_is_written_and_is_not_handed_on() {
    // `near` writes `"type": null`: it has no type itself, and a definition that inherits
    // from it takes the farther base's, so `text` is a key no component of a panel reads.
    // A child is built from `near` as flattened, where the type is the null: nothing is known
    // of its type and its `text` is not checked
    let found = lint(
        r#""far": { "type": "panel" },
           "near@far": { "type": null, "text": "x" },
           "k@near": { "text": "x" },
           "p": { "type": "panel", "controls": [{ "c@near": { "text": "x" } }] }"#,
    );
    let places: Vec<&str> = found.iter().map(|(_, _, place)| place.as_str()).collect();
    assert_eq!(places, ["k@near/text"], "{found:?}");
    assert_eq!(found[0].0, "core/unused_property");
}

#[test]
fn two_chains_of_one_table_keep_their_own_inherited_types() {
    // `text` is read by a label and by no component of a panel. Each chain's type is written
    // three bases away; a type found for one chain says nothing of the other, whichever of
    // them the table holds first
    let chain = |name: &str, kind: &str| {
        format!(
            r#""{name}0": {{ "type": "{kind}" }}, "{name}1@{name}0": {{}}, "{name}2@{name}1": {{}},
               "{name}3@{name}2": {{ "text": "x" }}"#
        )
    };
    for (panel, label) in [("a", "z"), ("z", "a")] {
        let found = lint(&format!(
            "{}, {}",
            chain(panel, "panel"),
            chain(label, "label")
        ));
        let places: Vec<&str> = found.iter().map(|(_, _, place)| place.as_str()).collect();
        assert_eq!(places, [format!("{panel}3@{panel}2/text")], "{found:?}");
        assert_eq!(found[0].0, "core/unused_property");
    }
}
