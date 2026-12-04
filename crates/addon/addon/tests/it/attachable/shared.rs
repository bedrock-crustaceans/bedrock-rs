//! What an attachable shares with a client entity, across the two families.

/// The kind of an `animations` entry is one fact, so one type: a linker that asks a client
/// entity and an attachable for it compares the answers without a conversion.
#[cfg(feature = "entity_client")]
#[test]
fn the_kind_of_an_animations_entry_is_one_type_for_entities_and_attachables() {
    use std::any::TypeId;

    use bedrock_addon::families::attachable::AnimationKind;
    assert_eq!(
        TypeId::of::<bedrock_addon::families::entity_client::AnimationKind>(),
        TypeId::of::<AnimationKind>(),
        "the entity and attachable families share one AnimationKind"
    );
    assert_eq!(
        TypeId::of::<bedrock_addon::visual::AnimationKind>(),
        TypeId::of::<AnimationKind>()
    );
}
