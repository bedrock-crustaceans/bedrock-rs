//! The three file kinds read on their own: a UI file, the `ui_defs` list and the global
//! variables.

use bedrock_addon_core::diagnostic::{Kind, Severity, codes};
use bedrock_addon_family_json_ui::{DefKey, GlobalVariables, UiDefsList, UiFile};
use bedrock_addon_json::Value;

use crate::common::*;

#[test]
fn a_file_that_is_no_json_object_is_rejected() {
    /// The one finding of a refusal, as `(kind, severity, path)`.
    fn refusal<T: std::fmt::Debug>(
        read: Result<
            bedrock_addon_core::document::Document<T>,
            bedrock_addon_core::document::Rejected,
        >,
    ) -> Vec<(Kind, Severity, String)> {
        read.unwrap_err()
            .diagnostics
            .iter()
            .map(|finding| {
                (
                    finding.kind(),
                    finding.severity,
                    finding.location.path.as_ref().unwrap().as_str().to_owned(),
                )
            })
            .collect()
    }
    for text in ["", "[]", "5", r#"{ "k": "#, "null"] {
        let syntax = |path: &str| vec![(Kind::Syntax, Severity::Error, path.to_owned())];
        assert_eq!(
            refusal(parse::<UiFile>("ui/a.json", text)),
            syntax("ui/a.json"),
            "{text}"
        );
        assert_eq!(
            refusal(parse::<GlobalVariables>("ui/_global_variables.json", text)),
            syntax("ui/_global_variables.json"),
            "{text}"
        );
        assert_eq!(
            refusal(parse::<UiDefsList>("ui/_ui_defs.json", text)),
            syntax("ui/_ui_defs.json"),
            "{text}"
        );
    }
}

#[test]
fn a_bom_and_comments_are_read_through() {
    let file = parse::<UiFile>("ui/a.json", "\u{feff}// c\n{ \"k\": {} /* d */ }").unwrap();
    assert_eq!(file.defs.len(), 1);
}

#[test]
fn of_a_repeated_member_the_last_is_kept() {
    let file = parse::<UiFile>(
        "ui/a.json",
        r#"{ "k": { "layer": 1 }, "k": { "layer": 2 } }"#,
    )
    .unwrap();
    assert_eq!(file.defs[&DefKey::parse("k")], json(r#"{ "layer": 2 }"#));
}

#[test]
fn a_vanilla_ui_file_reads_its_namespace_and_definitions() {
    let file = parse::<UiFile>(
        "ui/hud_crosshair_overlay.json",
        &vanilla("hud_crosshair_overlay.json"),
    )
    .unwrap();
    assert_eq!(file.namespace.as_deref(), Some("hud_crosshair"));
    assert_eq!(file.namespace_or_root(), "hud_crosshair");
    let keys: Vec<String> = file.defs.keys().map(ToString::to_string).collect();
    assert_eq!(keys, ["cursor_renderer", "hud_crosshair_screen"]);
}

#[test]
fn a_null_member_is_kept_and_defines_nothing() {
    let text = r#"{ "b@x.$y": { "layer": 1.50, "size": [ 1e2, -0 ] }, "a": null, "namespace": "n", "c@": 5 }"#;
    let file = parse::<UiFile>("ui/a.json", text).unwrap();
    assert_eq!(file.defs.len(), 3);
    assert!(file.defs[&DefKey::parse("a")].is_null());
    // the definitions come in key order
    let names: Vec<&str> = file
        .definitions()
        .map(|(key, _)| key.name.as_str())
        .collect();
    assert_eq!(names, ["b", "c"]);
}

#[test]
fn a_file_without_a_namespace_is_in_root() {
    let file = parse::<UiFile>("ui/a.json", r#"{ "k": {} }"#).unwrap();
    assert_eq!(file.namespace, None);
    assert_eq!(file.namespace_or_root(), "_root");
}

#[test]
fn a_namespace_that_is_no_string_is_kept_as_a_member_with_an_info() {
    let file = parse::<UiFile>("ui/a.json", r#"{ "namespace": 5, "k": {} }"#).unwrap();
    assert_eq!(file.namespace, None);
    assert_eq!(file.defs[&DefKey::parse("namespace")], Value::from(5_i64));
    let finding = file.diagnostics().iter().next().unwrap();
    assert!(finding.is(&codes::INVALID_TYPE));
    assert_eq!(finding.severity, Severity::Info);
}

#[test]
fn a_null_namespace_is_none() {
    let file = parse::<UiFile>("ui/a.json", r#"{ "namespace": null }"#).unwrap();
    assert!(file.diagnostics().is_empty());
    assert_eq!(file.namespace_or_root(), "_root");
}

#[test]
fn a_defs_list_reads_an_element_that_is_no_string_as_the_empty_path() {
    let text = r#"{ "ui_defs": [ "ui/b.json", "ui/a.json", 5 ], "note": "kept" }"#;
    let list = parse::<UiDefsList>("ui/_ui_defs.json", text).unwrap();
    assert_eq!(list.ui_defs, ["ui/b.json", "ui/a.json", ""]);
    assert!(list.extra.get("note").is_some());
}

#[test]
fn a_defs_list_that_is_no_array_lists_nothing_and_keeps_what_it_wrote() {
    let odd = parse::<UiDefsList>("ui/_ui_defs.json", r#"{ "ui_defs": "ui/a.json" }"#).unwrap();
    assert!(odd.ui_defs.is_empty());
    let found: Vec<(&str, Severity, String)> = odd
        .diagnostics()
        .iter()
        .map(|d| (d.code.id(), d.severity, d.location.json_path.to_string()))
        .collect();
    assert_eq!(
        found,
        [("core/invalid_type", Severity::Info, "ui_defs".to_owned())]
    );
    assert!(odd.extra.get("ui_defs").is_some());
}

#[test]
fn colours_are_three_or_four_numbers_or_a_name() {
    let colour = |text: &str| {
        let globals = parse::<GlobalVariables>(
            "ui/_global_variables.json",
            &format!(r#"{{ "$c": {text} }}"#),
        )
        .unwrap();
        globals.color("$c")
    };
    assert_eq!(colour("[1, 0, 0]"), Some([1.0, 0.0, 0.0, 1.0]));
    assert_eq!(colour("[0.5, 0.25, 1]"), Some([0.5, 0.25, 1.0, 1.0]));
    assert_eq!(colour("[0, 0, 0, 0.5]"), Some([0.0, 0.0, 0.0, 0.5]));
    assert_eq!(colour("[1, 1]"), None);
    assert_eq!(colour("[1, 1, 1, 1, 1]"), None);
    assert_eq!(colour(r#"[1, "x", 1]"#), None);
    for name in [
        "white", "black", "grey", "gray", "red", "green", "blue", "yellow", "orange", "purple",
        "cyan", "nil",
    ] {
        assert!(colour(&format!("\"{name}\"")).is_some(), "{name}");
    }
    assert_eq!(colour("\"nil\""), Some([0.0, 0.0, 0.0, 0.0]));
    assert_eq!(colour("\"mauve\""), None);
    assert_eq!(colour("\"text\""), None);
}

#[test]
fn a_variable_no_file_defines_has_no_colour() {
    let globals = parse::<GlobalVariables>("ui/_global_variables.json", "{}").unwrap();
    assert_eq!(globals.color("$missing"), None);
}
