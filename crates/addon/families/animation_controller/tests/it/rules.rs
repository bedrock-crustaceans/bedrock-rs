//! The findings of a controller file that loads: the states the game does not find, and what
//! the family tells beside the game (an implicit initial state, a member another spelling
//! replaces, a lower-cased transition, a remap curve out of order, events without a command
//! version).

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::pack_identity::PackType;

use crate::common::{
    STATE, context, controller, ctrl, expect, expect_at, find, lines, loaded, no_initial, rp, state,
};

/// The findings at `core/dropped_field` of `text`, as `<severity> <path>`.
fn replaced(text: &str) -> Vec<String> {
    loaded(controller(text, &rp(1, 16, 0)))
        .diagnostics()
        .iter()
        .filter(|d| d.code.id() == "core/dropped_field")
        .map(|d| format!("{:?} {}", d.severity, d.location.json_path))
        .collect()
}

// ---- states ----

#[test]
fn without_an_initial_or_a_default_state_the_first_state_is_initial_with_an_info() {
    let document = loaded(controller(
        &no_initial(r#"{"idle": {}, "walk": {}}"#),
        &rp(1, 16, 0),
    ));
    assert_eq!(
        document.animation_controllers["controller.animation.x"].initial_state_name(),
        Some("idle")
    );
    expect_at(
        document.diagnostics(),
        "core/implicit_initial_state",
        Severity::Info,
        "animation_controllers/controller.animation.x",
    );
}

#[test]
fn an_initial_state_in_another_case_is_not_found() {
    let text = r#"{"format_version": "1.10.0", "animation_controllers": {"controller.animation.x": {"initial_state": "Walk", "states": {"Walk": {}}}}}"#;
    let document = loaded(controller(text, &rp(1, 16, 0)));
    expect(
        document.diagnostics(),
        "animation_controller/state_not_found",
        Severity::Info,
        "Error: state Walk not found - defaulting to using state 0",
    );
}

#[test]
fn a_transition_to_a_missing_state_is_not_found() {
    let document = loaded(controller(
        &ctrl("1.10.0", r#"{"transitions": [{"nowhere": "1"}]}"#),
        &rp(1, 16, 0),
    ));
    expect(
        document.diagnostics(),
        "animation_controller/state_not_found",
        Severity::Info,
        "Error: state nowhere not found - defaulting to using state 0",
    );
}

// ---- transitions ----

#[test]
fn a_transition_lower_cased_in_a_1_10_0_file_is_an_info() {
    let document = loaded(controller(
        &ctrl(
            "1.10.0",
            r#"{"transitions": [{"idle": "query.get_name == 'Bob'"}]}"#,
        ),
        &rp(1, 16, 0),
    ));
    let c = &document.animation_controllers["controller.animation.x"];
    let t = &state(&document).transitions.as_ref().unwrap()[0];
    assert_eq!(c.transition_expression(t), "query.get_name == 'bob'");
    expect_at(
        document.diagnostics(),
        "core/case_folded_transition",
        Severity::Info,
        "animation_controllers/controller.animation.x/states/default/transitions/0/idle",
    );
}

#[test]
fn a_transition_of_a_1_17_30_file_keeps_its_case_without_an_info() {
    let document = loaded(controller(
        &ctrl(
            "1.17.30",
            r#"{"transitions": [{"idle": "query.get_name == 'Bob'"}]}"#,
        ),
        &rp(1, 16, 0),
    ));
    let c = &document.animation_controllers["controller.animation.x"];
    let t = &state(&document).transitions.as_ref().unwrap()[0];
    assert_eq!(c.transition_expression(t), "query.get_name == 'Bob'");
    assert!(
        find(
            document.diagnostics(),
            "core/case_folded_transition",
            Severity::Info
        )
        .is_none()
    );
}

// ---- member names ----

#[test]
fn every_member_in_another_case_is_an_info() {
    let text = r#"{"format_version": "1.10.0", "animation_controllers": {"Controller.Animation.Pig": {"States": {"a": {"Animations": ["x"], "Transitions": [{"a": "1"}]}}}}}"#;
    let document = loaded(controller(text, &rp(1, 16, 0)));
    let infos = document
        .diagnostics()
        .iter()
        .filter(|d| d.code.id() == "core/non_canonical_member_case" && d.severity == Severity::Info)
        .count();
    assert_eq!(infos, 4, "{:?}", lines(document.diagnostics()));
}

/// A member's name is matched in any case, so two members that differ in case alone are one
/// member, and the later one's value replaces the earlier's. The earlier one is told where the
/// file has it; one member alone, in whatever case, has nothing replaced.
#[test]
fn a_member_another_spelling_of_its_name_replaces_is_an_info_where_it_is() {
    for version in ["1.10.0", "1.8.0"] {
        assert_eq!(
            replaced(&ctrl(
                version,
                r#"{"on_entry": ["/say first"], "On_Entry": ["/say second"], "Transitions": [{"idle": "1"}], "transitions": [{"default": "0"}]}"#
            )),
            [
                format!("Info {STATE}/on_entry"),
                format!("Info {STATE}/Transitions"),
            ],
            "the member that is replaced is not told: {version}"
        );
        assert!(
            replaced(&ctrl(version, r#"{"On_Entry": ["/say second"]}"#)).is_empty(),
            "{version}"
        );
    }
    // A controller's own members.
    assert_eq!(
        replaced(
            r#"{"format_version": "1.10.0", "animation_controllers": {"controller.animation.x": {"initial_state": "default", "Initial_State": "other", "states": {"default": {"on_entry": ["/say gone"]}}, "States": {"default": {}, "other": {}}}}}"#
        ),
        [
            "Info animation_controllers/controller.animation.x/initial_state",
            "Info animation_controllers/controller.animation.x/states",
        ]
    );
}

/// Two spellings of one member with the same value replace nothing that matters, so nothing is
/// told, like every other "replaced" note; another value keeps the info.
#[test]
fn two_spellings_of_one_member_with_the_same_value_say_nothing() {
    let controller_with = |first: &str, second: &str| {
        format!(
            r#"{{"format_version": "1.10.0", "animation_controllers": {{"controller.animation.x": {{"initial_state": {first}, "Initial_State": {second}, "states": {{"default": {{}}, "other": {{}}}}}}}}}}"#
        )
    };
    assert!(
        replaced(&controller_with(r#""default""#, r#""default""#)).is_empty(),
        "a replaced member of the same value is told"
    );
    assert_eq!(
        replaced(&controller_with(r#""default""#, r#""other""#)),
        ["Info animation_controllers/controller.animation.x/initial_state"],
        "a replaced member of another value is not told"
    );
}

// ---- values ----

#[test]
fn a_remap_curve_out_of_numeric_order_is_an_info_and_kept_in_key_order() {
    let document = loaded(controller(
        &ctrl(
            "1.10.0",
            r#"{"variables": {"v": {"input": "q.life_time", "remap_curve": {"2": 1.0, "10": 0.0}}}}"#,
        ),
        &rp(1, 16, 0),
    ));
    assert_eq!(
        state(&document).variables.as_ref().unwrap()["v"].frames(),
        [(10.0, 0.0), (2.0, 1.0)]
    );
    expect_at(
        document.diagnostics(),
        "core/unordered_remap_curve",
        Severity::Info,
        "animation_controllers/controller.animation.x/states/default/variables/v/remap_curve",
    );
}

#[test]
fn a_command_in_a_pack_without_min_engine_version_is_an_info() {
    let cx = context(PackType::Behavior, None);
    let file = loaded(controller(
        &ctrl("1.10.0", r#"{"on_entry": ["/say hi"]}"#),
        &cx,
    ));
    expect_at(
        file.diagnostics(),
        "core/missing_min_engine_version",
        Severity::Info,
        "",
    );
}
