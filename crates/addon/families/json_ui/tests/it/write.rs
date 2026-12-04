//! Writing the file kinds back: round trips, the written shape and the fixed paths.

use bedrock_addon_core::document::{Content as _, Placed as _};
use bedrock_addon_family_json_ui::{DefKey, GlobalVariables, UiDefsList, UiFile};

use crate::common::*;

#[test]
fn a_vanilla_ui_file_round_trips() {
    for name in ["hud_crosshair_overlay.json", "achievement_screen.json"] {
        let text = vanilla(name);
        let (file, written) = round_trip::<UiFile>(&format!("ui/{name}"), &text);
        assert!(file.diagnostics().is_empty());
        // every member and value as written: the same JSON
        assert_eq!(json(&written), json(&text), "{name}");
    }
}

#[test]
fn a_written_ui_file_keeps_its_number_tags_and_member_order() {
    let (_, written) = round_trip::<UiFile>(
        "ui/hud_crosshair_overlay.json",
        &vanilla("hud_crosshair_overlay.json"),
    );
    // `16`, not `16.0`; `type` first
    assert!(
        written.contains("\"size\": [\n      16,\n      16\n    ]"),
        "{written}"
    );
    assert!(written.find("\"type\"").unwrap() < written.find("\"renderer\"").unwrap());
    assert!(written.starts_with("{\n  \"namespace\": \"hud_crosshair\""));
}

#[test]
fn a_ui_file_with_nulls_and_odd_keys_writes_back_what_it_read() {
    let text = r#"{ "b@x.$y": { "layer": 1.50, "size": [ 1e2, -0 ] }, "a": null, "namespace": "n", "c@": 5 }"#;
    let (_, written) = round_trip::<UiFile>("ui/a.json", text);
    assert_eq!(json(&written), json(text));
}

#[test]
fn a_ui_file_without_a_namespace_writes_none() {
    let (_, written) = round_trip::<UiFile>("ui/a.json", r#"{ "k": {} }"#);
    assert!(!written.contains("namespace"));
    assert_eq!(round_trip::<UiFile>("ui/a.json", "{}").1, "{}\n");
}

#[test]
fn a_namespace_that_is_no_string_is_written_back() {
    let file = parse::<UiFile>("ui/a.json", r#"{ "namespace": 5, "k": {} }"#).unwrap();
    assert_eq!(
        json(&file.to_json().unwrap()),
        json(r#"{ "namespace": 5, "k": {} }"#)
    );
}

#[test]
fn a_ui_file_built_by_hand_writes() {
    let mut file = UiFile {
        namespace: Some("mine".to_owned()),
        ..UiFile::default()
    };
    file.defs.insert(
        DefKey::parse("panel@common.base"),
        json(r#"{ "layer": 2 }"#),
    );
    assert_eq!(
        json(&file.to_json().unwrap()),
        json(r#"{ "namespace": "mine", "panel@common.base": { "layer": 2 } }"#)
    );
    let mut out = Vec::new();
    file.write_json(&mut out, bedrock_addon_json::WriteStyle::default())
        .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), file.to_json().unwrap());
}

#[test]
fn a_defs_list_round_trips_with_its_other_members() {
    let text = r#"{ "ui_defs": [ "ui/b.json", "ui/a.json", 5 ], "note": "kept" }"#;
    let (_, written) = round_trip::<UiDefsList>("ui/_ui_defs.json", text);
    assert_eq!(
        json(&written),
        json(r#"{ "ui_defs": [ "ui/b.json", "ui/a.json", 5 ], "note": "kept" }"#)
    );
}

#[test]
fn a_defs_list_has_its_fixed_path() {
    let (list, _) = round_trip::<UiDefsList>("ui/_ui_defs.json", r#"{ "ui_defs": [] }"#);
    assert_eq!(list.default_path().as_str(), "ui/_ui_defs.json");
}

#[test]
fn a_defs_list_built_by_hand_writes() {
    let built = UiDefsList {
        ui_defs: vec!["ui/mine.json".to_owned()],
        ..UiDefsList::default()
    };
    assert_eq!(
        json(&built.to_json().unwrap()),
        json(r#"{ "ui_defs": ["ui/mine.json"] }"#)
    );
}

#[test]
fn a_defs_list_writes_back_what_its_file_wrote() {
    let list = |text: &str| {
        let (list, written) = round_trip::<UiDefsList>("ui/_ui_defs.json", text);
        assert_eq!(written, json_text(text), "{text}");
        list.into_value()
    };
    // no member is invented for a file without one, and an empty one stays
    assert!(list("{}").ui_defs.is_empty());
    assert!(list(r#"{ "ui_defs": [] }"#).ui_defs.is_empty());
    assert!(list(r#"{ "other": 1 }"#).extra.get("ui_defs").is_none());
    // a value of the wrong type, and an element that is no string, stay as written
    assert!(list(r#"{ "ui_defs": "ui/a.json" }"#).ui_defs.is_empty());
    assert!(list(r#"{ "ui_defs": null }"#).ui_defs.is_empty());
    assert_eq!(
        list(r#"{ "ui_defs": ["ui/a.json", 5, null] }"#).ui_defs,
        ["ui/a.json", "", ""]
    );
    // a list of strings needs no copy beside it
    assert!(list(r#"{ "ui_defs": ["ui/a.json"] }"#).extra.is_empty());
}

#[test]
fn an_edited_defs_list_is_written_from_its_typed_paths() {
    let read = |text: &str| {
        let (list, written) = round_trip::<UiDefsList>("ui/_ui_defs.json", text);
        assert_eq!(written, json_text(text), "{text}");
        list.into_value()
    };
    let mut changed = read(r#"{ "ui_defs": ["ui/a.json", 5] }"#);
    changed.ui_defs.push("ui/b.json".to_owned());
    assert_eq!(
        changed.to_json().unwrap(),
        json_text(r#"{ "ui_defs": ["ui/a.json", "", "ui/b.json"] }"#)
    );
    let mut emptied = read(r#"{ "ui_defs": ["ui/a.json"] }"#);
    emptied.ui_defs.clear();
    assert_eq!(emptied.to_json().unwrap(), "{}\n");
}

#[test]
fn global_variables_round_trip_in_their_order() {
    let text = r#"{ "$b": [1, 0, 0], "$a": { "x": 1 }, "$c": "text" }"#;
    let (globals, written) = round_trip::<GlobalVariables>("ui/_global_variables.json", text);
    let names: Vec<&str> = globals.variables.keys().map(String::as_str).collect();
    assert_eq!(names, ["$b", "$a", "$c"]);
    assert_eq!(json(&written), json(text));
}

#[test]
fn global_variables_have_their_fixed_path() {
    let (globals, _) = round_trip::<GlobalVariables>("ui/_global_variables.json", "{}");
    assert_eq!(globals.default_path().as_str(), "ui/_global_variables.json");
}
