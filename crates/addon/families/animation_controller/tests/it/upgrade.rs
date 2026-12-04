//! A 1.8.0 controller file upgraded to the newest shape: the blend curves of `animations` and
//! the inputs of `parameters` become state variables.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::pack_identity::{PackPath, PackRef};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_animation_controller::AnimationControllerFile;
use bedrock_addon_family_animation_controller::history::upgrade;

use crate::common::{
    STATE, TYPE_ERROR, bp, controller, ctrl, expect, expect_prefix, fixture, lines, loaded,
    rejected, rp, unchecked,
};

/// Requires the written form of the upgraded `<name>.before.json` to be the written form of
/// `<name>.after.json`.
#[track_caller]
fn upgrades_to_its_after_file(name: &str) {
    let cx = unchecked();
    let before = loaded(controller(&fixture(&format!("{name}.before.json")), &cx));
    let after = loaded(controller(&fixture(&format!("{name}.after.json")), &cx));
    assert_eq!(before.to_json().unwrap(), after.to_json().unwrap());
}

/// The findings at `core/dropped_field` of a 1.8.0 file whose state `default` is `state`, as
/// `<severity> <path>`.
fn dropped(state: &str) -> Vec<String> {
    let file = loaded(controller(&ctrl("1.8.0", state), &unchecked()));
    file.diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/dropped_field")
        .map(|f| format!("{:?} {}", f.severity, f.location.json_path))
        .collect()
}

#[test]
fn a_1_8_0_file_is_marked_upgraded() {
    for name in [
        "curve_from_1_8_0",
        "parameters_to_variables_from_1_8_0",
        "empty_curve_list_from_1_8_0",
    ] {
        let file = loaded(controller(
            &fixture(&format!("{name}.before.json")),
            &unchecked(),
        ));
        assert!(file.version().upgraded, "{name}");
    }
}

#[test]
fn a_1_8_0_file_read_as_written_is_marked_upgraded_by_the_step() {
    let cx = bp(1, 16, 0);
    let read = AnimationControllerFile::parse_as_written(
        &PackPath::from_static("animation_controllers/x.json"),
        ctrl("1.8.0", "{}").as_bytes(),
        &cx,
    )
    .unwrap();
    let upgraded = upgrade(read, &cx).unwrap();
    assert!(upgraded.version().upgraded);
}

#[test]
fn a_curve_upgrades_to_its_after_file() {
    upgrades_to_its_after_file("curve_from_1_8_0");
}

#[test]
fn a_curve_becomes_a_variable_named_for_its_animation_and_index() {
    let file = loaded(controller(
        &fixture("curve_from_1_8_0.before.json"),
        &unchecked(),
    ));
    let state = &file.animation_controllers["controller.animation.x"].states["default"];
    let variable = &state.variables.as_ref().unwrap()["a_0"];
    assert_eq!(variable.input.source().unwrap().as_str(), "query.x");
    assert_eq!(variable.remap_curve.as_ref().unwrap().len(), 2);
    assert_eq!(file.format_version, FormatVersion::new(1, 10, 0));
}

#[test]
fn parameters_and_their_curves_upgrade_to_their_after_file() {
    upgrades_to_its_after_file("parameters_to_variables_from_1_8_0");
}

#[test]
fn an_empty_curve_list_upgrades_to_its_after_file() {
    upgrades_to_its_after_file("empty_curve_list_from_1_8_0");
}

#[test]
fn a_curve_without_a_parameter_refuses_the_file_at_its_variable_s_input() {
    let text = ctrl(
        "1.8.0",
        r#"{"parameters": ["q.x"], "animations": [{"walk": [{"0": 0}, {"0": 1}]}]}"#,
    );
    let d = rejected(controller(&text, &unchecked()));
    let found = d
        .iter()
        .find(|f| f.code.id() == "core/unknown_child_option")
        .unwrap_or_else(|| panic!("{:?}", lines(&d)));
    assert!(
        found
            .location
            .json_path
            .to_string()
            .ends_with("variables/walk_1/input")
    );
    assert!(found.code.to_string().starts_with(TYPE_ERROR));
}

/// An input of `parameters` no blend curve of the state reads goes with the member the step
/// removes, and is told where it is.
#[test]
fn a_parameter_no_curve_reads_is_an_info_where_it_is() {
    // Two inputs, one curve: the second input is read by nothing.
    assert_eq!(
        dropped(r#"{"parameters": ["q.x", "q.y"], "animations": [{"walk": [{"0": 0}]}]}"#),
        [format!("Info {STATE}/parameters/1")]
    );
    // No animation at all: both go.
    assert_eq!(
        dropped(r#"{"parameters": ["q.x", "q.y"]}"#),
        [
            format!("Info {STATE}/parameters/0"),
            format!("Info {STATE}/parameters/1")
        ]
    );
    // As many curves as inputs: nothing is lost.
    assert!(
        dropped(
            r#"{"parameters": ["q.x", "q.y"], "animations": [{"walk": [{"0": 0}, {"0": 1}]}]}"#
        )
        .is_empty()
    );
}

/// Of two `animations` entries of one name the later's curves take the variables
/// `<name>_<i>` of the earlier's; a curve of the earlier entry that another writes over is told
/// where it is.
#[test]
fn a_curve_a_later_entry_of_its_name_writes_over_is_an_info_where_it_is() {
    // The second `walk` has one curve: it takes `walk_0`; `walk_1` stays the first's.
    assert_eq!(
        dropped(
            r#"{"parameters": ["q.x", "q.y"], "animations": [{"walk": [{"0": 0}, {"0": 1}]}, {"walk": [{"0": 0.5}]}]}"#
        ),
        [format!("Info {STATE}/animations/0/walk/0")]
    );
    // The same curve again writes nothing over.
    assert!(
        dropped(
            r#"{"parameters": ["q.x", "q.y"], "animations": [{"walk": [{"0": 0}, {"0": 1}]}, {"walk": [{"0": 0}]}]}"#
        )
        .is_empty()
    );
}

#[test]
fn a_string_animation_entry_is_refused_in_1_8_0() {
    expect_prefix(
        &rejected(controller(
            &ctrl("1.8.0", r#"{"animations": ["walk"]}"#),
            &unchecked(),
        )),
        "core/unknown_child_option",
        Severity::Error,
        TYPE_ERROR,
    );
}

#[test]
fn a_1_10_0_member_is_refused_in_1_8_0() {
    let d = rejected(controller(
        &ctrl("1.8.0", r#"{"sound_effects": [{"effect": "a"}]}"#),
        &unchecked(),
    ));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'sound_effects' not valid here.",
    );
}

#[test]
fn parameters_in_another_case_is_an_unknown_member() {
    let text = ctrl(
        "1.8.0",
        r#"{"Parameters": ["q.x"], "animations": [{"walk": [{"0": 0}]}]}"#,
    );
    let d = rejected(controller(&text, &unchecked()));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'Parameters' not valid here.",
    );
}

#[test]
fn an_animation_entry_of_two_members_is_refused_in_1_8_0() {
    let d = rejected(controller(
        &ctrl("1.8.0", r#"{"animations": [{"walk": [{}], "run": [{}]}]}"#),
        &unchecked(),
    ));
    expect(
        &d,
        "core/too_many_children",
        Severity::Error,
        "Node has too many children (2 > 1)",
    );
}

#[test]
fn bind_to_actor_true_is_refused_in_1_8_0() {
    let d = rejected(controller(
        &ctrl(
            "1.8.0",
            r#"{"particle_effects": [{"effect": "a", "bind_to_actor": true}]}"#,
        ),
        &unchecked(),
    ));
    expect(
        &d,
        "core/value_not_allowed",
        Severity::Error,
        "Value 'true' not allowed",
    );
}

/// A 1.8.0 particle event's `pre_effect_script` is carried through the upgrade as Molang text.
#[test]
fn a_1_8_0_pre_effect_script_is_carried_as_molang_text() {
    let text = r#"{"format_version": "1.8.0", "animation_controllers": {"controller.animation.pig.move": {"initial_state": "default", "states": {"default": {"parameters": ["query.modified_move_speed", "query.is_baby"], "animations": [{"walk": [{"0.0": 0.0, "1.0": 1.0}, {"0.0": 1.0, "1.0": 0.5}]}], "transitions": [{"idle": "!query.is_moving"}], "particle_effects": [{"effect": "dust", "pre_effect_script": "v.x = 1;"}]}, "idle": {"animations": [{"look": []}]}}}}}"#;
    let file = loaded(controller(text, &rp(1, 16, 0)));
    assert!(file.version().upgraded);
    let state = &file.animation_controllers["controller.animation.pig.move"].states["default"];
    let effects = state.particle_effects.as_ref().expect("particle effects");
    let script = effects[0].pre_effect_script.as_ref().expect("the script");
    assert_eq!(script.source().expect("Molang text").as_str(), "v.x = 1;");
}

/// Every finding of reading a file as written and of its upgrade names no pack (the file was
/// read on its own) and the file.
#[test]
fn every_finding_of_the_reading_and_the_step_carries_its_pack_and_path() {
    let cx = rp(1, 16, 0);
    let path = PackPath::from_static("animation_controllers/x.json");
    let check = |found: &Diagnostics| {
        assert!(!found.is_empty());
        for finding in found {
            assert_eq!(
                finding.location.pack,
                Some(PackRef::app_data()),
                "{finding:#?}"
            );
            assert_eq!(finding.location.path.as_ref(), Some(&path), "{finding:#?}");
        }
    };
    // Not JSON: rejected while read.
    let rejected = AnimationControllerFile::parse_as_written(&path, b"{", &cx).unwrap_err();
    check(&rejected.diagnostics);
    // Members in another case: an information each while read.
    let cased = r#"{"format_version": "1.10.0", "animation_controllers": {"Controller.Animation.Pig": {"States": {"a": {"Animations": ["x"]}}}}}"#;
    let read = AnimationControllerFile::parse_as_written(&path, cased.as_bytes(), &cx).unwrap();
    check(read.diagnostics());
    // An input no curve reads: an information of the step.
    let old = r#"{"format_version": "1.8.0", "animation_controllers": {"controller.animation.x": {"states": {"default": {"parameters": ["q.x", "q.y"]}}}}}"#;
    let read = AnimationControllerFile::parse_as_written(&path, old.as_bytes(), &cx).unwrap();
    assert!(read.diagnostics().is_empty(), "{:#?}", read.diagnostics());
    let upgraded = upgrade(read, &cx).unwrap();
    check(upgraded.diagnostics());
}
