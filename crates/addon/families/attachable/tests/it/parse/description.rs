//! The description's own members as the family reads them through its version structs: the
//! identifier, the members each version declares, the name maps and the patterns of their keys,
//! the entries of `render_controllers` and `scripts.animate`, and the kinds of `animations`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_shared_visual::{AnimationKind, HasVisuals};

use crate::common::*;

/// The name maps whose pattern child the schema requires.
const REQUIRED_MAPS: [&str; 3] = ["materials", "textures", "geometry"];

/// Every map of slot or effect names.
const NAME_MAPS: [&str; 7] = [
    "materials",
    "textures",
    "geometry",
    "animations",
    "sound_effects",
    "particle_effects",
    "particle_emitters",
];

#[test]
fn an_identifier_is_kept_as_written_and_keyed_in_lower_case() {
    let document = loaded(attachable(
        &doc("1.10.0", r#"{"identifier": "Demo:Ghost"}"#),
        &cx(),
    ));
    assert_eq!(document.description.identifier.as_str(), "Demo:Ghost");
    assert_eq!(document.identifier().as_str(), "demo:ghost");
}

/// The schema's finding is at the object that lacks the member.
#[test]
fn a_description_without_an_identifier_is_refused_at_the_description() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let d = rejected(attachable(&doc(version, "{}"), &cx()));
        expect(
            &d,
            "core/required_child",
            Severity::Error,
            "Required child identifier not found",
        );
        expect_at(
            &d,
            "core/required_child",
            Severity::Error,
            &format!("{PAYLOAD}/description"),
        );
    }
}

#[test]
fn an_identifier_that_is_a_number_is_the_wrong_type() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let d = rejected(attachable(&doc(version, r#"{"identifier": 5}"#), &cx()));
        expect(
            &d,
            "core/unknown_child_option",
            Severity::Error,
            &format!("{TYPE_ERROR}string"),
        );
    }
}

#[test]
fn render_distance_is_no_member_at_any_version() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let d = rejected(attachable(
            &ghost(version, r#""render_distance": 32"#),
            &cx(),
        ));
        expect(&d, NOT_VALID, Severity::Error, &child("render_distance"));
    }
}

#[test]
fn particle_emitters_are_read_at_every_version() {
    let members = r#""particle_emitters": {"smoke": "demo:smoke"}"#;
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        silent(document.diagnostics());
        let emitters = document
            .description
            .slots
            .particle_emitters
            .as_ref()
            .unwrap();
        assert_eq!(emitters["smoke"], "demo:smoke");
    }
}

#[test]
fn queryable_geometry_is_no_member_of_1_8_0() {
    let d = rejected(attachable(
        &ghost("1.8.0", r#""queryable_geometry": "default""#),
        &cx(),
    ));
    expect(&d, NOT_VALID, Severity::Error, &child("queryable_geometry"));
}

#[test]
fn queryable_geometry_is_read_from_1_10_0() {
    for version in ["1.10.0", "1.26.0"] {
        let document = loaded(attachable(
            &ghost(version, r#""queryable_geometry": "default""#),
            &cx(),
        ));
        assert_eq!(
            document.description.slots.queryable_geometry.as_deref(),
            Some("default")
        );
    }
}

#[test]
fn the_boolean_members_are_false_when_absent() {
    let absent = loaded(attachable(&ghost("1.10.0", ""), &cx()));
    assert!(!absent.enable_attachables());
    assert!(!absent.held_item_ignores_lighting());
    assert!(!absent.hide_armor());
}

#[test]
fn the_boolean_members_read_what_is_written() {
    let members =
        r#""enable_attachables": true, "held_item_ignores_lighting": true, "hide_armor": true"#;
    let set = loaded(attachable(&ghost("1.10.0", members), &cx()));
    assert!(set.enable_attachables());
    assert!(set.held_item_ignores_lighting());
    assert!(set.hide_armor());
}

/// The game ignores an `animations` value without a known prefix, and says nothing of it.
#[test]
fn an_animation_without_a_known_prefix_loads_silently() {
    let members = r#""animations": {"x": "geometry.nope", "short": "animation"}"#;
    silent(loaded(attachable(&ghost("1.10.0", members), &cx())).diagnostics());
}

/// `controller.animation.` before `animation.`, in any case; `animation` without its dot is
/// neither, and a name the map lacks is nothing.
#[test]
fn an_animation_s_kind_is_told_by_the_prefix_of_its_value() {
    let members = r#""animations": {"x": "geometry.nope", "walk": "Animation.Ghost.Walk", "move": "controller.animation.ghost.move", "short": "animation"}"#;
    let document = loaded(attachable(&ghost("1.10.0", members), &cx()));
    assert_eq!(document.animation_kind("x"), None);
    assert_eq!(
        document.animation_kind("walk"),
        Some(AnimationKind::Animation)
    );
    assert_eq!(
        document.animation_kind("move"),
        Some(AnimationKind::Controller)
    );
    assert_eq!(document.animation_kind("short"), None);
    assert_eq!(document.animation_kind("absent"), None);
}

/// The controller prefix is all 21 characters of `controller.animation.`, its last dot
/// included; `animation.` alone is an animation.
#[test]
fn the_controller_prefix_needs_its_last_dot() {
    let members = r#""animations": {"no_dot": "controller.animationx", "bare": "controller.animation", "exact": "controller.animation.", "plain": "animation.x", "plain_exact": "animation."}"#;
    let document = loaded(attachable(&ghost("1.10.0", members), &cx()));
    assert_eq!(document.animation_kind("no_dot"), None);
    assert_eq!(document.animation_kind("bare"), None);
    assert_eq!(
        document.animation_kind("exact"),
        Some(AnimationKind::Controller)
    );
    assert_eq!(
        document.animation_kind("plain"),
        Some(AnimationKind::Animation)
    );
    assert_eq!(
        document.animation_kind("plain_exact"),
        Some(AnimationKind::Animation)
    );
}

/// The schema requires one `[a-zA-Z0-9_.-]+` child in each, told at the map.
#[test]
fn an_empty_materials_textures_or_geometry_map_is_refused() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        for map in REQUIRED_MAPS {
            let d = rejected(attachable(
                &ghost(version, &format!(r#""{map}": {{}}"#)),
                &cx(),
            ));
            expect(
                &d,
                "core/required_child",
                Severity::Error,
                "Required child [a-zA-Z0-9_.-]+ not found",
            );
            expect_at(
                &d,
                "core/required_child",
                Severity::Error,
                &format!("{PAYLOAD}/description/{map}"),
            );
        }
    }
}

/// The pattern child of the other name maps is optional.
#[test]
fn the_other_name_maps_may_be_empty() {
    let optional =
        r#""animations": {}, "sound_effects": {}, "particle_effects": {}, "particle_emitters": {}"#;
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        silent(loaded(attachable(&ghost(version, optional), &cx())).diagnostics());
    }
}

/// A name map's key must match `[a-zA-Z0-9_.-]+` in full: a colon fails it.
#[test]
fn a_name_map_key_outside_its_pattern_is_refused() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        for map in NAME_MAPS {
            let members = format!(r#""{map}": {{"my:tex": "textures/x"}}"#);
            let d = rejected(attachable(&ghost(version, &members), &cx()));
            expect(&d, NOT_VALID, Severity::Error, &child("my:tex"));
            expect_at(
                &d,
                NOT_VALID,
                Severity::Error,
                &format!("{PAYLOAD}/description/{map}/my:tex"),
            );
        }
    }
}

#[test]
fn a_condition_key_may_hold_a_colon() {
    let members = r#""render_controllers": [{"demo:controller.render.a": "1"}]"#;
    loaded(attachable(&ghost("1.10.0", members), &cx()));
}

#[test]
fn a_condition_key_with_a_space_is_refused() {
    for (version, members, key) in [
        (
            "1.10.0",
            r#""render_controllers": [{"controller render": "1"}]"#,
            "controller render",
        ),
        ("1.26.0", r#""scripts": {"animate": [{"a b": "1"}]}"#, "a b"),
    ] {
        let d = rejected(attachable(&ghost(version, members), &cx()));
        expect(&d, NOT_VALID, Severity::Error, &child(key));
    }
}

/// The elements of the 1.8 controller list take the pattern of a name map's key.
#[test]
fn a_1_8_0_controller_name_outside_its_pattern_is_refused() {
    let members = r#""animations": {"a": "animation.a"}, "animation_controllers": [{"my:move": "controller.animation.x"}]"#;
    let d = rejected(attachable(&ghost("1.8.0", members), &cx()));
    expect(&d, NOT_VALID, Severity::Error, &child("my:move"));
}

/// The game reads the member whose key sorts first, whichever is written first, and drops the
/// others without a message; we note each one dropped.
#[test]
fn the_members_of_a_render_controller_object_after_the_one_read_are_dropped_with_a_note() {
    for (version, members) in [
        (
            "1.10.0",
            r#""render_controllers": [{"controller.render.a": "q.is_baby", "controller.render.b": "1"}]"#,
        ),
        (
            "1.26.0",
            r#""render_controllers": [{"controller.render.b": "1", "controller.render.a": "q.is_baby"}]"#,
        ),
    ] {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        expect_at(
            document.diagnostics(),
            "core/dropped_field",
            Severity::Info,
            &format!("{PAYLOAD}/description/render_controllers/0/controller.render.b"),
        );
    }
}

#[test]
fn the_members_of_an_animate_object_after_the_one_read_are_dropped_with_a_note() {
    let members = r#""animations": {"a": "animation.a", "b": "animation.b"}, "scripts": {"animate": [{"b": "1", "a": "q.is_baby"}]}"#;
    let document = loaded(attachable(&ghost("1.26.0", members), &cx()));
    expect_at(
        document.diagnostics(),
        "core/dropped_field",
        Severity::Info,
        &format!("{PAYLOAD}/description/scripts/animate/0/b"),
    );
}

/// The game reads an empty object through the start of an empty member list; we keep the
/// entry where the file has it, naming nothing.
#[test]
fn an_empty_render_controller_object_is_kept_where_the_file_has_it() {
    let members = r#""render_controllers": ["controller.render.a", {}, {"controller.render.b": "q.is_baby"}]"#;
    for version in ["1.10.0", "1.26.0"] {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        let drawn: Vec<Option<String>> = document
            .visuals()
            .render_controllers
            .iter()
            .map(|entry| entry.controller().map(|id| id.as_str().to_owned()))
            .collect();
        assert_eq!(
            drawn,
            [
                Some("controller.render.a".to_owned()),
                None,
                Some("controller.render.b".to_owned())
            ]
        );
    }
    // Alone in its list too.
    let document = loaded(attachable(
        &ghost("1.10.0", r#""render_controllers": [{}]"#),
        &cx(),
    ));
    assert_eq!(document.visuals().render_controllers.len(), 1);
}

#[test]
fn an_empty_animate_object_is_kept_where_the_file_has_it() {
    let members = r#""animations": {"a": "animation.a", "b": "animation.b"}, "scripts": {"animate": ["a", {}, {"b": "q.is_baby"}, {}]}"#;
    for version in ["1.10.0", "1.26.0"] {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        let scripts = document.description.slots.scripts.as_ref().unwrap();
        let played: Vec<Option<&str>> = scripts
            .animate
            .iter()
            .flatten()
            .map(|entry| entry.name())
            .collect();
        assert_eq!(played, [Some("a"), None, Some("b"), None]);
    }
}
