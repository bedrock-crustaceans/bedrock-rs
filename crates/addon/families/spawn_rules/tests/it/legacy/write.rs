//! Writing a standard document back: what is kept as written, what is not invented, and the
//! history enum's own version.

use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::Single;
use bedrock_addon_family_spawn_rules::SpawnHistory;

use crate::common::{
    DROP_4, context, engine_standard_template, fixture, legacy, loads, round_trip, standard,
    wrong_shapes,
};

#[test]
fn a_document_using_every_key_is_written_back_byte_for_byte() {
    let text = fixture("legacy_all_keys.json");
    let document = loads(&text, &context());
    assert_eq!(document.to_json().unwrap(), text);
}

#[test]
fn a_document_using_every_key_round_trips() {
    let document = loads(&fixture("legacy_all_keys.json"), &context());
    round_trip(document.value(), "spawn_rules/x.json", &context());
}

#[test]
fn the_drop_4_spawn_rules_are_written_back_as_the_json_they_read() {
    let value = |t: &str| bedrock_addon_json::from_str_jsonc(t).unwrap();
    for name in DROP_4 {
        let text = fixture(&format!("drop_4/{name}.json"));
        let document = loads(&text, &context());
        let written = round_trip(document.value(), "spawn_rules/x.json", &context());
        assert_eq!(value(&written), value(&text), "{name}");
    }
}

#[test]
fn the_engine_s_standard_template_round_trips() {
    let document = loads(&engine_standard_template(), &context());
    round_trip(document.value(), "spawn_rules/x.json", &context());
}

#[test]
fn an_absent_format_version_is_not_invented() {
    let document = loads(&wrong_shapes(), &context());
    assert_eq!(standard(&document).format_version, None);
    let written = round_trip(document.value(), "spawn_rules/x.json", &context());
    assert!(!written.contains("format_version"), "{written}");
}

#[test]
fn a_member_of_the_wrong_shape_is_written_back_as_written() {
    let document = loads(&wrong_shapes(), &context());
    let written = round_trip(document.value(), "spawn_rules/x.json", &context());
    assert!(
        written.contains("\"minecraft:height_filter\": 7"),
        "{written}"
    );
    assert!(
        written.contains("\"minecraft:spawns_on_block_filter\": null"),
        "{written}"
    );
}

#[test]
fn a_member_written_as_null_is_not_written_back() {
    // The game's accessors treat `null` as missing: the document keeps no trace of it.
    let document = loads(
        &legacy(r#"{"minecraft:herd": {"min_size": null, "max_size": 3}}"#),
        &context(),
    );
    let written = round_trip(document.value(), "spawn_rules/x.json", &context());
    assert!(!written.contains("min_size"), "{written}");
}

#[test]
fn the_history_enum_writes_its_own_format_version() {
    let document = loads(
        &legacy(r#"{"minecraft:weight": {"default": 3}}"#),
        &context(),
    );
    let any: SpawnHistory = Single(standard(&document).clone());
    assert_eq!(any.parsed_version(), FormatVersion::new(1, 8, 0));
    let text = any.to_json().unwrap();
    assert!(
        text.starts_with("{\n  \"format_version\": \"1.8.0\""),
        "{text}"
    );
}
