//! An older `sounds/sound_definitions.json` upgraded, step by step, to the newest shape.

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::{FormatVersion, SemVersion};
use bedrock_addon_core::versioning::testing::{Checks, Run, step_output};
use bedrock_addon_family_sound_definitions_client::history;
use bedrock_addon_json::Value;

use super::common::{
    DISTANCES, ENVELOPE, FUNCTIONAL, LATEST, LEGACY, VANILLA_1_26_40, as_written, at, json, parse,
    v,
};

/// The 1.0.0 struct's step over `input`.
fn legacy_step(input: &str) -> Value {
    step_output::<history::v1_0_0::SoundDefinitions>(
        &json(input),
        Run::default(),
        &Checks::default(),
    )
    .expect("the step runs")
    .payload
}

/// The 1.14.0 struct's step over `input`.
fn distances_step(input: &str) -> bedrock_addon_core::versioning::testing::StepOutput {
    step_output::<history::v1_14_0::SoundDefinitions>(
        &json(input),
        Run::default(),
        &Checks::default(),
    )
    .expect("the step runs")
}

/// The 1.20.20 struct's step over `input`.
fn streaming_step(input: &str) -> Value {
    step_output::<history::v1_20_20::SoundDefinitions>(
        &json(input),
        Run::default(),
        &Checks::default(),
    )
    .expect("the step runs")
    .payload
}

#[test]
fn the_1_14_0_step_inserts_a_null_sounds_where_a_definition_has_none() {
    let out = legacy_step(r#"{"x": {"category": "neutral"}, "y": {"sounds": ["a"]}}"#);
    let inserted = at(&out, &["sound_definitions", "x", "sounds"]).expect("a sounds member");
    assert!(inserted.is_null(), "sounds is not null");
    assert_eq!(
        at(&out, &["sound_definitions", "y", "sounds"]),
        Some(&json(r#"["a"]"#)),
        "an existing sounds member changed"
    );
}

#[test]
fn the_1_14_0_step_drops_the_pitch_of_every_object_entry_and_of_nothing_else() {
    let out = legacy_step(
        r#"{"x": {"pitch": 2, "sounds": [{"name": "a", "pitch": 1.2, "volume": 0.5}, "s"]}}"#,
    );
    assert_eq!(
        at(&out, &["sound_definitions", "x", "sounds"]),
        Some(&json(r#"[{"name": "a", "volume": 0.5}, "s"]"#)),
        "the entry kept its pitch, or lost something else"
    );
    assert!(
        at(&out, &["sound_definitions", "x", "pitch"]).is_some(),
        "a definition-level pitch was dropped"
    );
}

#[test]
fn the_1_14_0_step_replaces_a_definition_that_is_no_object_with_the_filled_empty_object() {
    let out = legacy_step(r#"{"format_version": "1.10.0", "n": 5, "l": [1]}"#);
    let expected = json(r#"{"__use_legacy_max_distance": "true", "sounds": null}"#);
    for name in ["format_version", "n", "l"] {
        assert_eq!(
            at(&out, &["sound_definitions", name]),
            Some(&expected),
            "{name}"
        );
    }
}

#[test]
fn the_1_14_0_step_leaves_a_root_that_is_no_object_alone() {
    for root in ["[1, 2]", "null", "\"x\""] {
        assert_eq!(legacy_step(root), json(root), "{root}");
    }
}

#[test]
fn the_1_20_20_step_names_a_malformed_definition() {
    let out = distances_step(
        r#"{"format_version": "1.14.0", "sound_definitions": {"bad": "text", "ok": {}}}"#,
    );
    let logged: Vec<String> = out
        .diagnostics
        .iter()
        .map(ToString::to_string)
        .filter(|line| line.contains("that is malformed"))
        .collect();
    // Once from the step, once from the read of the newest struct.
    assert!(
        !logged.is_empty(),
        "no finding names the malformed definition"
    );
    assert!(
        logged
            .iter()
            .all(|line| line.contains("sound definitions has sound 'bad'that is malformed")),
        "{logged:#?}"
    );
}

#[test]
fn the_1_20_20_step_keeps_a_malformed_definition_as_written() {
    let out = distances_step(
        r#"{"format_version": "1.14.0", "sound_definitions": {"bad": "text", "ok": {}}}"#,
    );
    assert_eq!(
        at(&out.payload, &["sound_definitions", "bad"]),
        Some(&json("\"text\"")),
        "the malformed definition changed"
    );
}

#[test]
fn the_1_26_50_step_makes_a_streamed_object_entry_not_stream_concurrently_and_touches_no_other() {
    let out = streaming_step(
        r#"{"format_version": "1.20.20", "sound_definitions": {"x": {"sounds": [
            {"name": "a", "stream": false}, {"name": "b"}, "c",
            {"name": "d", "stream": true, "allow_concurrent_streaming": true}
        ]}, "y": {"sounds": {"k": {"name": "e", "stream": true}}}}}"#,
    );
    assert_eq!(
        at(&out, &["sound_definitions", "x", "sounds"]),
        Some(&json(
            r#"[{"name": "a", "stream": false}, {"name": "b"}, "c",
            {"name": "d", "stream": true, "allow_concurrent_streaming": true}]"#
        )),
        "an entry that does not stream, or says so already, changed"
    );
    // The step's output is the 1.26.50 struct's typed value, which keeps an object `sounds`
    // as written: the entry is as it was, no `allow_concurrent_streaming`.
    assert_eq!(
        at(&out, &["sound_definitions", "y", "sounds"]),
        Some(&json(r#"{"k": {"name": "e", "stream": true}}"#)),
        "a `sounds` that is no list was walked"
    );
}

/// Every shape of the file, as `(text, struct that reads it, upgraded)`.
fn shapes() -> [(&'static str, FormatVersion, bool); 4] {
    [
        (LEGACY, v(1, 0, 0), true),
        (ENVELOPE, v(1, 14, 0), true),
        (DISTANCES, v(1, 20, 20), true),
        (LATEST, v(1, 26, 50), false),
    ]
}

#[test]
fn a_file_is_marked_upgraded_unless_it_is_the_newest_shape() {
    for (text, _, upgraded) in shapes() {
        assert_eq!(parse(text).version().upgraded, upgraded, "{text}");
    }
}

#[test]
fn an_upgraded_file_is_read_by_the_struct_of_the_version_it_is_written_in() {
    for (text, struct_version, _) in shapes() {
        assert_eq!(parse(text).version().parsed_as, struct_version, "{text}");
    }
}

#[test]
fn upgrading_the_file_as_written_gives_what_parse_gives() {
    for (text, _, _) in shapes() {
        let mut found = Diagnostics::default();
        let stepped = as_written(text)
            .into_value()
            .upgrade(&LoadContext::detached(), &mut found);
        assert_eq!(&stepped, parse(text).value(), "{text}");
    }
}

#[test]
fn every_shape_of_the_file_upgrades_to_1_26_50() {
    for (text, _, _) in shapes() {
        assert_eq!(
            parse(text).format_version,
            Some(SemVersion::new(1, 26, 50)),
            "{text}"
        );
    }
}

#[test]
fn a_single_legacy_file_reports_the_distance_and_the_pitch_its_steps_drop() {
    let parsed = parse(LEGACY);
    let codes: Vec<&str> = parsed.diagnostics().iter().map(|d| d.code.id()).collect();
    // The zeroed distance, and the entry `pitch` the 1.14.0 step removes.
    assert_eq!(codes, ["core/dropped_field", "core/dropped_field"]);
    assert_eq!(
        parsed
            .diagnostics()
            .iter()
            .nth(1)
            .map(|d| (d.severity, d.location.json_path.to_string())),
        Some((
            bedrock_addon_core::diagnostic::Severity::Info,
            "mob.pig.say/sounds/0/pitch".to_owned()
        ))
    );
}

#[test]
fn the_1_26_40_pack_is_stamped_1_26_50() {
    assert_eq!(
        member(parse(VANILLA_1_26_40).json(), "format_version"),
        Some(&json(r#""1.26.50""#))
    );
}

#[test]
fn the_1_26_40_pack_s_streamed_entries_get_allow_concurrent_streaming_false() {
    let written = json(VANILLA_1_26_40);
    let document = parse(VANILLA_1_26_40);
    let (before, after) = (entries(&written), entries(document.json()));
    assert_eq!(before.len(), after.len());
    let mut streamed = 0;
    for (old, new) in before.iter().zip(&after) {
        if member(old, "stream") == Some(&Value::from(true)) {
            streamed += 1;
            assert_eq!(
                member(new, "allow_concurrent_streaming"),
                Some(&Value::from(false)),
                "{new:?}"
            );
        } else {
            assert_eq!(old, new, "an entry that does not stream is left as it is");
        }
    }
    assert_eq!(streamed, 58, "the 1.26.40 pack streams 58 music entries");
}

#[test]
fn the_1_26_40_pack_upgrades_without_a_finding() {
    let document = parse(VANILLA_1_26_40);
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

/// The functional documents as the game fills them in: `player-3` is a format string whose
/// three `{}` (identifier, category, sound) are saved as `FORMAT_PLACEHOLDER`.
fn functional_documents() -> impl Iterator<Item = (&'static str, String)> {
    FUNCTIONAL.iter().map(|(name, text)| {
        let text = if *name == "player-3" {
            text.replacen("FORMAT_PLACEHOLDER", "test_sound_event", 1)
                .replacen("FORMAT_PLACEHOLDER", "neutral", 1)
                .replacen("FORMAT_PLACEHOLDER", "sounds/random/click", 1)
        } else {
            (*text).to_owned()
        };
        (*name, text)
    })
}

#[test]
fn the_ten_embedded_functional_documents_run_both_steps() {
    for (name, text) in functional_documents() {
        assert_eq!(
            parse(&text).format_version,
            Some(SemVersion::new(1, 26, 50)),
            "{name}"
        );
    }
}

/// The category lint of this crate is the one finding, for the `ui/music` category of
/// `player-1`; the steps say nothing.
#[test]
fn the_ten_embedded_functional_documents_run_the_steps_without_a_message() {
    for (name, text) in functional_documents() {
        let findings: Vec<String> = parse(&text)
            .diagnostics()
            .iter()
            .map(|d| format!("{} {}", d.code.id(), d.location.json_path))
            .collect();
        let expected: &[&str] = if name == "player-1" {
            &["core/invalid_value sound_definitions/game_music_event/category"]
        } else {
            &[]
        };
        assert_eq!(findings, expected, "{name}");
    }
}

/// The entries of every definition's `sounds`, in file order.
fn entries(document: &Value) -> Vec<&Value> {
    let definitions = document
        .as_object()
        .and_then(|root| root.get("sound_definitions"))
        .and_then(Value::as_object)
        .expect("a sound_definitions object");
    definitions
        .iter()
        .filter_map(|(_, definition)| definition.as_object()?.get("sounds")?.as_array())
        .flat_map(|sounds| sounds.as_slice().iter())
        .collect()
}

/// The member `key` of an object entry.
fn member<'a>(entry: &'a Value, key: &str) -> Option<&'a Value> {
    entry.as_object()?.get(key)
}
