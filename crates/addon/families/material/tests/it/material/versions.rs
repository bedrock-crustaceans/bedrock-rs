//! The one version the format knows, the wrapper's: the gate that decides whether the client
//! unwraps a file, and the key rules a material reads with, which the wrapper decides.

use bedrock_addon_core::diagnostic::Severity::Info;
use bedrock_addon_family_material::{KeyRules, MaterialFileForm, MaterialKey};

use crate::common::{
    Rendered, SINGLE_IN_A_WRAPPER, file, finding, fixture_text, found, keys, parse_at,
};

/// The one finding of a wrapper the client does not unwrap.
fn read_flat_with_a_warning() -> Vec<Rendered> {
    vec![finding(
        "core/unsupported_version",
        Info,
        "materials/version",
        "unsupported format_version",
    )]
}

/// 1.0.0 is the floor and the ceiling: one step either side of it, in each of the three
/// numbers, is no wrapper, nor is a version that is no version. The game reads such a root as
/// the flat map without a word, one material named `materials`; we warn and create no such
/// material, keeping the member for write-back.
#[test]
fn a_wrapper_whose_version_is_not_1_0_0_is_read_flat_with_a_warning() {
    for version in [
        r#""version": "0.0.1","#,
        r#""version": "0.1.0","#,
        r#""version": "1.0.1","#,
        r#""version": "1.1.0","#,
        r#""version": "2.0.0","#,
        r#""version": "0.0.0","#,
        r#""version": "0.9.9","#,
        r#""version": "1.0.0-beta","#,
        r#""version": "","#,
        r#""version": 1,"#,
        r#""version": "one","#,
        "",
    ] {
        let text = format!(r#"{{"materials": {{{version} "a": {{}}}}}}"#);
        let document = file(&text);
        assert_eq!(document.form, MaterialFileForm::Flat, "{text}");
        assert!(document.materials.is_empty(), "{text}");
        assert!(document.extra.get("materials").is_some(), "{text}");
        assert_eq!(found(&text), read_flat_with_a_warning(), "{text}");
    }
}

#[test]
fn an_empty_materials_object_is_no_wrapper() {
    // "root.materials is a non-empty object": an empty one fails the gate like a bad version.
    let text = r#"{"materials": {}}"#;
    let document = file(text);
    assert_eq!(document.form, MaterialFileForm::Flat);
    assert!(document.materials.is_empty());
    assert_eq!(found(text), read_flat_with_a_warning());
}

#[test]
fn a_wrapper_with_only_its_version_is_unwrapped_to_no_material() {
    let text = r#"{"materials": {"version": "1.0.0"}}"#;
    let document = file(text);
    assert!(matches!(document.form, MaterialFileForm::Wrapped { .. }));
    assert!(document.materials.is_empty());
    assert_eq!(found(text), []);
}

/// The game reads the root as the material map without a word; we warn.
#[test]
fn a_second_root_member_makes_the_root_the_material_map() {
    let text = r#"{"materials": {"version": "1.0.0", "a": {}}, "other": {}}"#;
    let document = file(text);
    assert_eq!(document.form, MaterialFileForm::Flat);
    assert_eq!(keys(text), ["other"]);
    assert!(document.extra.get("materials").is_some());
    assert_eq!(found(text), read_flat_with_a_warning());
    // The other member is a legacy material: the wrapper's version reaches nothing.
    assert_eq!(
        document.key_rules(&MaterialKey::new("other")),
        Some(KeyRules::Legacy)
    );
}

#[test]
fn build_metadata_takes_no_part_in_the_gate() {
    let text = r#"{"materials": {"version": "1.0.0+build.7", "a": {}}}"#;
    let document = file(text);
    let MaterialFileForm::Wrapped { version } = &document.form else {
        panic!("not wrapped: {:?}", document.form);
    };
    assert_eq!(version.build, "build.7");
    assert_eq!(keys(text), ["a"]);
    assert_eq!(found(text), []);
}

#[test]
fn a_material_of_a_wrapped_1_0_0_file_reads_with_the_versioned_key_rules() {
    let document = file(r#"{"materials": {"version": "1.0.0", "a": {}, "b:a": {}}}"#);
    let key = MaterialKey::parse("b:a");
    assert_eq!(document.key_rules(&key), Some(KeyRules::Versioned));
    // The rules are the file's, not stamped on the material read on its own.
    assert_eq!(document.materials[&key].key_rules, None);
    assert_eq!(document.key_rules(&MaterialKey::new("nope")), None);
}

#[test]
fn a_material_of_a_flat_file_reads_with_the_legacy_key_rules() {
    // The vanilla sky file is the one vanilla file in the flat form.
    let document = file(&fixture_text("vanilla/sky.material"));
    assert_eq!(
        document.key_rules(&MaterialKey::new("sun_moon")),
        Some(KeyRules::Legacy)
    );
}

#[test]
fn a_single_material_reads_with_the_legacy_key_rules_also_inside_a_wrapper() {
    // The single material gets no version stamped on it.
    let alone = r#"{"vertexShader": "shaders/entity.vertex"}"#;
    for text in [alone, SINGLE_IN_A_WRAPPER] {
        let document = parse_at("materials/foo.material", text).expect("loads");
        assert_eq!(
            document.key_rules(&MaterialKey::new("foo")),
            Some(KeyRules::Legacy),
            "{text}"
        );
    }
}
