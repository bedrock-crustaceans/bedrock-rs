//! Writing a client entity back: round trips of the fixtures and the game's files, the version
//! written, what write-back keeps and what it never invents, and a value no file can hold.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::{Content, JsonDocument as _};
use bedrock_addon_core::id::{EntityId, MaterialId};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_entity_client::{Description, EntityClient};
use bedrock_addon_json::{EncodeError, Value, WriteStyle};
use bedrock_addon_test_support::json;

use crate::common::*;

mod seeded;

#[test]
fn every_version_round_trips_as_written() {
    for name in [
        "controllers_to_animate_from_1_8_0.before.json",
        "types_from_1_10_0_to_1_26_0.before.json",
        "types_from_1_10_0_to_1_26_0.after.json",
    ] {
        let text = fixture(name);
        let path = PackPath::from_static(PATH);
        let written = loaded(EntityClient::parse_as_written(
            &path,
            text.as_bytes(),
            &cx(),
        ));
        let out = written.to_json().unwrap();
        assert_eq!(json(&out), json(&text), "{name}");
        let again = loaded(EntityClient::parse_as_written(&path, out.as_bytes(), &cx()));
        assert_eq!(again.value(), written.value(), "{name}");
    }
}

/// `experimental_y_2026_drop_4/entity/frostbite.entity.json` of 1.26.60 writes back the JSON
/// value it read.
#[test]
fn the_drop_4_frostbite_writes_back_the_value_it_read() {
    let text = fixture("vanilla_frostbite.entity.json");
    let document = loaded(entity(&text, &rp(1, 26, 30)));
    let written = round_trip(&document, |text| entity(text, &rp(1, 26, 30)));
    assert_eq!(json(&written), json(&text));
}

/// Nothing is added, dropped or reordered beyond the members' declaration order.
#[test]
fn the_vanilla_sulfur_cube_writes_back_every_member_it_read() {
    let text = fixture("vanilla_sulfur_cube.entity.json");
    let document = loaded(entity(&text, &rp(1, 26, 30)));
    let written = round_trip(&document, |text| entity(text, &rp(1, 26, 30)));
    let (read, wrote) = (json(&text), json(&written));
    let description = |v: &Value| -> Value {
        v.as_object().unwrap()["minecraft:client_entity"]
            .as_object()
            .unwrap()["description"]
            .clone()
    };
    let mut keys_read: Vec<String> = description(&read)
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, _)| k.as_str().to_owned())
        .collect();
    let mut keys_wrote: Vec<String> = description(&wrote)
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, _)| k.as_str().to_owned())
        .collect();
    keys_read.sort();
    keys_wrote.sort();
    assert_eq!(keys_read, keys_wrote);
    for key in &keys_read {
        let member = |v: &Value| description(v).as_object().unwrap()[key.as_str()].clone();
        assert_eq!(member(&read), member(&wrote), "{key}");
    }
}

#[test]
fn the_full_1_26_shape_round_trips() {
    let text = fixture("types_from_1_10_0_to_1_26_0.after.json");
    let document = loaded(entity(&text, &cx()));
    let written = round_trip(&document, |text| entity(text, &cx()));
    assert_eq!(json(&written), json(&text));
}

/// Requires both writers to refuse `entity` at `path` and to give out no text.
#[track_caller]
fn refused(entity: &EntityClient, path: &str) {
    match entity.to_json() {
        Err(EncodeError::NotRepresentable { at, .. }) => assert_eq!(at.to_string(), path),
        Err(other) => panic!("{other}"),
        Ok(text) => {
            let outcome = crate::common::entity(&text, &cx());
            panic!(
                "written: {text}\nwhich this loader {}",
                if outcome.is_ok() { "reads" } else { "refuses" }
            );
        }
    }
    let mut out = Vec::new();
    assert!(entity.write_json(&mut out, WriteStyle::default()).is_err());
    assert!(out.is_empty());
}

/// A value built in code may hold what no file can; the text is given out only when this
/// loader reads it.
#[test]
fn a_description_the_schema_refuses_is_not_written() {
    const AT: &str = "minecraft:client_entity/description";
    refused(
        &EntityClient::new(EntityId::parse("")),
        &format!("{AT}/identifier"),
    );
    let mut key = EntityClient::new(EntityId::parse("demo:ghost"));
    key.description
        .slots
        .materials
        .insert("my:slot".to_owned(), MaterialId::parse("m"));
    refused(&key, &format!("{AT}/materials/my:slot"));
    let future = EntityClient {
        format_version: FormatVersion::new(99, 0, 0),
        ..EntityClient::new(EntityId::parse("demo:ghost"))
    };
    refused(&future, "format_version");
}

/// What the loader reads is written: the engine's own version.
#[test]
fn a_value_at_the_engine_s_version_is_written() {
    let engine = EntityClient {
        format_version: bedrock_addon_core::version::ENGINE_VERSION,
        ..EntityClient::new(EntityId::parse("demo:ghost"))
    };
    loaded(entity(&engine.to_json().unwrap(), &cx()));
}

/// The document a minimal client entity is written as.
const MINIMAL: &str = r#"{"format_version": "1.26.0", "minecraft:client_entity": {"description": {"identifier": "demo:ghost"}}}"#;

/// A minimal document writes its identifier and nothing else.
#[test]
fn a_minimal_document_writes_only_its_identifier() {
    let document = loaded(entity(&ghost("1.26.0", ""), &cx()));
    let written = round_trip(&document, |text| entity(text, &cx()));
    assert_eq!(json(&written), json(MINIMAL));
}

/// So does one built in code.
#[test]
fn a_value_built_in_code_writes_only_its_identifier() {
    let built = EntityClient::new(EntityId::parse("demo:ghost"));
    let document = loaded(entity(&ghost("1.26.0", ""), &cx()));
    assert_eq!(built.to_json().unwrap(), document.to_json().unwrap());
    assert_eq!(json(&built.to_json().unwrap()), json(MINIMAL));
    assert_eq!(
        built.description,
        Description::new(EntityId::parse("demo:ghost"))
    );
}

/// A written `false` and an empty object the schema allows are kept where the member has a
/// presence of its own.
#[test]
fn an_authored_false_or_empty_member_is_written_back() {
    let members = r#""particle_effects": {}, "enable_attachables": false, "spawn_egg": {}, "scripts": {}, "render_controllers": []"#;
    let document = loaded(entity(&ghost("1.26.0", members), &cx()));
    let written = round_trip(&document, |text| entity(text, &cx()));
    assert_eq!(json(&written), json(&ghost("1.26.0", members)));
}

/// `animations` and `sound_effects` keep their presence, so an empty object the author wrote
/// is written as it was read.
#[test]
fn an_authored_empty_slot_map_is_written_back() {
    for members in [
        r#""animations": {}"#,
        r#""sound_effects": {}"#,
        r#""animations": {}, "sound_effects": {}"#,
    ] {
        let document = loaded(entity(&ghost("1.26.0", members), &cx()));
        let written = round_trip(&document, |text| entity(text, &cx()));
        assert_eq!(json(&written), json(&ghost("1.26.0", members)), "{members}");
    }
}

#[test]
fn held_item_scale_is_written_as_the_shortest_number_that_reads_back() {
    // The vanilla sulfur cube's 2.678 must not come back as 2.677999973297119.
    let document = loaded(entity(
        &ghost("1.26.0", r#""held_item_scale": 2.678"#),
        &cx(),
    ));
    let written = round_trip(&document, |text| entity(text, &cx()));
    assert!(
        written.contains("\"held_item_scale\": 2.678\n"),
        "{written}"
    );
}

#[test]
fn an_integer_held_item_scale_is_written_as_a_real() {
    // the variant keeps no token kind.
    let document = loaded(entity(&ghost("1.26.0", r#""held_item_scale": 2"#), &cx()));
    let written = round_trip(&document, |text| entity(text, &cx()));
    assert!(written.contains("\"held_item_scale\": 2.0\n"), "{written}");
}

/// A newer stamp stays.
#[test]
fn a_newer_format_version_is_written_as_it_is() {
    let document = loaded(entity(&ghost("1.26.30", ""), &cx()));
    assert_eq!(document.format_version, FormatVersion::new(1, 26, 30));
    assert!(document.to_json().unwrap().contains(r#""1.26.30""#));
}

#[test]
fn an_upgraded_document_is_written_at_1_26_0() {
    let old = loaded(entity(&ghost("1.10.0", ""), &cx()));
    assert_eq!(old.format_version, FormatVersion::new(1, 26, 0));
    assert!(old.to_json().unwrap().contains(r#""1.26.0""#));
}

/// A value built with an older stamp is still written as the shape it is.
#[test]
fn a_value_with_an_older_stamp_is_written_at_1_26_0() {
    let stale = EntityClient {
        format_version: FormatVersion::new(1, 10, 0),
        ..EntityClient::new(EntityId::parse("demo:ghost"))
    };
    assert!(stale.to_json().unwrap().contains(r#""1.26.0""#));
}

#[test]
fn an_upgraded_document_written_at_1_26_reads_back_to_the_same_value() {
    for name in [
        "controllers_to_animate_from_1_8_0.before.json",
        "types_from_1_10_0_to_1_26_0.before.json",
    ] {
        let document = loaded(entity(&fixture(name), &cx()));
        round_trip(&document, |text| entity(text, &cx()));
    }
}

/// Lower-cased scripts are written lower-cased, so the 1.26.0 text means what the old one did.
#[test]
fn lower_cased_scripts_are_written_lower_cased() {
    let members = r#""scripts": {"pre_animation": ["Variable.X = 1;"], "scale": "Query.Is_Baby"}"#;
    let document = loaded(entity(&ghost("1.16.0", members), &cx()));
    let written = round_trip(&document, |text| entity(text, &cx()));
    assert!(written.contains("variable.x = 1;"), "{written}");
    assert!(written.contains("query.is_baby"), "{written}");
}

#[test]
fn the_default_path_is_the_identifier_below_entity() {
    use bedrock_addon_core::document::Placed;
    let document = loaded(entity(&ghost("1.26.0", ""), &cx()));
    assert_eq!(document.default_path().as_str(), "entity/demo/ghost.json");
}

/// The attachable payload beside a client entity is dropped, and so not written.
#[test]
fn the_attachable_payload_beside_a_client_entity_is_not_written() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let document = loaded(entity(&both_payloads(version), &cx()));
        let written = Content::to_json(document.value()).unwrap();
        assert!(!written.contains("attachable"), "{version}");
    }
}

/// What was read clamped is written, and reads back equal without the note.
#[test]
fn a_named_script_clamped_beyond_f32_is_written_and_reads_back_without_the_note() {
    for version in ["1.8.0", "1.10.0", "1.26.0"] {
        let document = loaded(entity(&named_scripts_beyond_f32(version), &cx()));
        let written = document.to_json().unwrap();
        let again = loaded(entity(&written, &cx()));
        assert_eq!(again.value(), document.value(), "{written}");
        assert!(clamp_warnings(again.diagnostics(), &written).is_empty());
    }
}

#[test]
fn a_list_condition_clamped_beyond_f32_is_written_and_reads_back_equal() {
    for version in ["1.10.0", "1.26.0"] {
        let document = loaded(entity(&list_conditions_beyond_f32(version), &cx()));
        let written = document.to_json().unwrap();
        let again = loaded(entity(&written, &cx()));
        assert_eq!(again.value(), document.value(), "{written}");
    }
}

/// The occurrences of a clamped number's text before it are what the author wrote.
#[test]
fn the_text_of_a_clamped_number_elsewhere_is_written_as_the_author_wrote_it() {
    let document = loaded(entity(&scale_after_its_own_text(), &cx()));
    let written = Content::to_json(document.value()).unwrap();
    assert_eq!(written.matches("1e39").count(), 3, "{written}");
    assert!(written.contains(r#""1e39": "1e39""#), "{written}");
    assert!(written.contains("textures/1e39"), "{written}");
}

#[cfg(feature = "molang")]
#[test]
fn a_script_the_compile_check_drops_is_not_written_back() {
    let members = r#""scripts": {"pre_animation": ["1 +"], "scale": "2.0"}"#;
    let document = loaded(entity(&ghost("1.26.0", members), &cx()));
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
        let document = loaded(entity(&ghost(version, members), &cx()));
        let text = round_trip(&document, |text| entity(text, &cx()));
        only_info_at(
            loaded(entity(&text, &cx())).diagnostics(),
            "core/invalid_value",
            &format!("{PAYLOAD}/description/render_controllers/1"),
        );
    }
}

#[test]
fn an_empty_animate_object_is_written_back_and_reads_without_a_warning() {
    let members = r#""animations": {"a": "animation.a", "b": "animation.b"}, "scripts": {"animate": ["a", {}, {"b": "q.is_baby"}, {}]}"#;
    for version in ["1.10.0", "1.26.0"] {
        let document = loaded(entity(&ghost(version, members), &cx()));
        let text = round_trip(&document, |text| entity(text, &cx()));
        let again = loaded(entity(&text, &cx()));
        assert_eq!(again.diagnostics().at_least(Severity::Warning).count(), 0);
    }
}

/// What was read clamped is written, and reads back equal without the note.
#[test]
fn a_held_item_scale_clamped_beyond_f32_is_written_and_reads_back_without_the_note() {
    for written in ["1e39", "1e999", "-1e39"] {
        let members = format!(r#""held_item_scale": {written}"#);
        let document = loaded(entity(&ghost("1.26.0", &members), &cx()));
        let text = Content::to_json(document.value()).unwrap();
        let again = loaded(entity(&text, &cx()));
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
        let document = loaded(entity(&text, &cx()));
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
