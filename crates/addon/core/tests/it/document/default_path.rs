//! `default_path`: the path a document of an identifier is written to when it has none.

use bedrock_addon_core::document::default_path;
use bedrock_addon_core::id::{BiomeId, BlockId, EntityId, GeometryId, Id, ItemId};
use bedrock_addon_core::pack_identity::PackPath;

#[test]
fn a_namespaced_identifier_is_written_under_its_namespace() {
    let ruby: BlockId = Id::from_static("demo:ruby_block");
    assert_eq!(
        default_path("blocks", &ruby).as_str(),
        "blocks/demo/ruby_block.json"
    );
}

#[test]
fn a_bare_vanilla_identifier_is_written_under_minecraft() {
    let stone: BlockId = Id::from_static("stone");
    assert_eq!(
        default_path("blocks", &stone).as_str(),
        "blocks/minecraft/stone.json"
    );
}

#[test]
fn an_identifier_without_a_namespace_is_written_as_its_text() {
    let geometry: GeometryId = Id::from_static("geometry.ruby_lamp");
    assert_eq!(
        default_path("models/entity", &geometry).as_str(),
        "models/entity/geometry.ruby_lamp.json"
    );
}

#[test]
fn the_suffixes_an_identifier_compares_without_are_left_out() {
    let pig: EntityId = Id::parse("minecraft:pig<minecraft:entity_born>");
    assert_eq!(
        default_path("entities", &pig).as_str(),
        "entities/minecraft/pig.json"
    );
    let wool: ItemId = Id::parse("minecraft:wool:3");
    assert_eq!(
        default_path("items", &wool).as_str(),
        "items/minecraft/wool.json"
    );
}

#[test]
fn a_malformed_identifier_stays_inside_the_directory() {
    // The loader keeps malformed identifiers as written; the writer still needs a valid path.
    let odd: BiomeId = Id::parse("demo:../a:b\u{1}");
    let path = default_path("biomes", &odd);
    assert_eq!(path.as_str(), "biomes/demo/_/a_b_.json");
    assert!(PackPath::new(path.as_str()).is_ok());
}
