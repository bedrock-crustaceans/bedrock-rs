//! Animation controllers in a pack stack: which files are read, how a definition is keyed, and
//! which of two definitions of one identifier wins.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::id::AnimationRef;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::StackSet;

use crate::animation_controller::stacks::{pack, stack, stacks};

/// A stack set whose behaviour stack is one pack of `files`.
fn behavior(packs: &[&[(&str, &str)]]) -> StackSet {
    let packs: Vec<_> = packs.iter().map(|files| pack(files)).collect();
    stacks(&packs, &[], LoadOptions::default())
}

/// A stack set whose resource stack is `packs`, highest priority first.
fn resource(packs: &[&[(&str, &str)]]) -> StackSet {
    let packs: Vec<_> = packs.iter().map(|files| pack(files)).collect();
    stack(&packs)
}

/// A 1.10.0 file whose controller `name` has the one state `state`.
fn one(name: &str, state: &str) -> String {
    format!(
        r#"{{"format_version": "1.10.0", "animation_controllers": {{"{name}": {{"states": {{"{state}": {{}}}}}}}}}}"#
    )
}

#[test]
fn a_controller_is_registered_under_its_lower_cased_identifier() {
    let file = r#"{"format_version": "1.10.0", "animation_controllers": {"controller.animation.Wiki.Cmd": {"initial_state": "Default", "states": {"Default": {"animations": ["Walk"]}}}}}"#;
    let set = behavior(&[&[("animation_controllers/c.json", file)]]);
    let registry = set.behavior.animation_controllers();
    let id = AnimationRef::parse("controller.animation.wiki.cmd");
    assert!(registry.get(&id).is_some(), "registered lower-cased");
}

/// Two resource packs whose `animation_controllers/x.json` define `controller.animation.x`,
/// with the state `top` on top and `low` below.
fn top_over_low() -> StackSet {
    resource(&[
        &[(
            "animation_controllers/x.json",
            &one("controller.animation.x", "top"),
        )],
        &[(
            "animation_controllers/x.json",
            &one("controller.animation.x", "low"),
        )],
    ])
}

#[test]
fn the_top_pack_s_controller_replaces_the_lower_one() {
    let set = top_over_low();
    assert!(
        set.resource
            .animation_controllers()
            .get(&AnimationRef::parse("controller.animation.x"))
            .unwrap()
            .states
            .contains_key("top")
    );
}

#[test]
fn the_replaced_controller_is_an_info() {
    let set = top_over_low();
    assert!(
        set.resource
            .animation_controllers()
            .diagnostics()
            .any(|d| d.code.id() == "core/animation_controller_shadowed"
                && d.severity == Severity::Info)
    );
}

#[test]
fn controllers_whose_identifiers_differ_in_case_alone_are_one() {
    let set = resource(&[
        &[(
            "animation_controllers/x.json",
            &one("controller.animation.x", "top"),
        )],
        &[(
            "animation_controllers/x.json",
            &one("controller.animation.X", "low"),
        )],
    ]);
    let registry = set.resource.animation_controllers();
    assert_eq!(registry.len(), 1);
    assert!(
        registry
            .get(&AnimationRef::parse("controller.animation.x"))
            .unwrap()
            .states
            .contains_key("top")
    );
}

#[test]
fn a_refused_top_file_leaves_the_lower_controller() {
    let broken = r#"{"format_version": "1.10.0", "animation_controllers": {"controller.animation.x": {"states": {"top": {"x": 1}}}}}"#;
    let set = resource(&[
        &[("animation_controllers/x.json", broken)],
        &[(
            "animation_controllers/x.json",
            &one("controller.animation.x", "low"),
        )],
    ]);
    assert!(
        set.resource
            .animation_controllers()
            .get(&AnimationRef::parse("controller.animation.x"))
            .unwrap()
            .states
            .contains_key("low")
    );
    assert_eq!(set.resource.animation_controllers().rejected().len(), 1);
}

#[test]
fn one_refused_controller_refuses_every_controller_of_its_file() {
    let text = r#"{"format_version": "1.10.0", "animation_controllers": {"controller.animation.a": {"states": {"s": {}}}, "controller.animation.b": {"states": {"s": {"x": 1}}}}}"#;
    let set = resource(&[&[("animation_controllers/x.json", text)]]);
    assert!(set.resource.animation_controllers().is_empty());
}

#[test]
fn a_file_in_a_sub_folder_is_not_read() {
    let set = resource(&[&[(
        "animation_controllers/sub/x.json",
        &one("controller.animation.x", "s"),
    )]]);
    assert!(set.resource.animation_controllers().is_empty());
}

#[test]
fn a_file_whose_extension_is_not_lower_case_json_is_not_read() {
    let text = one("controller.animation.x", "s");
    let set = resource(&[&[
        ("animation_controllers/x.JSON", &text),
        ("animation_controllers/y.json.txt", &text),
    ]]);
    assert!(set.resource.animation_controllers().is_empty());
}

/// Two files of one pack that define `controller.animation.x`, `b.json` listed before
/// `a.json`.
fn two_files_of_one_pack() -> StackSet {
    let named = |state: &str| {
        format!(
            r#"{{"format_version": "1.10.0", "animation_controllers": {{"controller.animation.x": {{"states": {{"{state}": {{}}}}}}}}}}"#
        )
    };
    let (a, b) = (named("from_a"), named("from_b"));
    resource(&[&[
        ("animation_controllers/b.json", b.as_str()),
        ("animation_controllers/a.json", a.as_str()),
    ]])
}

/// The game combines the files of one pack in `forEachIn` enumeration order; this crate
/// combines them in sorted path order, so the later path wins.
#[test]
fn of_two_files_of_one_pack_the_later_path_wins() {
    let set = two_files_of_one_pack();
    let x = set
        .resource
        .animation_controllers()
        .get(&AnimationRef::parse("controller.animation.x"))
        .unwrap();
    assert!(x.states.contains_key("from_b"));
}

#[test]
fn two_files_of_one_pack_defining_one_controller_are_a_duplicate_identifier_finding() {
    let set = two_files_of_one_pack();
    assert!(
        set.resource
            .animation_controllers()
            .diagnostics()
            .any(|d| d.code.id() == "core/duplicate_identifier")
    );
}
