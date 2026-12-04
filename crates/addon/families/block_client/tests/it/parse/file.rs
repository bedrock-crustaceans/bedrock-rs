//! One `blocks.json` read on its own: the file type's own read, the text around the root
//! object, files of many entries, and where each finding points.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_block_client::BlocksClient;
use bedrock_addon_test_support::assert_located;

use crate::common::{file, file_at, load_one, six};

/// The path every file is read under.
const PATH: &str = "blocks.json";

/// Reads `text` with the file type alone, as a user pack's `blocks.json`.
fn parse(text: &str) -> Result<Document<BlocksClient>, Rejected> {
    BlocksClient::parse(
        &PackPath::from_static(PATH),
        text.as_bytes(),
        &LoadContext::detached(),
    )
}

#[test]
fn the_file_type_holds_its_entries_in_file_order_with_their_findings() {
    let text = file_at(
        "7",
        r#""wool": {"textures": "w", "brightness_gamma": 1}, "x": 3"#,
    );
    let document = parse(&text).unwrap();
    assert_eq!(document.entries.len(), 2);
    assert_eq!(
        document.entries.keys().collect::<Vec<_>>(),
        ["wool", "x"],
        "file order, `format_version` apart"
    );
    assert_eq!(document.version().effective, FormatVersion::new(1, 1, 0));
    let codes: Vec<&str> = document.diagnostics().iter().map(|f| f.code.id()).collect();
    assert_eq!(
        codes,
        [
            "block_client/version_invalid",
            "core/ignored_member",
            "core/deprecated_member",
            "core/invalid_type"
        ]
    );
    assert_eq!(BlocksClient::NAME, "blocks.json");
}

#[test]
fn every_finding_of_a_file_read_alone_is_in_its_file() {
    let loaded = parse(r#"{"stone": {"textures": 5}}"#).expect("it loads");
    assert_located(loaded.diagnostics().iter(), PATH);
    let rejected = parse("[]").expect_err("no object");
    assert_located(rejected.diagnostics.iter(), PATH);
}

#[test]
fn a_byte_order_mark_and_comments_are_read_through() {
    let text = format!(
        "\u{feff}// a comment\n{}",
        file(r#""obsidian": /* inline */ {"textures": "a"}"#)
    );
    let loaded = load_one(&text);
    assert_eq!(loaded.textures("obsidian"), six("a"));
    assert_eq!(loaded.found(), []);
}

/// A file whose every entry is refused in some field: one finding per refused field.
#[test]
fn every_refused_field_of_many_entries_is_told() {
    let count = 300;
    let refused: Vec<String> = (0..count)
        .map(|n| format!(r#""demo:b{n}": {{"textures": 5, "sound": 5, "brightness_gamma": 1}}"#))
        .collect();
    let loaded = load_one(&file(&refused.join(", ")));
    assert_eq!(loaded.registry().diagnostics().count(), 3 * count);
    assert_eq!(loaded.registry().len(), count);
}

/// One key repeated many times: one finding per earlier value of the key.
#[test]
fn a_key_repeated_many_times_is_told_once_per_earlier_value() {
    let count = 300;
    let repeated = vec![r#""obsidian": {"textures": "a"}"#; count];
    let loaded = load_one(&file(&repeated.join(", ")));
    assert_eq!(loaded.registry().diagnostics().count(), count - 1);
    assert_eq!(loaded.textures("obsidian"), six("a"));
}

/// A file that loads, with the word `garbage` after its root object.
fn with_content_after_the_root() -> String {
    let valid = file(r#""obsidian": {"textures": "a"}"#);
    format!("{valid}\n garbage\n")
}

#[test]
fn content_after_the_root_object_is_ignored_with_an_information_at_its_span() {
    // Vanilla reads the first value and stops; the file loads, and the content is reported
    // once, where it is.
    let text = with_content_after_the_root();
    let loaded = load_one(&text);
    assert_eq!(loaded.textures("obsidian"), six("a"));
    let found: Vec<_> = loaded.registry().diagnostics().collect();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(found[0].code.id(), "core/syntax");
    // Ours: a JsonCpp reader stops at the root value in silence.
    assert_eq!(found[0].severity, Severity::Info);
    assert!(found[0].location.pack.is_some() && found[0].location.path.is_some());
    let span = found[0].location.span.expect("the content's span");
    let at = span.offset as usize;
    assert_eq!(&text[at..at + span.len as usize], "garbage");
}

#[test]
fn the_file_type_reports_content_after_the_root_object_too() {
    let document = parse(&with_content_after_the_root()).unwrap();
    let codes: Vec<&str> = document.diagnostics().iter().map(|f| f.code.id()).collect();
    assert_eq!(codes, ["core/syntax"]);
}

#[test]
fn a_comment_after_the_root_object_is_no_content() {
    let valid = file(r#""obsidian": {"textures": "a"}"#);
    let loaded = load_one(&format!("{valid}\n// the end\n"));
    assert_eq!(loaded.registry().diagnostics().count(), 0);
}

#[test]
fn a_second_object_after_the_root_is_content_after_it_and_no_repeated_key() {
    // The client's reader stops at the end of the root object: what follows is reported once,
    // as content after the root, and its keys are not keys of the file.
    for text in [
        r#"{"obsidian":{}} {"obsidian":{}}"#,
        r#"{"obsidian":{"textures":"a"}} // one
 {"obsidian":{}, "obsidian":{}}"#,
    ] {
        let loaded = load_one(text);
        let found: Vec<(&str, String)> = loaded
            .registry()
            .diagnostics()
            .filter(|f| f.severity >= Severity::Info)
            .map(|f| (f.code.id(), f.location.json_path.to_string()))
            .collect();
        assert_eq!(
            found,
            [
                ("core/syntax", String::new()),
                ("block_client/version_not_given", String::new())
            ],
            "{text}"
        );
    }
}

#[test]
fn a_key_repeated_inside_the_root_is_told_with_content_after_the_root() {
    let loaded = load_one(r#"{"obsidian":{}, "obsidian":{}} {"obsidian":{}}"#);
    let repeated = loaded
        .registry()
        .diagnostics()
        .filter(|f| f.code.id() == "core/duplicate_identifier")
        .count();
    assert_eq!(repeated, 1);
}

#[test]
fn findings_carry_the_span_of_the_value_their_path_names() {
    // The file is read from a parsed value; the span is found in the text by the finding's
    // path afterwards (core's `json::span_at`).
    let text = file(
        r#""obsidian": {"textures": 5, "sound": 5, "brightness_gamma": 1e999}, "dirt": {"sound": true, "sound": [7]}"#,
    );
    let loaded = load_one(&text);
    let found: Vec<_> = loaded.registry().diagnostics().collect();
    assert_eq!(found.len(), 5, "{found:#?}");
    for finding in found {
        assert!(finding.location.path.is_some() && finding.location.pack.is_some());
        let at = finding.location.json_path.to_string();
        let span = finding
            .location
            .span
            .unwrap_or_else(|| panic!("no span at {at}"));
        let covered = &text[span.offset as usize..(span.offset + span.len) as usize];
        let expected = match at.as_str() {
            "obsidian/textures" | "obsidian/sound" => "5",
            "obsidian/brightness_gamma" => "1e999",
            // A member written twice: the last, the one the client reads.
            "dirt/sound" => "[7]",
            other => panic!("a finding at {other}"),
        };
        assert_eq!(covered, expected, "{at}");
    }
}
