//! Free-text identifiers: any non-empty text, no namespace, compared as written.

use bedrock_addon_core::id::{AnimationRef, MaterialId, SoundEventName};

#[test]
fn a_free_id_takes_any_non_empty_text() {
    let id = SoundEventName::new("Random.Click with space").unwrap();
    assert_eq!(id.as_str(), "Random.Click with space");
    assert_eq!(id.path(), "Random.Click with space");
    assert_eq!(id.namespace(), None);
    assert!(!id.is_vanilla());
    assert_ne!(id, SoundEventName::new("random.click with space").unwrap());
    assert!(MaterialId::new("entity_alphatest").is_ok());
    assert!(AnimationRef::new("controller.animation.zombie.move").is_ok());
}

#[test]
fn a_free_id_with_a_colon_has_no_namespace() {
    let id = MaterialId::new("entity:entity_alphatest").unwrap();
    assert_eq!(id.namespace(), None);
    assert_eq!(id.path(), "entity:entity_alphatest");
}

/// The ids of the two trim tables (`TrimDataPacket`): free text, no namespace, so case and a
/// `minecraft:` prefix make another id.
#[test]
fn the_trim_ids_compare_as_written() {
    use bedrock_addon_core::id::{TrimMaterialId, TrimPatternId};

    assert_eq!(TrimPatternId::parse("ward"), TrimPatternId::parse("ward"));
    assert_ne!(TrimPatternId::parse("ward"), TrimPatternId::parse("Ward"));
    assert_ne!(
        TrimMaterialId::parse("quartz"),
        TrimMaterialId::parse("minecraft:quartz")
    );
}
