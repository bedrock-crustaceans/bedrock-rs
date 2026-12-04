//! The file's envelope: the root, the payload and `scenes`, the JSON the reader accepts and
//! refuses, and what the document says of itself.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::{PackPath, PackSide};
use bedrock_addon_family_dialogue::DialogueFile;
use bedrock_addon_family_dialogue::codes as dialogue_codes;

use crate::common::*;

#[test]
fn a_root_that_is_not_an_object_skips_the_file() {
    load_fixture("root_not_object");
    let diagnostics = rejected("[]");
    assert!(
        diagnostics
            .first_error()
            .is_some_and(|d| d.code.is(&dialogue_codes::ROOT_NOT_OBJECT))
    );
}

#[test]
fn a_missing_or_null_payload_skips_the_file() {
    load_fixture("missing_payload");
}

#[test]
fn scenes_that_are_not_an_array_skip_the_file() {
    load_fixture("scenes_not_array");
}

#[test]
fn a_truncated_file_is_skipped_with_the_reader_s_message() {
    let registry = load_fixture("truncated_json");
    let finding = registry.diagnostics().next().expect("the syntax error");
    assert!(
        finding.code.is(&dialogue_codes::READER),
        "{:?}",
        finding.code
    );
    let message = finding.syntax_message().expect("the reader's message");
    assert!(!message.is_empty());
    assert_eq!(
        finding.code.to_string(),
        format!("JSON: truncated.json has an error: \n {message}")
    );
}

#[test]
fn an_empty_file_is_a_syntax_error() {
    for text in ["", "   \n", "// only a comment\n"] {
        let diagnostics = rejected(text);
        let Some(finding) = diagnostics.first_error() else {
            panic!("{text:?}: {diagnostics:#?}");
        };
        let message = finding.syntax_message().expect("the reader's message");
        assert_eq!(
            finding.code.args_of(&dialogue_codes::READER),
            Some(&["a".to_owned(), message.to_owned()][..]),
            "{text:?}"
        );
    }
}

#[test]
fn a_byte_order_mark_is_skipped() {
    let path = PackPath::new("dialogue/a.json").unwrap();
    let mut bom = vec![0xEF, 0xBB, 0xBF];
    bom.extend_from_slice(file_of(r#"{"scene_tag": "a", "text": "x"}"#).as_bytes());
    let document = DialogueFile::parse(&path, &bom, &context()).expect("loads");
    assert_eq!(document.scenes.len(), 1);
}

#[test]
fn bad_bytes_or_too_deep_a_nesting_are_syntax_errors() {
    let path = PackPath::new("dialogue/a.json").unwrap();
    let syntax = |bytes: &[u8]| {
        let rejected = DialogueFile::parse(&path, bytes, &context()).expect_err("rejected");
        assert_eq!(rejected.diagnostics.len(), 1);
        let error = rejected.diagnostics.first_error().unwrap();
        assert!(error.code.is(&dialogue_codes::READER), "{:?}", error.code);
        assert!(
            error
                .code
                .to_string()
                .starts_with("JSON: a.json has an error: \n ")
        );
    };
    syntax(b"{\"format_version\": \"\xFF\"}");
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    syntax(deep.as_bytes());
}

#[test]
fn a_nesting_of_128_levels_is_within_the_limit() {
    // The root is then simply not an object.
    let path = PackPath::new("dialogue/a.json").unwrap();
    let nested = format!("{}{}", "[".repeat(128), "]".repeat(128));
    let rejected = DialogueFile::parse(&path, nested.as_bytes(), &context()).expect_err("rejected");
    assert_eq!(
        rejected.diagnostics.first_error().unwrap().code.to_string(),
        "JSON: a.json has an error: \n Root value is not a object"
    );
    assert_eq!(
        codes_at(&rejected.diagnostics),
        [at("dialogue/root_not_object", "")]
    );
}

#[test]
fn comments_anywhere_in_the_file_are_accepted() {
    let registry = load_fixture("comments");
    assert_eq!(
        scene(&registry, "commented").text,
        plain("Comments are fine.")
    );
}

/// The game's `Json::Reader` skips a file with trailing commas; every pack file here is read by
/// the one jsonc reader, so the file loads without a finding.
#[test]
fn trailing_commas_are_accepted() {
    let document = loads(
        r#"{
  "format_version": "1.14.0",
  "minecraft:npc_dialogue": {
    "scenes": [
      {
        "scene_tag": "a",
        "text": "x",
        "buttons": [ { "name": "b", "commands": [ "/say a", ], }, ],
        "on_open_commands": [ "/say open", ],
      },
    ],
  },
}"#,
    );
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.scenes.len(), 1);
    let scene = &document.scenes[0];
    assert_eq!(
        scene.buttons.as_ref().unwrap()[0]
            .commands
            .as_ref()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(scene.on_open_commands.as_ref().unwrap().len(), 1);
}

#[test]
fn a_doubled_or_leading_comma_is_a_syntax_error() {
    for text in [
        r#"{"format_version": "1.14.0",, "minecraft:npc_dialogue": {"scenes": []}}"#,
        r#"{"format_version": "1.14.0", "minecraft:npc_dialogue": {"scenes": [,]}}"#,
        r#"{, "format_version": "1.14.0", "minecraft:npc_dialogue": {"scenes": []}}"#,
    ] {
        let diagnostics = rejected(text);
        assert!(
            diagnostics
                .first_error()
                .is_some_and(|d| d.code.is(&dialogue_codes::READER)),
            "{text}"
        );
    }
}

/// As vanilla: content after the root is ignored.
#[test]
fn content_after_the_root_is_ignored() {
    let document = loads(
        r#"{"format_version": "1.14.0", "minecraft:npc_dialogue": {"scenes": [
            {"scene_tag": "a", "text": "x"}]}} trailing words"#,
    );
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.scenes.len(), 1);
}

/// As vanilla: of a member written twice the last value stands.
#[test]
fn a_repeated_member_takes_its_last_value() {
    let document = loads(
        r#"{"format_version": "1.13.0", "format_version": "1.14.0", "minecraft:npc_dialogue": {"scenes": [
            {"scene_tag": "first", "text": "x", "scene_tag": "last"}]}}"#,
    );
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.scenes[0].scene_tag.as_str(), "last");
}

#[test]
fn the_family_is_named_dialogue_and_read_on_the_behaviour_side() {
    assert_eq!(DialogueFile::NAME, "dialogue");
    assert_eq!(DialogueFile::SIDES, [PackSide::Behavior]);
}

#[test]
fn a_file_s_origin_is_its_path_on_the_behaviour_side() {
    let document =
        loads(r#"{"format_version": "1.14.0", "minecraft:npc_dialogue": {"scenes": []}}"#);
    assert_eq!(document.origin().path.as_str(), "dialogue/a.json");
    assert_eq!(document.origin().key, None);
    assert_eq!(document.origin().side, PackSide::Behavior);
}
