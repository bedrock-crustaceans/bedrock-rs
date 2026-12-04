//! Writing a controller file back: round trips and the file's default path.

use bedrock_addon_core::document::Placed;
use bedrock_addon_core::pack_identity::PackPath;

use crate::common::{bp, controller, ctrl, fixture, loaded, round_trip, unchecked};

#[test]
fn an_upgraded_1_8_0_file_round_trips() {
    let cx = unchecked();
    let document = loaded(controller(
        &fixture("parameters_to_variables_from_1_8_0.before.json"),
        &cx,
    ));
    round_trip(&document, |t| controller(t, &cx));
}

#[test]
fn a_state_of_every_member_kind_round_trips() {
    let cx = bp(1, 16, 0);
    let full = ctrl(
        "1.17.30",
        r#"{"variables": {"v": {"input": "q.life_time", "remap_curve": {"0": 1}}}, "animations": ["a", {"b": 0.5}],
            "transitions": [{"idle": "q.is_sneaking"}], "blend_transition": 0.2, "blend_via_shortest_path": true,
            "sound_effects": [{"effect": "s"}], "on_entry": ["/say x"], "on_exit": []}"#,
    );
    let document = loaded(controller(&full, &cx));
    round_trip(&document, |t| controller(t, &cx));
}

#[test]
fn the_default_path_is_named_for_the_first_controller() {
    let document = loaded(controller(&ctrl("1.10.0", "{}"), &bp(1, 16, 0)));
    assert_eq!(
        document.default_path(),
        PackPath::from_static("animation_controllers/x.json")
    );
}
