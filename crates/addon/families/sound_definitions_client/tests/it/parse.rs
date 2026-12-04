//! Reading `sounds/sound_definitions.json`: the members, the defaults and what is refused.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{ParseCx, VersionStruct};
use bedrock_addon_family_sound_definitions_client::SoundDefinitions;
use bedrock_addon_family_sound_definitions_client::history::{v1_0_0, v1_14_0, v1_20_20};
use bedrock_addon_json::{JsonPath, JsonSlice};

use super::common::{VANILLA_1_26_40, VANILLA_1_26_60, json, parse, path, round_trips};

#[test]
fn a_member_named_extra_or_json_is_an_unknown_member_like_any_other() {
    let text = r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"extra": 1, "json": 2, "sounds": [{"name": "a", "extra": {"k": 1}}]}}}"#;
    let parsed: SoundDefinitions = round_trips("sounds/sound_definitions.json", text);
    let x = parsed.get("x").unwrap();
    assert_eq!(x.extra.get("extra"), Some(&json("1")));
    assert_eq!(x.extra.get("json"), Some(&json("2")));
    assert_eq!(x.sounds[0].extra.get("extra"), Some(&json(r#"{"k": 1}"#)));
    assert_eq!(*parsed.json(), json(text));
}

#[test]
fn a_single_newest_definitions_file_keeps_the_json_it_read() {
    let cx = LoadContext::detached();
    // A 1.26.50 file runs no step: nothing is inserted (no `null` distance, no stamp).
    let newest = r#"{"format_version": [1, 26, 50], "sound_definitions": {"x": {"sounds": [{"name": "a", "stream": true}]}, "y": 5}}"#;
    let document = <SoundDefinitions as Content>::parse(
        &path("sounds/sound_definitions.json"),
        newest.as_bytes(),
        &cx,
    )
    .unwrap();
    assert_eq!(*document.json(), json(newest));
}

/// The context a struct of the 1.20.20 chain is read in.
fn context_of(load: &LoadContext) -> ParseCx<'_> {
    ParseCx {
        load,
        written: FormatVersionInput {
            version: Some(FormatVersion::new(1, 20, 20)),
            beta_literal: false,
            prerelease: false,
        },
        original_version: FormatVersion::new(1, 20, 20),
        at: JsonPath::new(),
    }
}

/// What the struct `S` makes of `{"x": ` and of a text that is JSON: the struct is a public
/// entry point (`VersionStruct::parse`), and a text that is no JSON gives no struct and one
/// syntax error.
fn syntax_findings<S: VersionStruct>(text: &str) -> (bool, Vec<(bool, Severity, String)>) {
    let load = LoadContext::detached();
    let cx = context_of(&load);
    let mut found = Diagnostics::default();
    let read = S::parse(JsonSlice::new(text), &cx, &mut found);
    let told = found
        .iter()
        .map(|f| {
            (
                f.is(&bedrock_addon_core::diagnostic::codes::SYNTAX),
                f.severity,
                f.location.json_path.to_string(),
            )
        })
        .collect();
    (read.is_some(), told)
}

#[test]
fn a_struct_given_a_text_that_is_no_json_says_so() {
    let expected = (false, vec![(true, Severity::Error, String::new())]);
    let text = r#"{"x": "#;
    assert_eq!(
        syntax_findings::<v1_0_0::SoundDefinitions>(text),
        expected,
        "1.0.0"
    );
    assert_eq!(
        syntax_findings::<v1_14_0::SoundDefinitions>(text),
        expected,
        "1.14.0"
    );
    assert_eq!(
        syntax_findings::<v1_20_20::SoundDefinitions>(text),
        expected,
        "1.20.20"
    );
    assert_eq!(
        syntax_findings::<SoundDefinitions>(text),
        expected,
        "1.26.50"
    );
}

#[test]
fn a_struct_given_a_text_that_is_json_reads_it_without_a_syntax_finding() {
    assert_eq!(
        syntax_findings::<v1_0_0::SoundDefinitions>(r#"{"x": {"sounds": []}}"#),
        (true, Vec::new())
    );
}

/// The paths of the findings of an information severity of `text` read on its own.
fn information_paths(text: &str) -> Vec<String> {
    let mut at: Vec<String> = parse(text)
        .diagnostics()
        .iter()
        .filter(|f| f.severity == Severity::Info)
        .map(|f| f.location.json_path.to_string())
        .collect();
    at.sort();
    at
}

/// A file without the wrapper has its definitions at the root, and a finding of the steps or
/// of the reading names the member there.
#[test]
fn a_finding_of_a_file_without_the_wrapper_is_at_the_root() {
    assert_eq!(
        information_paths(r#"{"x": {"category": "neutral", "sounds": [7], "zz": 1}, "y": 5}"#),
        ["x/sounds/0", "x/zz", "y"]
    );
}

#[test]
fn a_finding_of_a_file_with_the_wrapper_is_below_it() {
    assert_eq!(
        information_paths(
            r#"{"format_version": "1.14.0", "sound_definitions": {"x": {"category": "neutral", "sounds": [7], "zz": 1}}}"#
        ),
        ["sound_definitions/x/sounds/0", "sound_definitions/x/zz"]
    );
}

#[test]
fn the_1_26_60_pack_keeps_the_json_it_was_read_from() {
    // Format 1.26.60 runs no step: the document is what the pack wrote.
    assert_eq!(*parse(VANILLA_1_26_60).json(), json(VANILLA_1_26_60));
}

#[test]
fn the_1_26_60_pack_reads_without_a_finding() {
    let document = parse(VANILLA_1_26_60);
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn the_1_26_60_pack_reads_allow_concurrent_streaming_as_a_member() {
    let document = parse(VANILLA_1_26_60);
    for name in ["cauldron.cleanshulkerbox", "cauldron.dyeshulkerbox"] {
        let entry = &document.get(name).expect(name).sounds[0];
        // Read, so not one of the members the client ignores.
        assert!(
            entry.extra.get("allow_concurrent_streaming").is_none(),
            "{name}: {entry:?}"
        );
        assert!(entry.allow_concurrent_streaming, "{name}");
    }
}

#[test]
fn an_entry_given_as_a_path_streams_concurrently() {
    let document = parse(VANILLA_1_26_60);
    let click = &document.get("block.comparator.click").unwrap().sounds[0];
    assert!(click.allow_concurrent_streaming);
}

#[test]
fn the_1_26_40_pack_s_streamed_entries_read_as_not_streaming_concurrently() {
    let document = parse(VANILLA_1_26_40);
    let mut streamed = 0;
    for definition in document.sound_definitions.values() {
        for entry in &definition.sounds {
            assert_eq!(entry.allow_concurrent_streaming, !entry.stream, "{entry:?}");
            streamed += usize::from(entry.stream);
        }
    }
    assert_eq!(streamed, 58);
}

#[test]
fn allow_concurrent_streaming_defaults_to_true_and_reads_as_written_from_1_26_50() {
    let document = parse(
        r#"{"format_version": "1.26.50", "sound_definitions": {"music.x": {"category": "music", "sounds": [
            {"name": "a", "stream": true},
            {"name": "b", "stream": true, "allow_concurrent_streaming": false},
            "c",
            {"name": "d", "allow_concurrent_streaming": null}
        ]}}}"#,
    );
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    let flags: Vec<bool> = document
        .get("music.x")
        .unwrap()
        .sounds
        .iter()
        .map(|entry| entry.allow_concurrent_streaming)
        .collect();
    assert_eq!(flags, [true, false, true, true]);
}

/// Another type than a bool is read by the JSON library's bool conversion, with the crate's
/// warning, as `stream` is.
#[test]
fn allow_concurrent_streaming_of_another_type_than_a_bool_is_read_with_a_warning() {
    let document = parse(
        r#"{"format_version": "1.26.50", "sound_definitions": {"x": {"sounds": [{"name": "a", "allow_concurrent_streaming": 0}]}}}"#,
    );
    assert!(!document.get("x").unwrap().sounds[0].allow_concurrent_streaming);
    let findings: Vec<String> = document
        .diagnostics()
        .iter()
        .map(|d| format!("{} {:?} {}", d.code.id(), d.severity, d.location.json_path))
        .collect();
    assert_eq!(
        findings,
        ["core/invalid_value Info sound_definitions/x/sounds/0/allow_concurrent_streaming"]
    );
}
