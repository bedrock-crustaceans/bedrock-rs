//! The sides of the box beyond `f32`: read as the largest finite float with a note, refused
//! where no double holds them, and the note and the findings beside it where they are.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_entity_client_atomic::AabbDimensions;

use crate::common::*;

/// The game reads the sides as floats; we read a side beyond `f32` as the largest finite
/// float and note it.
#[test]
fn a_box_side_beyond_f32_is_read_as_the_largest_finite_float_with_a_note() {
    let at = "minecraft:atomic_client_entity/components/minecraft:aabb_dimensions";
    let document = loaded(atomic(&boxed("1e39", "1e300"), &cx()));
    assert_eq!(
        document.aabb_dimensions(),
        Some(&AabbDimensions::new(f32::MAX, f32::MAX))
    );
    expect_at(
        document.diagnostics(),
        "core/invalid_value",
        Severity::Info,
        &format!("{at}/width"),
    );
    expect_at(
        document.diagnostics(),
        "core/invalid_value",
        Severity::Info,
        &format!("{at}/height"),
    );
}

/// A number no double holds refuses the document, as the game's JSON parser does.
#[test]
fn a_box_side_no_double_holds_refuses_the_document() {
    let d = rejected(atomic(&boxed("1e39", "1e999"), &cx()));
    expect(
        &d,
        "core/document_json",
        Severity::Error,
        "Failed to parse the Minecraft Document JSON: Number too big to be stored in double.",
    );
}

/// Below zero it is still below zero: the constraint refuses it.
#[test]
fn a_box_side_beyond_f32_below_zero_is_refused_by_the_constraint() {
    let d = rejected(atomic(&boxed("-1e39", "1"), &cx()));
    expect(
        &d,
        "entity_client_atomic/not_negative_text",
        Severity::Error,
        NOT_NEGATIVE,
    );
    expect_at(
        &d,
        "entity_client_atomic/not_negative_text",
        Severity::Error,
        WIDTH_AT,
    );
}

#[test]
fn two_clamped_sides_leave_every_later_finding_where_it_is() {
    for later in [
        r#""render_controllers": [1]"#,
        r#""scripts": {"animate": ["idle", {"idle": "1.0"}]}"#,
        r#""materials": {"default": 3}"#,
        r#""hide_armor": true"#,
        r#""render_controllers": ["a", {"b": "1.0"}]"#,
        r#""geometry": {"default": "geometry.wisp"}"#,
    ] {
        let text = format!(
            r#"{{
  "format_version": "beta",
  "minecraft:atomic_client_entity": {{
    "components": {{
      /* the box,
         over two lines: 1e40 */
      "minecraft:aabb_dimensions": {{ "width": 1e39, // wide
        "height": 1e300 }}
    }},
    "description": {{
      "identifier": "demo:wisp",
      {later}
    }}
  }}
}}"#
        );
        clamp_changes_no_other_finding(
            &text,
            &[("1e39", "1e30", WIDTH_AT), ("1e300", "1e-09", HEIGHT_AT)],
            atomic_findings,
        );
    }
}

/// One side beyond `f32`, the other of the wrong type or below zero, in either order.
#[test]
fn a_clamped_side_leaves_a_finding_between_and_after_the_sides_where_it_is() {
    for (sides, beyond, within, at) in [
        (
            r#""width": 1e39, "height": "tall""#,
            "1e39",
            "1e30",
            WIDTH_AT,
        ),
        (r#""width": [], "height": 1e39"#, "1e39", "1e30", HEIGHT_AT),
        (r#""width": 1e39, "height": -1"#, "1e39", "1e30", WIDTH_AT),
        (
            r#""height": -1e39, "width": -2"#,
            "-1e39",
            "-1e30",
            HEIGHT_AT,
        ),
        (r#""width": 1e39"#, "1e39", "1e30", WIDTH_AT),
    ] {
        let text = wisp(
            "",
            &format!(r#""components": {{"minecraft:aabb_dimensions": {{{sides}}}}}"#),
        );
        clamp_changes_no_other_finding(&text, &[(beyond, within, at)], atomic_findings);
    }
}

/// Both sides are the same characters, which also stand in a comment, in string values and
/// in a key before them: each note is on its own member's token, and every other occurrence
/// is read as written.
#[test]
fn clamped_sides_whose_text_occurs_earlier_are_found_at_their_members() {
    for token in ["1e39", "1e300"] {
        let text = sides_after_their_own_text(token);
        let position = |member: &str| text.rfind(member).unwrap() + member.len();
        let (height, width) = (position("\"height\": "), position("\"width\": "));
        assert!(text.find(token).unwrap() < height && height < width);
        let document = loaded(atomic(&text, &cx()));
        clamp_warning_is_at(document.diagnostics(), HEIGHT_AT, height, token.len());
        clamp_warning_is_at(document.diagnostics(), WIDTH_AT, width, token.len());
        // The script is not compiled without the check, which the load tells once.
        let told = |code: &'static str| {
            document
                .diagnostics()
                .iter()
                .filter(move |f| f.code.id() == code)
                .count()
        };
        assert_eq!(told("core/invalid_value"), 2);
        assert_eq!(
            document.diagnostics().len(),
            2 + told("core/molang_not_checked")
        );
        assert_eq!(
            document.aabb_dimensions(),
            Some(&AabbDimensions::new(f32::MAX, f32::MAX))
        );
        let d = &document.description;
        assert_eq!(d.materials.as_ref().unwrap()[token].as_str(), token);
    }
}
