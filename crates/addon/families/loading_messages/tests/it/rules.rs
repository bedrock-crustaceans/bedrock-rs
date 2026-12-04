//! The findings the game's own checks give for `loading_messages.json`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_loading_messages::MessageList;
use bedrock_addon_test_support::json;

use super::common::{BEGINNER_MISSING, STAGES, codes, located, missing, parse, texts};

/// Neither the stage lists nor the beginner list are asked for: only the four screens.
#[test]
fn a_legacy_list_leaves_only_the_screen_lists_missing() {
    let doc = parse(
        r#"{ "loading_messages": ["a"], "beginner_loading_messages": ["b"],
             "mid_game_loading_messages": ["m"] }"#,
    );
    assert_eq!(
        texts(&doc),
        ["realms", "addons", "creative", "editor"].map(|screen| (
            "loading_messages/list_missing",
            Severity::Info,
            missing(&format!("{screen}_loading_messages"))
        ))
    );
}

#[test]
fn an_empty_legacy_list_leaves_the_other_lists_missing() {
    let doc = parse(r#"{ "loading_messages": [], "beginner_loading_messages": ["b"] }"#);
    assert_eq!(
        texts(&doc).len(),
        6,
        "mid, late and the four screens are missing"
    );
}

#[test]
fn a_file_without_beginner_messages_is_told_so_first() {
    let doc = parse(r#"{ "mid_game_loading_messages": ["m"] }"#);
    assert_eq!(
        texts(&doc)[0],
        (
            "loading_messages/beginner_missing",
            Severity::Info,
            BEGINNER_MISSING.to_owned()
        )
    );
}

#[test]
fn a_file_without_beginner_messages_names_every_other_missing_list() {
    let doc = parse(r#"{ "mid_game_loading_messages": ["m"] }"#);
    assert_eq!(
        texts(&doc)[1..],
        ["late_game", "realms", "addons", "creative", "editor"].map(|list| (
            "loading_messages/list_missing",
            Severity::Info,
            missing(&format!("{list}_loading_messages"))
        ))
    );
}

#[test]
fn an_empty_beginner_list_is_reported() {
    let doc = parse(&STAGES.replace(r#"["b1", "b2"]"#, "[]"));
    assert_eq!(
        texts(&doc),
        [(
            "loading_messages/beginner_empty",
            Severity::Info,
            "ProgressTips::getProgressTipStage called before loading the tips!".to_owned()
        )]
    );
    assert_eq!(located(&doc)[0].2, "beginner_loading_messages");
}

#[test]
fn an_empty_beginner_list_is_not_read_when_the_legacy_list_is_in_use() {
    let doc = parse(&STAGES.replace(r#"["b1", "b2"]"#, r#"[], "loading_messages": ["x"]"#));
    assert_eq!(codes(&doc), []);
}

#[test]
fn conditional_entries_the_game_skips_are_reported_at_their_index() {
    let doc = parse(&STAGES.replace(
        r#"["m1"]"#,
        r#"[{ "message": "m1", "condition": "$marketplace_not_disabled" },
            { "message": "m2", "condition": "$other" }, { "condition": "$x" }, 7,
            { "message": "m5" }]"#,
    ));
    assert_eq!(
        located(&doc),
        [
            (
                "core/invalid_value",
                Severity::Info,
                "mid_game_loading_messages/1/condition".to_owned()
            ),
            (
                "core/missing_required_field",
                Severity::Info,
                "mid_game_loading_messages/2/message".to_owned()
            ),
            (
                "core/invalid_value",
                Severity::Info,
                "mid_game_loading_messages/3".to_owned()
            ),
        ]
    );
}

#[test]
fn a_message_and_a_condition_of_the_wrong_type_are_reported() {
    let doc = parse(&STAGES.replace(
        r#"["m1"]"#,
        r#"[{ "message": true }, { "message": 4, "condition": null }, { "message": null }]"#,
    ));
    let at = |code: &'static str, path: &str| {
        (
            code,
            Severity::Info,
            format!("mid_game_loading_messages/{path}"),
        )
    };
    assert_eq!(
        located(&doc),
        [
            at("core/invalid_type", "0/message"),
            at("core/invalid_type", "1/message"),
            at("core/invalid_type", "1/condition"),
            at("core/invalid_value", "1/condition"),
            at("core/invalid_type", "2/message"),
        ]
    );
}

#[test]
fn a_missing_screen_list_is_named() {
    let doc = parse(
        &STAGES
            .replace(r#""creative_loading_messages": ["c1"],"#, "")
            .replace(
                r#""editor_loading_messages": ["e1"]"#,
                r#""creative_loading_messages": ["c1"]"#,
            ),
    );
    assert_eq!(
        texts(&doc),
        [(
            "loading_messages/list_missing",
            Severity::Info,
            missing("editor_loading_messages")
        )]
    );
}

#[test]
fn every_list_the_game_asks_for_is_named_when_missing() {
    for list in [
        MessageList::MidGame,
        MessageList::LateGame,
        MessageList::Realms,
        MessageList::Addons,
        MessageList::Creative,
        MessageList::Editor,
    ] {
        let mut root = json(STAGES);
        root.as_object_mut().unwrap().remove(list.key());
        let doc = parse(&bedrock_addon_test_support::json::compact_text(&root).unwrap());
        assert_eq!(
            texts(&doc),
            [(
                "loading_messages/list_missing",
                Severity::Info,
                missing(list.key())
            )],
            "{list:?}"
        );
    }
}

#[test]
fn non_string_tooltips_are_reported_at_their_index() {
    let doc = parse(&STAGES.replace(
        r#""editor_loading_messages""#,
        r#""store_progress_tooltips": ["a", true, 3, null], "editor_loading_messages""#,
    ));
    assert_eq!(
        located(&doc),
        (1..=3)
            .map(|i| (
                "core/invalid_value",
                Severity::Info,
                format!("store_progress_tooltips/{i}")
            ))
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_list_that_is_no_array_is_reported_as_the_wrong_type() {
    let doc = parse(
        &STAGES
            .replace(r#"["m1"]"#, r#"{ "z": "last", "a": "first" }"#)
            .replace(r#"["l1"]"#, "5"),
    );
    assert_eq!(
        located(&doc),
        [
            (
                "core/invalid_type",
                Severity::Info,
                "mid_game_loading_messages".to_owned()
            ),
            (
                "core/invalid_type",
                Severity::Info,
                "late_game_loading_messages".to_owned()
            ),
        ]
    );
}

#[test]
fn a_root_that_is_no_object_is_reported_as_the_wrong_type() {
    assert_eq!(
        codes(&parse("[1]"))[0],
        ("core/invalid_type", Severity::Info)
    );
}

#[test]
fn unknown_members_are_reported_at_their_path() {
    let text = STAGES.replace(
        r#""realms_loading_messages""#,
        r#""extra": [1], "note": "n", "realms_loading_messages""#,
    );
    assert_eq!(
        located(&parse(&text)),
        [
            (
                "core/unrecognized_field",
                Severity::Info,
                "extra".to_owned()
            ),
            ("core/unrecognized_field", Severity::Info, "note".to_owned()),
        ]
    );
}
