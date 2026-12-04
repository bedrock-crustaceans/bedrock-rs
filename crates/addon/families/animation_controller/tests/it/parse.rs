//! Reading a controller file: the members of a state, their shapes and defaults, and the input
//! that is refused.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_animation_controller::{BlendTransition, EventString, StateAnimation};

use crate::common::{
    bp, clean, controller, ctrl, expect, expect_prefix, lines, loaded, no_initial, pack_molang,
    rejected, rp, state,
};

// ---- the file and its controllers ----

#[test]
fn text_that_is_no_json_is_a_parse_error() {
    expect_prefix(
        &rejected(controller("[1, ", &bp(1, 16, 0))),
        "core/parse_error",
        Severity::Error,
        "parse error:\n",
    );
}

#[test]
fn a_controller_name_without_the_controller_prefix_is_refused() {
    let text = r#"{"format_version": "1.10.0", "animation_controllers": {"animation.pig.move": {"states": {"a": {}}}}}"#;
    expect(
        &rejected(controller(text, &rp(1, 16, 0))),
        "core/child_not_valid",
        Severity::Error,
        "child 'animation.pig.move' not valid here.",
    );
}

#[test]
fn a_state_name_with_a_space_is_refused() {
    expect(
        &rejected(controller(
            &no_initial(r#"{"my state": {}}"#),
            &rp(1, 16, 0),
        )),
        "core/child_not_valid",
        Severity::Error,
        "child 'my state' not valid here.",
    );
}

#[test]
fn missing_required_members_are_refused() {
    let cx = bp(1, 16, 0);
    let d = rejected(controller(
        r#"{"format_version": "1.10.0", "animation_controllers": {"controller.animation.x": {}}}"#,
        &cx,
    ));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child states not found",
    );
    let d = rejected(controller(
        &ctrl("1.10.0", r#"{"variables": {"v": {}}}"#),
        &cx,
    ));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child input not found",
    );
    let d = rejected(controller(
        &ctrl("1.10.0", r#"{"sound_effects": [{"locator": "a"}]}"#),
        &cx,
    ));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child effect not found",
    );
}

#[test]
fn an_unknown_state_member_is_refused() {
    expect(
        &rejected(controller(
            &ctrl("1.10.0", r#"{"comment": "x"}"#),
            &rp(1, 16, 0),
        )),
        "core/child_not_valid",
        Severity::Error,
        "child 'comment' not valid here.",
    );
}

#[test]
fn without_an_initial_state_the_state_named_default_is_initial() {
    let document = loaded(controller(
        &no_initial(r#"{"idle": {}, "default": {}}"#),
        &rp(1, 16, 0),
    ));
    assert_eq!(
        document.animation_controllers["controller.animation.x"].initial_state_name(),
        Some("default")
    );
    assert!(
        document.diagnostics().is_empty(),
        "{:?}",
        lines(document.diagnostics())
    );
}

// ---- a state ----

#[test]
fn a_state_reads_every_member() {
    let body = r#"{"variables": {"v": {"input": "query.modified_move_speed", "remap_curve": {"0": 0, "1": 1}}},
        "animations": ["walk", {"run": "query.modified_move_speed"}], "transitions": [{"idle": "query.is_sneaking"}],
        "blend_transition": 0.2, "blend_via_shortest_path": true, "particle_effects": [{"effect": "dust", "locator": "head"}],
        "sound_effects": [{"effect": "step"}], "on_entry": ["/say hi", "@s minecraft:ev", "v.x = 1;"], "on_exit": ["/say bye"]}"#;
    let document = loaded(controller(&ctrl("1.10.0", body), &rp(1, 16, 0)));
    clean(document.diagnostics());
    let s = state(&document);
    assert_eq!(s.variable_names(), ["variable.v"]);
    assert_eq!(s.animations.as_ref().unwrap().len(), 2);
    assert_eq!(s.transitions.as_ref().unwrap()[0].target, "idle");
    assert!(matches!(
        s.blend_transition,
        Some(BlendTransition::Seconds(_))
    ));
    let entry = s.on_entry.as_ref().unwrap();
    assert!(matches!(&entry[0], EventString::Command { .. }));
    assert!(matches!(&entry[1], EventString::EntityEvent(e) if e == "minecraft:ev"));
    assert!(matches!(&entry[2], EventString::Molang(_)));
    assert_eq!(s.on_exit.as_ref().unwrap().len(), 1);
}

#[test]
fn the_names_of_a_state_s_members_are_read_in_lower_case() {
    let text = r#"{"format_version": "1.10.0", "animation_controllers": {"controller.animation.Pig.Move": {"initial_state": "walk", "states": {"Walk": {
        "variables": {"Speed": {"input": "query.modified_move_speed"}}, "animations": ["Walk_Anim"],
        "particle_effects": [{"effect": "Dust", "locator": "Head"}]}}}}}"#;
    let document = loaded(controller(text, &rp(1, 16, 0)));
    let pig = &document.animation_controllers["controller.animation.Pig.Move"];
    let walk = pig.state("walk").unwrap();
    assert_eq!(pig.initial_state_name(), Some("Walk"));
    assert_eq!(walk.variable_names(), ["variable.speed"]);
    assert_eq!(
        walk.animations.as_ref().unwrap()[0].name().as_deref(),
        Some("walk_anim")
    );
    let effect = &walk.particle_effects.as_ref().unwrap()[0];
    assert_eq!(
        (
            effect.to_effect_name().as_str(),
            effect.to_locator_name().as_str()
        ),
        ("dust", "head")
    );
}

#[test]
fn a_state_animation_name_is_kept_as_written_and_read_in_lower_case() {
    let file = r#"{"format_version": "1.10.0", "animation_controllers": {"controller.animation.Wiki.Cmd": {"initial_state": "Default", "states": {"Default": {"animations": ["Walk"]}}}}}"#;
    let document = loaded(controller(file, &bp(1, 16, 0)));
    let state = &document.animation_controllers["controller.animation.Wiki.Cmd"].states["Default"];
    assert!(
        matches!(&state.animations.as_ref().unwrap()[0], StateAnimation::Name(n) if n == "Walk")
    );
    assert_eq!(
        state.animations.as_ref().unwrap()[0].name(),
        Some("walk".to_owned())
    );
}

#[test]
fn an_animation_object_of_several_members_keeps_them_in_order() {
    let document = loaded(controller(
        &ctrl(
            "1.10.0",
            r#"{"animations": [{"a": "1", "b": "q.life_time"}]}"#,
        ),
        &rp(1, 16, 0),
    ));
    assert!(
        matches!(&state(&document).animations.as_ref().unwrap()[0], StateAnimation::Weighted(w) if w.keys().collect::<Vec<_>>() == ["a", "b"])
    );
}

#[test]
fn empty_lists_read_as_empty() {
    let document = loaded(controller(
        &ctrl(
            "1.10.0",
            r#"{"animations": [], "transitions": [], "on_entry": []}"#,
        ),
        &rp(1, 16, 0),
    ));
    assert_eq!(state(&document).animations.as_deref(), Some(&[][..]));
}

#[test]
fn a_transition_must_have_exactly_one_member() {
    let cx = rp(1, 16, 0);
    expect(
        &rejected(controller(
            &ctrl("1.10.0", r#"{"transitions": [{"a": "q.x", "b": "q.y"}]}"#),
            &cx,
        )),
        "core/too_many_children",
        Severity::Error,
        "Node has too many children (2 > 1)",
    );
    expect(
        &rejected(controller(&ctrl("1.10.0", r#"{"transitions": [{}]}"#), &cx)),
        "core/too_few_children",
        Severity::Error,
        "Node has too few children (0 < 1)",
    );
}

// ---- blending ----

#[test]
fn a_blend_transition_curve_reads_its_frames() {
    let document = loaded(controller(
        &ctrl(
            "1.10.0",
            r#"{"blend_transition": {"0.0": 1.0, "0.5": 0.0}}"#,
        ),
        &rp(1, 16, 0),
    ));
    assert_eq!(
        state(&document).blend_transition.as_ref().unwrap().frames(),
        [(0.0, 1.0), (0.5, 0.0)]
    );
}

#[test]
fn a_blend_transition_key_that_is_no_number_is_time_zero() {
    let file = loaded(controller(
        &ctrl("1.10.0", r#"{"blend_transition": {"0.25": 0.5, "x": 1.0}}"#),
        &bp(1, 16, 0),
    ));
    let frames = state(&file).blend_transition.as_ref().unwrap().frames();
    assert!(
        frames.contains(&(0.25, 0.5)) && frames.contains(&(0.0, 1.0)),
        "{frames:?}"
    );
}

#[test]
fn a_blend_transition_of_zero_has_no_frames() {
    let document = loaded(controller(
        &ctrl("1.10.0", r#"{"blend_transition": 0}"#),
        &rp(1, 16, 0),
    ));
    assert!(
        state(&document)
            .blend_transition
            .as_ref()
            .unwrap()
            .frames()
            .is_empty()
    );
}

#[test]
fn blend_via_shortest_path_false_is_refused() {
    expect(
        &rejected(controller(
            &ctrl("1.10.0", r#"{"blend_via_shortest_path": false}"#),
            &rp(1, 16, 0),
        )),
        "core/value_not_allowed",
        Severity::Error,
        "Value 'false' not allowed",
    );
}

#[test]
fn blend_via_shortest_path_true_is_read() {
    for version in ["1.17.20", "1.17.30"] {
        let document = loaded(controller(
            &ctrl(version, r#"{"blend_via_shortest_path": true}"#),
            &bp(1, 16, 0),
        ));
        assert_eq!(
            state(&document).blend_via_shortest_path,
            Some(bedrock_addon_shared_shapes::TrueOnly),
            "{version}"
        );
    }
}

// ---- variables ----

#[test]
fn a_remap_curve_reads_its_frames() {
    let cx = rp(1, 16, 0);
    let read = |curve: &str| {
        loaded(controller(
            &ctrl(
                "1.10.0",
                &format!(r#"{{"variables": {{"v": {{"input": "q.life_time"{curve}}}}}}}"#),
            ),
            &cx,
        ))
    };
    let document = read(r#", "remap_curve": {"0.0": 0.0, "1.0": 1.0}"#);
    assert_eq!(
        state(&document).variables.as_ref().unwrap()["v"].frames(),
        [(0.0, 0.0), (1.0, 1.0)]
    );
    let document = read("");
    assert!(
        state(&document).variables.as_ref().unwrap()["v"]
            .frames()
            .is_empty()
    );
}

// ---- effects and events ----

#[test]
fn a_particle_effect_binds_to_the_actor_and_has_no_locator_by_default() {
    let document = loaded(controller(
        &ctrl("1.10.0", r#"{"particle_effects": [{"effect": "a"}]}"#),
        &rp(1, 16, 0),
    ));
    let effect = &state(&document).particle_effects.as_ref().unwrap()[0];
    assert!(effect.binds_to_actor());
    assert!(effect.locator.is_none());
}

#[test]
fn bind_to_actor_true_is_refused() {
    expect(
        &rejected(controller(
            &ctrl(
                "1.10.0",
                r#"{"particle_effects": [{"effect": "a", "bind_to_actor": true}]}"#,
            ),
            &rp(1, 16, 0),
        )),
        "core/value_not_allowed",
        Severity::Error,
        "Value 'true' not allowed",
    );
}

#[test]
fn bind_to_actor_false_does_not_bind() {
    let document = loaded(controller(
        &ctrl(
            "1.10.0",
            r#"{"particle_effects": [{"effect": "a", "bind_to_actor": false}]}"#,
        ),
        &rp(1, 16, 0),
    ));
    assert!(!state(&document).particle_effects.as_ref().unwrap()[0].binds_to_actor());
}

#[test]
fn state_events_read_as_commands_entity_events_or_molang() {
    let state = r#"{"on_entry": ["/tag @s add a", "@s wiki:e"], "on_exit": ["v.y = 0;"]}"#;
    let file = loaded(controller(&ctrl("1.10.0", state), &bp(1, 16, 0)));
    let state = &file.animation_controllers["controller.animation.x"].states["default"];
    let entry = state.on_entry.as_ref().unwrap();
    assert!(
        matches!(&entry[0], EventString::Command { command, command_version: 12 } if command == "tag @s add a")
    );
    assert!(matches!(&entry[1], EventString::EntityEvent(e) if e == "wiki:e"));
    let exit = state.on_exit.as_ref().unwrap();
    assert!(
        matches!(&exit[0], EventString::Molang(s) if s.raw_version() == Some(pack_molang(1, 10, 0)))
    );
}
