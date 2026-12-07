//! A legacy block is written at its own format version, in the shape the legacy reader takes:
//! the members of ours that no cereal document takes (`deprecated`, `deprecated_event_handlers`
//! and `ordered_v1_custom_components`) and what a rule of the newest format refuses.

use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::BlockId;
use bedrock_addon_family_block_server::Block;
use bedrock_addon_json::EncodeError;

#[allow(unused_imports)]
use crate::common::*;

/// The written text with its whitespace collapsed.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// An allow-listed 1.19.40 block's legacy events and components are written back as a
/// 1.19.40 document of `events` and legacy components, which reads back as the same block.
#[test]
fn legacy_events_and_components_are_written_in_their_legacy_shape() {
    let text = document(
        "1.19.40",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:queued_ticking": {"interval_range": [5, 9], "looping": true, "on_tick": {"event": "e"}}, "minecraft:on_interact": {"event": "e"}}, "events": {"e": {"sequence": [{"die": {}}, {"trigger": "e2"}], "randomize": [{"weight": 2, "run_command": {"command": ["say hi"]}}]}, "e2": {}}}"#,
    );
    let block = loads(&text, &allow_listed());
    assert!(!block.deprecated_event_handlers.is_empty());
    let written = block.to_json().expect("the block writes");
    let flat_text = flat(&written);
    assert!(
        flat_text.contains(r#""format_version": "1.19.40""#),
        "{written}"
    );
    for absent in ["deprecated", "ordered_v1_custom_components"] {
        assert!(!written.contains(absent), "{absent}: {written}");
    }
    assert!(flat_text.contains(r#""events": {"#), "{written}");
    assert!(flat_text.contains(r#""weight": 2.0"#), "{written}");
    assert!(
        flat_text.contains(r#""interval_range": [ 5, 9 ]"#),
        "{written}"
    );
    assert!(
        flat_text.contains(r#""minecraft:on_interact""#),
        "{written}"
    );
    let again = loads(&written, &allow_listed());
    assert_eq!(again.value(), block.value());
}

/// A legacy event's `swing` response is kept as written, the `hand` that 1.26.70 gave it
/// included.
#[test]
fn a_legacy_swing_response_keeps_its_hand_when_written() {
    let text = document(
        "1.19.40",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:on_interact": {"event": "e"}}, "events": {"e": {"swing": {"hand": "offhand"}}}}"#,
    );
    let block = loads(&text, &allow_listed());
    let written = block.to_json().expect("the block writes");
    assert!(
        flat(&written).contains(r#""swing": { "hand": "offhand" }"#),
        "{written}"
    );
}

/// A 1.21.60 block's v1 `minecraft:custom_components` list is written back as the list, at
/// 1.21.60, never as `ordered_v1_custom_components`.
#[test]
fn a_v1_custom_components_list_is_written_as_the_list() {
    let text = document(
        "1.21.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:custom_components": ["demo:glow", "demo:spin"], "minecraft:friction": 0.4}}"#,
    );
    let block = loads(&text, &context());
    assert_eq!(
        block.ordered_v1_custom_components,
        ["demo:glow", "demo:spin"]
    );
    let written = block.to_json().expect("the block writes");
    assert!(
        !written.contains("ordered_v1_custom_components"),
        "{written}"
    );
    assert!(
        flat(&written).contains(r#""minecraft:custom_components": [ "demo:glow", "demo:spin" ]"#),
        "{written}"
    );
    assert!(
        flat(&written).contains(r#""format_version": "1.21.60""#),
        "{written}"
    );
    assert_eq!(loads(&written, &context()).value(), block.value());
}

/// A block of the newest format that holds a member of ours has no text the game reads:
/// the writer refuses it at the member.
#[test]
fn a_member_of_ours_in_a_newest_block_is_not_representable() {
    let mut block = Block::new(BlockId::parse("demo:x".to_owned()));
    block
        .ordered_v1_custom_components
        .push("demo:glow".to_owned());
    match block.to_json() {
        Err(EncodeError::NotRepresentable { at, .. }) => {
            assert_eq!(
                at.to_string(),
                "minecraft:block/ordered_v1_custom_components"
            );
        }
        other => panic!("{other:?}"),
    }
}

/// What a block of `version` with `components` says in the upgrade phase, and what the writer
/// makes of it.
fn told_and_written(
    version: &str,
    components: &str,
) -> (Vec<(String, String)>, Result<String, String>) {
    use bedrock_addon_core::diagnostic::Phase;
    let text = document(
        version,
        &format!(
            r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
        ),
    );
    let loaded = loads(&text, &context());
    let told = loaded
        .diagnostics()
        .iter()
        .filter(|f| f.phase == Phase::Upgrade && f.severity == Severity::Info)
        .map(|f| (f.code.id().to_owned(), f.location.json_path.to_string()))
        .collect();
    (told, loaded.to_json().map_err(|error| format!("{error:?}")))
}

/// A legacy block is held in the shape of 1.26.20. A value only a file of 1.26.20 is held to a
/// rule for (`friction` in 0..=0.9, a light level up to 15, …) loads, as the game
/// reads the file at its own version, and the load says so at the member. Where the block
/// holds legacy components of an allow-listed pack (kept beside the components), they are
/// written back in their legacy shape at that version.
#[test]
fn a_legacy_block_the_newest_format_refuses_with_legacy_components_is_written_in_its_legacy_shape()
{
    use bedrock_addon_core::diagnostic::Phase;
    for (components, at) in [
        (
            r#""minecraft:destructible_by_explosion": {"explosion_resistance": -1}"#,
            "minecraft:block/components/minecraft:destructible_by_explosion/explosion_resistance",
        ),
        (
            r#""minecraft:selection_box": {"origin": [-8, 0, -8], "size": [16, 20, 16]}"#,
            "minecraft:block/components/minecraft:selection_box",
        ),
    ] {
        let text = document(
            "1.21.60",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}, "minecraft:breathability": "air"}}}}"#
            ),
        );
        let loaded = loads(&text, &allow_listed());
        assert!(!loaded.deprecated.is_empty(), "{components}");
        let told: Vec<(Kind, String)> = loaded
            .diagnostics()
            .iter()
            .filter(|f| f.phase == Phase::Upgrade && f.severity == Severity::Info)
            .filter(|f| f.code.kind() == Kind::InvalidValue)
            .map(|f| (f.code.kind(), f.location.json_path.to_string()))
            .collect();
        assert_eq!(told, [(Kind::InvalidValue, at.to_owned())], "{components}");
        // The legacy component is written back in its legacy shape at the block's own
        // version, where the rule does not hold, and the text reads back as the block
        // (the side-car has a legacy form, so the block has a text).
        let written = loaded.to_json().expect("a text of 1.21.60");
        assert!(
            written.contains(r#""format_version": "1.21.60""#)
                && written.contains(r#""minecraft:breathability": "air""#),
            "{components}: {written}"
        );
        let again = loads(&written, &allow_listed());
        assert_eq!(again.value(), loaded.value(), "{components}");
        let _ = at;
    }
}

/// A legacy block that a rule of 1.26.20 refuses is written at its own format version, where
/// the game holds it to no such rule: the text reads back as the same block with the same
/// warning, and is written as itself.
#[test]
fn a_legacy_block_the_newest_format_refuses_is_written_at_its_own_format_version_and_reads_back() {
    use bedrock_addon_core::diagnostic::Phase;
    for (version, components, at) in [
        (
            "1.21.60",
            r#""minecraft:destructible_by_explosion": {"explosion_resistance": -1}"#,
            "minecraft:block/components/minecraft:destructible_by_explosion/explosion_resistance",
        ),
        (
            "1.21.60",
            r#""minecraft:selection_box": {"origin": [-8, 0, -8], "size": [16, 20, 16]}"#,
            "minecraft:block/components/minecraft:selection_box",
        ),
        (
            "1.26.0",
            r#""minecraft:light_dampening": 16"#,
            "minecraft:block/components/minecraft:light_dampening",
        ),
    ] {
        let text = document(
            version,
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}"#
            ),
        );
        let told = |loaded: &bedrock_addon_core::document::Document<Block>| -> Vec<(Kind, String)> {
            loaded
                .diagnostics()
                .iter()
                .filter(|f| f.phase == Phase::Upgrade && f.severity == Severity::Info)
                .map(|f| (f.code.kind(), f.location.json_path.to_string()))
                .collect()
        };
        let loaded = loads(&text, &context());
        assert_eq!(
            told(&loaded),
            [(Kind::InvalidValue, at.to_owned())],
            "{text}"
        );
        let written = loaded
            .to_json()
            .unwrap_or_else(|error| panic!("{text} is not written: {error:?}"));
        assert!(
            written.contains(&format!(r#""format_version": "{version}""#)),
            "{written}"
        );
        let again = loads(&written, &context());
        assert_eq!(again.value(), loaded.value(), "{written}");
        assert_eq!(told(&again), told(&loaded), "{written}");
        assert_eq!(again.to_json().ok(), Some(written));
    }
}

/// The bounds themselves, and a block the rules have nothing against, are written.
#[test]
fn a_legacy_block_within_the_rules_of_the_newest_format_is_written_and_reads_back() {
    for components in [
        r#""minecraft:friction": 0"#,
        r#""minecraft:friction": 0.9"#,
        r#""minecraft:light_emission": 15"#,
        r#""minecraft:destructible_by_explosion": {"explosion_resistance": 0}"#,
        r#""minecraft:selection_box": {"origin": [-8, 0, -8], "size": [16, 16, 16]}"#,
    ] {
        let (told, written) = told_and_written("1.21.60", components);
        assert!(told.is_empty(), "{components}: {told:?}");
        let written = written.expect("a block within the rules is written");
        let again = loads(&written, &context());
        assert_eq!(again.to_json().ok(), Some(written), "{components}");
    }
}

/// A legacy component of an allow-listed pack, kept beside the components, is written back in
/// its legacy shape at the block's own version, where the rule does not hold (a legacy file has
/// no member for the side-car).
#[test]
fn a_legacy_component_beside_a_moved_member_is_written_in_its_legacy_shape() {
    let block = loads(
        &document(
            "1.21.60",
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:transformation": {"rotation": [0, 45, 0]}, "minecraft:breathability": "air"}}"#,
        ),
        &allow_listed(),
    );
    assert!(!block.deprecated.is_empty());
    let written = block.to_json().expect("a text of 1.21.60");
    assert!(
        written.contains(r#""format_version": "1.21.60""#)
            && written.contains(r#""minecraft:breathability": "air""#)
            && !written.contains("deprecated"),
        "{written}"
    );
    assert_eq!(loads(&written, &allow_listed()).value(), block.value());
}

/// Without a legacy component the block with a moved member is written at its own version and
/// reads back as itself.
#[test]
fn a_block_with_a_moved_member_is_written_at_its_own_version() {
    let block = loads(
        &document(
            "1.21.60",
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:transformation": {"rotation": [0, 45, 0]}}}"#,
        ),
        &allow_listed(),
    );
    let written = block.to_json().expect("a text of 1.21.60");
    assert!(
        written.contains(r#""format_version": "1.21.60""#),
        "{written}"
    );
    let again = loads(&written, &allow_listed());
    assert_eq!(again.value(), block.value(), "{written}");
    assert_eq!(again.to_json().ok(), Some(written));
}
