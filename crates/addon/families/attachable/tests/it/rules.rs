//! The findings of a file read alone: where the content log places them.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_family_attachable::Attachable;
use bedrock_addon_test_support::{assert_located, read_alone};

use crate::common::*;

const PATH: &str = "attachables/a.json";

/// Whether `text` loaded, and its findings.
fn read(text: &str) -> (bool, Vec<Diagnostic>) {
    read_alone::<Attachable>(PATH, text)
}

#[test]
fn the_findings_of_an_unknown_member_carry_the_file_and_pack() {
    // Loaded or refused, as the family grades an unknown member.
    let (_, findings) = read(
        r#"{"format_version": "1.10.0", "minecraft:attachable": {"description": {"identifier": "demo:a", "extra": 1}}}"#,
    );
    assert_located(&findings, PATH);
}

#[test]
fn the_findings_of_a_refused_file_carry_the_file_and_pack() {
    let (loaded, findings) = read("{");
    assert!(!loaded);
    assert_located(&findings, PATH);
}

#[test]
fn an_empty_identifier_is_refused() {
    let d = rejected(attachable(&doc("1.10.0", r#"{"identifier": ""}"#), &cx()));
    expect_at(
        &d,
        "visual/missing_identifier",
        Severity::Error,
        &format!("{PAYLOAD}/description/identifier"),
    );
}

/// The game's text names the value written; the document still loads.
#[test]
fn a_held_item_scale_at_or_below_zero_is_an_error() {
    // The file's path as the documents are loaded (`common::PATH`).
    let path = crate::common::PATH;
    for written in ["0", "-1.5"] {
        let members = format!(r#""held_item_scale": {written}"#);
        let document = loaded(attachable(&ghost("1.26.0", &members), &cx()));
        expect(
            document.diagnostics(),
            "visual/held_item_scale_invalid",
            Severity::Error,
            &format!(
                "In file '{path}', parameter \"held_item_scale\" has invalid value: must be greater than zero, was '{written}'."
            ),
        );
    }
}

/// The game reads an empty object through the start of an empty member list and says nothing;
/// we note it once, at the entry, as information: the file loads.
#[test]
fn an_empty_render_controller_object_is_noted_at_its_entry() {
    let members = r#""render_controllers": ["controller.render.a", {}, {"controller.render.b": "q.is_baby"}]"#;
    for version in ["1.10.0", "1.26.0"] {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        only_info_at(
            document.diagnostics(),
            "core/invalid_value",
            &format!("{PAYLOAD}/description/render_controllers/1"),
        );
    }
    // Alone in its list too.
    let document = loaded(attachable(
        &ghost("1.10.0", r#""render_controllers": [{}]"#),
        &cx(),
    ));
    only_info_at(
        document.diagnostics(),
        "core/invalid_value",
        &format!("{PAYLOAD}/description/render_controllers/0"),
    );
}

#[test]
fn an_empty_animate_object_is_noted_at_its_entry() {
    let members = r#""animations": {"a": "animation.a", "b": "animation.b"}, "scripts": {"animate": ["a", {}, {"b": "q.is_baby"}, {}]}"#;
    for version in ["1.10.0", "1.26.0"] {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        let d = document.diagnostics();
        for index in [1, 3] {
            expect_at(
                d,
                "core/invalid_value",
                Severity::Info,
                &format!("{PAYLOAD}/description/scripts/animate/{index}"),
            );
        }
        let told = d.at_least(Severity::Warning).count();
        assert_eq!(told, 0, "{}", lines(d).join("\n"));
    }
}

/// An entry after an empty one is told at the index the file has.
#[test]
fn an_animate_entry_after_an_empty_one_is_noted_at_its_own_index() {
    let members = r#""scripts": {"animate": [{}, "missing"]}"#;
    let document = loaded(attachable(&ghost("1.26.0", members), &cx()));
    expect_at(
        document.diagnostics(),
        "core/unresolved_reference",
        Severity::Info,
        &format!("{PAYLOAD}/description/scripts/animate/1"),
    );
}

/// String entries compare with the animations in lower case, object keys as written.
#[test]
fn an_animate_entry_that_names_no_animation_is_noted() {
    let members = r#""animations": {"Walk": "animation.walk"}, "scripts": {"animate": ["WALK", {"walk": "1"}, "run", {"Walk": "1"}]}"#;
    let document = loaded(attachable(&ghost("1.26.0", members), &cx()));
    let unresolved: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/unresolved_reference")
        .map(|f| {
            assert_eq!(f.severity, Severity::Info);
            f.location.json_path.to_string()
        })
        .collect();
    assert_eq!(
        unresolved,
        [
            format!("{PAYLOAD}/description/scripts/animate/2"),
            format!("{PAYLOAD}/description/scripts/animate/3")
        ]
    );
}
