//! Writing `sounds/sound_definitions.json` back: the text pinned in `write.pins` for every
//! fixture of the file, for probes of each member and version and for edits of the typed value
//! (`bedrock_addon_test_support::written_pins`), and the shape of what is written.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::id::SoundEventName;
use bedrock_addon_family_sound_definitions_client::{SoundDefinition, SoundDefinitions};
use bedrock_addon_json::Value;

use super::common::{LATEST, LATEST_WRITTEN, LEGACY, json, round_trips, written_json};

use bedrock_addon_test_support::written_pins::{
    assert_as_pinned, edited, fixtures, render, written,
};

const PATH: &str = "sounds/sound_definitions.json";

const PIG: &str = r#"{"format_version": "1.26.50", "sound_definitions": {"mob.pig.say": {"category": "neutral", "min_distance": 1, "max_distance": 16.0, "subtitle": "s", "sounds": ["a", {"name": "b", "volume": 0.5, "pitch": 2, "weight": 3, "is3D": false, "stream": true, "interruptible": false, "allow_concurrent_streaming": false, "load_on_low_memory": true}, null, 5]}}}"#;

/// Documents that reach every member of a definition, of an entry, of the root and every
/// version step.
const PROBES: &[&str] = &[
    PIG,
    r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"category": "ui", "external_event_name": "e", "external_event_parameters": [{"parameter": "p", "value": 1}, {"parameter": "q", "value": 0.5, "z": 1}, 3]}}}"#,
    r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"external_event_name": "e", "sounds": ["a"]}}}"#,
    r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"external_event_name": 5, "sounds": ["a"], "external_event_parameters": [{"parameter": "p"}]}, "y": {"external_event_name": null, "sounds": ["b"]}}}"#,
    r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"actions": [{"action_type": 1, "name": "n", "target": "t", "enabled": true, "param": 0.5, "delay": 1, "o": 2}, 4, {"action_type": 1.5}]}}}"#,
    r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"category": 5, "min_distance": "3", "max_distance": null, "subtitle": [], "__use_legacy_max_distance": "true", "sounds": "a"}}}"#,
    r#"{"format_version": "1.26.50", "stray": 1, "sound_definitions": {"x": 5, "y": {}, "music.z": {"category": "ui", "volume": 1, "pitch": 1}}}"#,
    r#"{"format_version": "1.26.50", "sound_definitions": 5}"#,
    r#"{"format_version": "1.26.50", "sound_definitions": null}"#,
    r#"{"format_version": "1.26.50"}"#,
    r#"{"format_version": [1, 26, 50], "sound_definitions": {"x": {"sounds": [{"name": "a", "stream": true}]}}}"#,
    r#"{"format_version": "1.26.60", "sound_definitions": {"x": {"sounds": [{"name": "a", "stream": true}, {"name": "b", "stream": true, "allow_concurrent_streaming": true}]}}}"#,
    r#"{"format_version": "1.20.20", "sound_definitions": {"x": {"sounds": [{"name": "a", "stream": true}], "max_distance": 16}}}"#,
    r#"{"format_version": "1.14.0", "sound_definitions": {"x": {"sounds": [{"name": "a", "pitch": 2}], "max_distance": 16}}}"#,
    r#"{"mob.pig.say": {"category": "neutral", "sounds": ["a"], "max_distance": 16, "min_distance": 2.5}}"#,
    r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"sounds": {"b": "y", "a": {"name": "x", "volume": 0.25}}}}}"#,
    r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"category": "music", "sounds": ["a", {"name": "b", "is3D": true}, {"name": "c", "is3D": false}]}}}"#,
    r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"min_distance": 0.1, "max_distance": 1.7976931348623157e308}}}"#,
    "[]",
    "{",
];

fn pig() -> SoundEventName {
    SoundEventName::parse("mob.pig.say")
}

#[test]
fn sound_definitions_are_written_as_pinned() {
    let mut cases: Vec<(String, String)> = Vec::new();
    // `bedrock_addon`'s fixtures, then the pack fragments of the determinism stack: the
    // family's own and the behaviour pack's copy, which the server family keeps.
    let addon = concat!(env!("CARGO_MANIFEST_DIR"), "/../../addon");
    let server = concat!(env!("CARGO_MANIFEST_DIR"), "/../sound_definitions_server");
    let roots = [addon, env!("CARGO_MANIFEST_DIR"), server];
    for (name, text) in roots.into_iter().flat_map(|root| fixtures(root, PATH)) {
        cases.push((name, written::<SoundDefinitions>(PATH, &text)));
    }
    for probe in PROBES {
        cases.push((
            (*probe).to_owned(),
            written::<SoundDefinitions>(PATH, probe),
        ));
    }
    cases.push((
        "PIG, the second entry's volume set to 0.75 and the first's weight to 2, the category to \"hostile\"".to_owned(),
        edited::<SoundDefinitions>(PATH, PIG, |sounds| {
            let pig = sounds.sound_definitions.get_mut(&pig()).expect("the pig");
            pig.sounds[1].volume = 0.75;
            pig.sounds[0].weight = 2;
            pig.category = "hostile".to_owned();
        }),
    ));
    cases.push((
        "PIG, a definition x added and the pig removed".to_owned(),
        edited::<SoundDefinitions>(PATH, PIG, |sounds| {
            let mut x = SoundDefinition::default();
            x.category = "ui".to_owned();
            x.subtitle = "subtitle.x".to_owned();
            sounds
                .sound_definitions
                .insert(SoundEventName::parse("x"), x);
            sounds.sound_definitions.shift_remove(&pig());
        }),
    ));
    assert_as_pinned(env!("CARGO_MANIFEST_DIR"), "it/write.pins", &render(&cases));
}

#[test]
fn a_newest_file_keeps_the_json_it_was_read_from() {
    let latest: SoundDefinitions = round_trips("sounds/sound_definitions.json", LATEST);
    // `json` is the JSON that was read: integer `2`, the `null`, the unknown-free entries.
    assert_eq!(*latest.json(), json(LATEST));
}

#[test]
fn a_newest_file_is_written_as_its_typed_value() {
    let latest: SoundDefinitions = round_trips("sounds/sound_definitions.json", LATEST);
    let text = latest.to_json().unwrap();
    // The distances as floats, the `null` as its reading.
    assert_eq!(json(&text), json(LATEST_WRITTEN));
    assert!(text.contains("\"min_distance\": 2.0,"), "{text}");
    assert!(text.contains("\"max_distance\": 0.0,"), "{text}");
}

#[test]
fn an_older_file_s_json_is_the_1_26_50_document_it_upgrades_to() {
    let legacy: SoundDefinitions = round_trips("sounds/sound_definitions.json", LEGACY);
    assert_eq!(
        *legacy.json(),
        json(
            r#"{"format_version": "1.26.50", "sound_definitions": {"mob.pig.say": {"category": "neutral", "max_distance": 0.0, "sounds": [{"name": "a"}], "__use_legacy_max_distance": "true", "min_distance": null}}}"#
        )
    );
}

#[test]
fn an_older_file_is_written_as_the_typed_value_of_its_upgrade() {
    let legacy: SoundDefinitions = round_trips("sounds/sound_definitions.json", LEGACY);
    // The `null` distance and the string flag as their readings.
    assert_eq!(
        json(&legacy.to_json().unwrap()),
        json(
            r#"{"format_version": "1.26.50", "sound_definitions": {"mob.pig.say": {"category": "neutral", "min_distance": 0.0, "max_distance": 0.0, "__use_legacy_max_distance": true, "sounds": [{"name": "a"}]}}}"#
        )
    );
}

#[test]
fn the_default_path_of_the_document_is_the_definitions_file() {
    let legacy: SoundDefinitions = round_trips("sounds/sound_definitions.json", LEGACY);
    assert_eq!(
        legacy.default_path().as_str(),
        "sounds/sound_definitions.json"
    );
}

#[test]
fn from_json_reads_a_newest_document_as_it_is() {
    let latest: SoundDefinitions = round_trips("sounds/sound_definitions.json", LATEST);
    assert_eq!(SoundDefinitions::from_json(json(LATEST)), latest);
}

#[test]
fn an_older_file_is_written_back_as_its_own_version_and_the_newest_as_its_typed_value() {
    use super::common::{DISTANCES, ENVELOPE, as_written};
    for text in [LEGACY, ENVELOPE, DISTANCES, LATEST] {
        let rewritten: Value =
            bedrock_addon_json::from_str_jsonc(&as_written(text).to_json().unwrap()).unwrap();
        let expected = if text == LATEST { LATEST_WRITTEN } else { text };
        assert_eq!(rewritten, json(expected), "{text}");
    }
}

#[test]
fn a_float_beyond_f32_is_written_as_the_largest_double() {
    // Both read as infinity through the f32 the client reads; the write gives the largest
    // double, which the client's float cast makes infinity again.
    let text = r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"min_distance": 1e39, "max_distance": 1e999, "sounds": [{"name": "a", "volume": -1e39}]}}}"#;
    let parsed: SoundDefinitions = round_trips("sounds/sound_definitions.json", text);
    let x = parsed.get("x").unwrap();
    assert_eq!(x.min_distance, f32::INFINITY);
    assert_eq!(x.max_distance, f32::INFINITY);
    assert_eq!(x.sounds[0].volume, f32::NEG_INFINITY);
    let written = parsed.to_json().unwrap();
    assert!(
        written.contains("\"max_distance\": 1.7976931348623157e308"),
        "{written}"
    );
    assert!(
        written.contains("\"volume\": -1.7976931348623157e308"),
        "{written}"
    );
}

#[test]
fn a_float_no_json_holds_is_refused_at_its_member() {
    use bedrock_addon_json::EncodeError;
    use bedrock_addon_json::JsonPath;
    let mut parsed = SoundDefinitions::from_json(json(
        r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"sounds": [{"name": "a", "pitch": 2}]}}}"#,
    ));
    parsed.sound_definitions[0].sounds[0].pitch = f32::NAN;
    let error = parsed.to_json().unwrap_err();
    let mut expected = JsonPath::of_keys(["sound_definitions", "x", "sounds"]);
    expected.push_index(0);
    expected.push("pitch");
    assert!(
        matches!(&error, EncodeError::NotRepresentable { at, .. } if *at == expected),
        "{error:?}"
    );
}

/// The merge recurses into an object and replaces an array whole: an object written as an
/// array would replace a lower pack's entries it merged into before.
const OBJECT_FORMS: &str = r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"sounds": {"b": "y", "a": {"name": "x", "volume": 0.5}}}, "y": {"actions": {"k": {"name": "n"}}}, "z": {"external_event_name": "e", "external_event_parameters": {"p": {"parameter": "q"}}}}}"#;

#[test]
fn a_list_given_as_an_object_is_read_in_member_order() {
    let parsed: SoundDefinitions = round_trips("sounds/sound_definitions.json", OBJECT_FORMS);
    let x = parsed.get("x").unwrap();
    assert_eq!(x.sounds.len(), 2);
    assert_eq!(x.sounds[0].name, "x");
    assert_eq!(parsed.get("y").unwrap().actions[0].name, "n");
    assert_eq!(
        parsed.get("z").unwrap().external_event_parameters[0].parameter,
        "q"
    );
}

#[test]
fn a_list_given_as_an_object_is_written_as_an_object() {
    assert_eq!(written_json(OBJECT_FORMS), json(OBJECT_FORMS));
}

#[test]
fn a_root_that_is_no_object_is_written_as_written() {
    for text in [
        "[]",
        "[{\"sound_definitions\": {}}]",
        "5",
        "\"sounds\"",
        "true",
    ] {
        assert_eq!(written_json(text), json(text), "{text}");
    }
}
