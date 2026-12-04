//! The engine's pushable upgrade tests (`tests/fixtures/engine/pushable_upgrade_*.json`):
//! what the chain makes of `pushable` at each version.

use bedrock_addon_core::document::Content;
use bedrock_addon_json::Value;

use crate::common::engine::PUSHABLE_UPGRADE;
use crate::common::{cx, fixture, stable};

/// The mob has `pushable_by_block` and `pushable_by_entity` where the game's test expects the
/// components, and never the old `pushable`.
#[test]
fn the_engine_s_pushable_upgrade_documents_get_the_pushable_split_where_the_game_does() {
    for (name, pushable) in PUSHABLE_UPGRADE {
        let text = fixture(&format!("engine/{name}"));
        let (entity, _) = stable(&text, &cx());
        let written: Value =
            bedrock_addon_json::from_str_jsonc(&entity.to_json().unwrap()).unwrap();
        let components = written
            .as_object()
            .and_then(|root| root.get("minecraft:entity"))
            .and_then(Value::as_object)
            .and_then(|payload| payload.get("components"))
            .and_then(Value::as_object);
        let has = |key: &str| components.is_some_and(|c| c.get(key).is_some());
        assert_eq!(has("minecraft:pushable_by_block"), pushable, "{name}");
        assert_eq!(has("minecraft:pushable_by_entity"), pushable, "{name}");
        assert!(!has("minecraft:pushable"), "{name}");
    }
}
