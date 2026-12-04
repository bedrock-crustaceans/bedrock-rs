//! Which files of a pack the group reads, and which loader reads them.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_family_poi::LOADER;

use super::{tg, ty};
use crate::common::{block_of, clean, describe, fixture_group, group, tag_of};

/// The type loader walks `poi/blocks` and the tag loader walks
/// `poi/tags`, each without sub-folders; the directories (`poi`, `poi_types`, `poi_tags`, `pois`,
/// `points_of_interest`) and `poi/types` are read by nothing.
#[test]
fn types_load_from_poi_blocks_and_tags_from_poi_tags_only() {
    let poi = fixture_group("blocks_and_tags_only");
    assert!(poi.types.contains(&ty("test:x")), "poi/blocks/x.json");
    assert!(poi.tags.contains(&tg("test:z")), "poi/tags/z.json");
    for (id, path) in [
        ("test:w", "poi/blocks/sub/w.json"),
        ("test:y", "poi/blocks/y.json"),
        ("test:t", "poi/types/t.json"),
        ("test:v", "poi_types/v.json"),
        ("test:u", "points_of_interest/u.json"),
    ] {
        assert!(!poi.types.contains(&ty(id)), "{path} is not read");
    }
    assert_eq!((poi.types.len(), poi.tags.len()), (1, 1));
    assert_eq!(poi.rejected().count(), 0);
    clean(&poi);
}

/// The directory decides the loader, not the payload key: a tag file in `poi/blocks` is a type
/// file without its payload, and a type file in `poi/tags` a tag file without its own.
#[test]
fn a_document_in_the_other_document_s_directory_is_rejected_by_that_directory_s_loader() {
    let forge = block_of("test:forge", "", r#"["minecraft:anvil"]"#);
    let civic = tag_of("test:civic", "");
    let poi = group(&[
        ("poi/blocks/civic.json", &civic),
        ("poi/tags/forge.json", &forge),
    ]);
    assert_eq!((poi.types.len(), poi.tags.len()), (0, 0));
    let types: Vec<&str> = poi
        .types
        .rejected()
        .iter()
        .map(|r| r.origin.path.as_str())
        .collect();
    let tags: Vec<&str> = poi
        .tags
        .rejected()
        .iter()
        .map(|r| r.origin.path.as_str())
        .collect();
    assert_eq!(types, ["poi/blocks/civic.json"]);
    assert_eq!(tags, ["poi/tags/forge.json"]);
    for rejected in poi.rejected() {
        let missing: Vec<&Diagnostic> = rejected
            .diagnostics
            .iter()
            .filter(|f| {
                f.severity == Severity::Error
                    && matches!(f.code.id(), "core/payload_under_other_key")
            })
            .collect();
        assert_eq!(
            missing.len(),
            1,
            "{}",
            describe(rejected.diagnostics.iter())
        );
    }
}

/// `PoiTypeLoader::loadResources` reads `poi/blocks`, `PoiTagLoader::loadResources` `poi/tags`.
#[test]
fn types_are_read_from_poi_blocks_and_tags_from_poi_tags() {
    assert_eq!(LOADER.walk.directories, ["poi/blocks", "poi/tags"]);
}

#[test]
fn a_file_with_neither_payload_is_rejected_once_at_its_file() {
    let poi = fixture_group("unknown_payload");
    assert_eq!((poi.types.len(), poi.tags.len()), (0, 0));
    let skipped: Vec<_> = poi.rejected().collect();
    assert_eq!(skipped.len(), 1, "the file is rejected once");
    assert_eq!(skipped[0].origin.path.as_str(), "poi/blocks/forge.json");
    let errors: Vec<&Diagnostic> = poi
        .diagnostics()
        .filter(|d| d.severity == Severity::Error && d.code.id() != "poi/failed_to_load")
        .collect();
    assert_eq!(errors.len(), 1, "{}", describe(poi.diagnostics()));
    assert_eq!(errors[0].code.id(), "core/payload_under_other_key");
    assert_eq!(
        errors[0]
            .location
            .path
            .as_ref()
            .map(bedrock_addon_core::pack_identity::PackPath::as_str),
        Some("poi/blocks/forge.json")
    );
}
