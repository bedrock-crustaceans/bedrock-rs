//! `admire_item`, `barter`, `trade_table`, `tamemount`, `wither_target_highest_damage`,
//! `inventory`, `shareables` and `economy_trade_table`: their values, defaults and refused
//! input.

use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_family_entity_server::component::{
    AdmireItem, Barter, EntityTypes, Tamemount, TradeTable, WitherTargetHighestDamage,
};
use bedrock_addon_shared_shapes::ItemDescriptor;

use bedrock_addon_core::diagnostic::Severity;

use crate::common::component::*;

#[test]
fn admire_item_reads_its_defaults() {
    let (admire, _) = strict::<AdmireItem>("{}");
    assert_eq!(admire, AdmireItem::default());
    assert_eq!(
        (admire.duration, admire.cooldown_after_being_attacked),
        (10, 10)
    );
}

#[test]
fn barter_reads_its_defaults() {
    let (barter, _) = strict::<Barter>("{}");
    assert_eq!(barter, Barter::default());
    assert_eq!(barter.cooldown_after_being_attacked, 10);
}

#[test]
fn trade_table_reads_its_defaults() {
    assert_eq!(strict::<TradeTable>("{}").0, TradeTable::default());
}

#[test]
fn tamemount_reads_items_and_its_tame_event() {
    let value = round_trip::<Tamemount>(
        r#"{"min_temper": 0, "max_temper": 100, "feed_text": "action.interact.feed",
            "ride_text": "action.interact.mount",
            "feed_items": [{"item": "minecraft:wheat", "temper_mod": 3},
                           {"item": {"tags": "query.any_tag('minecraft:horse_food')"}, "temper_mod": 5}],
            "auto_reject_items": [{"item": "minecraft:horsearmorleather"}],
            "tame_event": {"event": "minecraft:on_tame", "target": "self"}}"#,
    );
    assert_eq!(value.feed_items.len(), 2);
    assert_eq!(value.feed_items[0].temper_mod, 3);
    assert!(matches!(
        value.feed_items[1].item,
        Some(ItemDescriptor::Tags { .. })
    ));
    assert_eq!(value.auto_reject_items.len(), 1);
    assert_eq!(
        value.tame_event.as_ref().and_then(|e| e.event.as_deref()),
        Some("minecraft:on_tame")
    );
}

#[test]
fn tamemount_reads_its_defaults() {
    let (default, _) = strict::<Tamemount>("{}");
    assert_eq!(default, Tamemount::default());
    assert_eq!(default.attempt_temper_mod, 5);
    assert_eq!(default.max_temper, 100);
}

#[test]
fn wither_target_highest_damage_reads_one_or_many_mob_descriptors() {
    let one = round_trip::<WitherTargetHighestDamage>(
        r#"{"priority": 1, "entity_types": {"filters": {"test": "is_family", "subject": "other", "value": "monster"}, "max_dist": 32}}"#,
    );
    assert!(matches!(one.entity_types, EntityTypes::One(_)));
    let many = round_trip::<WitherTargetHighestDamage>(
        r#"{"entity_types": [{"max_dist": 24}, {"must_see": true}]}"#,
    );
    let EntityTypes::Many(list) = &many.entity_types else {
        panic!("an array")
    };
    assert_eq!(list[0].max_dist, 24.0);
    assert_eq!(list[1].max_dist, 16.0);
    assert_eq!(list[1].must_see, Some(true));
}

#[test]
fn a_negative_wither_target_priority_is_refused() {
    let (value, d) =
        read_as::<WitherTargetHighestDamage>(r#"{"priority": -1}"#, ConvertMode::Strict);
    assert!(value.is_none());
    assert!(
        has(
            &d,
            |c| c.id() == "core/invalid_value",
            Severity::Error,
            "priority"
        ),
        "{d:?}"
    );
}

// ---- inventory, shareables, economy_trade_table: read inside a document ----

#[test]
fn inventory_reads_its_values() {
    assert_eq!(
        written(
            "1.26.60",
            "minecraft:inventory",
            &engine("inventory_chest.json")
        ),
        json(&engine("inventory_chest.json"))
    );
}

#[test]
fn inventory_reads_its_values_below_1_26_60() {
    assert_eq!(
        written(
            "1.26.50",
            "minecraft:inventory",
            &engine("inventory_hopper.json")
        ),
        json(&engine("inventory_hopper.json"))
    );
}

/// The defaults: `container_type` "none", 5 slots.
#[test]
fn inventory_reads_its_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        assert_eq!(
            written(version, "minecraft:inventory", &engine("empty.json")),
            json(
                r#"{"container_type": "none", "inventory_size": 5, "can_be_siphoned_from": false,
                    "private": false, "restrict_to_owner": false, "additional_slots_per_strength": 0}"#
            ),
            "{version}"
        );
    }
}

#[test]
fn a_string_inventory_size_is_refused_at_1_26_60() {
    assert_error_at(
        "1.26.60",
        "minecraft:inventory",
        &engine("inventory_string_size.json"),
        "inventory_size",
        "core/invalid_type",
    );
}

/// The 1.26.60 template's `shareables`, with two items.
#[test]
fn shareables_read_their_items() {
    let (components, _) = written_components(&engine("template_1_26_60.json"));
    let shareables = member(&components, "minecraft:shareables");
    assert!(
        has_members(
            &shareables,
            &json(
                r#"{"singular_pickup": true, "all_items": true, "all_items_max_amount": 1,
                      "all_items_want_amount": -1, "all_items_surplus_amount": -1}"#
            )
        ),
        "{shareables:?}"
    );
    assert_eq!(
        at(&shareables, "items/0/item"),
        Some(json(r#""minecraft:is_food""#))
    );
    assert_eq!(at(&shareables, "items/1/max_amount"), Some(json("1")));
}

/// An item's defaults: −1 amounts, priority 0, every flag false.
#[test]
fn a_shareable_item_takes_its_defaults() {
    assert_members(
        "1.26.60",
        "minecraft:shareables",
        r#"{"items": [{"item": "minecraft:apple"}]}"#,
        r#"{"items": [{"item": "minecraft:apple", "want_amount": -1, "surplus_amount": -1,
            "max_amount": -1, "pickup_limit": -1, "craft_into": "", "priority": 0,
            "admire": false, "barter": false, "stored_in_inventory": false,
            "consume_item": false, "pickup_only": false}]}"#,
    );
}

#[test]
fn shareables_read_their_defaults() {
    for version in ["1.26.60", "1.26.50"] {
        assert_eq!(
            written(version, "minecraft:shareables", &engine("empty.json")),
            json(
                r#"{"singular_pickup": false, "all_items": false, "all_items_want_amount": -1,
                    "all_items_surplus_amount": -1, "all_items_max_amount": -1, "items": []}"#
            ),
            "{version}"
        );
    }
}

/// The 1.26.60 template's `economy_trade_table`: every value the game's test asserts.
#[test]
fn economy_trade_table_reads_its_values() {
    let (cereal, _) = written_components(&engine("template_1_26_60.json"));
    let table = member(&cereal, "minecraft:economy_trade_table");
    assert!(
        has_members(
            &table,
            &json(
                r#"{"display_name": "entity.villager.toolsmith", "table": "trading/tool_smith_trades.json",
                    "new_screen": true, "hero_demand_discount": -6,
                    "cured_discount": {"min": -30, "max": -24}, "nearby_cured_discount": -18,
                    "persist_trades": true, "convert_trades_economy": true,
                    "show_trade_screen": false, "use_legacy_price_formula": true}"#
            )
        ),
        "{table:?}"
    );
}

#[test]
fn economy_trade_table_reads_its_defaults() {
    assert_members(
        "1.26.60",
        "minecraft:economy_trade_table",
        &engine("empty.json"),
        r#"{"display_name": "", "table": "", "new_screen": false, "hero_demand_discount": -4,
            "nearby_cured_discount": -20, "max_nearby_cured_discount": -200,
            "persist_trades": false, "convert_trades_economy": false, "show_trade_screen": true,
            "use_legacy_price_formula": false}"#,
    );
    let defaults = written(
        "1.26.60",
        "minecraft:economy_trade_table",
        &engine("empty.json"),
    );
    for key in ["cured_discount", "max_cured_discount"] {
        assert_eq!(at(&defaults, key), Some(json("[-25, -20]")), "{key}");
    }
}

/// The typed default of `use_legacy_price_formula` is `false`.
#[test]
fn use_legacy_price_formula_defaults_to_false() {
    assert_eq!(
        at(
            &written("1.26.60", "minecraft:economy_trade_table", "{}"),
            "use_legacy_price_formula"
        ),
        Some(json("false"))
    );
}
