//! An identifier inside a document: read leniently from a JSON string, written as written.

use bedrock_addon_core::id::{BlockId, EntityId};
use bedrock_addon_test_support::compact_text;

use super::common::typed;

#[derive(Debug, bedrock_addon_core::schema::Schema)]
struct Placer {
    block: BlockId,
    entity: Option<EntityId>,
}

#[test]
fn a_json_string_reads_and_writes_back_as_written() {
    let text = r#"{"block":"stone","entity":"minecraft:pig<minecraft:entity_born>"}"#;
    let placer: Placer = typed(text).unwrap();
    assert_eq!(placer.block, BlockId::new("minecraft:stone").unwrap());
    assert_eq!(placer.block.as_str(), "stone");
    assert_eq!(
        placer.entity.as_ref().and_then(EntityId::event),
        Some("minecraft:entity_born")
    );
    assert_eq!(compact_text(&placer).unwrap(), text);
}

#[test]
fn a_malformed_identifier_is_kept_not_rejected() {
    let placer: Placer = typed(r#"{"block":"demo:bad block"}"#).unwrap();
    assert_eq!(placer.block.as_str(), "demo:bad block");
    assert!(!placer.block.is_well_formed());
    assert!(placer.entity.is_none());
}

#[test]
fn a_json_value_other_than_a_string_is_rejected() {
    for text in [r#"{"block":5}"#, r#"{"block":true}"#, r#"{"block":null}"#] {
        assert!(typed::<Placer>(text).is_err(), "{text} is no identifier");
    }
}
