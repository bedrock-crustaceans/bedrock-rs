//! The 1.8.0 step: each element of `animation_controllers` becomes an animation
//! `controller__<name>` and an entry of `scripts.animate`.

use bedrock_addon_core::diagnostic::{Disposition, Kind, Severity};
use bedrock_addon_core::document::Content as _;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_entity_client::EntityClient;
use bedrock_addon_json::JsonPath;
use bedrock_addon_test_support::json::strict as json;

use super::{DESCRIPTION, at, one_step, run_1_8, text_at};
use crate::common::*;

#[test]
fn the_1_8_step_moves_the_controller_list_into_animations_and_animate() {
    let out = run_1_8(&ghost(
        "1.8.0",
        r#""animations": {"walk": "animation.x.walk"}, "animation_controllers": [{"setup": "controller.animation.x.setup"}, {"move": "controller.animation.x.move"}]"#,
    ));
    let p = &out.payload;
    assert!(
        text_at(p, "format_version") == Some("1.10.0"),
        "the document is stamped 1.10.0",
    );
    assert!(
        text_at(p, &format!("{DESCRIPTION}/animations/controller__setup"))
            == Some("controller.animation.x.setup"),
        "each controller becomes an animation named controller__<name>",
    );
    assert!(
        text_at(p, &format!("{DESCRIPTION}/scripts/animate/1")) == Some("controller__move"),
        "each controller is appended to scripts.animate, in order",
    );
    assert!(
        at(p, &format!("{DESCRIPTION}/animation_controllers")).is_none(),
        "the list is removed",
    );
    assert!(out.diagnostics.is_empty(), "nothing is reported");
}

/// With `animations` and no controllers nothing is inserted.
#[test]
fn the_1_8_step_adds_no_animate_without_a_controller_list() {
    let out = run_1_8(&ghost(
        "1.8.0",
        r#""animations": {"walk": "animation.x.walk"}"#,
    ));
    assert!(
        at(&out.payload, &format!("{DESCRIPTION}/scripts")).is_none(),
        "no scripts.animate without controllers",
    );
}

/// An empty list moves nothing and creates nothing.
#[test]
fn the_1_8_step_removes_an_empty_controller_list_and_adds_no_animate() {
    let out = run_1_8(&ghost(
        "1.8.0",
        r#""animations": {"walk": "animation.x.walk"}, "animation_controllers": []"#,
    ));
    assert!(
        at(&out.payload, &format!("{DESCRIPTION}/scripts")).is_none()
            && at(
                &out.payload,
                &format!("{DESCRIPTION}/animation_controllers"),
            )
            .is_none(),
        "an empty list is removed and adds no animate",
    );
}

#[test]
fn the_1_8_step_turns_the_fixture_s_controllers_into_animate_entries() {
    let before = fixture("controllers_to_animate_from_1_8_0.before.json");
    let after = fixture("controllers_to_animate_from_1_8_0.after.json");
    let (stepped, diagnostics) = one_step(&before, &cx());
    assert_eq!(stepped, json(&after));
    silent(&diagnostics);
}

/// The whole load goes on to 1.26.0 and keeps the moved controllers.
#[test]
fn a_1_8_0_document_with_controllers_loads_upgraded_to_1_26_0_with_its_controllers_moved() {
    let before = fixture("controllers_to_animate_from_1_8_0.before.json");
    let document = loaded(entity(&before, &cx()));
    assert!(document.version().upgraded);
    assert_eq!(document.format_version, FormatVersion::new(1, 26, 0));
    assert_eq!(
        document.description.slots.animations.as_ref().unwrap()["controller__move"].as_str(),
        "controller.animation.pig.move"
    );
}

#[test]
fn the_1_8_step_writes_a_controller_over_an_animation_of_its_name() {
    let members = r#""animations": {"controller__move": "animation.x.old", "walk": "animation.x.walk"}, "animation_controllers": [{"move": "controller.animation.x.move"}]"#;
    let (stepped, _) = one_step(&ghost("1.8.0", members), &cx());
    assert_eq!(
        text_at(
            &stepped,
            &format!("{DESCRIPTION}/animations/controller__move")
        ),
        Some("controller.animation.x.move")
    );
    // Overwritten in place: still two animations.
    let animations = at(&stepped, &format!("{DESCRIPTION}/animations")).unwrap();
    assert_eq!(animations.as_object().unwrap().len(), 2);
}

/// The game's step needs `animations` to move the controllers into; without it the list stays
/// a member the 1.10.0 schema does not declare, and the file is refused.
#[test]
fn a_1_8_0_controller_list_without_animations_is_refused() {
    let members = r#""animation_controllers": [{"move": "controller.animation.x.move"}]"#;
    let d = rejected(entity(&ghost("1.8.0", members), &cx()));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'animation_controllers' not valid here.",
    );
    expect_at(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "minecraft:client_entity/description/animation_controllers",
    );
}

/// Without `animations` the 1.8 step leaves the controller list where it is, refuses it and
/// converts nothing: no `animations`, no `scripts`.
#[test]
fn the_1_8_step_converts_nothing_of_a_controller_list_without_animations() {
    let out = run_1_8(&ghost(
        "1.8.0",
        r#""animation_controllers": [{"move": "controller.animation.x.move"}]"#,
    ));
    assert!(
        out.diagnostics.iter().any(|f| {
            f.code.id() == "core/child_not_valid"
                && f.severity == Severity::Error
                && f.code.to_string() == "child 'animation_controllers' not valid here."
                && f.location.json_path.to_string()
                    == "minecraft:client_entity/description/animation_controllers"
        }),
        "the list that stays is an undeclared member of 1.10.0",
    );
    assert!(
        at(&out.payload, &format!("{DESCRIPTION}/animations")).is_none()
            && at(&out.payload, &format!("{DESCRIPTION}/scripts")).is_none(),
        "nothing moved",
    );
}

#[test]
fn a_controller_element_of_two_members_is_read_by_its_smallest_key() {
    // Written `b` first: the member read is the smallest key by bytes, not the first written.
    let members = r#""animations": {"walk": "animation.x.walk"}, "animation_controllers": [{"b": "controller.animation.x.b", "a": "controller.animation.x.a"}]"#;
    let document = loaded(entity(&ghost("1.8.0", members), &cx()));
    let animations = document.description.slots.animations.as_ref().unwrap();
    assert_eq!(
        animations["controller__a"].as_str(),
        "controller.animation.x.a"
    );
    assert!(!animations.contains_key("controller__b"));
    expect_at(
        document.diagnostics(),
        "core/dropped_field",
        Severity::Info,
        "minecraft:client_entity/description/animation_controllers/0/b",
    );
    assert_eq!(
        document
            .diagnostics()
            .iter()
            .filter(|f| f.code.id() == "core/dropped_field")
            .count(),
        1
    );
}

/// A 1.8.0 document whose own animation `controller__move` meets the controller `move`.
fn own_animation_under_a_controller_s_name(own: &str) -> String {
    ghost(
        "1.8.0",
        &format!(
            r#""animations": {{"walk": "animation.x.walk", "controller__move": "{own}"}}, "animation_controllers": [{{"move": "controller.animation.pig.move"}}]"#
        ),
    )
}

/// An animation `controller__<name>` the file already has is written over by the controller
/// of that name (the game's step inserts under the name whatever is there); the file's is
/// noted where it is.
#[test]
fn an_animation_of_the_file_under_a_controller_s_name_is_noted_as_replaced() {
    let document = loaded(entity(
        &own_animation_under_a_controller_s_name("animation.x.mine"),
        &cx(),
    ));
    expect_at(
        document.diagnostics(),
        "core/dropped_field",
        Severity::Info,
        "minecraft:client_entity/description/animations/controller__move",
    );
    assert_eq!(
        document.description.slots.animations.as_ref().unwrap()["controller__move"].as_str(),
        "controller.animation.pig.move"
    );
}

/// The same value under the controller's name says nothing.
#[test]
fn an_animation_of_the_file_equal_to_the_controller_of_its_name_is_not_noted() {
    let document = loaded(entity(
        &own_animation_under_a_controller_s_name("controller.animation.pig.move"),
        &cx(),
    ));
    assert!(
        document
            .diagnostics()
            .iter()
            .all(|f| f.code.kind() != Kind::UnknownMember(Disposition::Dropped)),
        "{}",
        lines(document.diagnostics()).join("\n")
    );
}

/// A 1.8.0 document whose two controller elements have the one key `move`.
fn two_controllers_of_one_key(first: &str, second: &str) -> String {
    ghost(
        "1.8.0",
        &format!(
            r#""animations": {{"walk": "animation.x.walk"}}, "animation_controllers": [{{"move": "{first}"}}, {{"move": "{second}"}}]"#
        ),
    )
}

/// Two elements of `animation_controllers` with one key make one `controller__<key>`, the
/// later one writing over the earlier. The controller that goes is the earlier ELEMENT's,
/// noted where the file has it, and not at `animations/controller__<key>`, a member the file
/// does not have.
#[test]
fn a_controller_a_later_element_of_the_same_key_replaces_is_noted_at_its_element() {
    let document = loaded(entity(
        &two_controllers_of_one_key("controller.animation.x.a", "controller.animation.x.b"),
        &cx(),
    ));
    assert_eq!(
        document.description.slots.animations.as_ref().unwrap()["controller__move"].as_str(),
        "controller.animation.x.b"
    );
    let dropped: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/dropped_field")
        .map(|f| format!("{:?} {}", f.severity, f.location.json_path))
        .collect();
    assert_eq!(
        dropped,
        ["Info minecraft:client_entity/description/animation_controllers/0/move"],
        "the controller that is written over is not told where the file has it"
    );
    assert!(
        document.diagnostics().iter().all(|f| !f
            .location
            .json_path
            .to_string()
            .ends_with("controller__move")),
        "{:#?}",
        document.diagnostics()
    );
}

/// The same controller twice under one key says nothing.
#[test]
fn a_controller_written_twice_under_its_key_is_not_noted() {
    for controller in ["controller.animation.x.a", "controller.animation.x.b"] {
        let document = loaded(entity(
            &two_controllers_of_one_key(controller, controller),
            &cx(),
        ));
        assert_eq!(
            document.description.slots.animations.as_ref().unwrap()["controller__move"].as_str(),
            controller
        );
        assert!(
            document.diagnostics().iter().all(|f| f.code.kind()
                != Kind::UnknownMember(Disposition::Dropped)
                && f.code.id() != "core/dropped_field"),
            "{}",
            lines(document.diagnostics()).join("\n")
        );
    }
}

/// Where the document's findings place a member the 1.8.0 step moved: an animation made of
/// the later of two controllers named `move`.
#[test]
fn a_moved_member_is_placed_as_the_file_has_it() {
    let text = r#"{"format_version": "1.8.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost", "animations": {"controller__move": "animation.x.own"}, "animation_controllers": [{"move": "controller.animation.x.a"}, {"move": "controller.animation.x.b"}]}}}"#;
    let path = PackPath::from_static("entity/a.json");
    let document = EntityClient::parse(&path, text.as_bytes(), &LoadContext::detached())
        .expect("the file loads");
    let held = JsonPath::of_keys([
        "minecraft:client_entity",
        "description",
        "animations",
        "controller__move",
    ]);
    assert_eq!(
        document.diagnostics().place_of(&held).to_string(),
        "minecraft:client_entity/description/animation_controllers/1/move"
    );
}

/// A 1.8.0 `demo:ghost` with a walk animation and the `animation_controllers` elements
/// `controllers`: what its load says (`code Severity at path`, the Molang note aside), and the
/// text it is written as, on one line. The written text has to load.
#[track_caller]
fn ghost_with_controllers(controllers: &str) -> (Vec<String>, String) {
    let text = ghost(
        "1.8.0",
        &format!(
            r#""animations": {{"walk": "animation.x.walk"}}, "animation_controllers": [{controllers}]"#
        ),
    );
    let document = loaded(entity(&text, &cx()));
    let told = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() != "core/molang_not_checked")
        .map(|f| {
            format!(
                "{} {:?} at {}",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    let written = document.to_json().expect("written");
    loaded(entity(&written, &cx()));
    (
        told,
        written.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

/// An element of a 1.8.0 `animation_controllers` list without a member moves nothing and
/// goes with the list: noted at the element of the file.
#[test]
fn a_client_entity_controller_element_without_a_member_is_noted_where_it_is() {
    let (found, written) = ghost_with_controllers(r#"{},{"move":"controller.animation.x.move"}"#);
    assert_eq!(
        found,
        ["core/dropped_field Info at minecraft:client_entity/description/animation_controllers/0"]
    );
    assert!(written.contains("controller__move"), "{written}");
    let (found, _) = ghost_with_controllers(r#"{"move":"controller.animation.x.move"}"#);
    assert_eq!(found, [] as [&str; 0]);
}
