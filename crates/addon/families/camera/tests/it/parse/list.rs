//! Reading a camera list file: its members and what is refused.

use bedrock_addon_core::document::JsonDocument;
use bedrock_addon_core::id::{CameraListId, CameraPresetId};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_camera::CameraList;

use crate::common::*;

fn invalid() -> (&'static str, String, String) {
    finding("camera/list_invalid", "", "Invalid Camera List file")
}

fn missing(path: &str) -> (&'static str, String, String) {
    finding(
        "core/missing_required_field_worded",
        path,
        "missing required field",
    )
}

#[test]
fn every_member_of_a_list_reads_into_its_field() {
    let document = loads(list(&list_json(
        "1.21.60",
        "ex:all",
        r#"["minecraft:free", "ex:b"]"#,
    )));
    assert_eq!(
        document.value(),
        &CameraList::new(
            CameraListId::parse("ex:all"),
            vec![
                CameraPresetId::parse("minecraft:free"),
                CameraPresetId::parse("ex:b")
            ]
        )
    );
}

#[test]
fn a_list_without_cameras_is_refused() {
    let d = rejects(list(
        r#"{"format_version": "1.21.60", "minecraft:camera_list": {"identifier": "ex:l"}}"#,
    ));
    assert_eq!(
        errors(&d),
        [missing("minecraft:camera_list/cameras"), invalid()]
    );
}

#[test]
fn a_list_without_an_identifier_is_refused() {
    let d = rejects(list(
        r#"{"format_version": "1.21.60", "minecraft:camera_list": {"cameras": ["ex:a"]}}"#,
    ));
    assert_eq!(
        errors(&d),
        [missing("minecraft:camera_list/identifier"), invalid()]
    );
}

#[test]
fn a_list_without_its_payload_is_refused() {
    let d = rejects(list(r#"{"format_version": "1.21.60"}"#));
    assert_eq!(errors(&d), [missing("minecraft:camera_list"), invalid()]);
}

#[test]
fn a_list_identifier_needs_a_namespace() {
    let d = rejects(list(&list_json("1.21.60", "nonamespace", r#"["ex:a"]"#)));
    assert_eq!(
        errors(&d)[0],
        finding(
            "camera/identifier",
            "minecraft:camera_list/identifier",
            "Identifier requires a namespace and name separated by a ':' and each must have at least one alphanumeric or underscore character."
        )
    );
}

/// `^\w+:\w+$`: unlike a preset's, a list's identifier may not be empty.
#[test]
fn a_list_identifier_may_not_be_empty() {
    let d = rejects(list(&list_json("1.21.60", "", r#"["ex:a"]"#)));
    assert_eq!(errors(&d)[0].0, "camera/identifier");
}

#[test]
fn a_third_root_member_of_a_list_is_an_unknown_member() {
    let text = list_json("1.21.60", "ex:l", r#"["ex:a"]"#);
    let d = rejects(list(&text.replacen('{', r#"{"extra": 1, "#, 1)));
    assert_eq!(
        errors(&d),
        [
            finding(
                "core/unrecognized_field_worded",
                "extra",
                "this member was found in the input, but is not present in the Schema"
            ),
            invalid()
        ]
    );
}

#[test]
fn a_list_of_cameras_that_is_not_an_array_is_refused() {
    let d = rejects(list(&list_json("1.21.60", "ex:l", r#"{"a": 1}"#)));
    assert_eq!(
        errors(&d)[0],
        finding(
            "core/invalid_type_worded",
            "minecraft:camera_list/cameras",
            "expected an array"
        )
    );
}

#[test]
fn a_list_that_is_not_json_is_refused_with_the_path_of_the_file() {
    let d = rejects(list(r#"{"format_version": "1.21.60", "#));
    let found = errors(&d);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "camera/list_not_json");
    assert!(
        found[0]
            .2
            .starts_with("Camera List file cameras/lists/test.json is not valid JSON: "),
        "{}",
        found[0].2
    );
}

fn trailing_content() -> (String, (&'static str, String, String)) {
    let text = format!(
        "{} trailing",
        list_json("1.21.60", "ex:l", r#"["minecraft:free"]"#)
    );
    let expected = finding(
        "camera/list_not_json",
        "",
        "Camera List file cameras/lists/test.json is not valid JSON: \
         content after the JSON value is ignored",
    );
    (text, expected)
}

/// Content after a camera list's root value is the game's own "not valid JSON" text, as an
/// information.
#[test]
fn a_camera_list_with_trailing_content_loads_with_an_information() {
    let (text, expected) = trailing_content();
    let loaded = loads(list(&text));
    assert_eq!(infos(loaded.diagnostics()), [expected]);
}

/// The same on the as-written path: the stage closes a successful parse.
#[test]
fn a_camera_list_with_trailing_content_reads_the_same_information_as_written() {
    let (text, expected) = trailing_content();
    let written = CameraList::parse_as_written(
        &PackPath::from_static("cameras/lists/test.json"),
        text.as_bytes(),
        &LoadContext::detached(),
    );
    let written = match written {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    };
    assert_eq!(infos(written.diagnostics()), [expected]);
}
