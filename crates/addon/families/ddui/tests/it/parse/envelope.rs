//! What the client's loader does with a file before its struct is read: the envelope of two
//! members, the payload key, text that is no JSON object.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_ddui::{UiComposition, UiRoot};

use crate::common::*;

#[test]
fn a_composition_payload_in_the_root_folder_is_a_missing_object() {
    let text = demo_screen().replace(ROOT_KEY, COMPOSITION_KEY);
    assert_eq!(found(&rejects(root(&text))), [missing_object(ROOT_KEY)]);
}

#[test]
fn a_root_payload_in_the_composition_folder_is_a_missing_object() {
    assert_eq!(
        found(&rejects(composition(&demo_screen()))),
        [missing_object(COMPOSITION_KEY)]
    );
}

#[test]
fn truncated_json_is_a_missing_object_with_the_reader_s_text_as_a_note() {
    let text = demo_screen();
    let d = rejects(root(&text[..text.len() - 20]));
    let got = found(&d);
    assert_eq!(got.len(), 2, "{got:#?}");
    assert_eq!(got[0].0, Severity::Info);
    assert_eq!(got[0].1, "core/document_json");
    assert!(
        got[0]
            .3
            .starts_with("Failed to parse the Minecraft Document JSON: "),
        "{}",
        got[0].3
    );
    assert_eq!(got[1], missing_object(ROOT_KEY));
}

#[test]
fn a_third_member_of_the_document_is_a_missing_object_with_the_member_count_as_a_note() {
    let text = demo_screen().replacen('{', r#"{ "extra": 1, "#, 1);
    assert_eq!(
        found(&rejects(root(&text))),
        [
            info("core/document_member_count", "", MEMBER_COUNT),
            missing_object(ROOT_KEY)
        ]
    );
}

/// The envelope reader's verdict comes first: with three members the payload key is never
/// looked at, so the note is there whichever key is wrong.
#[test]
fn three_members_without_the_payload_key_carry_the_member_count_as_a_note() {
    let text =
        demo_screen()
            .replace(ROOT_KEY, COMPOSITION_KEY)
            .replacen('{', r#"{ "extra": 1, "#, 1);
    assert_eq!(
        found(&rejects(root(&text))),
        [
            info("core/document_member_count", "", MEMBER_COUNT),
            missing_object(ROOT_KEY)
        ]
    );
}

/// Two members, neither of them the payload key: the loader stops before the load.
#[test]
fn two_members_without_the_payload_key_are_a_missing_object() {
    let text = demo_screen()
        .replace(r#""format_version": "1.21.130""#, r#""other": "1.21.130""#)
        .replace(ROOT_KEY, COMPOSITION_KEY);
    assert_eq!(found(&rejects(root(&text))), [missing_object(ROOT_KEY)]);
}

#[test]
fn an_empty_file_and_null_are_missing_objects() {
    for text in ["", "  \n", "null", "// nothing\n"] {
        let got = found(&rejects(root(text)));
        assert_eq!(got.len(), 2, "{text:?}: {got:#?}");
        assert_eq!(
            (got[0].0, got[0].1),
            (Severity::Info, "core/empty_document")
        );
        assert_eq!(got[1], missing_object(ROOT_KEY));
    }
}

#[test]
fn a_document_that_is_no_object_is_a_missing_object() {
    for text in ["[]", "5", r#""text""#] {
        let got = found(&rejects(root(text)));
        assert_eq!(got.len(), 2, "{text:?}: {got:#?}");
        assert_eq!((got[0].0, got[0].1), (Severity::Info, "core/document_json"));
        assert_eq!(got[1], missing_object(ROOT_KEY));
    }
}

#[test]
fn bytes_that_are_no_text_are_a_missing_object() {
    let path = PackPath::from_static("ddui/root/test.json");
    let rejected = UiRoot::parse(&path, &[0xff, 0xfe, b'{', b'}'], &LoadContext::detached())
        .expect_err("not UTF-8");
    let got = found(&rejected.diagnostics);
    assert_eq!((got[0].0, got[0].1), (Severity::Info, "core/document_json"));
    assert_eq!(got[1], missing_object(ROOT_KEY));
    assert_eq!(got.len(), 2);
}

#[test]
fn json_nested_past_the_reader_s_limit_is_a_missing_object() {
    let path = PackPath::from_static("ddui/root/test.json");
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    let rejected =
        UiComposition::parse(&path, deep.as_bytes(), &LoadContext::detached()).expect_err("deep");
    assert_eq!(
        found(&rejected.diagnostics)[1],
        missing_object(COMPOSITION_KEY)
    );
}

/// Of a member written twice the last stands: the envelope still has two members.
#[test]
fn a_document_member_written_twice_counts_once_and_the_last_stands() {
    let text = demo_screen().replacen('{', r#"{ "format_version": "1.0.0", "#, 1);
    let document = loads(root(&text));
    assert_eq!(
        document.version().written,
        Some(bedrock_addon_family_ddui::FORMAT_VERSION)
    );
    let text = demo_screen().replacen(
        '{',
        r#"{ "minecraft:ui-root": { "description": { "identifier": "demo:first" } }, "#,
        1,
    );
    assert_eq!(
        loads(root(&text)).description.identifier.as_str(),
        "demo:screen"
    );
}

/// A syntax error below the payload is the file's, at its place.
#[test]
fn a_syntax_error_inside_the_payload_is_a_missing_object() {
    let text = panel(r#"{ "component": "Form.Button" "attribs": {} }"#);
    let got = found(&rejects(root(&text)));
    assert_eq!(got.last(), Some(&missing_object(ROOT_KEY)), "{got:#?}");
    let text = composition_json("demo:c", "", r#"{ "component": }"#);
    let got = found(&rejects(composition(&text)));
    assert_eq!(
        got.last(),
        Some(&missing_object(COMPOSITION_KEY)),
        "{got:#?}"
    );
}

/// Content after the root value refuses the document: the data-driven UI files are read
/// through the game's document input, whose JSON parse stops at it, before the envelope stage
/// looks at the file.
#[test]
fn content_after_the_root_value_refuses_the_file() {
    let refusal = error(
        "core/document_json",
        "",
        "Failed to parse the Minecraft Document JSON: The document root must not be followed by other values.",
    );
    let text = format!("{} trailing", demo_screen());
    let refused = rejects(root(&text));
    assert_eq!(found(&refused), [refusal, failed_to_load()]);
    assert_eq!(spanned(&text, refused.iter().next().unwrap()), "trailing");
}

/// Refused by the envelope stage (three members, a malformed version, the wrong payload key)
/// the content after the root is told once, as a syntax note; with no usable version it is
/// the document input's refusal, told once.
#[test]
fn content_after_the_root_value_is_told_once_when_the_envelope_refuses_the_file() {
    let note = (Severity::Info, "core/syntax");
    let refusal = (Severity::Error, "core/document_json");
    let cases = [
        (demo_screen().replacen('{', r#"{ "extra": 1, "#, 1), note),
        (demo_screen().replace(r#""1.21.130""#, r#""abc""#), note),
        (
            demo_screen().replace("minecraft:ui-root", "minecraft:ui-composition"),
            note,
        ),
        (demo_screen().replace(r#""1.21.130""#, "1"), refusal),
        (
            demo_screen().replace(r#""1.21.130""#, r#""1.26.20""#),
            refusal,
        ),
    ];
    for (text, expected) in cases {
        let text = format!("{text} trailing");
        let got = found(&rejects(root(&text)));
        let told: Vec<(Severity, &str)> = got
            .iter()
            .filter(|f| f.1 == "core/syntax" || f.1 == "core/document_json")
            .map(|f| (f.0, f.1))
            .collect();
        assert_eq!(told, [expected], "{text}: {got:#?}");
    }
}
