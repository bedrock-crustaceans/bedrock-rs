//! The root members of an item beside `format_version` and `minecraft:item`: a root
//! `use_beta_features`, which no 1.26.60 string names, and any third member. Each is a root
//! member nothing reads, told where it is as an information of ours (the game says nothing of
//! it), and the item loads.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};

use crate::item::common::*;

/// The `UnrecognizedField` findings of `d`: their paths and severities.
fn unknown(d: &Diagnostics) -> Vec<(String, Severity)> {
    d.iter()
        .filter(|f| f.code.id() == "core/unrecognized_field")
        .map(|f| (f.location.json_path.to_string(), f.severity))
        .collect()
}

/// The findings above information of `d`: their paths and codes.
fn told(d: &Diagnostics) -> Vec<(String, &'static str)> {
    above_info(d)
        .into_iter()
        .map(|f| (f.location.json_path.to_string(), f.code.id()))
        .collect()
}

/// The unknown members of `d`, as `path code severity` lines.
fn unknown_lines(d: &Diagnostics) -> Vec<String> {
    unknown_members(d)
        .iter()
        .map(|f| format!("{} {} {:?}", f.location.json_path, f.code.id(), f.severity))
        .collect()
}

/// A root `use_beta_features` neither gates the item nor refuses it, whatever its value and
/// whatever the format: no 1.26.60 path counts the root's members.
#[test]
fn a_root_use_beta_features_neither_gates_nor_rejects() {
    for (version, components, flag) in [
        ("1.10", "", "true"),
        ("1.21.0", r#""minecraft:max_stack_size": 1"#, "true"),
        ("1.21.50", r#""minecraft:icon": "stick""#, "true"),
        ("1.21.50", r#""minecraft:icon": "stick""#, "false"),
        ("1.21.50", r#""minecraft:icon": "stick""#, "7"),
        ("1.21.60", r#""minecraft:icon": "stick""#, "7"),
    ] {
        let text = item(version, "demo:x", components).replacen(
            '{',
            &format!(r#"{{"use_beta_features": {flag}, "#),
            1,
        );
        let document = loads(&text, &third_party());
        assert_eq!(told(document.diagnostics()), [], "{version} {flag}");
        assert_eq!(
            unknown(document.diagnostics()),
            [("use_beta_features".to_owned(), Severity::Info)],
            "{version} {flag}"
        );
    }
}

/// A doubled root `use_beta_features` is one root member nothing reads, told once.
#[test]
fn a_doubled_use_beta_features_is_read_as_its_last_copy() {
    let text = r#"{"format_version": "1.21.60", "use_beta_features": true, "use_beta_features": false, "minecraft:item": {"description": {"identifier": "demo:x"}, "components": {}}}"#;
    let item = loads(text, &third_party());
    assert_eq!(
        unknown_lines(item.diagnostics()),
        ["use_beta_features core/unrecognized_field Info"]
    );
}

/// A root `use_beta_features` with comments around it (between its value and the comma that
/// follows, between the comma before it and its key, between its key and its colon) is one
/// root member nothing reads, told at its key.
#[test]
fn a_root_use_beta_features_is_taken_out_with_comments_around_it() {
    let rest = r#""format_version": "1.21.60", "minecraft:item": {"description": {"identifier": "demo:x"}, "components": {}}"#;
    for text in [
        format!(r#"{{"use_beta_features": true /* the toggle */, {rest}}}"#),
        format!("{{\"use_beta_features\": true // the toggle\n, {rest}}}"),
        format!(r#"{{{rest}, /* a, b */ "use_beta_features": true}}"#),
        format!("{{{rest}, // a, b\n \"use_beta_features\": true /* c */}}"),
        format!(r#"{{"use_beta_features" /* "use_beta_features" */ : true, {rest}}}"#),
    ] {
        let item = loads(&text, &third_party());
        assert_eq!(
            unknown_lines(item.diagnostics()),
            ["use_beta_features core/unrecognized_field Info"],
            "{text}"
        );
    }
}

/// A root `use_beta_features` whose key is written with an escape is that member, told under
/// its name.
#[test]
fn a_root_use_beta_features_written_with_an_escape_is_taken_out() {
    let text = r#"{"format_version": "1.21.60", "use_beta_features": true, "minecraft:item": {"description": {"identifier": "demo:x"}, "components": {}}}"#;
    let item = loads(text, &third_party());
    assert_eq!(
        unknown_lines(item.diagnostics()),
        ["use_beta_features core/unrecognized_field Info"]
    );
}

/// Any third root member neither refuses nor gates an item.
#[test]
fn a_third_root_member_does_not_reject_an_item() {
    let text = item("1.26.30", "demo:x", r#""minecraft:icon": "stick""#).replacen(
        '{',
        r#"{"demo:note": {"a": 1}, "#,
        1,
    );
    let document = loads(&text, &third_party());
    assert_eq!(told(document.diagnostics()), []);
    assert_eq!(
        unknown(document.diagnostics()),
        [("demo:note".to_owned(), Severity::Info)]
    );
}

/// A root member is no member of the payload: the strict 1.26.50 slice does not refuse it.
#[test]
fn a_third_root_member_does_not_reject_a_1_26_50_item() {
    let text = item("1.26.50", "demo:x", r#""minecraft:icon": "stick""#).replacen(
        '{',
        r#"{"note": 1, "#,
        1,
    );
    loads(&text, &third_party());
}
