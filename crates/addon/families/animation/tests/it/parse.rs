//! Reading an animation file: the members, their shapes and defaults, and the input that is
//! refused.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_animation::{
    AnimationFile, AxisElement, Channel, EventString, Keyframe, LerpMode, LoopMode, OneOrMany,
};

use crate::common::{
    TYPE_ERROR, anim, animation, bp, clean, expect, expect_prefix, fixture, lines, loaded,
    rejected, rp, the,
};

// ---- the file ----

#[test]
fn text_that_is_no_json_is_a_parse_error() {
    let d = rejected(animation(r#"{"format_version" "1.8.0"}"#, &rp(1, 21, 0)));
    expect_prefix(&d, "core/parse_error", Severity::Error, "parse error:\n");
}

/// The game's reader (jsoncpp) refuses a trailing comma; this crate's reader accepts it.
#[test]
fn a_trailing_comma_is_accepted() {
    loaded(animation(&anim(r#"{"loop": true,}"#), &rp(1, 21, 0)));
}

#[test]
fn an_unreadable_file_is_a_parse_error() {
    // Vanilla ignores `getResource`'s result, so an unreadable file is the empty string.
    for bytes in [&b""[..], &b"\xff\xfe\x00"[..]] {
        let d = rejected(AnimationFile::parse(
            &PackPath::from_static("animations/x.json"),
            bytes,
            &rp(1, 21, 0),
        ));
        expect_prefix(&d, "core/parse_error", Severity::Error, "parse error:\n");
    }
}

#[test]
fn the_vanilla_bee_with_line_comments_reads() {
    // resource_pack/animations/bee.animation.json (`//` comments)
    let document = loaded(animation(&fixture("bee.animation.json"), &rp(1, 21, 0)));
    assert!(document.get("animation.bee.fly.bobbing").is_some());
}

#[test]
fn block_and_line_comments_are_read_over() {
    let block = "{ /* before */ \"format_version\": \"1.8.0\", // after\n \"animations\": {\"animation.x\": {}} }";
    loaded(animation(block, &rp(1, 21, 0)));
}

#[test]
fn an_unknown_member_refuses_every_animation_of_the_file() {
    let text = r#"{"format_version": "1.8.0", "animations": {"animation.ok": {}, "animation.x": {"loops": true}}}"#;
    let d = rejected(animation(text, &rp(1, 21, 0)));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'loops' not valid here.",
    );
}

#[test]
fn an_identifier_that_is_no_animation_name_is_refused() {
    let text = r#"{"format_version": "1.8.0", "animations": {"animation:foo": {}}}"#;
    let d = rejected(animation(text, &rp(1, 21, 0)));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'animation:foo' not valid here.",
    );
}

#[test]
fn an_empty_map_whose_pattern_child_is_required_is_refused() {
    let cx = rp(1, 21, 0);
    let d = rejected(animation(&anim(r#"{"bones": {}}"#), &cx));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        "Required child [a-zA-Z0-9_.-]+ not found",
    );
    let d = rejected(animation(
        r#"{"format_version": "1.8.0", "animations": {}}"#,
        &cx,
    ));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        r"Required child animation\.[a-zA-Z0-9_.-]+ not found",
    );
    let d = rejected(animation(
        &anim(r#"{"bones": {"a": {"rotation": {}}}}"#),
        &cx,
    ));
    expect(
        &d,
        "core/required_child",
        Severity::Error,
        r"Required child [0-9]+(\.[0-9]+)? not found",
    );
}

#[test]
fn a_member_name_in_another_case_is_read_without_a_finding() {
    let text = r#"{"FORMAT_VERSION": "1.8.0", "animations": {"Animation.foo": {"Loop": true, "Timeline": {"0.0": "/say hi"}, "bones": {"b": {"rotation": [{"X": 1}, {"y": 2}]}}}}}"#;
    let document = loaded(animation(text, &rp(1, 21, 0)));
    clean(document.diagnostics());
    let foo = document.get("animation.foo").unwrap();
    assert_eq!(foo.loop_mode(), LoopMode::Loop);
    assert_eq!(foo.timeline.as_ref().unwrap().len(), 1);
}

#[test]
fn the_findings_of_an_animation_follow_its_member_order() {
    let text = r#"{"format_version": "1.8.0", "animations": {"animation.x": {"blend_weight": {}, "animation_length": "x"}}}}"#;
    let d = rejected(animation(text, &rp(1, 21, 0)));
    let told: Vec<_> = d
        .iter()
        .filter(|f| f.code.id() == "core/unknown_child_option")
        .map(|f| f.location.json_path.to_string())
        .collect();
    assert_eq!(
        told,
        [
            "animations/animation.x/blend_weight",
            "animations/animation.x/animation_length"
        ],
        "{:?}",
        lines(&d)
    );
}

// ---- numbers ----

/// A Molang member that is a number beyond `f32` is the largest finite float of its sign, with
/// an info at the number. The game's `asFloat` gives an infinity, which the writer has no
/// spelling for.
#[test]
fn a_molang_number_beyond_f32_is_read_as_the_largest_finite_float_with_an_info() {
    let text = r#"{"format_version": "1.8.0", "animations": {"animation.x": {"anim_time_update": 1e39, "blend_weight": -1e999, "bones": {"b": {"scale": [1, 1e39, 2]}}}}}"#;
    let document = loaded(animation(text, &rp(1, 21, 0)));
    let a = the(&document);
    assert_eq!(a.anim_time_update, Some(Molang::Const(f32::MAX)));
    assert_eq!(a.blend_weight, Some(Molang::Const(f32::MIN)));
    let infos: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/invalid_value" && f.severity == Severity::Info)
        .map(|f| {
            let span = f.location.span.expect("the number's token");
            let (from, to) = (span.offset as usize, (span.offset + span.len) as usize);
            format!("{} {}", f.location.json_path, &text[from..to])
        })
        .collect();
    assert_eq!(
        infos,
        [
            "animations/animation.x/anim_time_update 1e39",
            "animations/animation.x/blend_weight -1e999",
            "animations/animation.x/bones/b/scale/1 1e39",
        ],
        "{}",
        lines(document.diagnostics()).join("\n")
    );
}

#[test]
fn the_largest_float_is_read_without_an_info() {
    let text = r#"{"format_version": "1.8.0", "animations": {"animation.x": {"blend_weight": 3.4028235e38}}}"#;
    let document = loaded(animation(text, &rp(1, 21, 0)));
    assert!(
        !document
            .diagnostics()
            .iter()
            .any(|f| f.kind() == Kind::InvalidValue && f.severity == Severity::Info)
    );
}

/// A number a float does not hold is read without a `LossyConversion` information, where the
/// render controller, fog and geometry walks tell one.
#[test]
fn a_float_that_narrows_has_no_lossy_conversion_info() {
    let text = r#"{"format_version": "1.8.0", "animations": {"animation.x": {"animation_length": 0.123456789012}}}"#;
    let document = loaded(animation(text, &rp(1, 21, 0)));
    assert!(
        document
            .diagnostics()
            .iter()
            .all(|f| f.code.id() != "core/lossy_conversion"),
        "{:?}",
        lines(document.diagnostics())
    );
}

// ---- loop and length ----

#[test]
fn the_loop_member_gives_the_loop_mode() {
    let cx = rp(1, 21, 0);
    for (json, mode) in [
        (r#"{"loop": true}"#, LoopMode::Loop),
        (r#"{"loop": false}"#, LoopMode::Stop),
        (
            r#"{"loop": "hold_on_last_frame"}"#,
            LoopMode::HoldOnLastFrame,
        ),
        ("{}", LoopMode::Stop),
    ] {
        assert_eq!(
            the(&loaded(animation(&anim(json), &cx))).loop_mode(),
            mode,
            "{json}"
        );
    }
}

#[test]
fn a_loop_string_other_than_hold_on_last_frame_is_refused() {
    let d = rejected(animation(&anim(r#"{"loop": "hold"}"#), &rp(1, 21, 0)));
    expect(
        &d,
        "core/not_allowed_regex",
        Severity::Error,
        "Value 'hold' not allowed.  Must match at least one of the following regex patterns: hold_on_last_frame",
    );
}

#[test]
fn a_loop_string_matches_its_value_case_sensitively() {
    let d = rejected(animation(
        &anim(r#"{"loop": "Hold_On_Last_Frame"}"#),
        &bp(1, 16, 0),
    ));
    expect_prefix(
        &d,
        "core/not_allowed_regex",
        Severity::Error,
        "Value 'Hold_On_Last_Frame' not allowed.",
    );
}

#[test]
fn an_animation_without_a_length_lasts_until_its_last_keyframe_or_timeline_event() {
    let body = r#"{"bones": {"a": {"position": {"1.25": [0,0,0]}}}, "timeline": {"2.0": "/say"}, "sound_effects": {"3.0": {"effect": "s"}}}"#;
    let document = loaded(animation(&anim(body), &rp(1, 21, 0)));
    assert!((the(&document).length() - 2.0).abs() < f32::EPSILON);
}

#[test]
fn a_written_animation_length_is_the_length() {
    let body = r#"{"animation_length": 0.5, "bones": {"a": {"position": {"1.0": [0,0,0]}}}}"#;
    let document = loaded(animation(&anim(body), &rp(1, 21, 0)));
    assert!((the(&document).length() - 0.5).abs() < f32::EPSILON);
}

// ---- bones and channels ----

#[test]
fn a_bone_name_with_a_space_is_refused() {
    let d = rejected(animation(
        &anim(r#"{"bones": {"left arm": {}}}"#),
        &rp(1, 21, 0),
    ));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'left arm' not valid here.",
    );
}

#[test]
fn a_bone_is_found_by_its_name_in_any_case() {
    let text = r#"{"format_version": "1.8.0", "animations": {"animation.Foo.Bar": {"bones": {"Head": {"scale": 1}}}}}"#;
    let document = loaded(animation(text, &rp(1, 21, 0)));
    let foo = document.get("animation.foo.bar").unwrap();
    assert!(foo.bone("head").is_some());
}

#[test]
fn relative_to_rotation_takes_only_entity() {
    let d = rejected(animation(
        &anim(r#"{"bones": {"a": {"relative_to": {"rotation": "parent"}}}}"#),
        &rp(1, 21, 0),
    ));
    expect_prefix(
        &d,
        "core/not_allowed_regex",
        Severity::Error,
        "Value 'parent' not allowed.",
    );
}

#[test]
fn relative_to_has_no_position_member() {
    let d = rejected(animation(
        &anim(r#"{"bones": {"a": {"relative_to": {"position": "entity"}}}}"#),
        &rp(1, 21, 0),
    ));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'position' not valid here.",
    );
}

#[test]
fn relative_to_entity_matches_in_any_case() {
    let document = loaded(animation(
        &anim(r#"{"bones": {"a": {"relative_to": {"rotation": "Entity"}}}}"#),
        &rp(1, 21, 0),
    ));
    assert!(
        the(&document)
            .bone("a")
            .unwrap()
            .rotation_relative_to_entity()
    );
}

#[test]
fn a_number_scale_is_a_uniform_channel() {
    let document = loaded(animation(
        &anim(r#"{"bones": {"a": {"scale": 0.7}}}"#),
        &rp(1, 21, 0),
    ));
    assert!(matches!(
        the(&document).bone("a").unwrap().scale,
        Some(Channel::Uniform(_))
    ));
}

#[test]
fn an_array_of_three_is_a_vec3_channel() {
    let document = loaded(animation(
        &anim(r#"{"bones": {"a": {"rotation": [0, "math.sin(q.anim_time*90)", 0]}}}"#),
        &rp(1, 21, 0),
    ));
    assert!(matches!(
        the(&document).bone("a").unwrap().rotation,
        Some(Channel::Vec3(_))
    ));
}

#[test]
fn a_position_array_of_fewer_than_three_is_no_channel() {
    let empty = rejected(animation(
        &anim(r#"{"bones": {"a": {"position": []}}}"#),
        &rp(1, 21, 0),
    ));
    expect(
        &empty,
        "core/child_not_valid",
        Severity::Error,
        "child 'position' not valid here.",
    );
    let d = rejected(animation(
        &anim(r#"{"bones": {"a": {"position": [0, 1]}}}"#),
        &rp(1, 21, 0),
    ));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'position' not valid here.",
    );
    assert!(
        d.iter().all(|f| f.code.id() != "core/array_too_small"),
        "{:?}",
        lines(&d)
    );
}

#[test]
fn the_vanilla_squid_rotates_by_an_axis_sequence() {
    // resource_pack/animations/squid.animation.json
    let document = loaded(animation(&fixture("squid.animation.json"), &rp(1, 21, 0)));
    let rotate = document.get("animation.squid.rotate").unwrap();
    let Some(Channel::AxisSequence(elements)) = &rotate.bone("body").unwrap().rotation else {
        panic!()
    };
    let axes: Vec<&str> = elements
        .iter()
        .map(|e| match e {
            AxisElement::Axes(a) => a.keys().next().unwrap().as_str(),
            AxisElement::Positional(_) => "positional",
        })
        .collect();
    assert_eq!(axes, ["y", "x", "y"]);
}

#[test]
fn a_rotation_array_mixes_positional_and_axis_elements() {
    let document = loaded(animation(
        &anim(r#"{"bones": {"a": {"rotation": [0, {"y": "90"}, 0]}}}"#),
        &rp(1, 21, 0),
    ));
    let Some(Channel::AxisSequence(e)) = &the(&document).bone("a").unwrap().rotation else {
        panic!()
    };
    assert!(matches!(&e[0], AxisElement::Positional(_)));
    assert!(matches!(&e[1], AxisElement::Axes(a) if a.contains_key("y")));
    assert!(matches!(&e[2], AxisElement::Positional(_)));
}

#[test]
fn an_axis_key_keeps_the_case_it_is_written_in() {
    let document = loaded(animation(
        &anim(r#"{"bones": {"b": {"rotation": [{"X": 1}, {"y": 2}]}}}"#),
        &rp(1, 21, 0),
    ));
    let Some(Channel::AxisSequence(axes)) = &the(&document).bone("b").unwrap().rotation else {
        panic!()
    };
    assert!(matches!(&axes[0], AxisElement::Axes(a) if a.contains_key("X")));
}

#[test]
fn an_axis_sequence_in_position_is_a_type_error() {
    let body = r#"{"bones": {"body": {"position": [{"y": 1}, {"x": 2}, {"y": 3}]}}}"#;
    expect_prefix(
        &rejected(animation(&anim(body), &rp(1, 21, 0))),
        "core/unknown_child_option",
        Severity::Error,
        TYPE_ERROR,
    );
}

#[test]
fn an_axis_object_in_position_is_a_type_error_at_its_element() {
    let d = rejected(animation(
        &anim(r#"{"bones": {"a": {"position": [{"x": 1}, {"y": 2}]}}}"#),
        &rp(1, 21, 0),
    ));
    let found = d
        .iter()
        .find(|f| f.code.id() == "core/unknown_child_option")
        .unwrap_or_else(|| panic!("{:?}", lines(&d)));
    assert!(
        found.location.json_path.to_string().ends_with("position/0"),
        "{}",
        found.location.json_path
    );
}

// ---- keyframes ----

#[test]
fn a_time_key_that_is_no_decimal_number_is_refused() {
    let body = r#"{"bones": {"a": {"position": {".5": [0, 0, 0]}}}, "timeline": {"1e1": "/say"}}"#;
    let d = rejected(animation(&anim(body), &rp(1, 21, 0)));
    let unknown: Vec<_> = d
        .iter()
        .filter(|f| f.code.id() == "core/child_not_valid")
        .collect();
    assert_eq!(unknown.len(), 2, "{:?}", lines(&d));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child '.5' not valid here.",
    );
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child '1e1' not valid here.",
    );
}

#[test]
fn a_scalar_keyframe_is_a_type_error() {
    let d = rejected(animation(
        &anim(r#"{"bones": {"a": {"scale": {"0.0": 1.0}}}}"#),
        &rp(1, 21, 0),
    ));
    expect_prefix(&d, "core/unknown_child_option", Severity::Error, TYPE_ERROR);
}

#[test]
fn a_keyframe_of_two_numbers_is_too_small() {
    let d = rejected(animation(
        &anim(r#"{"bones": {"a": {"scale": {"0.0": [0, 1]}}}}"#),
        &rp(1, 21, 0),
    ));
    expect(
        &d,
        "core/array_too_small",
        Severity::Error,
        "Array too small (2 < 3)",
    );
}

#[test]
fn a_keyframe_of_four_numbers_is_too_large() {
    let d = rejected(animation(
        &anim(r#"{"bones": {"a": {"scale": {"0.0": [0, 1, 2, 3]}}}}"#),
        &rp(1, 21, 0),
    ));
    expect(
        &d,
        "core/array_too_large",
        Severity::Error,
        "Array too large (4 > 3)",
    );
    let d = rejected(animation(
        &anim(r#"{"bones": {"a": {"scale": {"0.0": {"pre": [0, 1, 2, 3]}}}}}"#),
        &rp(1, 21, 0),
    ));
    expect(
        &d,
        "core/array_too_large",
        Severity::Error,
        "Array too large (4 > 3)",
    );
}

#[test]
fn keyframes_mix_plain_and_split_values_with_their_lerp_modes() {
    let body = r#"{"bones": {"a": {"rotation": {"0": [0,0,0], "0.5": {"lerp_mode": "catmullrom", "post": [1,0,0]}, "1.0": {"pre": [2,0,0], "post": [3,0,0]}}}}}"#;
    let document = loaded(animation(&anim(body), &rp(1, 21, 0)));
    let channel = the(&document).bone("a").unwrap().rotation.as_ref().unwrap();
    let modes: Vec<LerpMode> = channel
        .keyframes_by_time()
        .iter()
        .map(|(_, k)| match k {
            Keyframe::Split(p) => p.lerp_mode.unwrap_or_default(),
            _ => LerpMode::Linear,
        })
        .collect();
    assert_eq!(
        modes,
        [LerpMode::Linear, LerpMode::CatmullRom, LerpMode::Linear]
    );
}

#[test]
fn keyframes_are_ordered_by_time() {
    let body = r#"{"bones": {"a": {"position": {"1.0": [1,0,0], "0.0": [0,0,0]}}}}"#;
    let document = loaded(animation(&anim(body), &rp(1, 21, 0)));
    let times: Vec<f32> = the(&document)
        .bone("a")
        .unwrap()
        .position
        .as_ref()
        .unwrap()
        .keyframes_by_time()
        .iter()
        .map(|(t, _)| *t)
        .collect();
    assert_eq!(times, [0.0, 1.0]);
}

#[test]
fn keyframes_at_equal_times_keep_their_written_order() {
    let document = loaded(animation(
        &anim(r#"{"bones": {"a": {"position": {"0": [1,0,0], "0.0": [2,0,0]}}}}"#),
        &rp(1, 21, 0),
    ));
    let channel = the(&document).bone("a").unwrap().position.as_ref().unwrap();
    let Channel::Keyframes(frames) = channel else {
        panic!()
    };
    let sorted = channel.keyframes_by_time();
    assert_eq!(sorted.len(), 2);
    assert!(std::ptr::eq(sorted[0].1, &raw const frames["0"]));
}

#[test]
fn a_lerp_mode_matches_in_any_case() {
    let document = loaded(animation(
        &anim(
            r#"{"bones": {"a": {"position": {"0": {"lerp_mode": "Linear", "post": [0, 0, 0]}}}}}"#,
        ),
        &rp(1, 21, 0),
    ));
    let Some(Channel::Keyframes(frames)) = &the(&document).bone("a").unwrap().position else {
        panic!()
    };
    assert!(matches!(&frames["0"], Keyframe::Split(p) if p.lerp_mode == Some(LerpMode::Linear)));
}

#[test]
fn an_unknown_lerp_mode_is_refused() {
    let d = rejected(animation(
        &anim(r#"{"bones": {"a": {"position": {"0": {"lerp_mode": "step"}}}}}"#),
        &rp(1, 21, 0),
    ));
    expect_prefix(
        &d,
        "core/not_allowed_keys",
        Severity::Error,
        "Value 'step' not allowed.  Must match at least one of the following keys: ",
    );
}

// ---- events ----

#[test]
fn a_timeline_event_reads_as_a_command_an_entity_event_molang_or_ignored_text() {
    let body = r#"{"timeline": {"0.0": ["/say hi", "@s wiki:grow", "v.x = 1;", "@a foo", "@sfoo", ""], "0.5": "@s "}}"#;
    let document = loaded(animation(&anim(body), &bp(1, 16, 0)));
    let timeline = the(&document).timeline.as_ref().unwrap();
    let OneOrMany::Many(events) = &timeline["0.0"] else {
        panic!("{timeline:?}")
    };
    assert!(matches!(&events[0], EventString::Command { command, .. } if command == "say hi"));
    assert!(matches!(&events[1], EventString::EntityEvent(e) if e == "wiki:grow"));
    assert!(matches!(&events[2], EventString::Molang(s) if s.as_str() == "v.x = 1;"));
    assert!(matches!(&events[3], EventString::Ignored(t) if t == "@a foo"));
    assert!(matches!(&events[4], EventString::Ignored(t) if t == "@sfoo"));
    assert!(matches!(&events[5], EventString::Ignored(t) if t.is_empty()));
    assert!(
        matches!(&timeline["0.5"], OneOrMany::One(EventString::EntityEvent(e)) if e.is_empty())
    );
}

#[test]
fn an_entity_event_keeps_the_spaces_after_at_s_but_the_first() {
    let document = loaded(animation(
        &anim(r#"{"timeline": {"0": "@s  wiki:grow"}}"#),
        &bp(1, 16, 0),
    ));
    let timeline = the(&document).timeline.as_ref().unwrap();
    assert!(
        matches!(&timeline["0"], OneOrMany::One(EventString::EntityEvent(e)) if e == " wiki:grow")
    );
}

#[test]
fn every_event_member_may_be_a_list() {
    let body = r#"{"particle_effects": {"0": [{"effect": "a"}, {"effect": "b"}]}, "sound_effects": {"0": [{"effect": "s"}]}, "timeline": {"0": ["/a", "/b"]}}"#;
    let document = loaded(animation(&anim(body), &rp(1, 21, 0)));
    let a = the(&document);
    assert!(
        matches!(&a.particle_effects.as_ref().unwrap()["0"], OneOrMany::Many(v) if v.len() == 2)
    );
    assert!(matches!(&a.sound_effects.as_ref().unwrap()["0"], OneOrMany::Many(v) if v.len() == 1));
    assert!(matches!(&a.timeline.as_ref().unwrap()["0"], OneOrMany::Many(v) if v.len() == 2));
}

#[test]
fn a_particle_effect_binds_to_the_actor_and_has_no_script_by_default() {
    let document = loaded(animation(
        &anim(r#"{"particle_effects": {"0": {"effect": "Smoke", "locator": "Head"}}}"#),
        &rp(1, 21, 0),
    ));
    let OneOrMany::One(effect) = &the(&document).particle_effects.as_ref().unwrap()["0"] else {
        panic!()
    };
    assert!(effect.binds_to_actor());
    assert!(effect.pre_effect_script.is_none());
}

#[test]
fn particle_effect_and_locator_names_are_read_in_lower_case() {
    let document = loaded(animation(
        &anim(r#"{"particle_effects": {"0": {"effect": "Smoke", "locator": "Head"}}}"#),
        &rp(1, 21, 0),
    ));
    let OneOrMany::One(effect) = &the(&document).particle_effects.as_ref().unwrap()["0"] else {
        panic!()
    };
    assert_eq!(
        (
            effect.to_effect_name().as_str(),
            effect.to_locator_name().as_str()
        ),
        ("smoke", "head")
    );
    assert_eq!(effect.effect, "Smoke");
}

#[test]
fn a_particle_effect_without_a_locator_has_the_empty_locator() {
    let document = loaded(animation(
        &anim(r#"{"particle_effects": {"0": {"effect": "a"}}}"#),
        &rp(1, 21, 0),
    ));
    let OneOrMany::One(effect) = &the(&document).particle_effects.as_ref().unwrap()["0"] else {
        panic!()
    };
    assert_eq!(effect.to_locator_name(), "");
}

#[test]
fn a_particle_effect_bound_to_the_actor_by_true_is_refused() {
    let cx = rp(1, 21, 0);
    let d = rejected(animation(
        &anim(r#"{"particle_effects": {"0": {"effect": "a", "bind_to_actor": true}}}"#),
        &cx,
    ));
    expect(
        &d,
        "core/value_not_allowed",
        Severity::Error,
        "Value 'true' not allowed",
    );
    loaded(animation(
        &anim(r#"{"particle_effects": {"0": {"effect": "a", "bind_to_actor": false}}}"#),
        &cx,
    ));
}
