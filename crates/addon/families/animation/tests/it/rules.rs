//! The findings the family adds to an animation file that loads, where the game is silent.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::pack_identity::PackType;

use crate::common::{anim, animation, bp, context, expect_at, lines, loaded, rp, the};

#[test]
fn bones_whose_names_differ_in_case_alone_are_both_kept_with_an_info() {
    let document = loaded(animation(
        &anim(r#"{"bones": {"Head": {"scale": 1}, "head": {"scale": 2}}}"#),
        &rp(1, 21, 0),
    ));
    assert_eq!(the(&document).bones.as_ref().unwrap().len(), 2);
    expect_at(
        document.diagnostics(),
        "core/duplicate_bone",
        Severity::Info,
        "animations/animation.x/bones/head",
    );
}

#[test]
fn every_event_string_the_game_ignores_is_an_info() {
    let body = r#"{"timeline": {"0.0": ["/say hi", "@s wiki:grow", "v.x = 1;", "@a foo", "@sfoo", ""], "0.5": "@s "}}"#;
    let document = loaded(animation(&anim(body), &bp(1, 16, 0)));
    let unrecognized: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|d| d.code.id() == "core/unrecognized_event_string")
        .map(|d| format!("{:?} {}", d.severity, d.location.json_path))
        .collect();
    assert_eq!(
        unrecognized,
        [
            "Info animations/animation.x/timeline/0.0/3",
            "Info animations/animation.x/timeline/0.0/4"
        ],
        "{:?}",
        lines(document.diagnostics())
    );
}

/// The game only asserts in debug builds: a command in a pack without `min_engine_version` has
/// no command version, and the crate tells it.
#[test]
fn a_command_in_a_pack_without_min_engine_version_is_an_info() {
    let cx = context(PackType::Resource, None);
    let document = loaded(animation(&anim(r#"{"timeline": {"0": "/say"}}"#), &cx));
    expect_at(
        document.diagnostics(),
        "core/missing_min_engine_version",
        Severity::Info,
        "",
    );
}
