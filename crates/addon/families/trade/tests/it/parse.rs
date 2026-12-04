//! Reading a trade table into the typed value: the newest format's documents, its defaults
//! and the game's own files.

use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_trade::{ItemList, Quantity};

use crate::common::*;

#[test]
fn a_null_weight_in_a_legacy_table_reads_as_no_weight() {
    // The hand-written legacy parser below 1.21.30 is not a strict reader: its `null`
    // handling is the family's own.
    let table = doc(
        None,
        r#"[{"trades": [{"weight": null, "wants": [{"item": "minecraft:wheat"}], "gives": [{"item": "minecraft:emerald"}]}]}]"#,
    );
    let document = loads(&table);
    let trade = &document.value().tiers[0].groups[0].trades[0];
    assert_eq!(trade.weight, None);
    assert_eq!(trade.wants[0].items()[0].item.as_str(), "minecraft:wheat");
}

#[test]
fn the_legacy_parser_reads_an_item_number_as_its_text() {
    let numbered = r#"{"wants": [{"item": 5}], "gives": [{"item": "minecraft:emerald"}]}"#;
    let document = loads(&doc(None, &flat(&[numbered.to_owned()])));
    assert_eq!(
        document.value().tiers[0].groups[0].trades[0].wants[0].items()[0]
            .item
            .as_str(),
        "5"
    );
}

// The game's own trade table test fills a template with its own arguments ("1.21.30", 2, 1,
// "test:offer", "test:receive", 6); the fixture is that table.

#[test]
fn the_games_own_test_table_loads_without_a_finding_as_the_newest_struct() {
    let document = loads(&fixture("engine_test_table.json"));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 21, 30));
}

#[test]
fn the_games_own_test_table_reads_the_values_the_game_expects() {
    let document = loads(&fixture("engine_test_table.json"));
    let table = document.value();
    assert_eq!(table.tiers.len(), 1, "Expected number of tiers to match");
    assert_eq!(
        table.tiers[0].total_exp_required, 2,
        "Expected exp to unlock to match"
    );
    assert_eq!(
        table.tiers[0].groups.len(),
        1,
        "Expected number of groups to match"
    );
    let group = &table.tiers[0].groups[0];
    assert_eq!(
        group.num_to_select,
        Some(1),
        "Expected number to select to match"
    );
    assert_eq!(group.trades.len(), 1, "Expected number of trades to match");
    let trade = &group.trades[0];
    assert_eq!(trade.max_uses, Some(6));
    assert_eq!(trade.wants[0].items()[0].item.as_str(), "test:offer");
    assert_eq!(trade.gives[0].items()[0].item.as_str(), "test:receive");
}

#[test]
fn a_stamped_group_without_num_to_select_reads_none_and_picks_nothing() {
    let document = loads(&doc(
        Some("1.21.30"),
        r#"[{"total_exp_required": 0, "groups": [{"trades": [
            {"wants": [{"item": "minecraft:wheat"}], "gives": [{"item": "minecraft:emerald"}]}
        ]}]}]"#,
    ));
    let group = &document.value().tiers[0].groups[0];
    assert_eq!((group.num_to_select, group.num_to_select()), (None, 0));
}

#[test]
fn a_stamped_trade_without_its_scalars_reads_the_schema_defaults() {
    let document = loads(&doc(
        Some("1.21.30"),
        r#"[{"total_exp_required": 0, "groups": [{"trades": [
            {"wants": [{"item": "minecraft:wheat"}], "gives": [{"item": "minecraft:emerald"}]}
        ]}]}]"#,
    ));
    let traded = trade(document.value(), 0, 0, 0);
    assert_eq!(
        (traded.trader_exp(), traded.max_uses(), traded.weight()),
        (1, 7, 1)
    );
}

#[test]
fn vanillas_1_26_10_butcher_table_loads_without_a_finding_as_the_newest_struct() {
    let document = loads(&fixture("butcher_trades_1_26_10.json"));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 21, 30));
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 26, 10))
    );
    assert!(!document.version().upgraded);
}

#[test]
fn vanillas_1_26_10_butcher_table_has_five_tiers_with_their_thresholds() {
    let document = loads(&fixture("butcher_trades_1_26_10.json"));
    let table = document.value();
    assert_eq!(table.tiers.len(), 5);
    assert_eq!(table.tiers[2].total_exp_required, 70);
}

#[test]
fn every_entry_of_vanillas_butcher_table_is_a_choice_of_items_with_empty_functions() {
    let document = loads(&fixture("butcher_trades_1_26_10.json"));
    for tier in &document.value().tiers {
        for group in &tier.groups {
            for trade in &group.trades {
                for list in trade.wants.iter().chain(&trade.gives) {
                    let ItemList::Choice { choice } = list else {
                        panic!("a bare item: {list:?}");
                    };
                    for item in choice {
                        assert_eq!(item.functions.as_deref(), Some(&[][..]));
                    }
                }
            }
        }
    }
}

#[test]
fn a_trade_that_writes_max_uses_only_reads_the_default_trader_exp() {
    let document = loads(&fixture("butcher_trades_1_26_10.json"));
    // Tier 0, group 1, trade 0.
    let first = trade(document.value(), 0, 1, 0);
    assert_eq!(first.trader_exp, None);
    assert_eq!(first.trader_exp(), 1);
    assert_eq!(first.max_uses(), 12);
}

#[test]
fn the_butchers_chicken_offer_reads_its_quantity_price_multiplier_and_selection() {
    let document = loads(&fixture("butcher_trades_1_26_10.json"));
    let table = document.value();
    let chicken = &trade(table, 0, 0, 0).wants[0].items()[0];
    assert_eq!(chicken.item.as_str(), "minecraft:chicken");
    assert_eq!(chicken.quantity_range(), (14, 14));
    assert_eq!(chicken.price_multiplier, Some(0.05));
    assert_eq!(table.tiers[0].groups[0].num_to_select(), 1);
}

#[test]
fn vanillas_1_26_10_cleric_table_loads_without_a_finding() {
    let document = loads(&fixture("cleric_trades_1_26_10.json"));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn omitted_trade_members_read_their_defaults() {
    let document = loads(&fixture("cleric_trades_1_26_10.json"));
    let plain = trade(document.value(), 0, 0, 0);
    assert_eq!((plain.trader_exp, plain.max_uses), (None, None));
    assert_eq!((plain.trader_exp(), plain.max_uses()), (1, 7));
    assert!(plain.reward_exp());
    assert_eq!(plain.weight(), 1);
}

#[test]
fn a_quantity_with_a_max_only_reads_one_to_max() {
    let document = loads(&fixture("cleric_trades_1_26_10.json"));
    let dye = &trade(document.value(), 1, 0, 1).gives[0].items()[0];
    assert_eq!(dye.item.as_str(), "minecraft:dye:4");
    assert_eq!(
        dye.quantity,
        Some(Quantity::Range {
            min: None,
            max: Some(2)
        })
    );
    assert_eq!(dye.quantity_range(), (1, 2));
}

#[test]
fn a_stamped_quantity_of_one_or_more_loads_in_both_forms() {
    for (quantity, expected) in [
        ("1", Quantity::Exact(1)),
        ("64", Quantity::Exact(64)),
        (
            r#"{"min": 1, "max": 1}"#,
            Quantity::Range {
                min: Some(1),
                max: Some(1),
            },
        ),
        (
            r"{}",
            Quantity::Range {
                min: None,
                max: None,
            },
        ),
    ] {
        let document = loads(&doc(
            Some("1.21.30"),
            &format!(
                r#"[{{"total_exp_required": 0, "groups": [{{"trades": [{{
                    "wants": [{{"item": "minecraft:wheat", "quantity": {quantity}}}],
                    "gives": [{{"item": "minecraft:emerald"}}]}}]}}]}}]"#
            ),
        ));
        assert!(document.diagnostics().is_empty());
        let item = &document.value().tiers[0].groups[0].trades[0].wants[0].items()[0];
        assert_eq!(item.quantity, Some(expected));
    }
}

#[test]
fn a_stamped_min_above_max_loads_as_written() {
    // The strict struct has no order rule: `min > max` is neither rejected nor reordered.
    let document = loads(&doc(
        Some("1.21.30"),
        r#"[{"total_exp_required": 0, "groups": [{"trades": [{
            "wants": [{"item": "minecraft:wheat", "quantity": {"min": 5, "max": 2}}],
            "gives": [{"item": "minecraft:emerald"}]}]}]}]"#,
    ));
    assert!(document.diagnostics().is_empty());
    let item = &document.value().tiers[0].groups[0].trades[0].wants[0].items()[0];
    assert_eq!(
        item.quantity,
        Some(Quantity::Range {
            min: Some(5),
            max: Some(2)
        })
    );
    assert_eq!(item.quantity_range(), (5, 2));
}
