//! Numbers beyond `f32`: where the reader clamps them to the largest finite float with a note,
//! where it refuses them, and where the note and the findings beside it stand.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::Molang;
use bedrock_addon_shared_visual::HeldItemScale;

use crate::common::*;

#[test]
fn a_clamped_scale_leaves_the_path_of_a_later_wrong_type_where_it_is() {
    // An array is no Molang value: the finding is `scripts.scale`'s, not the clamped
    // member's.
    let members = r#""held_item_scale": 1e39, "scripts": {"scale": [1E400]}"#;
    let text = ghost("1.26.0", members);
    clamp_changes_no_other_finding(&text, &[("1e39", "1e30", &scale_at())], entity_findings);
    let found = entity_findings(&text);
    expect_at(
        &found,
        "core/unknown_child_option",
        Severity::Error,
        "minecraft:client_entity/description/scripts/scale",
    );
    expect(
        &found,
        "core/unknown_child_option",
        Severity::Error,
        "unknown child schema option type.  Allowed types: molang",
    );
}

/// The game's schema takes any number where Molang is declared and the loader reads it as a
/// float; we read a number beyond `f32` as the largest finite float of its sign and note it.
#[test]
fn a_named_script_beyond_f32_is_read_as_the_largest_finite_float() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let text = named_scripts_beyond_f32(version);
        let document = loaded(entity(&text, &cx()));
        let scripts = document.description.slots.scripts.as_ref().unwrap();
        assert_eq!(scripts.scale, Some(Molang::Const(f32::MAX)), "{version}");
        assert_eq!(scripts.scalex, Some(Molang::Const(f32::MIN)), "{version}");
        assert_eq!(
            clamp_warnings(document.diagnostics(), &text),
            ["scripts/scale 1e39", "scripts/scalex -1e999"],
            "{version}: {}",
            lines(document.diagnostics()).join("\n")
        );
    }
}

#[test]
fn a_list_condition_beyond_f32_is_clamped_with_a_note() {
    for version in ["1.10.0", "1.26.0"] {
        let text = list_conditions_beyond_f32(version);
        let document = loaded(entity(&text, &cx()));
        assert_eq!(
            clamp_warnings(document.diagnostics(), &text),
            [
                "render_controllers/1/controller.render.b 1e39",
                "scripts/animate/1/walk -1e39"
            ],
            "{version}: {}",
            lines(document.diagnostics()).join("\n")
        );
    }
}

/// Before 1.26.0 the elements of `initialize` and `pre_animation` are Molang: the number is
/// clamped like any (and the 1.10 step then drops it as it drops any number).
#[test]
fn a_script_list_element_beyond_f32_is_clamped_below_1_26_0() {
    for version in ["1.8.0", "1.10.0"] {
        let text = ghost(
            version,
            r#""scripts": {"pre_animation": [1e39, "v.x = 1;"]}"#,
        );
        let document = loaded(entity(&text, &cx()));
        assert_eq!(
            clamp_warnings(document.diagnostics(), &text),
            ["scripts/pre_animation/0 1e39"],
            "{version}: {}",
            lines(document.diagnostics()).join("\n")
        );
    }
}

/// Where the schema declares no number, the number stays the wrong type it is.
#[test]
fn a_number_beyond_f32_where_no_number_is_declared_is_not_clamped() {
    for text in [
        ghost("1.26.0", r#""scripts": {"pre_animation": [1e39]}"#),
        ghost(
            "1.8.0",
            r#""render_controllers": [{"controller.render.b": 1e39}]"#,
        ),
    ] {
        let d = rejected(entity(&text, &cx()));
        assert!(
            clamp_warnings(&d, &text).is_empty(),
            "{}",
            lines(&d).join("\n")
        );
    }
}

#[test]
fn a_number_beyond_f32_in_an_undeclared_member_is_that_member_s_finding_alone() {
    let text = ghost("1.8.0", r#""scripts": {"hide_held_items": 1e39}"#);
    let d = rejected(entity(&text, &cx()));
    assert_eq!(d.len(), 1, "{}", lines(&d).join("\n"));
    expect_at(
        &d,
        NOT_VALID,
        Severity::Error,
        "minecraft:client_entity/description/scripts/hide_held_items",
    );
    assert!(clamp_warnings(&d, &text).is_empty());
}

#[test]
fn the_largest_float_itself_is_read_without_a_note() {
    let document = loaded(entity(
        &ghost("1.26.0", r#""scripts": {"scale": 3.4028235e38}"#),
        &cx(),
    ));
    silent(document.diagnostics());
}

/// The clamp of `min_engine_version` at the top level: a number no double holds there loads,
/// and nothing is told. The attachable's twin of the schema keeps the largest finite double
/// with a warning; the client entity does not clamp there.
#[test]
fn a_number_no_double_holds_in_min_engine_version_is_not_clamped() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let document = loaded(entity(
            &ghost(version, r#""min_engine_version": [1e999, 0, 0]"#),
            &cx(),
        ));
        assert!(document.description.min_engine_version.is_some());
        assert_eq!(lines(document.diagnostics()), [""; 0], "{version}");
    }
}

/// The clamped number is found by its place, not by its text: only the scale is replaced,
/// and the note is on the scale's own token.
#[test]
fn a_clamped_number_is_located_by_its_path_when_its_text_occurs_before_it() {
    let text = scale_after_its_own_text();
    assert_eq!(text.matches("1e39").count(), 4);
    let document = loaded(entity(&text, &cx()));
    assert_eq!(
        document.description.slots.held_item_scale,
        Some(HeldItemScale::Number(f32::MAX))
    );
    let found: Vec<_> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/invalid_value")
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{}",
        lines(document.diagnostics()).join("\n")
    );
    assert_eq!(
        found[0].location.json_path.to_string(),
        "minecraft:client_entity/description/held_item_scale"
    );
    let span = found[0].location.span.expect("the number's token");
    assert_eq!(span.offset as usize, text.rfind("1e39").unwrap());
    assert_eq!(span.len, 4);
}
