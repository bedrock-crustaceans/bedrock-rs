//! Round trips: of the newest shape, of older documents once upgraded and as written, and what
//! write-back keeps and never invents.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::{Content, JsonDocument as _};
use bedrock_addon_core::id::AttachableId;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_attachable::history::AttachableHistory;
use bedrock_addon_family_attachable::{Attachable, Description};
use bedrock_addon_test_support::json::strict as json;

use crate::common::*;

#[test]
fn the_full_1_26_0_shape_round_trips() {
    let text = fixture("upgrade_from_1_10_0.after.json");
    let document = loaded(attachable(&text, &cx()));
    let written = round_trip(&document, |text| attachable(text, &cx()));
    assert_eq!(json(&written), json(&text));
}

/// Written back, the newest shape is the document that was read.
#[test]
fn the_newest_shape_is_written_back_as_read() {
    let text = fixture("wand_at_1_26_0.json");
    let document = loaded(attachable(&text, &cx()));
    let written = round_trip(&document, |text| attachable(text, &cx()));
    assert_eq!(json(&written), json(&text));
}

/// A minimal document writes its identifier and nothing else.
#[test]
fn a_minimal_document_writes_its_identifier_alone() {
    let document = loaded(attachable(&ghost("1.26.0", ""), &cx()));
    let written = round_trip(&document, |text| attachable(text, &cx()));
    assert_eq!(
        json(&written),
        json(
            r#"{"format_version": "1.26.0", "minecraft:attachable": {"description": {"identifier": "demo:ghost"}}}"#
        )
    );
}

#[test]
fn an_attachable_built_from_its_identifier_writes_as_the_minimal_document() {
    let document = loaded(attachable(&ghost("1.26.0", ""), &cx()));
    let written = round_trip(&document, |text| attachable(text, &cx()));
    let built = Attachable::new(AttachableId::parse("demo:ghost"));
    assert_eq!(built.to_json().unwrap(), written);
    assert_eq!(
        built.description,
        Description::new(AttachableId::parse("demo:ghost"))
    );
}

/// A written `false` and an empty object the schema allows are kept where the member has a
/// presence of its own.
#[test]
fn a_written_false_or_empty_object_is_written_back() {
    let members = r#""particle_effects": {}, "enable_attachables": false, "spawn_egg": {}, "scripts": {}, "render_controllers": []"#;
    let document = loaded(attachable(&ghost("1.26.0", members), &cx()));
    let written = round_trip(&document, |text| attachable(text, &cx()));
    assert_eq!(json(&written), json(&ghost("1.26.0", members)));
}

#[test]
fn held_item_scale_is_written_as_the_shortest_number_that_reads_back() {
    // 2.678 must not come back as 2.677999973297119.
    let document = loaded(attachable(
        &ghost("1.26.0", r#""held_item_scale": 2.678"#),
        &cx(),
    ));
    let written = round_trip(&document, |text| attachable(text, &cx()));
    assert!(
        written.contains("\"held_item_scale\": 2.678\n"),
        "{written}"
    );
}

#[test]
fn an_integer_held_item_scale_is_written_as_a_real() {
    // the variant keeps no token kind.
    let document = loaded(attachable(
        &ghost("1.26.0", r#""held_item_scale": 2"#),
        &cx(),
    ));
    let written = round_trip(&document, |text| attachable(text, &cx()));
    assert!(written.contains("\"held_item_scale\": 2.0\n"), "{written}");
}

#[test]
fn a_stamp_newer_than_1_26_0_is_written_as_it_is() {
    let document = loaded(attachable(&ghost("1.26.30", ""), &cx()));
    assert_eq!(document.format_version, FormatVersion::new(1, 26, 30));
    assert!(document.to_json().unwrap().contains(r#""1.26.30""#));
}

/// An upgraded document is written at 1.26.0.
#[test]
fn an_upgraded_document_is_written_at_1_26_0() {
    let old = loaded(attachable(&ghost("1.10.0", ""), &cx()));
    assert_eq!(old.format_version, FormatVersion::new(1, 26, 0));
    assert!(old.to_json().unwrap().contains(r#""1.26.0""#));
}

/// A value built with an older stamp is still written as the shape it is.
#[test]
fn a_value_built_with_an_older_stamp_is_written_at_1_26_0() {
    let stale = Attachable {
        format_version: FormatVersion::new(1, 10, 0),
        ..Attachable::new(AttachableId::parse("demo:ghost"))
    };
    assert!(stale.to_json().unwrap().contains(r#""1.26.0""#));
}

#[test]
fn an_upgraded_document_written_at_1_26_reads_back_to_the_same_value() {
    for name in [
        "vanilla/diamond_helmet.json",
        "vanilla/diamond_helmet.player.json",
        "upgrade_from_1_10_0.before.json",
    ] {
        let document = loaded(attachable(&fixture(name), &cx()));
        round_trip(&document, |text| attachable(text, &cx()));
    }
}

/// Lower-cased scripts are written lower-cased, so the 1.26.0 text means what the old one did.
#[test]
fn lower_cased_scripts_are_written_lower_cased() {
    let members = r#""scripts": {"pre_animation": ["Variable.X = 1;"], "scale": "Query.Is_Baby"}"#;
    let document = loaded(attachable(&ghost("1.16.0", members), &cx()));
    let written = round_trip(&document, |text| attachable(text, &cx()));
    assert!(written.contains("variable.x = 1;"), "{written}");
    assert!(written.contains("query.is_baby"), "{written}");
}

/// Read as written, a document keeps its own struct and is written back as it was read.
#[test]
fn a_document_read_as_written_is_written_back_in_its_own_version() {
    let before = fixture("vanilla/diamond_helmet.json");
    let written = loaded(Attachable::parse_as_written(
        &PackPath::from_static(PATH),
        before.as_bytes(),
        &cx(),
    ));
    assert!(matches!(written.value(), AttachableHistory::V1_8_0(_)));
    assert_eq!(written.parsed_version(), FormatVersion::new(1, 8, 0));
    assert_eq!(json(&written.to_json().unwrap()), json(&before));
}

#[test]
fn every_version_round_trips_as_written() {
    for name in [
        "vanilla/diamond_helmet.json",
        "vanilla/diamond_helmet.player.json",
        "vanilla/trident.entity.json",
        "upgrade_from_1_10_0.before.json",
        "upgrade_from_1_10_0.after.json",
    ] {
        let text = fixture(name);
        let path = PackPath::from_static(PATH);
        let written = loaded(Attachable::parse_as_written(&path, text.as_bytes(), &cx()));
        let out = written.to_json().unwrap();
        // The version is written in full: vanilla's trident says "1.10".
        let text = text.replace(
            r#""format_version": "1.10","#,
            r#""format_version": "1.10.0","#,
        );
        assert_eq!(json(&out), json(&text), "{name}");
        let again = loaded(Attachable::parse_as_written(&path, out.as_bytes(), &cx()));
        assert_eq!(again.value(), written.value(), "{name}");
    }
}

/// A script the compile check drops is not written back; the rest round-trips.
#[cfg(feature = "molang")]
#[test]
fn a_dropped_script_is_not_written_back_and_the_rest_round_trips() {
    let members = r#""scripts": {"pre_animation": ["1 +"], "scale": "2.0"}"#;
    let document = loaded(attachable(&ghost("1.26.0", members), &cx()));
    let text = document.to_json().unwrap();
    assert!(!text.contains("pre_animation"), "{text}");
    assert!(text.contains("\"scale\""), "{text}");
}

/// The written text holds the empty entry and reads back to the same value with the same note:
/// a fixed point.
#[test]
fn an_empty_render_controller_object_is_written_back_and_noted_again() {
    let members = r#""render_controllers": ["controller.render.a", {}, {"controller.render.b": "q.is_baby"}]"#;
    for version in ["1.10.0", "1.26.0"] {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        let text = round_trip(&document, |text| attachable(text, &cx()));
        only_info_at(
            loaded(attachable(&text, &cx())).diagnostics(),
            "core/invalid_value",
            &format!("{PAYLOAD}/description/render_controllers/1"),
        );
    }
}

#[test]
fn an_empty_animate_object_is_written_back_and_reads_without_a_warning() {
    let members = r#""animations": {"a": "animation.a", "b": "animation.b"}, "scripts": {"animate": ["a", {}, {"b": "q.is_baby"}, {}]}"#;
    for version in ["1.10.0", "1.26.0"] {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        let text = round_trip(&document, |text| attachable(text, &cx()));
        let again = loaded(attachable(&text, &cx()));
        assert_eq!(again.diagnostics().at_least(Severity::Warning).count(), 0);
    }
}

/// What was read clamped is written, and reads back equal without the note.
#[test]
fn a_held_item_scale_clamped_beyond_f32_is_written_and_reads_back_without_the_note() {
    for written in ["1e39", "1e999", "-1e39"] {
        let members = format!(r#""held_item_scale": {written}"#);
        let document = loaded(attachable(&ghost("1.26.0", &members), &cx()));
        let text = Content::to_json(document.value()).unwrap();
        let again = loaded(attachable(&text, &cx()));
        assert_eq!(again.value(), document.value());
        assert!(
            again
                .diagnostics()
                .iter()
                .all(|f| f.code.to_string() != "invalid value"),
            "{text}"
        );
    }
}

/// Every other occurrence of a clamped scale's text is written as the author wrote it.
#[test]
fn the_text_of_a_clamped_scale_elsewhere_in_the_file_is_written_as_written() {
    for token in ["1e999", "1e39", "-1e39"] {
        let (text, _) = scale_after_its_text_elsewhere(token);
        let document = loaded(attachable(&text, &cx()));
        let written = document.to_json().unwrap();
        for kept in [
            format!(r#""min_engine_version": "{token}""#),
            format!(r#""default": "textures/{token}""#),
            format!(r#""{token}": "{token}""#),
            format!(r#""a": "held_item_scale: {token}""#),
            format!(r#""queryable_geometry": "{token}""#),
        ] {
            assert!(written.contains(&kept), "{kept} in {written}");
        }
        assert_eq!(written.matches(token).count(), 6, "{written}");
    }
}
