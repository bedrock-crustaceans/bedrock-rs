//! `held_item_scale`: the format versions that declare it, the scale a value gives, and a number
//! beyond `f32`, which is read as the largest finite float of its sign with a note at its token
//! that moves no other finding.

use bedrock_addon_core::diagnostic::{Kind, Severity};
use bedrock_addon_shared_visual::HeldItemScale;
use bedrock_addon_test_support::none_of_kind;

use crate::common::*;

#[test]
fn held_item_scale_is_no_member_below_1_26_0() {
    for version in ["1.8.0", "1.10.0"] {
        let d = rejected(entity(&ghost(version, r#""held_item_scale": 2.0"#), &cx()));
        expect(&d, NOT_VALID, Severity::Error, &child("held_item_scale"));
    }
}

#[test]
fn held_item_scale_is_read_from_1_26_0() {
    let document = loaded(entity(&ghost("1.26.0", r#""held_item_scale": 2.0"#), &cx()));
    assert_eq!(document.held_item_scale(), 2.0);
    silent(document.diagnostics());
}

/// The game stores a scale only above zero, so the scale stays 1.0; the value is kept as
/// written.
#[test]
fn a_held_item_scale_at_or_below_zero_scales_by_one_and_is_kept_as_written() {
    for (written, value) in [("0", 0.0), ("-1.5", -1.5)] {
        let members = format!(r#""held_item_scale": {written}"#);
        let document = loaded(entity(&ghost("1.26.0", &members), &cx()));
        assert_eq!(document.held_item_scale(), 1.0, "{written}");
        assert_eq!(
            document.description.slots.held_item_scale,
            Some(HeldItemScale::Number(value)),
            "{written}"
        );
    }
}

#[test]
fn a_held_item_scale_just_above_zero_is_the_scale() {
    let document = loaded(entity(
        &ghost("1.26.0", r#""held_item_scale": 0.25"#),
        &cx(),
    ));
    none_of_kind(document.diagnostics(), Kind::InvalidValue);
    assert_eq!(document.held_item_scale(), 0.25);
}

#[test]
fn an_absent_held_item_scale_is_one_and_says_nothing() {
    let document = loaded(entity(&ghost("1.26.0", ""), &cx()));
    silent(document.diagnostics());
    assert_eq!(document.held_item_scale(), 1.0);
}

/// The game's schema takes any number and the loader reads it as a float; we read a number
/// beyond `f32` as the largest finite float of its sign and note it at the member.
#[test]
fn a_held_item_scale_beyond_f32_is_read_as_the_largest_finite_float_with_a_note() {
    for (written, expected) in [("1e39", f32::MAX), ("1e999", f32::MAX), ("-1e39", f32::MIN)] {
        let members = format!(r#""held_item_scale": {written}"#);
        let document = loaded(entity(&ghost("1.26.0", &members), &cx()));
        assert_eq!(
            document.description.slots.held_item_scale,
            Some(HeldItemScale::Number(expected)),
            "{written}"
        );
        assert!(
            document
                .diagnostics()
                .iter()
                .any(|f| f.code.id() == "core/invalid_value"
                    && f.severity == Severity::Info
                    && f.location.json_path.to_string() == scale_at()
                    && f.code.to_string() == "invalid value"),
            "{written}: {}",
            lines(document.diagnostics()).join("\n")
        );
    }
}

#[test]
fn the_largest_finite_float_as_held_item_scale_is_read_without_a_finding() {
    let members = format!(r#""held_item_scale": {:?}"#, f32::MAX);
    let document = loaded(entity(&ghost("1.26.0", &members), &cx()));
    silent(document.diagnostics());
}

/// Before 1.26.0 `held_item_scale` is an undeclared member, whatever its value: one finding,
/// and no clamp.
#[test]
fn a_held_item_scale_beyond_f32_where_it_is_no_member_is_that_member_s_finding_alone() {
    for version in ["1.8.0", "1.10.0", "1.21.0"] {
        let d = rejected(entity(&ghost(version, r#""held_item_scale": 1e39"#), &cx()));
        expect(
            &d,
            NOT_VALID,
            Severity::Error,
            "child 'held_item_scale' not valid here.",
        );
        assert_eq!(d.len(), 1, "{version}: {}", lines(&d).join("\n"));
    }
}

/// The span of a wrong type after the clamped scale is the member's value, in the file's own
/// bytes, as with a scale in range.
#[test]
fn a_clamped_scale_leaves_the_span_of_a_later_wrong_type_where_it_is() {
    let text = &format!(
        r#"{{
  "format_version": "1.26.0",
  "{PAYLOAD}": {{
    "description": {{
      "identifier": "demo:ghost",
      "held_item_scale": 1e39,
      "textures": {{
        "default": "textures/ghost"
      }},
      "hide_armor": 3
    }}
  }}
}}"#
    );
    clamp_changes_no_other_finding(text, &[("1e39", "1e30", &scale_at())], entity_findings);
    let found = entity_findings(text);
    let wrong = find(&found, "core/unknown_child_option", Severity::Error).unwrap();
    let span = wrong.location.span.unwrap();
    let covered = &text[span.offset as usize..][..span.len as usize];
    assert!(
        text[..span.offset as usize].ends_with("\"hide_armor\": ")
            || covered.contains("hide_armor"),
        "{covered:?}"
    );
}

/// Comments before the scale, some with numbers in them, move none of the findings after it,
/// whether they refuse the document or not.
#[test]
fn a_clamped_scale_after_a_comment_leaves_every_later_finding_where_it_is() {
    for (beyond, within) in [("1e39", "1e30"), ("-1e39", "-1e30"), ("1e999", "1e-09")] {
        // Marks the members that refuse the document.
        const REJECTED: &str = "/*rejected*/";
        for later in [
            r#"/*rejected*/"spawn_egg": {"texture_index": 1.5}"#,
            r#"/*rejected*/"scripts": {"animate": ["walk", {"walk": []}]}"#,
            r#"/*rejected*/"render_controllers": ["a", 7]"#,
            r#"/*rejected*/"materials": {"default": {"x": 1}}"#,
            r#"/*rejected*/"unknown_member": 1"#,
            r#""scripts": {"pre_animation": ["1 +"], "animate": ["missing"]}"#,
            r#""hide_armor": true"#,
        ] {
            // A document that loads with a scale below zero names the value read in the
            // scale's own finding, which is the clamped one: not the same text, by design.
            if beyond.starts_with('-') && !later.contains(REJECTED) {
                continue;
            }
            let later = later.replace(REJECTED, "");
            let text = format!(
                r#"{{"format_version": "1.26.0", "{PAYLOAD}": {{
  /* a comment
     over two lines, with a number: 1e40 */
  "description": {{
    "identifier": "demo:ghost", // 1e41
    "spawn_egg": {{ "texture": "spawn_egg" }},
    "held_item_scale": /* here */ {beyond},
    {later}
  }}
}}}}"#
            );
            clamp_changes_no_other_finding(
                &text,
                &[(beyond, within, &scale_at())],
                entity_findings,
            );
        }
    }
}

/// The same characters in a comment, a string value, a key and an earlier member: only the
/// member's own token is the number.
#[test]
fn a_clamped_scale_whose_text_occurs_earlier_is_noted_at_its_own_token() {
    for token in ["1e999", "1e39", "-1e39"] {
        let (text, at) = scale_after_its_text_elsewhere(token);
        let document = loaded(entity(&text, &cx()));
        clamp_warning_is_at(document.diagnostics(), &scale_at(), at, token.len());
        let limit = if token.starts_with('-') {
            f32::MIN
        } else {
            f32::MAX
        };
        assert_eq!(
            document.description.slots.held_item_scale,
            Some(HeldItemScale::Number(limit))
        );
    }
}

#[test]
fn the_text_of_a_clamped_scale_elsewhere_in_the_file_is_read_as_written() {
    for token in ["1e999", "1e39", "-1e39"] {
        let (text, _) = scale_after_its_text_elsewhere(token);
        let document = loaded(entity(&text, &cx()));
        let textures = &document.description.slots.textures;
        assert_eq!(textures["default"].as_str(), format!("textures/{token}"));
        assert_eq!(textures[token].as_str(), token);
    }
}

/// A wrong type after a clamped scale whose text occurs earlier is where it is with a scale in
/// range of the same length.
#[test]
fn a_wrong_type_after_a_clamped_scale_whose_text_occurs_earlier_is_where_it_is() {
    let member = "\"held_item_scale\": ";
    for token in ["1e999", "1e39", "-1e39"] {
        let (text, _) = scale_after_its_text_elsewhere(token);
        let wrong = text.replace("\"queryable_geometry\": \"", "\"hide_armor\": \"");
        let in_range = wrong.replace(
            &format!("{member}{token}"),
            &format!("{member}{}", &"0.25000"[..token.len()]),
        );
        let spans = |text: &str| -> Vec<String> {
            findings(entity(text, &cx()))
                .iter()
                .filter(|f| f.severity == Severity::Error)
                .map(|f| spanned(f, text))
                .collect()
        };
        assert_eq!(spans(&wrong), spans(&in_range));
        assert_eq!(spans(&wrong).len(), 1);
    }
}

/// Whatever stands around the token, as the last member or not, the token alone is the number.
#[test]
fn a_clamped_scale_is_noted_at_its_token_whatever_stands_around_it() {
    for (before, after) in [
        ("", " /* after */"),
        ("", " // after\n"),
        ("/* before */ ", " /* after */ "),
        ("\n\t", "\n\t"),
        ("", ""),
    ] {
        let text = format!(
            r#"{{"format_version": "1.26.0", "{PAYLOAD}": {{"description": {{"identifier": "demo:ghost", "held_item_scale":{before}1e39{after}, "hide_armor": true}}}}}}"#
        );
        let document = loaded(entity(&text, &cx()));
        clamp_warning_is_at(
            document.diagnostics(),
            &scale_at(),
            text.find("1e39").unwrap(),
            4,
        );
        assert_eq!(
            document.description.slots.held_item_scale,
            Some(HeldItemScale::Number(f32::MAX))
        );
        let last = text.replace(r#", "hide_armor": true"#, "");
        let document = loaded(entity(&last, &cx()));
        clamp_warning_is_at(
            document.diagnostics(),
            &scale_at(),
            last.find("1e39").unwrap(),
            4,
        );
    }
}
