//! Reading a metadata file (`worldgen/metadata/*.dat`): its leading version string and its body.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_jigsaw::JigsawMetadata;

use crate::common::{context, load_fixture, names};

#[test]
fn a_1_21_50_metadata_file_keeps_its_version_and_body() {
    let jigsaw = load_fixture("metadata_1_21_50");
    let file = jigsaw
        .metadata
        .get(&PackPath::new("worldgen/metadata/a.dat").unwrap())
        .expect("the metadata file");
    assert_eq!(file.format_version, "1.21.50");
    assert_eq!(file.body, [1, 2, 3]);
    assert_eq!(file.version().parsed_as, FormatVersion::new(1, 21, 50));
}

#[test]
fn a_bad_leading_string_refuses_the_metadata_file() {
    let jigsaw = load_fixture("metadata_bad_leading_string");
    assert_eq!(jigsaw.metadata.rejected().len(), 1);
}

#[test]
fn an_empty_leading_string_has_no_version() {
    let d = JigsawMetadata::parse(
        &PackPath::new("worldgen/metadata/a.dat").unwrap(),
        &[0, 1, 2],
        &context(),
    )
    .expect_err("no version")
    .diagnostics;
    assert_eq!(names(&d, Severity::Error), ["core/no_valid_version"]);
}

#[test]
fn a_file_that_ends_inside_its_leading_string_is_a_bad_version_string() {
    let d = JigsawMetadata::parse(
        &PackPath::new("worldgen/metadata/a.dat").unwrap(),
        &[9, b'1'],
        &context(),
    )
    .expect_err("the stream ends inside the string")
    .diagnostics;
    assert_eq!(
        names(&d, Severity::Error),
        ["jigsaw/bad_format_version_string"]
    );
}

/// The body of a `.dat` file is kept as bytes, unread, and the crate says so in a
/// `SkippedCacheDocument` information.
#[test]
fn a_metadata_body_is_kept_unread_with_an_information() {
    let mut bytes = vec![7];
    bytes.extend_from_slice(b"1.21.90");
    bytes.extend_from_slice(&[0xde, 0xad]);
    let loaded = JigsawMetadata::parse(
        &PackPath::new("worldgen/metadata/a.dat").unwrap(),
        &bytes,
        &context(),
    )
    .expect("the file loads");
    assert_eq!(loaded.body, [0xde, 0xad], "the body is kept");
    assert_eq!(
        names(loaded.diagnostics(), Severity::Info),
        ["core/skipped_cache_document"]
    );
}
