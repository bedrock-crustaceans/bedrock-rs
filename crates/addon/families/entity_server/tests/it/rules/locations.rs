//! Where a finding is placed: the file, the member as the file has it, the index of a list
//! element, the offset in the file.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::JsonDocument;
use bedrock_addon_family_entity_server::Entity;

use crate::common::{cx, doc, outcome, stable, with_code};

/// The span of a finding in a file with a byte-order mark is an offset into the file as
/// written, the mark's three bytes included (the loader blanks the mark).
#[test]
fn a_finding_in_a_file_with_a_byte_order_mark_is_at_the_file_s_offset() {
    let text = "\u{feff}{\"format_version\": \"1.26.50\", \"minecraft:entity\": @}";
    let rejected = crate::common::parse(text).expect_err("not JSON");
    let spans: Vec<(String, u32)> = rejected
        .diagnostics
        .iter()
        .filter_map(|f| f.location.span.map(|s| (f.code.id().to_owned(), s.offset)))
        .collect();
    let at = u32::try_from(text.find('@').unwrap()).unwrap();
    assert!(
        spans.iter().any(|(_, offset)| *offset == at),
        "{spans:?}, `@` at {at}"
    );
}

/// The lenient conversion wraps the legacy single interaction object (and a single
/// `play_sounds` string) into a one-element array before the typed read; a finding names the
/// member as the file has it, without the element `0` the file does not have.
#[test]
fn a_finding_in_a_legacy_single_interaction_is_at_the_member_as_written() {
    let at = |interactions: &str| -> Vec<String> {
        let text = crate::common::doc(
            "1.21.0",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:interact": {{"interactions": {interactions}}}}}}}"#
            ),
        );
        let (_, found) = crate::common::stable(&text, &crate::common::cx());
        // The legacy schema reader's type line, strict at 1.21.0.
        found
            .iter()
            .filter(|f| f.kept && f.code.id() == "core/unknown_child_option")
            .map(|f| f.location.json_path.to_string())
            .filter(|at| at.contains("minecraft:interact"))
            .collect()
    };
    let base = "minecraft:entity/components/minecraft:interact/interactions";
    // The single object: no element in the file.
    assert_eq!(
        at(r#"{"hurt_item": "x", "swing": true}"#),
        [format!("{base}/hurt_item")]
    );
    // A list: the element the file has, the first and another.
    assert_eq!(
        at(r#"[{"hurt_item": "x", "swing": true}]"#),
        [format!("{base}/0/hurt_item")]
    );
    assert_eq!(
        at(r#"[{"swing": true}, {"hurt_item": "x"}]"#),
        [format!("{base}/1/hurt_item")]
    );
}

// An unknown member of a goal is told whatever its key holds. The
// finding's path writes `/` and `~` in the key escaped; the member is the key as written.
#[test]
fn an_unknown_goal_member_is_told_whatever_characters_its_key_holds() {
    for (key, written) in [("plain", "plain"), ("a/b", "a~1b"), ("a~b", "a~0b")] {
        let text = doc(
            "1.26.50",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{"minecraft:behavior.float": {{"priority": 0, "{key}": 1}}}}}}"#
            ),
        );
        // A strict slice refuses it.
        let refused = outcome(&text, &cx());
        assert!(refused.value.is_none());
        let found = refused.diagnostics;
        let told: Vec<(Severity, String)> = with_code(&found, "core/unrecognized_field")
            .iter()
            .map(|f| (f.severity, f.location.json_path.to_string()))
            .collect();
        assert_eq!(
            told,
            [(
                Severity::Error,
                format!("minecraft:entity/components/minecraft:behavior.float/{written}")
            )],
            "{key:?}"
        );
        // The path's last step is the key as the file has it.
        let unknown = with_code(&found, "core/unrecognized_field")[0];
        assert_eq!(
            unknown.location.json_path.segments().last(),
            Some(bedrock_addon_json::JsonPathSegment::Key(key))
        );
    }
}

/// A file refused before it is read (no UTF-8, nested past the limit) names its file as a
/// file refused by the read does.
#[test]
fn a_file_refused_before_the_read_is_placed_in_its_file() {
    use bedrock_addon_core::document::Content;
    let path = bedrock_addon_core::pack_identity::PackPath::new("entities/creaking.json").unwrap();
    let nested = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for bytes in [&b"{\"a\": \"\xff\"}"[..], nested.as_bytes()] {
        for rejected in [
            Entity::parse(&path, bytes, &cx()).unwrap_err(),
            Entity::parse_as_written(&path, bytes, &cx()).unwrap_err(),
        ] {
            let refusal = with_code(&rejected.diagnostics, "core/syntax")[0];
            assert!(refusal.location.pack.is_some(), "{refusal:#?}");
            assert_eq!(refusal.location.path.as_ref(), Some(&path));
        }
    }
}

/// What the lenient conversion tells of a list element is at the index the file has the
/// element at: a goal's second failing element behind the first it took out, and a rule of
/// a typed component behind an element left out.
#[test]
fn a_finding_of_the_lenient_conversion_behind_an_element_left_out_is_at_the_index_of_the_file() {
    let text = doc(
        "1.16.0",
        r#"{ "description": { "identifier": "demo:x" }, "components": {
            "minecraft:behavior.raid_garden": { "priority": 1, "blocks": [ 7, "carrots", 8, "wheat", 9 ] },
            "minecraft:home": { "home_block_list": [ 7, "bee_nest", {}, "beehive", true ] },
            "minecraft:anger_level": { "on_increase_sounds": [ 7, { "sound": "a", "condition": { "expression": "1" } }, { "sound": "b", "condition": "1" }, { "sound": "c", "condition": { "expression": "1" } } ] }
        } }"#,
    );
    let (_, found) = stable(&text, &cx());
    let at: Vec<String> = found
        .iter()
        .filter(|finding| finding.severity >= Severity::Warning)
        .map(|finding| finding.location.json_path.to_string())
        .filter(|path| path.contains("/components/"))
        .collect();
    let c = "minecraft:entity/components/minecraft:";
    assert_eq!(
        at,
        [
            // `raid_garden`'s hand-written legacy reader says nothing: its three are
            // informations; `home` and `anger_level` are schema readers.
            format!("{c}home/home_block_list/0"),
            format!("{c}home/home_block_list/2"),
            format!("{c}home/home_block_list/4"),
            format!("{c}anger_level/on_increase_sounds/0"),
            format!("{c}anger_level/on_increase_sounds/1/condition"),
            format!("{c}anger_level/on_increase_sounds/3/condition"),
        ],
        "{found:#?}"
    );
}

/// A list element the lenient conversion leaves out for what it is (an empty list where a
/// string is asked) is told at the element: the file has nothing below it.
#[test]
fn an_element_left_out_for_what_it_is_is_told_at_the_element_the_file_has() {
    let text = doc(
        "1.16.0",
        r#"{ "description": { "identifier": "demo:x" }, "components": {
            "minecraft:home": { "home_block_list": [ "bee_nest", [], "beehive" ] }
        } }"#,
    );
    let (_, found) = stable(&text, &cx());
    let at: Vec<String> = found
        .iter()
        .map(|finding| format!("{} {}", finding.code.id(), finding.location.json_path))
        .filter(|told| told.contains("/components/"))
        .collect();
    // `home`'s legacy reader is a schema reader (typed first at 1.26.50): the element no
    // option takes is its type line, at the element the file has; strict at 1.16.0, the
    // component at its defaults.
    assert_eq!(
        at,
        [
            "core/unknown_child_option minecraft:entity/components/minecraft:home/home_block_list/1",
            "core/value_rewritten minecraft:entity/components/minecraft:home",
            "core/dropped_field minecraft:entity/components/minecraft:home/home_block_list"
        ],
        "{found:#?}"
    );
}

/// The other entry, `parse_as_written` and then `upgrade`, tells what the load tells of a
/// document whose lenient conversion left elements out, at the same places.
#[test]
fn the_upgrade_of_a_document_as_written_tells_what_the_load_tells_behind_an_element_left_out() {
    use bedrock_addon_core::document::Content;
    use bedrock_addon_core::pack_identity::PackPath;
    let text = doc(
        "1.16.0",
        r#"{ "description": { "identifier": "demo:x" }, "components": {
            "minecraft:behavior.raid_garden": { "priority": 1, "blocks": [ 7, "carrots", 8, "wheat" ] },
            "minecraft:anger_level": { "on_increase_sounds": [ 7, { "sound": "a", "condition": { "expression": "1" } }, { "sound": "b", "condition": "1" } ] }
        } }"#,
    );
    let path = PackPath::new("entities/test.json").unwrap();
    let told = |d: &bedrock_addon_core::diagnostic::Diagnostics| -> Vec<String> {
        d.iter()
            .map(|f| format!("{} {}", f.code.id(), f.location.json_path))
            .collect()
    };
    let loaded = Entity::parse(&path, text.as_bytes(), &cx()).expect("it loads");
    let written = Entity::parse_as_written(&path, text.as_bytes(), &cx()).expect("it is read");
    let upgraded = Entity::upgrade(written, &cx()).expect("it upgrades");
    assert_eq!(told(upgraded.diagnostics()), told(loaded.diagnostics()));
    assert!(
        told(loaded.diagnostics())
            .iter()
            .any(|told| told.ends_with("behavior.raid_garden/blocks/2")),
        "{:#?}",
        loaded.diagnostics()
    );
}
