//! A scene tag stored twice in one file: the first scene stays.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_family_dialogue::DialogueText;

use crate::common::*;

#[test]
fn the_same_tag_twice_in_one_file_keeps_the_first() {
    let registry = load_fixture("duplicate_within_file");
    assert_eq!(scene(&registry, "a").text, plain("First."));
    assert_eq!(registry.rejected()[0].origin.key.as_deref(), Some("a"));
    assert!(
        registry.diagnostics().all(|d| d.kind() != Kind::Shadowed),
        "one pack: nothing is shadowed"
    );
}

#[test]
fn a_duplicate_within_a_file_is_dropped_from_the_file_with_a_kept_error() {
    let document = loads(&file_of(
        r#"{"scene_tag": "a", "text": "first"}, {"scene_tag": "a", "text": "second"}"#,
    ));
    assert_eq!(document.scenes.len(), 1);
    assert_eq!(
        document.scenes[0].text,
        DialogueText::Plain("first".to_owned())
    );
    let found: Vec<_> = document
        .diagnostics()
        .iter()
        .map(|d| {
            (
                d.code.to_string(),
                d.severity,
                d.location.json_path.to_string(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [(
            "JSON: a.json has an error: \n A scene with a scene name of 'a' already exists. Skipping scene..."
                .to_owned(),
            // a kept error
            Severity::Error,
            "minecraft:npc_dialogue/scenes/1".to_owned()
        )]
    );
    assert_eq!(
        codes_at(document.diagnostics()),
        [at("dialogue/duplicate", "minecraft:npc_dialogue/scenes/1")]
    );
}

#[test]
fn a_dropped_scene_does_not_reserve_its_tag() {
    // The first `a` has no text and is dropped; the second one is the first stored.
    let registry = registry_of_one(&file_of(
        r#"{"scene_tag": "a"}, {"scene_tag": "a", "text": "second"}"#,
    ));
    assert_eq!(
        scene(&registry, "a").text,
        DialogueText::Plain("second".to_owned())
    );
    assert!(
        registry
            .diagnostics()
            .all(|d| d.code.kind() != Kind::Duplicate)
    );
}
