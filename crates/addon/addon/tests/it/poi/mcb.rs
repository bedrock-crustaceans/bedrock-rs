//! The POI documents vanilla ships as MCB files (`mcb/` in the family's fixtures): they load
//! through the storage's POI body decoder to the same documents as their decoded twins.

use bedrock_addon::id::PoiTagId;
use bedrock_addon::pack::PackOrigin;

use super::common::{describe, fixture_dir};
use super::stacks::{fixture_packs_from, pack_from, stack};

/// The decoded set, as a pack of the game.
const SET: &str = "experimental_poi";

/// A file below the POI family's `tests/fixtures`.
fn file(rest: &str) -> Vec<u8> {
    let path = fixture_dir(rest);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The MCB originals (header 1.26.40), the files the game ships: every one of the 20 loads on
/// a base-game stack without a finding, to the same documents as the decoded twins.
#[test]
fn the_mcb_originals_load_on_a_game_stack_without_a_finding() {
    let mut files = Vec::new();
    for kind in ["blocks", "tags"] {
        let dir = super::common::fixture_dir(&format!("mcb/{kind}"));
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        for name in names {
            files.push((
                format!("poi/{kind}/{name}"),
                file(&format!("mcb/{kind}/{name}")),
            ));
        }
    }
    assert_eq!(files.len(), 20);
    let header = file("mcb/blocks/cleric.json");
    assert_eq!(&header[..12], b"\x7fMCB\x01\x00\x1a\x00\x28\x00\x00\x00");
    let baked = stack(vec![pack_from(10, PackOrigin::Package, files)]);
    let poi = baked.poi();
    assert_eq!(
        (poi.types.len(), poi.tags.len(), poi.rejected().count()),
        (19, 1, 0)
    );
    assert_eq!(
        poi.diagnostics().count(),
        0,
        "{}",
        describe(poi.diagnostics())
    );
    assert_eq!(baked.report().iter().count(), 0);
    let decoded = stack(fixture_packs_from(SET, PackOrigin::Package));
    for (id, document) in &poi.types {
        assert_eq!(
            Some(document.value()),
            decoded
                .poi()
                .types
                .get(id)
                .map(bedrock_addon::document::Document::value),
            "{id:?}"
        );
    }
    let village = PoiTagId::from_static("minecraft:village");
    assert_eq!(
        poi.tags
            .get(&village)
            .map(bedrock_addon::document::Document::value),
        decoded
            .poi()
            .tags
            .get(&village)
            .map(bedrock_addon::document::Document::value)
    );
}
