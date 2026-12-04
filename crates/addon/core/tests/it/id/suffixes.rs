//! The suffixes: the entity event and the item aux value.

use bedrock_addon_core::id::{BlockId, EntityId, IdError, ItemId};

use super::common::assert_same_key;

#[test]
fn an_entity_event_is_split_off_and_ignored_by_the_comparison() {
    // A trailing `<event>` is split off the identifier and ignored by comparison.
    let pig = EntityId::new("minecraft:pig<minecraft:entity_born>").unwrap();
    assert_eq!(pig.event(), Some("minecraft:entity_born"));
    assert_eq!(pig.as_str(), "minecraft:pig<minecraft:entity_born>");
    assert_eq!(pig.namespace(), Some("minecraft"));
    assert_eq!(pig.path(), "pig");
    assert_same_key(&pig, &EntityId::new("pig").unwrap());
    assert_eq!(EntityId::new("demo:ghost").unwrap().event(), None);
}

#[test]
fn a_bare_entity_with_a_namespaced_event_has_no_namespace() {
    let pig = EntityId::new("pig<minecraft:entity_born>").unwrap();
    assert_eq!(pig.namespace(), None);
    assert_eq!(pig.path(), "pig");
    assert!(pig.is_vanilla());
}

#[test]
fn an_unclosed_or_empty_event_is_malformed() {
    assert!(matches!(
        EntityId::new("demo:pig<born"),
        Err(IdError::InvalidChar { index: 8, ch: '<' })
    ));
    assert!(matches!(
        EntityId::new("demo:pig<>"),
        Err(IdError::InvalidChar { index: 8, ch: '<' })
    ));
    let lenient = EntityId::parse("demo:pig<born");
    assert_eq!(lenient.event(), None);
    assert_same_key(&lenient, &EntityId::new("demo:pig").unwrap());
}

#[test]
fn an_item_aux_value_is_split_off_and_ignored_by_the_comparison() {
    // A legacy `ns:name:aux` registers as `ns:name`
    let wool = ItemId::new("minecraft:wool:3").unwrap();
    assert_eq!(wool.aux(), Some(3));
    assert_eq!(wool.path(), "wool");
    assert_same_key(&wool, &ItemId::new("wool").unwrap());
    assert_eq!(ItemId::new("minecraft:wool").unwrap().aux(), None);
    assert_eq!(ItemId::new("demo:x:-1").unwrap().aux(), Some(-1));
    assert_eq!(ItemId::new("demo:x:-32768").unwrap().aux(), Some(i16::MIN));
}

#[test]
fn a_bad_aux_value_is_malformed_but_still_split_off() {
    // An aux that is not a number.
    assert!(matches!(
        ItemId::new("custom:item3:not_an_aux_value"),
        Err(IdError::InvalidChar { index: 12, ch: ':' })
    ));
    assert!(ItemId::new("demo:x:32768").is_err());
    let bad = ItemId::parse("custom:item3:not_an_aux_value");
    assert_eq!(bad.aux(), None);
    assert_same_key(&bad, &ItemId::new("custom:item3").unwrap());
}

#[test]
fn only_entities_take_an_event_and_only_items_an_aux() {
    assert!(BlockId::new("demo:pig<born>").is_err());
    assert!(EntityId::new("demo:pig:3").is_err());
}
