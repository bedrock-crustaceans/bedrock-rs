//! Namespaced identifiers: the `minecraft` default, the split at the colon, and comparison as
//! written.

use bedrock_addon_core::id::{BiomeId, BlockId, Id, IdError, ItemId, Kind, StructureId};

use super::common::assert_same_key;

#[test]
fn a_bare_block_id_equals_its_minecraft_spelling() {
    let bare = BlockId::new("stone").unwrap();
    let full = BlockId::new("minecraft:stone").unwrap();
    assert_same_key(&bare, &full);
    assert_eq!(bare.as_str(), "stone", "as_str keeps what was written");
    assert_eq!(full.as_str(), "minecraft:stone");
}

#[test]
fn namespace_and_path_split_at_the_colon() {
    let id = BlockId::new("demo:ruby_block").unwrap();
    assert_eq!(id.namespace(), Some("demo"));
    assert_eq!(id.path(), "ruby_block");
    assert!(!id.is_vanilla());
}

#[test]
fn a_bare_id_has_no_namespace_but_is_vanilla_by_default() {
    let id = ItemId::new("apple").unwrap();
    assert_eq!(id.namespace(), None);
    assert_eq!(id.path(), "apple");
    assert!(id.is_vanilla(), "the minecraft namespace is defaulted");
    assert!(ItemId::new("minecraft:apple").unwrap().is_vanilla());
}

#[test]
fn namespaced_ids_do_not_fold_case() {
    let lower = BlockId::new("demo:ruby").unwrap();
    let upper = BlockId::new("demo:Ruby").unwrap();
    assert_ne!(lower, upper);
    assert_ne!(
        BlockId::new("Minecraft:stone").unwrap(),
        BlockId::new("stone").unwrap()
    );
}

#[test]
fn a_different_namespace_is_a_different_id() {
    assert_ne!(
        BiomeId::new("demo:plains").unwrap(),
        BiomeId::new("plains").unwrap()
    );
}

#[test]
fn a_kind_without_the_default_requires_a_namespace() {
    assert!(matches!(
        <StructureId as Ctor>::new("house"),
        Err(IdError::MissingNamespace)
    ));
    let id = StructureId::new("mystructure:house").unwrap();
    assert_eq!(id.namespace(), Some("mystructure"));
    assert!(!id.is_vanilla());
}

#[test]
fn a_lenient_bare_id_without_the_default_keeps_no_namespace() {
    let id = StructureId::parse("house");
    assert!(!id.is_well_formed());
    assert_eq!(id.namespace(), None);
    assert!(!id.is_vanilla());
    assert_ne!(id, StructureId::new("minecraft:house").unwrap());
}

/// Lets one test call `new` through a trait object-free path for any alias.
trait Ctor: Sized {
    fn new(text: &str) -> Result<Self, IdError>;
}

impl<K: Kind> Ctor for Id<K> {
    fn new(text: &str) -> Result<Self, IdError> {
        Id::new(text)
    }
}
