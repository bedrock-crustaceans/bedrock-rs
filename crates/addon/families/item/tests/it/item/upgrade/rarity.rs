//! The `minecraft:rarity` of a file from 1.20.30 to 1.21.29 is read into the component by the
//! 1.21.30 step, and what that reading says of the value is said: the upgraded load has the
//! findings a file of 1.21.30 with the same value has, at the same key, and a value the
//! component does not read at all is told as dropped.

use bedrock_addon_core::diagnostic::Severity;

use super::super::common::*;

/// What the load of a `minecraft:rarity` of `value` at `version` says of that member, sorted.
fn rarity_told(version: &str, value: &str) -> Vec<String> {
    let cx = third_party();
    let text = format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x", "menu_category": {{"category": "items"}}}}, "components": {{"minecraft:rarity": {value}, "minecraft:max_stack_size": 16}}}}}}"#
    );
    let mut told: Vec<String> = findings(&text, &cx)
        .iter()
        .filter(|f| {
            f.location.json_path.segments().any(|segment| {
                matches!(
                    segment,
                    bedrock_addon_json::JsonPathSegment::Key("minecraft:rarity")
                )
            })
        })
        .map(|f| {
            format!(
                "{} {:?} at {}",
                f.code.id(),
                f.severity,
                f.location.json_path
            )
        })
        .collect();
    told.sort();
    told
}

/// The `minecraft:rarity` member as the item of `version` holding `value` is written, or
/// `refused` or `absent`.
fn rarity_written(version: &str, value: &str) -> String {
    let cx = third_party();
    let text = format!(
        r#"{{"format_version": "{version}", "minecraft:item": {{"description": {{"identifier": "demo:x", "menu_category": {{"category": "items"}}}}, "components": {{"minecraft:rarity": {value}, "minecraft:max_stack_size": 16}}}}}}"#
    );
    // The member as it is written (the step puts it after the components the file's
    // format binds; the order of the members is nothing to the game).
    // A value the typed read fails refuses the item: nothing is written.
    let Ok(document) = load(&text, &cx) else {
        return "refused".to_owned();
    };
    let written = document.to_json().expect("written");
    let value: bedrock_addon_json::Value = bedrock_addon_json::from_str_jsonc(&written).unwrap();
    let rarity = value.as_object().and_then(|root| {
        root.get("minecraft:item")?
            .as_object()?
            .get("components")?
            .as_object()?
            .get("minecraft:rarity")
            .cloned()
    });
    rarity.map_or_else(
        || "absent".to_owned(),
        |rarity| bedrock_addon_json::to_text(&rarity).unwrap(),
    )
}

#[test]
fn the_rarity_an_older_file_holds_is_told_as_the_1_21_30_reader_tells_it() {
    for value in [
        r#""epic""#,
        "5",
        r#"{"value": 7, "zz": 1}"#,
        r#"{"value": "rare", "zz": 1}"#,
    ] {
        // The 1.21.30 slice's typed read fails a value of another type (`0x8`) and refuses
        // the item; below it the game's legacy reader takes the key in silence
        // and the same word is the crate's own information.
        let newer: Vec<String> = rarity_told("1.21.30", value)
            .iter()
            .map(|f| f.replace(" Error ", " Info "))
            .collect();
        // The refused item stops reading at the failed member; the legacy chain goes on and
        // tells what follows it too, so the older findings hold the newer ones.
        for version in ["1.20.30", "1.20.50", "1.21.10"] {
            let older = rarity_told(version, value);
            assert!(
                newer.iter().all(|f| older.contains(f)),
                "{version} {value}: {older:?} lacks {newer:?}"
            );
        }
    }
    assert_eq!(rarity_told("1.21.10", r#""epic""#), [] as [&str; 0]);
    assert!(!rarity_told("1.21.10", "5").is_empty(), "a number is told");
}

/// Whatever the value: the findings and the written text of the 1.21.30 file, exactly. The
/// 1.21.30 slice refuses the item for them: nothing is written. Below it the legacy chain
/// tells the same word as an information and writes the member.
#[test]
fn a_rarity_of_a_float_or_null_is_told_as_the_1_21_30_file_and_written_by_the_legacy_chain() {
    for value in ["-0.0", "1.0", "null"] {
        let newer: Vec<String> = rarity_told("1.21.30", value)
            .iter()
            .map(|f| f.replace(" Error ", " Info "))
            .collect();
        let kept = rarity_written("1.20.30", value);
        if value != "null" {
            assert_eq!(rarity_written("1.21.30", value), "refused", "{value}");
        }
        for version in ["1.20.30", "1.21.10"] {
            assert_eq!(
                (rarity_told(version, value), rarity_written(version, value)),
                (newer.clone(), kept.clone()),
                "{version} {value}"
            );
        }
    }
}

/// A value of another shape: at 1.21.30 the file's own slice reads it, cereal's 0x8, and the
/// item is refused.
#[test]
fn a_rarity_of_another_shape_refuses_a_1_21_30_item() {
    let cx = third_party();
    for value in ["[1]", "true", r#"{"value": {"a": 1}}"#] {
        let text = format!(
            r#"{{"format_version": "1.21.30", "minecraft:item": {{"description": {{"identifier": "demo:x", "menu_category": {{"category": "items"}}}}, "components": {{"minecraft:rarity": {value}, "minecraft:max_stack_size": 16}}}}}}"#
        );
        let d = rejects(&text, &cx);
        assert!(
            d.iter().any(|f| f.severity == Severity::Error
                && f.location
                    .json_path
                    .to_string()
                    .starts_with("minecraft:item/components/minecraft:rarity")),
            "{value}: {d:#?}"
        );
    }
}

/// Below 1.21.30 the game's legacy reader takes a value of another shape in silence, and the
/// 1.21.30 reader's word on it is the crate's own: what is told and what is written.
#[test]
fn a_value_that_is_no_rarity_is_told_and_not_written_below_1_21_30() {
    for (value, findings, member) in EXPECTED_UNREAD {
        assert_eq!(rarity_told("1.21.10", value), *findings, "{value}");
        assert_eq!(
            rarity_written("1.21.10", value)
                .split_whitespace()
                .collect::<String>(),
            *member,
            "{value}"
        );
    }
}

/// A `minecraft:rarity` that is no rarity: the value, what is told at the key, and the member
/// as it is written. The game's legacy reader takes the key of such a file in silence; the
/// 1.21.30 reader's word on it is the crate's own, an information.
const EXPECTED_UNREAD: &[(&str, &[&str], &str)] = &[
    (
        "[1]",
        &["core/syntax Info at minecraft:item/components/minecraft:rarity"],
        "absent",
    ),
    (
        "true",
        &["core/invalid_type Info at minecraft:item/components/minecraft:rarity"],
        "absent",
    ),
    (
        r#"{"value": {"a": 1}}"#,
        &[
            "core/dropped_component Info at minecraft:item/components/minecraft:rarity",
            "core/invalid_type Info at minecraft:item/components/minecraft:rarity/value",
        ],
        "absent",
    ),
];
