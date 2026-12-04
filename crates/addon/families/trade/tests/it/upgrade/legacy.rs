//! Legacy documents upgraded to the newest shape: flat trades, defaults and the deprecated
//! side-cars.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_trade::{ItemList, Tier, TradeTable};

use crate::common::*;

/// One tier with one group of one trade, as in a 1.26.10 file.
const ONE_TRADE: &str = r#"[{"total_exp_required": 0, "groups": [{"num_to_select": -1, "trades": [
    {"wants": [{"item": "minecraft:wheat", "quantity": 20}], "gives": [{"item": "minecraft:emerald"}]}
]}]}]"#;

/// A tier whose group has no `num_to_select`.
const GROUP_WITHOUT_SELECT: &str = r#"[{"total_exp_required": 0, "groups": [{"trades": [
    {"wants": [{"item": "minecraft:wheat"}], "gives": [{"item": "minecraft:emerald"}]},
    {"wants": [{"item": "minecraft:potato"}], "gives": [{"item": "minecraft:emerald"}]}
]}]}]"#;

#[test]
fn a_document_of_flat_tiers_upgrades_without_a_finding() {
    let document = loads(&fixture("flat_tiers.json"));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn each_flat_tier_becomes_one_group_that_selects_all() {
    let document = loads(&fixture("flat_tiers.json"));
    let table = document.value();
    assert_eq!(table.tiers.len(), 2);
    for tier in &table.tiers {
        assert_eq!(tier.groups.len(), 1);
        assert_eq!(tier.groups[0].num_to_select, Some(-1));
    }
    assert_eq!(table.tiers[0].groups[0].trades.len(), 2);
}

#[test]
fn a_tier_without_total_exp_required_takes_its_index() {
    let document = loads(&fixture("flat_tiers.json"));
    for (index, tier) in document.value().tiers.iter().enumerate() {
        assert_eq!(tier.total_exp_required, u32::try_from(index).unwrap());
    }
}

#[test]
fn the_trades_of_a_flat_tier_keep_their_members() {
    let document = loads(&fixture("flat_tiers.json"));
    let table = document.value();
    let first = trade(table, 0, 0, 0);
    assert_eq!((first.trader_exp, first.max_uses), (Some(2), Some(16)));
    assert_eq!(
        trade(table, 1, 0, 0).gives[0].items()[0].item.as_str(),
        "minecraft:bread"
    );
}

#[test]
fn a_legacy_document_without_a_version_loads_without_a_finding_and_is_marked_upgraded() {
    let legacy = loads(&doc(None, ONE_TRADE));
    assert!(
        legacy.diagnostics().is_empty(),
        "no missing format version finding: {:#?}",
        legacy.diagnostics()
    );
    assert_eq!(legacy.version().written, None);
    assert_eq!(legacy.version().parsed_as, FormatVersion::new(0, 0, 0));
    assert!(legacy.version().upgraded);
}

#[test]
fn a_legacy_trade_without_its_scalars_reads_the_stamped_defaults() {
    let legacy = loads(&doc(None, ONE_TRADE));
    let traded = trade(legacy.value(), 0, 0, 0);
    assert_eq!(
        (
            traded.trader_exp(),
            traded.max_uses(),
            traded.reward_exp(),
            traded.weight()
        ),
        (1, 7, true, 1)
    );
}

#[test]
fn a_legacy_table_upgrades_to_the_value_of_the_same_table_stamped_1_21_30() {
    let legacy = loads(&doc(None, ONE_TRADE));
    let stamped = loads(&doc(Some("1.21.30"), ONE_TRADE));
    assert_eq!(legacy.value(), stamped.value());
}

#[test]
fn four_flat_tiers_take_0_1_2_3_as_their_exp_thresholds() {
    let legacy = loads(&fixture("farmer_trades_unstamped.json"));
    let totals: Vec<u32> = legacy
        .value()
        .tiers
        .iter()
        .map(|t| t.total_exp_required)
        .collect();
    assert_eq!(totals, [0, 1, 2, 3]);
}

#[test]
fn the_unstamped_farmer_table_upgrades_to_what_the_game_restamped_it_as() {
    let legacy = loads(&fixture("farmer_trades_unstamped.json"));
    let restamped = loads(&fixture("farmer_trades_1_26_10.json"));
    let (legacy, restamped) = (legacy.value(), restamped.value());
    let totals = |table: &TradeTable| -> Vec<u32> {
        table.tiers.iter().map(|t| t.total_exp_required).collect()
    };
    assert_eq!(totals(legacy), totals(restamped));
    for (old, new) in legacy.tiers.iter().zip(&restamped.tiers) {
        assert_eq!(old.groups.len(), 1);
        assert_eq!(old.groups[0].num_to_select, new.groups[0].num_to_select);
        let items = |tier: &Tier| -> Vec<(String, (u32, u32))> {
            tier.groups[0]
                .trades
                .iter()
                .flat_map(|t| t.wants.iter().chain(&t.gives))
                .flat_map(ItemList::items)
                .map(|i| (i.item.as_str().to_owned(), i.quantity_range()))
                .collect()
        };
        assert_eq!(items(old), items(new));
    }
}

#[test]
fn legacy_functions_and_filters_are_held_under_the_deprecated_names() {
    let document = loads(WITH_SIDE_CARS);
    let item = &trade(document.value(), 0, 0, 0).wants[0].items()[0];
    assert_eq!(
        (item.functions.as_ref(), item.filters.as_ref()),
        (None, None)
    );
    assert!(item.legacy_functions.is_some() && item.legacy_filters.is_some());
}

#[test]
fn a_legacy_group_without_num_to_select_selects_all() {
    let legacy = loads(&doc(None, GROUP_WITHOUT_SELECT));
    assert_eq!(legacy.value().tiers[0].groups[0].num_to_select, Some(-1));
}

/// The strict fixture with its `format_version` taken out, so the legacy parser reads it.
fn unstamped_butcher() -> String {
    let stamped = fixture("butcher_trades_1_26_10_legacy_members.json");
    let unstamped = stamped.replace(r#""format_version": "1.26.10","#, "");
    assert_ne!(stamped, unstamped);
    unstamped
}

#[test]
fn the_strict_fixture_without_its_version_is_read_by_the_legacy_parser_without_errors() {
    let document = loads(&unstamped_butcher());
    assert_eq!(document.version().parsed_as, FormatVersion::new(0, 0, 0));
    assert!(above_info(document.diagnostics()).is_empty());
}

#[test]
fn a_flat_trades_member_beside_groups_is_dropped_and_told() {
    let document = loads(&unstamped_butcher());
    // Tier 0 keeps its two groups; its flat `trades` is not read.
    assert_eq!(document.value().tiers[0].groups.len(), 2);
    found_at(
        document.diagnostics(),
        "core/dropped_field",
        Severity::Info,
        "tiers/0/trades",
    );
}

#[test]
fn a_missing_total_exp_required_takes_the_tier_index_and_a_written_one_is_kept() {
    let document = loads(&unstamped_butcher());
    let table = document.value();
    assert_eq!(table.tiers[1].total_exp_required, 1);
    assert_eq!(table.tiers[2].total_exp_required, 70);
}

#[test]
fn biomes_are_read_by_the_gate_of_the_unstamped_strict_fixture() {
    let document = loads(&unstamped_butcher());
    assert!(
        trade(document.value(), 0, 0, 0).wants[0].items()[0]
            .legacy_filters
            .is_some()
    );
}
