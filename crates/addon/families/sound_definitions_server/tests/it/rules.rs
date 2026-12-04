//! The findings the content log prints for a server sound definitions document: names, tags and
//! the values this crate notes.

use bedrock_addon_core::diagnostic::Severity;

use super::common::*;

const NO_WHITESPACE: &str = "expected string to match the \"^\\S+$\" regex";

#[test]
fn a_name_with_whitespace_is_refused() {
    let diagnostics = rejected(&file(r#"{"sound_event_name": "demo:boss theme"}"#));
    one_error(&diagnostics, "core/string_mismatch", NO_WHITESPACE);
}

/// The empty name fails the namespace rule as well.
#[test]
fn an_empty_name_is_refused_for_its_whitespace_pattern_too() {
    let diagnostics = rejected(&file(r#"{"sound_event_name": ""}"#));
    assert!(
        diagnostics
            .iter()
            .any(|d| d.code.id() == "core/string_mismatch" && d.to_string().contains(NO_WHITESPACE)),
        "{:#?}",
        lines(&diagnostics)
    );
}

#[test]
fn a_name_with_a_tab_a_newline_or_a_no_break_space_is_refused() {
    for spaced in ["demo:tab\\there", "demo:x\\n", "demo:\u{a0}x"] {
        let text = file(&format!(r#"{{"sound_event_name": "{spaced}"}}"#));
        assert!(
            rejected(&text)
                .iter()
                .any(|d| d.code.id() == "core/string_mismatch"),
            "{spaced}"
        );
    }
}

#[test]
fn a_name_without_a_namespace_or_with_the_minecraft_one_is_refused() {
    let prefix = "string must be prefixed with a namespace (eg. namespace:value)";
    let invalid = "string has invalid namespace (minecraft)";
    for (name, text) in [
        ("click", prefix),
        (":click", prefix),
        ("demo:", prefix),
        ("minecraft:", prefix),
        ("minecraft:click", invalid),
        ("Minecraft:click", invalid),
        ("MINECRAFT:click", invalid),
    ] {
        let document = file(&format!(r#"{{"sound_event_name": "{name}"}}"#));
        let code = if text == prefix {
            "sound_definitions_server/needs_namespace"
        } else {
            "sound_definitions_server/invalid_namespace"
        };
        one_error(&rejected(&document), code, text);
    }
}

/// A longer namespace that only starts like `minecraft`, and a second colon, pass.
#[test]
fn a_namespace_that_only_starts_like_minecraft_and_a_second_colon_pass() {
    for name in ["minecrafty:click", "xminecraft:click", "demo:a:b", ":a:b"] {
        let document = file(&format!(r#"{{"sound_event_name": "{name}"}}"#));
        assert!(loads(&document).diagnostics().is_empty(), "{name}");
    }
}

#[test]
fn minecraft_is_refused_in_a_base_game_pack_too() {
    let text = file(r#"{"sound_event_name": "minecraft:click"}"#);
    let refused = parse_with(&text, &context(false, true)).unwrap_err();
    one_error(
        &refused.diagnostics,
        "sound_definitions_server/invalid_namespace",
        "string has invalid namespace (minecraft)",
    );
}

#[test]
fn a_tag_key_or_value_with_whitespace_or_empty_is_refused() {
    let regex = "expected string to match the \"^\\S+$\" regex";
    for tags in [
        r#"{ "demo:k": "a b" }"#,
        r#"{ "demo:k": ["ok", "no way"] }"#,
        r#"{ "bad key": "v" }"#,
        r#"{ "demo:k": "" }"#,
        r#"{ "": "v" }"#,
    ] {
        let text = file(&format!(
            r#"{{"sound_event_name": "demo:x", "tags": {tags}}}"#
        ));
        one_error(&rejected(&text), "core/string_mismatch", regex);
    }
}

#[test]
fn a_tag_value_that_is_no_string_or_list_of_strings_is_refused() {
    for tags in [
        r#"{ "demo:k": 3 }"#,
        r#"{ "demo:k": {"a": 1} }"#,
        r#"{ "demo:k": ["a", 3] }"#,
        r#"{ "demo:k": true }"#,
    ] {
        let text = file(&format!(
            r#"{{"sound_event_name": "demo:x", "tags": {tags}}}"#
        ));
        one_error(&rejected(&text), "core/invalid_type", "");
    }
}

#[test]
fn a_positive_finite_duration_has_no_seconds_note() {
    let text = file(
        r#"{"sound_event_name": "demo:x", "duration_info": {"mode": "game_time", "seconds": 1.0e9}}"#,
    );
    assert!(loads(&text).diagnostics().is_empty());
}

/// The game accepts a `duration_info.seconds` or a `broadcast_range` at or below 0 without a
/// check; this crate notes it, as an information.
#[test]
fn a_seconds_or_range_at_or_below_zero_is_an_information_of_ours() {
    for (definition, at) in [
        (
            r#""duration_info": {"mode": "game_time", "seconds": 0}"#,
            "duration_info/seconds",
        ),
        (
            r#""duration_info": {"mode": "game_time", "seconds": -1}"#,
            "duration_info/seconds",
        ),
        (r#""broadcast_range": 0"#, "broadcast_range"),
        (r#""broadcast_range": -4"#, "broadcast_range"),
    ] {
        let text = file(&format!(
            r#"{{"sound_event_name": "demo:x", {definition}}}"#
        ));
        let document = loads(&text);
        let found: Vec<_> = document.diagnostics().iter().collect();
        assert_eq!(found.len(), 1, "{definition}");
        assert_eq!(
            (found[0].code.id(), found[0].severity),
            ("core/invalid_value", Severity::Info)
        );
        assert_eq!(
            found[0].location.json_path.to_string(),
            format!("minecraft:server_sound_definitions/0/{at}")
        );
    }
}

#[test]
fn a_small_positive_seconds_or_range_is_no_finding() {
    for fine in [
        r#""duration_info": {"mode": "game_time", "seconds": 0.001}"#,
        r#""broadcast_range": 0.001"#,
    ] {
        let text = file(&format!(r#"{{"sound_event_name": "demo:x", {fine}}}"#));
        assert!(loads(&text).diagnostics().is_empty(), "{fine}");
    }
}
