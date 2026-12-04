//! The writer of a file's own struct (`Item::parse_as_written`, `ItemHistory::to_json`): the
//! item as it was read, in its own format, and its upgrade.

use bedrock_addon_core::document::JsonDocument;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_item::Item;

use super::super::common::*;

/// Every format version with a struct of its own, oldest first.
const VERSIONS: &[&str] = &[
    "1.16.100", "1.19.83", "1.20.0", "1.20.10", "1.20.20", "1.20.30", "1.20.40", "1.20.50",
    "1.20.60", "1.20.80", "1.21.10", "1.21.30", "1.21.40", "1.21.50", "1.21.60", "1.21.80",
    "1.21.90", "1.21.110", "1.26.0", "1.26.30",
];

/// An older document's unknown members and `events` (warnings in its own slice), which the
/// newest writer refuses: the as-written writer writes them all.
#[test]
fn an_older_document_s_unknown_members_are_written_as_it_was_read() {
    let older = r#"{"format_version": "1.21.90", "minecraft:item": {
        "description": {"identifier": "demo:old", "mystery": 1},
        "components": {"minecraft:tags": {"tags": ["demo:shiny"], "note": "kept"}, "minecraft:icon": "x"},
        "events": {"demo:e": {"run_command": {"command": ["say hi"]}}}}}"#;
    let as_read = written_as_read(older, &third_party());
    for member in ["\"mystery\"", "\"note\"", "\"events\""] {
        assert!(as_read.contains(member), "{member}: {as_read}");
    }
}

/// An older document written through `history`: in its own version, with its own members.
#[test]
fn a_document_is_written_as_written_through_history() {
    let old = item(
        "1.20.40",
        "demo:old",
        r#""minecraft:use_duration": 1.6, "minecraft:max_stack_size": 1"#,
    );
    let document = Item::parse_as_written(
        &PackPath::from_static("items/x.json"),
        old.as_bytes(),
        &third_party(),
    )
    .unwrap();
    assert_eq!(document.value().parsed_version().to_string(), "1.20.40");
    let written = document.to_json().unwrap();
    assert!(written.contains("\"1.20.40\""), "{written}");
    assert!(written.contains("minecraft:use_duration"), "{written}");
}

/// `ItemHistory::upgrade` of a document read as written is the item the load gives.
#[test]
fn a_document_read_as_written_upgrades_to_the_item_the_load_gives() {
    let old = item(
        "1.20.40",
        "demo:old",
        r#""minecraft:use_duration": 1.6, "minecraft:max_stack_size": 1"#,
    );
    let document = Item::parse_as_written(
        &PackPath::from_static("items/x.json"),
        old.as_bytes(),
        &third_party(),
    )
    .unwrap();
    let upgraded =
        bedrock_addon_family_item::history::ItemHistory::upgrade(document, &third_party()).unwrap();
    assert_eq!(*upgraded.value(), *loads(&old, &third_party()).value());
}

#[test]
fn upgrade_keeps_the_unknown_members_a_parse_keeps() {
    for version in ["1.10.0", "1.20.40"] {
        let old = format!(
            r#"{{"format_version": "{version}", "minecraft:item": {{
                "description": {{"identifier": "demo:old", "zz_description": 1}},
                "components": {{"minecraft:max_stack_size": 1}},
                "zz_payload": 2
            }}}}"#
        );
        let path = PackPath::from_static("items/x.json");
        let parsed = loads(&old, &third_party());
        assert!(
            !parsed.unknown().is_empty(),
            "{version}: the parse keeps a member"
        );
        let document = Item::parse_as_written(&path, old.as_bytes(), &third_party()).unwrap();
        let upgraded =
            bedrock_addon_family_item::history::ItemHistory::upgrade(document, &third_party())
                .unwrap();
        assert_eq!(*upgraded.value(), *parsed.value(), "{version}");
        assert_eq!(upgraded.unknown(), parsed.unknown(), "{version}");
    }
}

/// The as-read text of a `member` at `version` with a stack size, and the document it is of;
/// `None` where the file is refused.
fn written_as_it_was_read(version: &str, member: &str) -> Option<(String, String)> {
    let text = format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x"}}, "components": {{{member}, "minecraft:max_stack_size": 16}}}}}}"#
    );
    let path = PackPath::new("items/x.json").unwrap();
    let as_read = Item::parse_as_written(&path, text.as_bytes(), &third_party()).ok()?;
    let written = as_read.to_json().expect("written as read");
    Some((text, written))
}

/// The members of a format that changed between the formats, each with a stack size.
const FORMAT_MEMBERS: [&str; 4] = [
    r#""minecraft:use_modifiers": {"use_duration": 1.65, "movement_modifier": 0.375}"#,
    r#""minecraft:use_duration": 1.65"#,
    r#""tag:zz_tag": {}"#,
    r#""minecraft:rarity": "epic""#,
];

/// The versions a third-party component-based item loads at.
fn third_party_versions() -> impl Iterator<Item = &'static &'static str> {
    VERSIONS
        .iter()
        .filter(|version| !["1.16.100", "1.19.83"].contains(version))
}

/// The writer of a file's own struct writes only what that format has: a `use_modifiers`
/// below 1.26.30 has no `start_using`.
#[test]
fn an_item_written_as_it_was_read_has_only_the_members_of_its_format() {
    for version in third_party_versions().filter(|version| **version != "1.26.30") {
        for member in FORMAT_MEMBERS {
            let Some((_, written)) = written_as_it_was_read(version, member) else {
                continue;
            };
            assert!(
                !written.contains("start_using"),
                "{version} {member}: {written}"
            );
        }
    }
}

/// The as-read text reads with the findings the file had, nothing new (a member told as not
/// read is not in the text, nor its finding), and upgrades to the item the file upgrades to.
#[test]
fn an_item_written_as_it_was_read_reads_and_upgrades_as_the_file_does() {
    let cx = third_party();
    let path = PackPath::new("items/x.json").unwrap();
    let told = |d: &bedrock_addon_core::diagnostic::Diagnostics| -> Vec<String> {
        d.iter()
            .map(|f| {
                format!(
                    "{} {:?} at {}",
                    f.code.id(),
                    f.severity,
                    f.location.json_path
                )
            })
            .collect()
    };
    let subset = |of: Vec<String>, whole: Vec<String>| of.iter().all(|f| whole.contains(f));
    for version in third_party_versions() {
        for member in FORMAT_MEMBERS {
            let Some((text, written)) = written_as_it_was_read(version, member) else {
                continue;
            };
            let as_read = Item::parse_as_written(&path, text.as_bytes(), &cx).expect("reads");
            let again = Item::parse_as_written(&path, written.as_bytes(), &cx).expect("reads");
            assert!(
                subset(told(again.diagnostics()), told(as_read.diagnostics())),
                "{version} {member}: {written}"
            );
            let (first, second) = (loads(&text, &cx), loads(&written, &cx));
            assert!(
                subset(told(second.diagnostics()), told(first.diagnostics())),
                "{version} {member}: {written}"
            );
            assert_eq!(
                second.value().components,
                first.value().components,
                "{version} {member}: {written}"
            );
            assert_eq!(
                second.to_json().unwrap(),
                first.to_json().unwrap(),
                "{version} {member}"
            );
        }
    }
}
