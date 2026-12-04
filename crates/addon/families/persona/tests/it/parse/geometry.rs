//! The geometry file of a piece: a keyed model found by its name, the file's version, and the
//! bone the load retargets.

use bedrock_addon_json::{Value, from_str_jsonc};

use crate::common::{lines, only, with_geometry};

// ---- geometry -----------------------------------------------------------------------------

#[test]
fn a_keyed_model_is_found_by_its_name() {
    let pieces = with_geometry(&[(
        "hat.geometry.json",
        r#"{ "format_version": "1.12.0", "geometry.hat": { "bones": [] } }"#,
    )]);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    let geometry = only(&pieces).geometry.as_ref().expect("the geometry file");
    assert_eq!(geometry.path.as_str(), "pieces/hat/hat.geometry.json");
    assert_eq!(geometry.format_version(), "1.12.0");
    assert!(geometry.model("geometry.hat").is_some());
    assert_eq!(geometry.models().collect::<Vec<_>>(), ["geometry.hat"]);
    let file = geometry.model_file("geometry.hat").expect("the model");
    let members = file.as_object().unwrap();
    assert_eq!(
        members.get("format_version").and_then(Value::as_str),
        Some("1.12.0")
    );
    assert!(members.get("geometry.hat").is_some());
    assert_eq!(geometry.model_file("geometry.other"), None);
}

#[test]
fn a_geometry_file_without_a_format_version_is_1_0() {
    let pieces = with_geometry(&[("hat.geometry.json", r#"{ "geometry.hat": {} }"#)]);
    let geometry = only(&pieces).geometry.as_ref().unwrap();
    assert_eq!(geometry.format_version(), "1.0");
}

#[test]
fn a_geometry_file_whose_format_version_is_no_text_is_1_0() {
    let pieces = with_geometry(&[(
        "hat.geometry.json",
        r#"{ "format_version": 2, "geometry.hat": {} }"#,
    )]);
    assert_eq!(
        only(&pieces).geometry.as_ref().unwrap().format_version(),
        "1.0"
    );
}

#[test]
fn a_bone_whose_parent_is_hip_hangs_on_waist() {
    let pieces = with_geometry(&[(
        "hat.geometry.json",
        r#"{ "format_version": "1.12.0", "geometry.hat": { "bones": [{ "name": "a", "parent": "hip" }, { "name": "b", "parent": "waist" }, { "name": "hip" }, { "name": "c", "parent": "Hip" }, 3] }, "geometry.b": { "bones": [{ "name": "d", "parent": "hip" }] }, "geometry.c": { "bones": 3 }, "geometry.d": 4 }"#,
    )]);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    let geometry = only(&pieces).geometry.as_ref().unwrap();
    let bones = |model: &str| -> Vec<(String, Option<String>)> {
        let bones = geometry
            .model(model)
            .unwrap()
            .as_object()
            .unwrap()
            .get("bones");
        bones
            .and_then(|v| v.as_array())
            .unwrap()
            .as_slice()
            .iter()
            .filter_map(|bone| bone.as_object())
            .map(|bone| {
                let text = |key: &str| bone.get(key).and_then(Value::as_str).map(str::to_owned);
                (text("name").unwrap(), text("parent"))
            })
            .collect()
    };
    assert_eq!(
        bones("geometry.hat"),
        [
            ("a".to_owned(), Some("waist".to_owned())),
            ("b".to_owned(), Some("waist".to_owned())),
            ("hip".to_owned(), None),
            ("c".to_owned(), Some("Hip".to_owned())),
        ]
    );
    assert_eq!(
        bones("geometry.b"),
        [("d".to_owned(), Some("waist".to_owned()))]
    );
}

#[test]
fn the_geometry_file_held_is_the_file_after_the_retarget_not_as_authored() {
    let authored = r#"{ "format_version": "1.12.0", "geometry.hat": { "bones": [{ "name": "a", "parent": "hip", "pivot": [0, 1, 0] }, { "name": "hip", "parent": "root" }] } }"#;
    let pieces = with_geometry(&[("hat.geometry.json", authored)]);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    let held = &only(&pieces).geometry.as_ref().unwrap().json;
    // Not the author's file: the one bone parent `hip` is `waist`, and nothing else differs.
    assert_ne!(*held, from_str_jsonc(authored).unwrap());
    let retargeted = authored.replace(r#""parent": "hip""#, r#""parent": "waist""#);
    assert_eq!(*held, from_str_jsonc(&retargeted).unwrap());
}

#[test]
fn a_geometry_file_without_a_hip_parent_is_held_as_it_was_written() {
    let written = r#"{ "format_version": "1.12.0", "geometry.hat": { "bones": [{ "name": "a", "parent": "waist", "pivot": [0, 1, 0] }, { "name": "hip", "parent": "root" }] } }"#;
    let pieces = with_geometry(&[("hat.geometry.json", written)]);
    assert_eq!(
        only(&pieces).geometry.as_ref().unwrap().json,
        from_str_jsonc(written).unwrap()
    );
}
