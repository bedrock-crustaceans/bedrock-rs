//! Reading `loading_messages.json` into its lists of tips.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_loading_messages::{LoadingMessage, LoadingMessages, MessageList};
use bedrock_addon_test_support::json;

use super::common::{STAGES, codes, parse, shown};

#[test]
fn a_file_with_every_list_reads_without_findings() {
    assert_eq!(codes(&parse(STAGES)), []);
}

#[test]
fn the_stage_lists_hold_their_tips() {
    let doc = parse(STAGES);
    assert_eq!(doc.tips(MessageList::Beginner), ["b1", "b2"]);
    assert_eq!(doc.tips(MessageList::MidGame), ["m1"]);
    assert_eq!(doc.tips(MessageList::LateGame), ["l1"]);
}

#[test]
fn a_plain_text_tip_is_a_text_message() {
    let doc = parse(STAGES);
    assert_eq!(
        doc.list(MessageList::Beginner).unwrap()[0],
        LoadingMessage::Text("b1".to_owned())
    );
}

#[test]
fn a_file_with_stage_lists_does_not_use_the_legacy_list() {
    assert!(!parse(STAGES).uses_legacy_list());
}

#[test]
fn a_legacy_list_with_an_element_is_every_stage() {
    let doc = parse(
        r#"{ "loading_messages": ["a"], "beginner_loading_messages": ["b"],
             "mid_game_loading_messages": ["m"] }"#,
    );
    assert!(doc.uses_legacy_list());
    for stage in [
        MessageList::Beginner,
        MessageList::MidGame,
        MessageList::LateGame,
    ] {
        assert_eq!(doc.tips(stage), ["a"], "{stage:?}");
    }
}

#[test]
fn a_legacy_list_leaves_the_screen_lists_their_own() {
    let doc = parse(r#"{ "loading_messages": ["a"] }"#);
    assert_eq!(
        doc.tips(MessageList::Realms),
        [] as [&str; 0],
        "a screen list is its own"
    );
}

#[test]
fn an_empty_legacy_list_leaves_the_stage_lists_in_use() {
    let doc = parse(r#"{ "loading_messages": [], "beginner_loading_messages": ["b"] }"#);
    assert!(!doc.uses_legacy_list());
    assert_eq!(doc.tips(MessageList::Beginner), ["b"]);
    assert_eq!(doc.tips(MessageList::MidGame), [] as [&str; 0]);
}

/// The game accepts only the marketplace condition and skips an entry without a message;
/// the entries it skips are kept as written.
#[test]
fn conditional_entries_the_game_skips_are_left_out_of_the_tips() {
    let doc = parse(&STAGES.replace(
        r#"["m1"]"#,
        r#"[{ "message": "m1", "condition": "$marketplace_not_disabled" },
            { "message": "m2", "condition": "$other" }, { "condition": "$x" }, 7,
            { "message": "m5" }]"#,
    ));
    assert_eq!(doc.tips(MessageList::MidGame), ["m1", "m5"]);
}

#[test]
fn skipped_elements_are_kept_as_written() {
    let doc = parse(&STAGES.replace(
        r#"["m1"]"#,
        r#"[{ "message": "m1", "condition": "$marketplace_not_disabled" },
            { "message": "m2", "condition": "$other" }, { "condition": "$x" }, 7,
            { "message": "m5" }]"#,
    ));
    let list = doc.list(MessageList::MidGame).unwrap();
    assert_eq!(list.len(), 5);
    assert_eq!(list[3], LoadingMessage::Other(json("7")));
    assert_eq!(list[1].shown(), None);
}

#[test]
fn message_and_condition_are_read_as_the_game_reads_strings() {
    let doc = parse(&STAGES.replace(
        r#"["m1"]"#,
        r#"[{ "message": true }, { "message": 4, "condition": null }, { "message": null }]"#,
    ));
    let LoadingMessage::Conditional(first) = &doc.list(MessageList::MidGame).unwrap()[0] else {
        panic!("an object with a message")
    };
    assert_eq!(
        (first.message.as_str(), first.condition.as_deref()),
        ("true", None)
    );
    // A null condition is the condition "", which the game does not know.
    assert_eq!(doc.tips(MessageList::MidGame), ["true", ""]);
}

#[test]
fn a_missing_screen_list_is_absent_and_the_others_are_read() {
    let doc = parse(
        &STAGES
            .replace(r#""creative_loading_messages": ["c1"],"#, "")
            .replace(
                r#""editor_loading_messages": ["e1"]"#,
                r#""creative_loading_messages": ["c1"]"#,
            ),
    );
    assert_eq!(doc.tips(MessageList::Realms), ["r1"]);
    assert_eq!(doc.tips(MessageList::Addons), ["a1"]);
    assert_eq!(doc.tips(MessageList::Creative), ["c1"]);
    assert_eq!(doc.list(MessageList::Editor), None);
}

#[test]
fn a_file_that_is_not_json_is_refused() {
    let rejected = LoadingMessages::parse(
        &PackPath::from_static("loading_messages.json"),
        b"{ nope",
        &LoadContext::detached(),
    )
    .unwrap_err();
    let found: Vec<_> = rejected.diagnostics.iter().map(shown).collect();
    assert_eq!(
        found,
        [(
            "loading_messages/loading_not_json",
            Severity::Error,
            "Failed to read loading messages file".to_owned()
        )]
    );
}

#[test]
fn tooltips_are_converted_to_text() {
    let doc = parse(&STAGES.replace(
        r#""editor_loading_messages""#,
        r#""store_progress_tooltips": ["a", true, 3, null], "editor_loading_messages""#,
    ));
    assert_eq!(doc.tooltips(), ["a", "true", "", ""]);
}

#[test]
fn a_list_that_is_an_object_is_iterated_by_key_as_the_game_does() {
    let doc = parse(&STAGES.replace(r#"["m1"]"#, r#"{ "z": "last", "a": "first" }"#));
    assert_eq!(doc.tips(MessageList::MidGame), ["first", "last"]);
}

#[test]
fn a_list_that_is_a_scalar_is_present_and_holds_nothing() {
    let doc = parse(&STAGES.replace(r#"["l1"]"#, "5"));
    assert_eq!(doc.list(MessageList::LateGame), Some(&[][..]));
}

#[test]
fn a_root_that_is_no_object_has_no_list_and_is_kept_as_written() {
    let doc = parse("[1]");
    let kept = LoadingMessages {
        written: Some(json("[1]")).into(),
        ..LoadingMessages::default()
    };
    assert_eq!(doc.value(), &kept);
    assert_eq!(*doc.written, kept.written.0);
}

#[test]
fn a_member_written_twice_keeps_the_last_one_in_the_text() {
    let doc = parse(
        r#"{ "beginner_loading_messages": ["first"], "beginner_loading_messages": ["last"] }"#,
    );
    assert_eq!(doc.tips(MessageList::Beginner), ["last"]);
}

#[test]
fn loading_messages_are_placed_at_the_pack_root() {
    assert_eq!(
        LoadingMessages::default().default_path().as_str(),
        "loading_messages.json"
    );
}
