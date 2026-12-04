//! How deep an attachable file may nest: to the JSON limit and no further. The description's
//! own types nest to a fixed depth; `min_engine_version` is kept as written, whatever it is,
//! and the `null` scan walks the whole value, so both are tried at the limit. And content
//! after the root value.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_json::MAX_JSON_DEPTH;

use crate::common::*;

/// `demo:ghost` at 1.26.0 with `member` holding `levels` nested arrays around `inner`.
fn nested(member: &str, levels: usize, inner: &str) -> String {
    ghost(
        "1.26.0",
        &format!(
            r#""{member}": {}{inner}{}"#,
            "[".repeat(levels),
            "]".repeat(levels)
        ),
    )
}

/// The root, the payload and the description are three levels.
const OWN: usize = 3;

#[test]
fn a_document_nests_to_the_json_limit_and_no_further() {
    // `min_engine_version` is an array of anything: kept, and written back as it was.
    let deepest = nested("min_engine_version", MAX_JSON_DEPTH - OWN, "1");
    let document = loaded(attachable(&deepest, &cx()));
    clean(document.diagnostics());
    round_trip(&document, |text| attachable(text, &cx()));
    for levels in [MAX_JSON_DEPTH - OWN + 1, MAX_JSON_DEPTH, 100_000] {
        let d = rejected(attachable(
            &nested("min_engine_version", levels, "1"),
            &cx(),
        ));
        assert_eq!(d.len(), 1);
        let found = find(&d, "core/syntax", Severity::Error).unwrap();
        assert_eq!(
            found.code.to_string(),
            "the JSON nests too deeply",
            "{levels}"
        );
    }
}

/// The description's own types nest to a fixed depth: a list nested to the limit inside
/// `render_controllers` is refused at its first element, before the `null` at its bottom is
/// read.
#[test]
fn a_list_nested_to_the_json_limit_in_render_controllers_is_refused_at_its_first_element() {
    let text = nested("render_controllers", MAX_JSON_DEPTH - OWN, "null");
    let d = rejected(attachable(&text, &cx()));
    assert_eq!(
        lines(&d),
        [
            "Error core/unknown_child_option minecraft:attachable/description/render_controllers/0 unknown child schema option type.  Allowed types: string, object"
        ]
    );
}

/// In `min_engine_version` a `null` is part of the value as written.
#[test]
fn a_null_at_the_json_limit_in_min_engine_version_is_kept() {
    let text = nested("min_engine_version", MAX_JSON_DEPTH - OWN, "null");
    let document = loaded(attachable(&text, &cx()));
    round_trip(&document, |text| attachable(text, &cx()));
}

/// An unclosed run of brackets is as deep as a closed one.
#[test]
fn an_unclosed_run_of_brackets_past_the_limit_is_refused_as_syntax() {
    let open = "[".repeat(100_000);
    let d = rejected(attachable(&open, &cx()));
    assert_eq!(d.len(), 1);
    let found = find(&d, "core/syntax", Severity::Error).unwrap();
    assert_eq!(found.code.to_string(), "the JSON nests too deeply");
}

#[test]
fn content_after_the_root_is_noted_at_its_span_and_the_document_loads() {
    for trailing in ["}", " 5", "\n{\"minecraft:attachable\": 1}", " garbage"] {
        let text = format!("{}{trailing}", ghost("1.26.0", r#""hide_armor": true"#));
        let document = loaded(attachable(&text, &cx()));
        assert!(document.hide_armor());
        let warnings: Vec<_> = document.diagnostics().at_least(Severity::Info).collect();
        assert_eq!(warnings.len(), 1, "{trailing:?}");
        let found = warnings[0];
        assert_eq!(found.code.id(), "core/syntax");
        assert_eq!(found.severity, Severity::Info);
        assert_eq!(
            found.code.to_string(),
            "content after the JSON value is ignored"
        );
        // The span is the content itself, in the file's bytes.
        let span = found.location.span.unwrap();
        assert_eq!(
            &text[span.offset as usize..][..span.len as usize],
            trailing.trim()
        );
    }
}

#[test]
fn content_after_the_root_is_not_written_back() {
    for trailing in ["}", " 5", "\n{\"minecraft:attachable\": 1}", " garbage"] {
        let text = format!("{}{trailing}", ghost("1.26.0", r#""hide_armor": true"#));
        let document = loaded(attachable(&text, &cx()));
        let written = round_trip(&document, |text| attachable(text, &cx()));
        assert!(loaded(attachable(&written, &cx())).diagnostics().is_empty());
    }
}

#[test]
fn white_space_and_comments_after_the_root_are_no_content() {
    let text = format!("{} \n // the end\n", ghost("1.26.0", ""));
    silent(loaded(attachable(&text, &cx())).diagnostics());
}

/// The peek that tells an attachable from a client entity reads the root as the load does: a
/// client entity followed by content is still a client entity.
#[test]
fn content_after_the_root_does_not_change_which_payload_a_file_is() {
    const BOTH: &str = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "example:ghost"}}, "minecraft:attachable": {"description": {"identifier": "example:sword"}}}"#;
    for trailing in ["", " }", " 5"] {
        let text = format!("{BOTH}{trailing}");
        let d = rejected(attachable(&text, &cx()));
        expect_at(
            &d,
            "core/ignored_payload",
            Severity::Error,
            "minecraft:attachable",
        );
    }
}

#[test]
fn a_version_the_gate_refuses_is_refused_with_content_after_the_root() {
    let text = format!("{} }}", ghost("0.9.0", ""));
    let d = rejected(attachable(&text, &cx()));
    assert!(find(&d, "visual/unknown_version", Severity::Error).is_some());
}
