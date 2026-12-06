//! The trigger members a struct lists: its `EventTrigger` fields, and the struct itself where it
//! is marked `trigger`.

use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::shared::EventTrigger;

use super::Boss;

#[test]
fn an_event_trigger_field_is_a_trigger_member() {
    assert_eq!(Boss::triggers(), ["on_x"]);
}

/// A struct that is an event trigger itself (an entity's `on_hurt` component).
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(trigger)]
struct OnHurt {
    #[schema(default = String::new())]
    event: String,
    on_x: Option<EventTrigger>,
}

#[test]
fn a_struct_marked_trigger_is_its_own_trigger_member_before_its_fields() {
    assert_eq!(OnHurt::triggers(), ["", "on_x"]);
    let mut out = Vec::new();
    OnHurt::trigger_members("minecraft:on_hurt", &mut out);
    assert_eq!(out, ["minecraft:on_hurt", "minecraft:on_hurt.on_x"]);
}
