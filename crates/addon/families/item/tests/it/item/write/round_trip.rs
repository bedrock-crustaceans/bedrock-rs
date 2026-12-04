//! Round trips: an item written by the newest writer reads back as itself, at the value level
//! for the newest format and upgraded for an older one.

use bedrock_addon_core::document::{ComponentRef, Content, JsonDocument};
use bedrock_addon_family_item::{Item, ItemFormat};

use super::super::common::*;

#[test]
fn a_newest_format_document_round_trips_at_the_value_level() {
    let first = loaded_value(RICH);
    let written = first.to_json().unwrap();
    let second = loaded_value(&written);
    assert_eq!(first, second, "{written}");
}

#[test]
fn shorthands_are_written_in_the_object_form() {
    let written = loaded_value(RICH).to_json().unwrap();
    assert!(written.contains("\"minecraft:glint\": {"), "{written}");
}

/// The legacy reading of a newest-format document is part of its value, and the written text
/// gives the same one.
#[test]
fn a_newest_format_document_reads_back_with_the_legacy_reading_it_had() {
    let first = loads(RICH, &third_party()).into_value();
    let written = first.to_json().unwrap();
    let second = loads(&written, &third_party()).into_value();
    assert_eq!(first.legacy.shared, second.legacy.shared, "{written}");
    assert_eq!(first, second, "{written}");
}

/// A component the legacy reader also reads is held in the form the writer writes it in
/// (`{"value": 16}` for `16`), whatever form the file had.
#[test]
fn the_legacy_reading_holds_a_component_in_the_form_the_writer_writes() {
    let stack = |form: &str| {
        let text = item(
            "1.26.30",
            "demo:x",
            &format!(r#""minecraft:max_stack_size": {form}, "minecraft:icon": "x""#),
        );
        loads(&text, &third_party()).into_value()
    };
    let (short, long) = (stack("16"), stack(r#"{"value": 16}"#));
    assert_eq!(short, long);
    assert_eq!(
        short.legacy.shared.get("minecraft:max_stack_size"),
        Some(&bedrock_addon_json::from_str_jsonc(r#"{"value": 16}"#).unwrap())
    );
}

/// What the legacy reader computes from a newest-format document is what it was once the
/// document is written and read back.
#[test]
fn what_the_legacy_reader_computes_reads_back_the_same() {
    let timed = loads(
        &item(
            "1.26.30",
            "demo:x",
            r#""minecraft:use_duration": 1.6, "minecraft:icon": "x""#,
        ),
        &third_party(),
    )
    .into_value();
    assert_eq!(timed.legacy.use_duration_ticks(), Some(32));
    let again = loads(&timed.to_json().unwrap(), &third_party()).into_value();
    assert_eq!(again, timed);
}

#[test]
fn an_older_document_is_written_upgraded() {
    let old = item(
        "1.20.40",
        "demo:old",
        r#""minecraft:use_duration": 1.6, "minecraft:icon": {"texture": "old"}, "tag:demo:t": {}, "minecraft:max_stack_size": 1"#,
    );
    let first = loaded_value(&old);
    let written = first.to_json().unwrap();
    assert!(
        written.contains("\"format_version\": \"1.26.50\""),
        "{written}"
    );
    assert!(written.contains("\"textures\""), "{written}");
    let mut second = loaded_value(&written);
    // the side-car and the legacy reading are not read back at 1.26.50
    second.deprecated = first.deprecated.clone();
    second.legacy = first.legacy.clone();
    assert_eq!(first, second);
}

/// An item upgraded from the 1.21.60 custom component list is written at
/// 1.26.30 with keyed custom components only; read back, the output gives no finding (no
/// `__deprecated_components`, which 1.26.30 does not bind) and the same components.
#[test]
fn an_upgraded_custom_component_list_reads_back_without_findings() {
    let old = item(
        "1.21.60",
        "demo:x",
        r#""minecraft:max_stack_size": 2, "minecraft:custom_components": [{"name": "demo:shake", "data": {"power": 2}}, "demo:roll"]"#,
    );
    let first = loaded_value(&old);
    let written = first.to_json().unwrap();
    assert!(!written.contains("__deprecated_components"), "{written}");
    let reread = loads(&written, &third_party());
    assert!(
        above_info(reread.diagnostics()).is_empty(),
        "{:#?}",
        reread.diagnostics()
    );
    let names = |item: &Item| {
        item.components
            .iter()
            .filter_map(|e| match e {
                ComponentRef::Custom(c) => Some((c.name.clone(), c.parameters.clone())),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&first), names(reread.value()), "{written}");
}

#[test]
fn a_legacy_format_item_is_written_in_its_own_format() {
    let json = item(
        "1.10",
        "minecraft:camera",
        r#""minecraft:use_duration": 100000, "minecraft:block": "minecraft:camera", "minecraft:is_meat": false"#,
    );
    let first = loads(&json, &allowlisted()).into_value();
    let written = first.to_json().unwrap();
    assert!(written.contains("\"1.10.0\""), "{written}");
    let second = loads(&written, &allowlisted()).into_value();
    assert_eq!(second.legacy.format, ItemFormat::Legacy);
    assert_eq!(first.legacy.format_item, second.legacy.format_item);
}

/// A component-based item's `minecraft:block` and `minecraft:frame_count` are read by the
/// game's legacy reader at every version and are no component of any format: the item holds
/// them in its legacy reading, and the writer writes them from there.
#[test]
fn the_block_and_the_frame_count_of_a_component_based_item_are_written_back() {
    for (version, cx) in [
        ("1.26.30", third_party()),
        ("1.21.10", third_party()),
        ("1.20.0", allowlisted()),
        ("1.16.100", allowlisted()),
    ] {
        for (member, written_as) in [
            (
                r#""minecraft:block": "minecraft:stone""#,
                r#""minecraft:block": "minecraft:stone""#,
            ),
            (
                r#""minecraft:frame_count": 3"#,
                r#""minecraft:frame_count": 3"#,
            ),
        ] {
            let text = item(
                version,
                "demo:x",
                &format!(r#"{member}, "minecraft:max_stack_size": 16"#),
            );
            let read = loads(&text, &cx);
            let told: Vec<String> = read
                .diagnostics()
                .iter()
                .filter(|f| {
                    f.location.json_path.to_string().contains(":block")
                        || f.location.json_path.to_string().contains("frame_count")
                })
                .map(|f| f.code.id().to_owned())
                .collect();
            assert_eq!(told, [] as [&str; 0], "{version} {member}");
            let read = read.into_value();
            let written = read.to_json().expect("written");
            assert!(written.contains(written_as), "{version}: {written}");
            let again = loads(&written, &cx).into_value();
            assert_eq!(
                again.legacy.block, read.legacy.block,
                "{version}: {written}"
            );
            assert_eq!(
                again.legacy.frame_count, read.legacy.frame_count,
                "{version}"
            );
            assert_eq!(
                again.to_json().expect("written again"),
                written,
                "{version}"
            );
            if version == "1.26.30" {
                assert_eq!(again, read, "{written}");
            }
        }
    }
}

/// The legacy item format: the whole document is the legacy reading (`format`,
/// `format_item`).
const LEGACY_FORMAT_ITEM: &str = r#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "demo:x", "category": "Nature"}, "components": {"minecraft:max_stack_size": 16, "minecraft:foil": true, "minecraft:block": "minecraft:stone", "minecraft:use_duration": 32, "minecraft:hand_equipped": true, "zz_unknown": {"a": 1}}}}"#;

/// The newest writer writes a legacy format item whole: the text reads back to the same value
/// and is written as itself.
#[test]
fn a_legacy_format_item_is_written_whole() {
    let cx = allowlisted();
    let first = loads(LEGACY_FORMAT_ITEM, &cx);
    assert_eq!(first.value().legacy.format, ItemFormat::Legacy);
    assert!(first.value().legacy.format_item.is_some());
    let written = first.to_json().expect("written");
    for token in [
        "Nature",
        "minecraft:foil",
        "minecraft:stone",
        "32",
        "hand_equipped",
        "zz_unknown",
    ] {
        assert!(written.contains(token), "{token}: {written}");
    }
    let second = loads(&written, &cx);
    assert_eq!(second.value(), first.value(), "{written}");
    assert_eq!(second.to_json().expect("written again"), written);
}

/// The writer of the file's own struct writes a legacy format item whole too.
#[test]
fn a_legacy_format_item_is_written_whole_as_it_was_read() {
    let cx = allowlisted();
    let path = bedrock_addon_core::pack_identity::PackPath::new("items/x.json").unwrap();
    let as_read = Item::parse_as_written(&path, LEGACY_FORMAT_ITEM.as_bytes(), &cx).expect("loads");
    let written = as_read.to_json().expect("written as read");
    let again = Item::parse_as_written(&path, written.as_bytes(), &cx).expect("reads");
    assert_eq!(again.value(), as_read.value(), "{written}");
    assert_eq!(again.to_json().expect("written again"), written);
}

/// The perf item of the game's tests (`LoaderPerfTests-1.json`), its group given a namespace,
/// loads without a warning and round-trips.
#[test]
fn the_perf_item_with_a_namespaced_group_loads_and_round_trips() {
    let fixed = item_fixture("loader_perf/LoaderPerfTests-1.json")
        .replace("itemGroup.name.axe", "minecraft:itemGroup.name.axe");
    let document = loads(&fixed, &third_party());
    assert!(
        above_info(document.diagnostics()).is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let written = document.to_json().unwrap();
    let again = loads(&written, &third_party());
    assert!(
        above_info(again.diagnostics()).is_empty(),
        "{:#?}",
        again.diagnostics()
    );
    assert_eq!(again.to_json().unwrap(), written);
}
