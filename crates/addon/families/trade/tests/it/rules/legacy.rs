//! The legacy parser's messages and what each one drops.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::{Document, JsonDocument};
use bedrock_addon_family_trade::TradeTable;

#[test]
fn a_groups_member_that_is_no_array_rejects_the_table_with_the_games_text() {
    let d = rejects(r#"{"tiers": [{"groups": {}}]}"#);
    let finding = found_at(&d, "trade/groups_array", Severity::Error, "tiers/0/groups");
    assert_eq!(finding.code.to_string(), "\"groups\" must be an array");
}

#[test]
fn a_null_groups_member_is_no_groups_and_the_flat_form_is_read_instead() {
    let tiers = format!(r#"[{{"groups": null, "trades": [{}]}}]"#, a_trade(""));
    let document = loads(&doc(None, &tiers));
    assert!(above_info(document.diagnostics()).is_empty());
    let groups = &document.value().tiers[0].groups;
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].num_to_select, Some(-1));
}

#[test]
fn a_group_whose_trades_is_missing_or_no_array_is_dropped_alone() {
    let document = loads(&doc(
        None,
        &format!(
            r#"[{{"groups": [{{"trades": {{}}}}, {{"trades": [{}]}}, {{"num_to_select": 1}}]}}]"#,
            a_trade("")
        ),
    ));
    let d = document.diagnostics();
    let wrong = found_at(
        d,
        "trade/trades_array",
        Severity::Error,
        "tiers/0/groups/0/trades",
    );
    assert_eq!(wrong.code.to_string(), "\"trades\" must be an array");
    let missing = found_at(
        d,
        "trade/trades_missing",
        Severity::Error,
        "tiers/0/groups/2/trades",
    );
    assert_eq!(missing.code.to_string(), "\"trades\" must be an array");
    assert_eq!(above_info(d).len(), 2, "{}", summary(d));
    let groups = &document.value().tiers[0].groups;
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].trades.len(), 1);
}

#[test]
fn flat_trades_that_is_no_array_leaves_the_tier_without_groups() {
    let document = loads(&doc(None, r#"[{"trades": {}}]"#));
    let finding = only(document.diagnostics());
    assert_eq!(finding.code.id(), "trade/trades_array");
    assert_eq!(finding.location.json_path.to_string(), "tiers/0/trades");
    assert!(document.value().tiers[0].groups.is_empty());
}

#[test]
fn a_trade_whose_wants_holds_only_an_empty_choice_is_dropped_alone() {
    let empty = r#"{"wants": [{"choice": []}], "gives": [{"item": "minecraft:emerald"}]}"#;
    let document = loads(&doc(None, &flat(&[empty.to_owned(), a_trade("")])));
    let finding = only(document.diagnostics());
    assert_eq!(
        (finding.code.id(), finding.severity),
        ("trade/no_offers", Severity::Error)
    );
    assert_eq!(
        finding.location.json_path.to_string(),
        "tiers/0/trades/0/wants"
    );
    let text = finding.code.to_string();
    assert!(text.starts_with("Trade table {"), "{text}");
    assert!(
        text.ends_with("} doesn't contain any offers, at least one is required"),
        "{text}"
    );
    let trades = &document.value().tiers[0].groups[0].trades;
    assert_eq!(trades.len(), 1);
    assert_eq!(
        trades[0].wants[0].items()[0].item.as_str(),
        "minecraft:wheat"
    );
}

#[test]
fn a_trade_without_gives_is_dropped_alone_with_the_games_receives_text() {
    for gives in [r#""gives": [], "#, r#""gives": [{"choice": []}], "#, ""] {
        let empty = format!(r#"{{{gives}"wants": [{{"item": "minecraft:wheat"}}]}}"#);
        let document = loads(&doc(None, &flat(&[a_trade(""), empty])));
        let finding = only(document.diagnostics());
        assert_eq!(
            (finding.code.id(), finding.severity),
            ("trade/no_receives", Severity::Error)
        );
        assert_eq!(
            finding.location.json_path.to_string(),
            "tiers/0/trades/1/gives"
        );
        let text = finding.code.to_string();
        assert!(text.starts_with("Trade {"), "{text}");
        assert!(
            text.ends_with("} doesn't have any recieves, at least one is required"),
            "{text}"
        );
        assert_eq!(document.value().tiers[0].groups[0].trades.len(), 1);
    }
}

#[test]
fn a_trade_without_wants_reports_the_offers_only() {
    // `wants` is read first; the trade is dropped before `gives` is looked at.
    let document = loads(&doc(None, &flat(&["{}".to_owned(), a_trade("")])));
    let finding = only(document.diagnostics());
    assert_eq!(
        finding.location.json_path.to_string(),
        "tiers/0/trades/0/wants"
    );
}

#[test]
fn a_legacy_trade_dropped_at_wants_or_gives_tells_nothing_of_the_members_after_them() {
    // The game returns at the first of the two that holds no entry: the members after it are
    // not read, so nothing is told of them.
    for (trade, side) in [
        (
            r#"{"wants": [], "gives": [{"item": "x:y", "price_multiplier": "p"}], "trader_exp": "x"}"#,
            "wants",
        ),
        (
            r#"{"wants": [{"item": "x:y"}], "gives": [{"choice": []}], "max_uses": true, "weight": 0.5}"#,
            "gives",
        ),
    ] {
        let document = loads(&doc(None, &flat(&[trade.to_owned(), a_trade("")])));
        let told: Vec<String> = document
            .diagnostics()
            .iter()
            .map(|f| format!("{} {}", f.code.id(), f.location.json_path))
            .collect();
        let code = if side == "wants" {
            "trade/no_offers"
        } else {
            "trade/no_receives"
        };
        assert_eq!(
            told,
            [
                format!("{code} tiers/0/trades/0/{side}"),
                "core/dropped_field tiers/0/trades/0".to_owned()
            ],
            "{trade}"
        );
    }
}

#[test]
fn a_legacy_weight_of_zero_or_less_drops_the_trade_with_the_games_text() {
    for (weight, text) in [
        (0, "Invalid weight value: 0"),
        (-2, "Invalid weight value: -2"),
    ] {
        let bad = a_trade(&format!(r#""weight": {weight}, "#));
        let document = loads(&doc(
            None,
            &grouped(r#""num_to_select": 1, "#, &[bad, a_trade("")]),
        ));
        let finding = only(document.diagnostics());
        assert_eq!(
            (finding.code.id(), finding.severity),
            ("trade/invalid_weight", Severity::Error)
        );
        assert_eq!(
            finding.location.json_path.to_string(),
            "tiers/0/groups/0/trades/0/weight"
        );
        assert_eq!(finding.code.to_string(), text);
        assert_eq!(document.value().tiers[0].groups[0].trades.len(), 1);
    }
}

/// A trade whose scalars are written as other types than the members take.
fn converted_scalars() -> Document<TradeTable> {
    let trade = r#"{"wants": [{"item": true, "price_multiplier": "x"}],
        "gives": [{"item": "minecraft:emerald", "price_multiplier": 1}],
        "trader_exp": 2.9, "max_uses": true, "reward_exp": 0, "weight": 4.2}"#;
    loads(&doc(
        None,
        &grouped(r#""num_to_select": 1.0, "#, &[trade.to_owned()]),
    ))
}

#[test]
fn each_scalar_the_legacy_parser_converts_is_told_at_its_member() {
    let document = converted_scalars();
    // The game converts in silence; each value read as another one than the file writes is
    // told as information at its member. `1.0` is the number 1: nothing to tell.
    let told: Vec<(&str, Severity, String)> = infos(document.diagnostics())
        .iter()
        .map(|f| (f.code.id(), f.severity, f.location.json_path.to_string()))
        .collect();
    let at = |member: &str| format!("tiers/0/groups/0/trades/0/{member}");
    assert_eq!(
        told,
        [
            (
                "core/invalid_type",
                Severity::Info,
                at("wants/0/price_multiplier")
            ),
            ("core/invalid_type", Severity::Info, at("wants/0/item")),
            ("core/invalid_value", Severity::Info, at("trader_exp")),
            ("core/invalid_type", Severity::Info, at("max_uses")),
            ("core/invalid_type", Severity::Info, at("reward_exp")),
            ("core/invalid_value", Severity::Info, at("weight")),
        ]
    );
}

#[test]
fn legacy_scalars_convert_as_jsoncpp_does() {
    let document = converted_scalars();
    let group = &document.value().tiers[0].groups[0];
    assert_eq!(group.num_to_select, Some(1));
    let traded = &group.trades[0];
    assert_eq!(
        (
            traded.trader_exp,
            traded.max_uses,
            traded.reward_exp,
            traded.weight
        ),
        (Some(2), Some(1), Some(false), Some(4))
    );
    let wanted = &traded.wants[0].items()[0];
    assert_eq!(wanted.item.as_str(), "true");
    // A price multiplier that is no number reads as absent (the game: 0.0).
    assert_eq!(wanted.price_multiplier, None);
    assert_eq!(traded.gives[0].items()[0].price_multiplier, Some(1.0));
}

#[test]
fn a_legacy_scalar_no_conversion_takes_is_told_and_reads_as_absent() {
    for (member, key, code) in [
        (r#""trader_exp": "2", "#, "trader_exp", "core/invalid_type"),
        (r#""trader_exp": -1, "#, "trader_exp", "core/invalid_value"),
        (r#""max_uses": [7], "#, "max_uses", "core/invalid_type"),
        (
            r#""max_uses": 3000000000, "#,
            "max_uses",
            "core/invalid_value",
        ),
        (
            r#""reward_exp": "yes", "#,
            "reward_exp",
            "core/invalid_type",
        ),
    ] {
        let document = loads(&doc(
            None,
            &grouped(r#""num_to_select": 1, "#, &[a_trade(member)]),
        ));
        let finding = only_info(document.diagnostics());
        assert_eq!(
            (finding.code.id(), finding.severity),
            (code, Severity::Info),
            "{member}"
        );
        assert_eq!(
            finding.location.json_path.to_string(),
            format!("tiers/0/groups/0/trades/0/{key}")
        );
        let traded = &document.value().tiers[0].groups[0].trades[0];
        assert_eq!(
            (traded.trader_exp, traded.max_uses, traded.reward_exp),
            (None, None, None)
        );
    }
}

#[test]
fn a_legacy_item_that_is_an_object_reads_as_an_empty_name_and_is_told() {
    let trade = r#"{"wants": [{"item": {}}], "gives": [{"item": "minecraft:emerald"}]}"#;
    let document = loads(&doc(None, &flat(&[trade.to_owned()])));
    let finding = only_info(document.diagnostics());
    assert_eq!(finding.code.id(), "core/invalid_type");
    assert_eq!(
        finding.location.json_path.to_string(),
        "tiers/0/trades/0/wants/0/item"
    );
    let item = &document.value().tiers[0].groups[0].trades[0].wants[0].items()[0];
    assert_eq!(item.item.as_str(), "");
}

#[test]
fn a_legacy_entry_that_is_no_object_is_told_and_dropped() {
    let trade = r#"{"wants": ["minecraft:wheat", {"item": "minecraft:carrot"}],
        "gives": [{"item": "minecraft:emerald"}]}"#;
    let document = loads(&doc(None, &flat(&[trade.to_owned()])));
    let finding = only_info(document.diagnostics());
    assert_eq!(finding.code.id(), "core/invalid_type");
    assert_eq!(
        finding.location.json_path.to_string(),
        "tiers/0/trades/0/wants/0"
    );
    assert_eq!(document.value().tiers[0].groups[0].trades[0].wants.len(), 1);
}

#[test]
fn a_legacy_real_beyond_an_integer_member_is_told_as_a_value() {
    let document = loads(&doc(
        None,
        &grouped(
            r#""num_to_select": 1, "#,
            &[a_trade(r#""max_uses": 1e30, "#)],
        ),
    ));
    let finding = only_info(document.diagnostics());
    assert_eq!(finding.code.id(), "core/invalid_value");
    assert_eq!(
        finding.location.json_path.to_string(),
        "tiers/0/groups/0/trades/0/max_uses"
    );
}

#[test]
fn a_legacy_integer_member_takes_both_ends_of_its_type() {
    // `u32` takes 0 and its maximum, `i32` both of its ends.
    let ends = a_trade(r#""trader_exp": 4294967295, "max_uses": -2147483648, "#);
    let document = loads(&doc(None, &grouped(r#""num_to_select": 1, "#, &[ends])));
    assert!(above_info(document.diagnostics()).is_empty());
    let traded = &document.value().tiers[0].groups[0].trades[0];
    assert_eq!(
        (traded.trader_exp, traded.max_uses),
        (Some(u32::MAX), Some(i32::MIN))
    );
    let zero = a_trade(r#""trader_exp": 0, "max_uses": 2147483647, "reward_exp": false, "#);
    let document = loads(&doc(None, &grouped(r#""num_to_select": 1, "#, &[zero])));
    assert!(above_info(document.diagnostics()).is_empty());
    let traded = &document.value().tiers[0].groups[0].trades[0];
    assert_eq!(
        (traded.trader_exp, traded.max_uses, traded.reward_exp()),
        (Some(0), Some(i32::MAX), false)
    );
}

#[test]
fn an_integer_one_past_an_end_of_its_type_is_told_as_a_value() {
    for (member, key) in [
        (r#""trader_exp": 4294967296, "#, "trader_exp"),
        (r#""max_uses": 2147483648, "#, "max_uses"),
        (r#""max_uses": -2147483649, "#, "max_uses"),
    ] {
        let document = loads(&doc(
            None,
            &grouped(r#""num_to_select": 1, "#, &[a_trade(member)]),
        ));
        let finding = only_info(document.diagnostics());
        assert_eq!(finding.code.id(), "core/invalid_value", "{member}");
        assert!(finding.location.json_path.to_string().ends_with(key));
    }
}

#[test]
fn a_legacy_group_that_is_no_object_is_dropped_for_having_no_trades() {
    let document = loads(&doc(None, r#"[{"groups": [3]}]"#));
    let finding = only(document.diagnostics());
    assert_eq!(finding.code.id(), "trade/trades_missing");
    assert_eq!(
        finding.location.json_path.to_string(),
        "tiers/0/groups/0/trades"
    );
    assert!(document.value().tiers[0].groups.is_empty());
}

#[test]
fn a_legacy_trade_that_is_no_object_is_dropped_for_having_no_wants() {
    let document = loads(&doc(None, &flat(&["5".to_owned(), a_trade("")])));
    let finding = only(document.diagnostics());
    assert_eq!(finding.code.id(), "trade/no_offers");
    assert_eq!(
        finding.location.json_path.to_string(),
        "tiers/0/trades/0/wants"
    );
    assert_eq!(document.value().tiers[0].groups[0].trades.len(), 1);
}

#[test]
fn a_legacy_tier_with_neither_groups_nor_trades_is_read_as_the_flat_form_without_trades() {
    let document = loads(&doc(None, "[{}]"));
    let finding = only(document.diagnostics());
    assert_eq!(finding.code.id(), "trade/trades_missing");
    assert_eq!(finding.location.json_path.to_string(), "tiers/0/trades");
    assert_eq!(finding.code.to_string(), "\"trades\" must be an array");
}

#[test]
fn a_legacy_choice_that_is_no_array_leaves_the_entry_a_bare_item() {
    use bedrock_addon_family_trade::ItemList;
    let trade = r#"{"wants": [{"item": "minecraft:wheat", "choice": null},
        {"item": "minecraft:carrot", "choice": {}}],
        "gives": [{"item": "minecraft:emerald"}]}"#;
    let document = loads(&doc(None, &flat(&[trade.to_owned()])));
    let wants = &document.value().tiers[0].groups[0].trades[0].wants;
    assert!(matches!(wants[0], ItemList::Item(_)) && matches!(wants[1], ItemList::Item(_)));
    assert_eq!(wants[1].items()[0].item.as_str(), "minecraft:carrot");
    // `choice` is then a member the item does not have.
    let d = document.diagnostics();
    found_at(
        d,
        "core/unrecognized_field",
        Severity::Info,
        "tiers/0/trades/0/wants/0/choice",
    );
    found_at(
        d,
        "core/unrecognized_field",
        Severity::Info,
        "tiers/0/trades/0/wants/1/choice",
    );
    assert!(above_info(d).is_empty());
}

#[test]
fn an_unknown_member_of_a_legacy_table_is_told_as_information_and_ignored() {
    let document = loads(
        r#"{"note": 1, "tiers": [{"tag": "x", "groups": [{"label": "y", "trades": [
            {"comment": "z", "wants": [{"item": "minecraft:wheat", "count": 2}],
             "gives": [{"choice": [{"item": "minecraft:emerald", "amount": 1}]}]}]}]}]}"#,
    );
    let d = document.diagnostics();
    for path in [
        "note",
        "tiers/0/tag",
        "tiers/0/groups/0/label",
        "tiers/0/groups/0/trades/0/comment",
        "tiers/0/groups/0/trades/0/wants/0/count",
        "tiers/0/groups/0/trades/0/gives/0/choice/0/amount",
    ] {
        found_at(d, "core/unrecognized_field", Severity::Info, path);
    }
    assert!(above_info(d).is_empty(), "{}", summary(d));
}

/// Below 1.21.30 the table is read by the legacy parser,
/// which binds no `__DEP_*` member: an author-written one is an unknown member, a warning, and
/// the table loads.
#[test]
fn an_author_written_dep_member_of_a_legacy_table_is_an_unknown_member_and_the_table_loads() {
    let trade = r#"{"wants": [{"item": "minecraft:wheat",
        "__DEP_fnctns": [{"function": "set_data", "data": 1}]}],
        "gives": [{"item": "minecraft:emerald"}]}"#;
    let document = loads(&doc(Some("1.20.30"), &grouped("", &[trade.to_owned()])));
    let d = document.diagnostics();
    assert!(!d.has_errors(), "{d:#?}");
    let told: Vec<String> = infos(d)
        .iter()
        .map(|f| format!("{:?} {} {}", f.severity, f.code.id(), f.location.json_path))
        .collect();
    assert_eq!(
        told,
        ["Info core/unrecognized_field tiers/0/groups/0/trades/0/wants/0/__DEP_fnctns"],
        "{d:#?}"
    );
}

/// A legacy trade that goes for its `wants`, `gives` or `weight`, and a group that goes for
/// its `trades`, is told at the trade or the group too: the member's line does not say that
/// the other members go with it.
#[test]
fn a_legacy_trade_or_group_that_goes_whole_for_one_member_is_told_where_it_is() {
    let document = loads(&doc(
        None,
        r#"[{"groups": [
            {"num_to_select": 1, "trades": [
                {"wants": [{"item": "minecraft:emerald"}], "gives": [{"item": "minecraft:bread"}]},
                {"wants": 7, "gives": [{"item": "minecraft:carrot"}]},
                {"wants": [{"item": "minecraft:emerald"}], "gives": "x"},
                {"wants": [{"item": "minecraft:emerald"}], "gives": [{"item": "minecraft:cookie"}], "weight": 0}]},
            {"num_to_select": 1, "trades": 7}]}]"#,
    ));
    let d = document.diagnostics();
    for at in [
        "tiers/0/groups/0/trades/1",
        "tiers/0/groups/0/trades/2",
        "tiers/0/groups/0/trades/3",
        "tiers/0/groups/1",
    ] {
        found_at(d, "core/dropped_field", Severity::Info, at);
    }
    assert_eq!(document.tiers[0].groups.len(), 1);
    assert_eq!(document.tiers[0].groups[0].trades.len(), 1);
}

/// A group left without a trade is not upgraded (this crate's own finding, at the group).
#[test]
fn a_group_left_without_a_trade_is_told_at_the_group() {
    let document = loads(&doc(
        None,
        r#"[{"groups": [{"num_to_select": 0, "trades": []}, {"num_to_select": 1, "trades": [
            {"wants": [{"item": "minecraft:emerald"}], "gives": [{"item": "minecraft:bread"}]}]}]}]"#,
    ));
    found_at(
        document.diagnostics(),
        "core/dropped_field",
        Severity::Info,
        "tiers/0/groups/0",
    );
}

/// A member of a `trader_material_type` function entry other than `function` goes with the
/// expansion below 1.18.20 and is told where it is.
#[test]
fn a_member_of_the_material_function_the_expansion_does_not_read_is_told() {
    let document = loads(&doc(
        None,
        r#"[{"trades": [{"wants": [{"item": "minecraft:emerald"}], "gives": [{"item": "minecraft:boat", "functions": [{"function": "trader_material_type", "zz": 3}]}]}]}]"#,
    ));
    found_at(
        document.diagnostics(),
        "core/unrecognized_field",
        Severity::Info,
        "tiers/0/trades/0/gives/0/functions/0/zz",
    );
}

/// What the step tells of a member is at the index the file has it at, behind a trade, an
/// entry or a `choice` element the reader left out, and behind a group it left out.
// The quantities are booleans, whose finding no number has: the legacy judge reads these
// documents too and puts numbers where they are, and a number's finding must be one the
// document does not have already.
#[test]
fn a_finding_of_the_step_behind_a_group_trade_or_entry_the_reader_leaves_out_is_at_the_index_of_the_file()
 {
    let document = loads(
        r#"{"tiers": [{"groups": [
            {"trades": 7},
            {"trades": [{"wants": [{"item": "minecraft:wheat"}]}]},
            {"trades": [
                {"wants": [{"item": "minecraft:wheat"}]},
                {"wants": [7, {"item": "minecraft:wheat", "quantity": false}],
                 "gives": [{"choice": []}, {"choice": [7, {"item": "minecraft:emerald", "quantity": true}]}]}
            ]}
        ]}]}"#,
    );
    let d = document.diagnostics();
    let upgrade: Vec<String> = d
        .iter()
        .filter(|f| f.phase == bedrock_addon_core::diagnostic::Phase::Upgrade)
        .map(|f| format!("{} {}", f.code.id(), f.location.json_path))
        .collect();
    assert_eq!(
        upgrade,
        [
            "core/invalid_value tiers/0/groups/1/trades",
            "core/dropped_field tiers/0/groups/1",
            "core/invalid_type tiers/0/groups/2/trades/1/wants/1/quantity",
            "core/invalid_type tiers/0/groups/2/trades/1/gives/1/choice/1/quantity",
        ],
        "{d:#?}"
    );
}

#[test]
fn a_finding_of_the_step_behind_a_flat_trade_the_reader_leaves_out_is_at_the_index_of_the_file() {
    let document = loads(
        r#"{"tiers": [{"trades": [
            {"gives": [{"item": "minecraft:emerald"}]},
            {"wants": [{"item": "minecraft:wheat", "quantity": false}], "gives": [{"item": "minecraft:emerald"}]}
        ]}]}"#,
    );
    found_at(
        document.diagnostics(),
        "core/invalid_type",
        Severity::Info,
        "tiers/0/trades/1/wants/0/quantity",
    );
}

/// The other door, `parse_as_written` and then `history::upgrade`, tells the step's findings
/// where the file has the members too: the document it is given carries what the reader
/// recorded.
#[test]
fn the_step_run_on_a_document_as_written_tells_its_findings_at_the_index_of_the_file() {
    use bedrock_addon_core::pack_identity::PackPath;
    let text = r#"{"tiers": [{"groups": [
        {"trades": 7},
        {"trades": [
            {"wants": [{"item": "minecraft:wheat"}]},
            {"wants": [7, {"item": "minecraft:wheat", "quantity": false}],
             "gives": [{"item": "minecraft:emerald"}]}
        ]}
    ]}]}"#;
    let path = PackPath::from_static("trading/test_trades.json");
    let cx = crate::common::cx();
    let written = TradeTable::parse_as_written(&path, text.as_bytes(), &cx).expect("it is read");
    let upgraded = bedrock_addon_family_trade::history::upgrade(written, &cx).expect("it loads");
    let told = |d: &bedrock_addon_core::diagnostic::Diagnostics| -> Vec<String> {
        d.iter()
            .map(|f| format!("{} {}", f.code.id(), f.location.json_path))
            .collect()
    };
    assert_eq!(
        told(upgraded.diagnostics()),
        told(loads(text).diagnostics())
    );
    found_at(
        upgraded.diagnostics(),
        "core/invalid_type",
        Severity::Info,
        "tiers/0/groups/1/trades/1/wants/1/quantity",
    );
}

#[test]
fn an_empty_choice_left_among_other_entries_is_told() {
    // An entry whose `choice` is empty goes; where other entries stay, it is told.
    let document = loads(&doc(
        None,
        r#"[{"trades": [{"wants": [{"item": "a:b"}, {"choice": []}], "gives": [{"item": "minecraft:bread"}]}]}]"#,
    ));
    let found: Vec<String> = document
        .diagnostics()
        .iter()
        .map(|f| format!("{} at {}", f.code.id(), f.location.json_path))
        .collect();
    assert_eq!(
        found,
        ["core/invalid_value at tiers/0/trades/0/wants/1/choice"]
    );
}
