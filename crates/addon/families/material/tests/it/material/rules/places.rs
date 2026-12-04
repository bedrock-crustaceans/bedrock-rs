//! Where a finding of a material file read on its own is: its pack and file, its path in the
//! file, and the bytes of its span.

use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_material::MaterialFile;

use crate::common::{assert_in_the_file, flat, found, parse, text_of, wrapped};

#[test]
fn a_finding_of_a_material_file_read_alone_is_in_its_pack_and_file() {
    let file = "materials/test.material";
    let loaded = parse(&wrapped(r#""a": {"varient": []}"#)).expect("it loads");
    assert_in_the_file(file, loaded.diagnostics().iter());
    let rejected = parse("{").expect_err("no JSON");
    assert_in_the_file(file, rejected.diagnostics.iter());
}

#[test]
fn a_finding_of_a_refused_material_file_has_its_span_counted_from_the_start_of_the_file() {
    // A byte-order mark is three bytes of the file: the span counts them. The file is refused
    // for its keyword: the findings of a refusal have their spans too.
    let inner = wrapped(r#""x": {"blendSrc": "Bad", "depthBias": -1e999}"#);
    let text = format!("\u{feff}{inner}");
    let path = PackPath::new("materials/a.material").unwrap();
    let refused = MaterialFile::parse(&path, text.as_bytes(), &LoadContext::detached())
        .expect_err("a keyword the client cannot load");
    let covered: Vec<(String, Option<&str>)> = refused
        .diagnostics
        .iter()
        .map(|finding| {
            (
                finding.location.json_path.to_string(),
                text_of(finding, &text),
            )
        })
        .collect();
    assert_eq!(
        covered,
        [
            ("materials/x/depthBias".to_owned(), Some("-1e999")),
            ("materials/x/blendSrc".to_owned(), Some(r#""Bad""#)),
        ]
    );
}

/// The code and path of each finding of reading `text` on its own.
fn paths(text: &str) -> Vec<(&'static str, String)> {
    found(text).into_iter().map(|f| (f.0, f.2)).collect()
}

#[test]
fn a_finding_of_a_material_file_is_at_its_path_in_the_wrapped_or_the_flat_file() {
    // The same members wrapped and flat: the wrapper's member is part of the path, as it is
    // in the gate's finding.
    let members = r#""x": {"blendSrc": "Bad"}, "x:p": {}, "y": {"depthBias": 1e999}"#;
    assert_eq!(
        paths(&wrapped(members)),
        [
            ("core/invalid_value", "materials/y/depthBias".to_owned()),
            ("material/defined_twice", "materials/x:p".to_owned()),
            ("core/invalid_value", "materials/x/blendSrc".to_owned()),
        ]
    );
    assert_eq!(
        paths(&flat(members)),
        [
            ("core/invalid_value", "y/depthBias".to_owned()),
            ("material/defined_twice", "x:p".to_owned()),
            ("core/invalid_value", "x/blendSrc".to_owned()),
        ]
    );
}

#[test]
fn a_finding_of_a_single_material_inside_a_wrapper_is_below_the_wrapper() {
    assert_eq!(
        paths(r#"{"materials": {"version": "1.0.0", "vertexShader": "s", "blendSrc": "Bad"}}"#),
        [("core/invalid_value", "materials/blendSrc".to_owned())]
    );
}
