//! The geometry file of a piece read by the geometry family.

use crate::persona::common::{hat, meta, only};
use bedrock_addon::families::persona::PersonaPieces;

/// A hair piece whose one geometry source names `geometry.hat`, with `files` beside it.
fn with_geometry(files: &[(&str, &str)]) -> PersonaPieces {
    hat(
        &meta(r#""geometry_sources": [{ "geometry": "geometry.hat" }]"#),
        files,
    )
}

/// The model `geometry.hat` of a keyed geometry file of 1.12.0, as the client hands it over:
/// the piece's geometry file, and the model with the file's version as text.
fn keyed_model_of_1_12_0() -> (bedrock_addon::storage::PackPath, String) {
    let pieces = with_geometry(&[(
        "hat.geometry.json",
        r#"{ "format_version": "1.12.0", "geometry.hat": { "bones": [{ "name": "head", "parent": "hip" }], "texturewidth": 64 }, "geometry.other": { "bones": [] } }"#,
    )]);
    let geometry = only(&pieces).geometry.as_ref().unwrap();
    assert_eq!(geometry.format_version(), "1.12.0");
    let file = geometry.model_file("geometry.hat").unwrap();
    (
        geometry.path.clone(),
        bedrock_addon::json::to_text(&file).unwrap(),
    )
}

#[test]
fn the_geometry_file_reader_refuses_the_model_as_a_file_of_1_12_0() {
    use bedrock_addon::document::Content;
    use bedrock_addon::families::geometry::GeometryFile;
    use bedrock_addon::load::LoadContext;

    // The client puts the character's model together in memory and registers it with the
    // file's version; a geometry *file* of 1.12.0 has no keyed models, so the geometry
    // family's file reader refuses the piece file as it stands.
    let (path, text) = keyed_model_of_1_12_0();
    let refused =
        GeometryFile::parse(&path, text.as_bytes(), &LoadContext::detached()).unwrap_err();
    let told: Vec<String> = refused
        .diagnostics
        .iter()
        .map(crate::persona::common::line)
        .collect();
    assert_eq!(
        told,
        [
            "info core/unrecognized_field_worded pieces/hat/hat.geometry.json geometry.hat",
            "error core/required_child pieces/hat/hat.geometry.json",
            "error geometry/did_not_validate pieces/hat/hat.geometry.json",
        ]
    );
}

#[test]
fn the_keyed_reader_takes_the_model_with_the_files_version() {
    use bedrock_addon::load::LoadContext;

    let (path, text) = keyed_model_of_1_12_0();
    let document = bedrock_addon::families::geometry::load_keyed_file(
        &path,
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap_or_else(|rejected| panic!("{rejected:?}"));
    assert_eq!(
        document.value().format_version,
        bedrock_addon::version::FormatVersion::new(1, 12, 0)
    );
    let models = &document.value().geometries;
    assert_eq!(models.len(), 1);
    assert_eq!(models[0].description.identifier.as_str(), "geometry.hat");
}

#[test]
fn the_keyed_reader_gets_the_model_with_its_bone_already_on_waist() {
    use bedrock_addon::load::LoadContext;

    let (path, text) = keyed_model_of_1_12_0();
    let document = bedrock_addon::families::geometry::load_keyed_file(
        &path,
        text.as_bytes(),
        &LoadContext::detached(),
    )
    .unwrap_or_else(|rejected| panic!("{rejected:?}"));
    assert_eq!(
        document.value().geometries[0].bones.as_ref().unwrap()[0]
            .parent
            .as_deref(),
        Some("waist")
    );
}
