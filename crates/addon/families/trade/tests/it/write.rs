//! Writing a trade table back: round trips, the history path and values built in code.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Kind, Severity};
use bedrock_addon_core::document::{Content, JsonDocument};
use bedrock_addon_core::id::ItemId;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_trade::history::{self, TradeHistory, v0};
use bedrock_addon_family_trade::{Group, ItemList, Quantity, Tier, Trade, TradeItem, TradeTable};
use bedrock_addon_json::{EncodeError, Value};
use bedrock_addon_test_support::json;

use crate::common::*;

/// The findings of `d` at `severity` of the kind `kind`.
fn of_kind(d: &Diagnostics, kind: Kind, severity: Severity) -> Vec<&Diagnostic> {
    d.iter()
        .filter(|f| f.code.kind() == kind && f.severity == severity)
        .collect()
}

/// The member `key` of the object `value`.
fn member<'a>(value: &'a Value, key: &str) -> &'a Value {
    value.as_object().unwrap().get(key).unwrap()
}

/// Writes `table`, reads the text back strictly (it is a 1.21.30 document) and requires the
/// same value and an identical rewrite; the written text.
#[track_caller]
fn rewritten(table: &TradeTable) -> String {
    let written = table.to_json().unwrap();
    let again = loads(&written);
    assert_eq!(again.version().parsed_as, FormatVersion::new(1, 21, 30));
    assert_eq!(again.value(), table);
    assert_eq!(again.to_json().unwrap(), written);
    written
}

/// The 1.26.10 files of the game.
const VANILLA_FILES: [&str; 3] = [
    "butcher_trades_1_26_10.json",
    "cleric_trades_1_26_10.json",
    "farmer_trades_1_26_10.json",
];

#[test]
fn vanillas_1_26_10_files_are_written_back_with_their_tiers_and_the_1_21_30_stamp() {
    for name in VANILLA_FILES {
        let text = fixture(name);
        let document = loads(&text);
        let written = json(&rewritten(document.value()));
        let original = json(&text);
        // Nothing added, nothing lost. The stamp is written as 1.21.30, the version of the
        // only struct from it on.
        assert_eq!(
            member(&written, "tiers"),
            member(&original, "tiers"),
            "{name}"
        );
        assert_eq!(member(&written, "format_version"), &json(r#""1.21.30""#));
        assert_eq!(written.as_object().unwrap().len(), 2);
    }
}

#[test]
fn vanillas_1_26_10_files_are_written_back_in_the_files_own_member_order() {
    for name in VANILLA_FILES {
        let text = fixture(name);
        let document = loads(&text);
        let written = json(&rewritten(document.value()));
        // `Value` equality does not look at member order; the texts of the two `tiers` do.
        let text_of = |value: &Value| bedrock_addon_json::to_text(member(value, "tiers")).unwrap();
        assert_eq!(text_of(&written), text_of(&json(&text)), "{name}");
    }
}

#[test]
fn an_upgraded_legacy_table_is_written_as_a_document_that_reads_back_equal() {
    // A table without a legacy blob is written as a 1.21.30 document; one with a blob in the
    // legacy shape at 1.20.30, never with a `__DEP_` member.
    for name in [
        "flat_tiers.json",
        "quantity_forms.json",
        "farmer_trades_unstamped.json",
    ] {
        let document = loads(&fixture(name));
        assert_eq!(document.version().parsed_as, FormatVersion::new(0, 0, 0));
        if holds_a_legacy_blob(document.value()) {
            legacy_rewritten(document.value());
        } else {
            rewritten(document.value());
        }
    }
}

/// Whether an item of `table` holds `__DEP_fnctns` or `__DEP_fltrs`.
fn holds_a_legacy_blob(table: &TradeTable) -> bool {
    table
        .tiers
        .iter()
        .flat_map(|tier| &tier.groups)
        .flat_map(|group| &group.trades)
        .flat_map(|trade| trade.wants.iter().chain(&trade.gives))
        .flat_map(ItemList::items)
        .any(|item| item.legacy_functions.is_some() || item.legacy_filters.is_some())
}

/// Writes `table`, which holds a legacy blob: a 1.20.30 legacy document without a `__DEP_`
/// member, which reads back to the same value with no finding above information and writes
/// again to the same text; the written text.
#[track_caller]
fn legacy_rewritten(table: &TradeTable) -> String {
    let written = table.to_json().unwrap();
    assert!(!written.contains("__DEP_"), "{written}");
    assert_eq!(
        member(&json(&written), "format_version"),
        &json(r#""1.20.30""#)
    );
    let again = loads(&written);
    assert_eq!(again.version().parsed_as, FormatVersion::new(0, 0, 0));
    assert_eq!(again.value(), table, "{written}");
    assert!(
        above_info(again.diagnostics()).is_empty(),
        "{:#?}",
        again.diagnostics()
    );
    assert_eq!(again.to_json().unwrap(), written);
    written
}

#[test]
fn the_games_own_test_table_round_trips_at_the_value_level() {
    let document = loads(&fixture("engine_test_table.json"));
    let written = document.to_json().unwrap();
    let again = loads(&written);
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn the_side_cars_are_written_back_in_the_legacy_shape_and_read_equal() {
    let document = loads(&doc(
        Some("1.18.20"),
        r#"[{"trades": [{"wants": [{"item": "minecraft:wheat",
            "functions": [{"function": "set_data", "data": 3}],
            "biomes": ["desert"]}], "gives": [{"item": "minecraft:emerald"}]}]}]"#,
    ));
    let written = legacy_rewritten(document.value());
    let again = loads(&written);
    assert!(of_kind(again.diagnostics(), Kind::Deprecated, Severity::Warning).is_empty());
}

#[test]
fn a_table_with_side_cars_is_written_as_a_1_20_30_legacy_document() {
    // Held under the deprecated names; written back in the legacy shape, since the game
    // rejects a document that writes those names.
    let document = loads(WITH_SIDE_CARS);
    let written: Value = bedrock_addon_json::from_str_jsonc(&document.to_json().unwrap()).unwrap();
    let expected: Value = bedrock_addon_json::from_str_jsonc(
        r#"{"format_version":"1.20.30","tiers":[{"total_exp_required":0,"groups":[{"num_to_select":-1,"trades":[{
            "wants":[{"quantity":20,"item":"minecraft:wheat",
                "functions":[{"function":"set_data","data":0}],
                "filters":{"test":"is_daytime","value":true}}],
            "gives":[{"item":"minecraft:emerald"}]}]}]}]}"#,
    )
    .unwrap();
    assert_eq!(written, expected);
}

/// A version, a wanted entry and the announcements the load is expected to make.
type AnnouncementCase = (&'static str, &'static str, Vec<(String, String)>);

/// Where a legacy blob is announced, and what the written table carries it as.
fn announcement(member: &str, written_as: &str) -> (String, String) {
    (
        format!("Info Upgrade at tiers/0/trades/0/wants/0/{member}: "),
        format!(
            "| value held in another form than it is written in: written back as \
             `{written_as}` of a 1.20.30 legacy document, which keeps its legacy evaluation"
        ),
    )
}

/// What the written table says that the file did not is said when the file is loaded: a
/// legacy `functions` or `filters` (or the filter the gates make of `biomes` or of a
/// `trader_material_type` function) keeps its legacy evaluation, and the newest format has it
/// under a deprecated name the game warns of. The first load announces it as an information
/// of the upgrade, a finding of this crate with no text of the game's, at the member the
/// FILE has, saying which member the written table carries it as.
///
/// Each case: the version, the wanted entry, the announcements expected.
fn announcement_cases() -> Vec<AnnouncementCase> {
    vec![
        // `functions` and the filter made of `biomes`.
        (
            "1.18.20",
            r#"{"item": "minecraft:wheat", "functions": [{"function": "set_data", "data": 3}], "biomes": ["desert"]}"#,
            vec![
                announcement("functions", "functions"),
                announcement("biomes", "filters"),
            ],
        ),
        // The file's own `filters`.
        (
            "1.20.30",
            r#"{"item": "minecraft:wheat", "filters": {"test": "is_daytime"}}"#,
            vec![announcement("filters", "filters")],
        ),
        // The filters of the five items a `trader_material_type` function expands into.
        (
            "1.18.10",
            r#"{"item": "minecraft:boat", "functions": [{"function": "trader_material_type"}]}"#,
            vec![announcement("functions", "filters")],
        ),
        // Neither: nothing is announced.
        (
            "1.18.20",
            r#"{"item": "minecraft:wheat", "quantity": 2}"#,
            vec![],
        ),
    ]
}

/// The table of one case.
fn announced_table(
    version: &str,
    wants: &str,
) -> bedrock_addon_core::document::Document<TradeTable> {
    loads(&doc(
        Some(version),
        &format!(
            r#"[{{"trades": [{{"wants": [{wants}], "gives": [{{"item": "minecraft:emerald"}}]}}]}}]"#
        ),
    ))
}

/// The `core/value_rewritten` findings of `d`, as text.
fn announced(d: &Diagnostics) -> Vec<String> {
    d.iter()
        .filter(|f| f.code.id() == "core/value_rewritten")
        .map(|f| {
            assert!(
                f.is(&core_codes::VALUE_REWRITTEN),
                "a finding of ours has no text of the game's: {:?}",
                f.code
            );
            format!(
                "{:?} {:?} at {}: {f}",
                f.severity, f.phase, f.location.json_path
            )
        })
        .collect()
}

#[test]
fn a_blob_written_under_its_deprecated_name_is_announced_at_the_member_of_the_file() {
    for (version, wants, expected) in announcement_cases() {
        let document = announced_table(version, wants);
        let told = announced(document.diagnostics());
        assert!(
            told.iter()
                .zip(&expected)
                .all(|(told, (at, says))| told.starts_with(at.as_str())
                    && told.ends_with(says.as_str()))
                && told.len() == expected.len(),
            "{wants}: {told:#?}\nexpected {expected:#?}"
        );
    }
}

#[test]
fn the_announcement_of_a_blob_is_not_the_games_deprecation_finding() {
    for (version, wants, _) in announcement_cases() {
        let document = announced_table(version, wants);
        for severity in [Severity::Info, Severity::Warning] {
            assert_eq!(
                of_kind(document.diagnostics(), Kind::Deprecated, severity).len(),
                0,
                "{wants}"
            );
        }
    }
}

#[test]
fn a_table_with_an_announced_blob_is_written_as_a_legacy_document_that_announces_it_again() {
    // The written table is a legacy document when a blob was announced (no `__DEP_` member,
    // which the game rejects), reads back to the same value with no finding above
    // information, and its upgrade announces the same members again.
    for (version, wants, expected) in announcement_cases() {
        let document = announced_table(version, wants);
        let written = document.to_json().unwrap();
        assert!(!written.contains("__DEP_"), "{written}");
        let again = loads(&written);
        assert_eq!(again.value(), document.value(), "{written}");
        assert!(above_info(again.diagnostics()).is_empty(), "{written}");
        assert_eq!(
            announced(again.diagnostics()).is_empty(),
            expected.is_empty(),
            "{written}"
        );
    }
}

/// The tiers of a document that has every form and every optional member written.
const FORMS_AND_MEMBERS: &str = r#"[{"groups": [{"trades": [{
        "wants": [
            {"item": "minecraft:wheat"},
            {"choice": []},
            {"choice": [{"quantity": 3, "item": "minecraft:carrot", "functions": []}]},
            {"quantity": {"min": 3, "max": 3}, "item": "minecraft:potato"},
            {"quantity": {"max": 2}, "item": "minecraft:melon"},
            {"quantity": {}, "item": "minecraft:pumpkin", "price_multiplier": 0.0}
        ],
        "gives": [{"item": "minecraft:emerald", "filters": {"test": "is_daytime", "value": true}}],
        "trader_exp": 1, "max_uses": 7, "reward_exp": true, "weight": 1
    }]}, {"num_to_select": 0, "trades": [
        {"wants": [{"item": "minecraft:wheat"}], "gives": [{"item": "minecraft:emerald"}]}
    ]}], "total_exp_required": 0}]"#;

#[test]
fn the_forms_and_the_presence_of_members_are_written_back_as_read() {
    let document = loads(&doc(Some("1.21.30"), FORMS_AND_MEMBERS));
    assert!(above_info(document.diagnostics()).is_empty());
    let written = rewritten(document.value());
    assert_eq!(member(&json(&written), "tiers"), &json(FORMS_AND_MEMBERS));
}

#[test]
fn a_member_written_as_its_default_is_a_value_and_an_absent_one_is_not_written() {
    let document = loads(&doc(Some("1.21.30"), FORMS_AND_MEMBERS));
    let traded = &document.value().tiers[0].groups[0].trades[0];
    assert_eq!(
        (
            traded.trader_exp,
            traded.max_uses,
            traded.reward_exp,
            traded.weight
        ),
        (Some(1), Some(7), Some(true), Some(1))
    );
    assert!(matches!(traded.wants[1], ItemList::Choice { ref choice } if choice.is_empty()));
    assert_eq!(traded.wants[5].items()[0].price_multiplier, Some(0.0));
    assert_eq!(traded.wants[0].items()[0].price_multiplier(), 0.0);
}

/// A table of one tier, one group and one trade, built in code.
fn hand_built_table() -> TradeTable {
    let emerald = TradeItem::new(ItemId::new("minecraft:emerald").unwrap());
    let wheat = TradeItem {
        quantity: Some(Quantity::Range {
            min: Some(18),
            max: Some(22),
        }),
        price_multiplier: Some(0.05),
        ..TradeItem::new(ItemId::new("minecraft:wheat").unwrap())
    };
    TradeTable {
        tiers: vec![Tier {
            groups: vec![Group {
                num_to_select: Some(1),
                trades: vec![Trade {
                    wants: vec![ItemList::Choice {
                        choice: vec![wheat],
                    }],
                    gives: vec![ItemList::Item(emerald)],
                    trader_exp: Some(2),
                    ..Trade::default()
                }],
            }],
            total_exp_required: 0,
        }],
    }
}

#[test]
fn a_table_built_by_hand_is_written_and_read_back() {
    let written = rewritten(&hand_built_table());
    assert_eq!(
        json(&written),
        json(
            r#"{"format_version": "1.21.30", "tiers": [{"groups": [{"num_to_select": 1, "trades": [{
                "wants": [{"choice": [{"quantity": {"min": 18, "max": 22},
                    "item": "minecraft:wheat", "price_multiplier": 0.05}]}],
                "gives": [{"item": "minecraft:emerald"}], "trader_exp": 2}]}],
                "total_exp_required": 0}]}"#
        )
    );
}

#[test]
fn the_accessors_apply_the_defaults_of_the_members_left_out() {
    let table = hand_built_table();
    let traded = &table.tiers[0].groups[0].trades[0];
    assert_eq!(
        (
            traded.trader_exp(),
            traded.max_uses(),
            traded.reward_exp(),
            traded.weight()
        ),
        (2, 7, true, 1)
    );
    assert_eq!(traded.wants[0].items()[0].quantity_range(), (18, 22));
    assert_eq!(traded.gives[0].items()[0].quantity_range(), (1, 1));
    assert_eq!(Group::default().num_to_select(), 0);
    assert_eq!(table.tiers[0].groups[0].num_to_select(), 1);
}

#[test]
fn quantity_bounds_apply_the_defaults_of_a_missing_bound() {
    assert_eq!(Quantity::Exact(4).bounds(), (4, 4));
    assert_eq!(
        Quantity::Range {
            min: Some(2),
            max: None
        }
        .bounds(),
        (2, 1)
    );
}

/// The path the history tests parse at.
fn path() -> PackPath {
    PackPath::from_static("trading/test_trades.json")
}

#[test]
fn a_legacy_file_parses_as_the_legacy_struct_as_written() {
    let text = fixture("flat_tiers.json");
    let as_written = TradeTable::parse_as_written(&path(), text.as_bytes(), &cx()).unwrap();
    assert_eq!(as_written.version().parsed_as, FormatVersion::new(0, 0, 0));
    assert_eq!(as_written.value().parsed_version(), v0::VERSION);
    let TradeHistory::V0(legacy) = as_written.value() else {
        panic!("not the legacy struct: {:?}", as_written.value());
    };
    // The struct is the document as written: flat trades, no total_exp_required.
    assert_eq!(legacy.format_version, None);
    assert_eq!(legacy.tiers.len(), 2);
    assert!(legacy.tiers[0].groups.is_none());
    assert_eq!(legacy.tiers[0].trades.as_ref().map(Vec::len), Some(2));
    assert_eq!(legacy.tiers[1].total_exp_required, None);
}

#[test]
fn a_legacy_file_written_in_its_own_version_is_the_same_document() {
    let text = fixture("flat_tiers.json");
    let as_written = TradeTable::parse_as_written(&path(), text.as_bytes(), &cx()).unwrap();
    let rewritten = as_written.to_json().unwrap();
    assert_eq!(json(&rewritten), json(&text));
    let again = TradeTable::parse_as_written(&path(), rewritten.as_bytes(), &cx()).unwrap();
    assert_eq!(again.value(), as_written.value());
}

#[test]
fn upgrading_a_legacy_file_parsed_as_written_gives_what_parse_gives() {
    let text = fixture("flat_tiers.json");
    let as_written = TradeTable::parse_as_written(&path(), text.as_bytes(), &cx()).unwrap();
    let upgraded = history::upgrade(as_written, &cx()).unwrap();
    let parsed = loads(&text);
    assert_eq!(upgraded.value(), parsed.value());
    assert_eq!(upgraded.version(), parsed.version());
    assert!(upgraded.version().upgraded);
}

/// A legacy file stamped 1.18.10 that the gates change.
fn stamped_legacy_file() -> String {
    doc(
        Some("1.18.10"),
        r#"[{"trades": [{"wants": [{"item": "minecraft:boat", "biomes": ["desert"],
            "functions": [{"function": "trader_material_type"}]}],
            "gives": [{"item": "minecraft:emerald"}]}]}]"#,
    )
}

#[test]
fn a_stamped_legacy_file_keeps_its_version_when_written_in_its_own_shape() {
    let text = stamped_legacy_file();
    let as_written = TradeTable::parse_as_written(&path(), text.as_bytes(), &cx()).unwrap();
    let rewritten = as_written.to_json().unwrap();
    assert_eq!(json(&rewritten), json(&text));
    // The gates still see 1.18.10 after the rewrite: the same upgrade.
    assert_eq!(loads(&rewritten).value(), loads(&text).value());
}

#[test]
fn the_upgrade_of_a_stamped_legacy_file_parsed_as_written_still_runs_its_gates() {
    let text = stamped_legacy_file();
    let as_written = TradeTable::parse_as_written(&path(), text.as_bytes(), &cx()).unwrap();
    let upgraded = history::upgrade(as_written, &cx()).unwrap();
    assert_eq!(upgraded.value(), loads(&text).value());
    assert_eq!(
        upgraded.value().tiers[0].groups[0].trades[0].wants[0]
            .items()
            .len(),
        5
    );
}

#[test]
fn a_1_21_30_file_parses_as_the_newest_struct_and_is_written_back_with_its_tiers() {
    let text = fixture("cleric_trades_1_26_10.json");
    let as_written = TradeTable::parse_as_written(&path(), text.as_bytes(), &cx()).unwrap();
    assert!(matches!(as_written.value(), TradeHistory::V1_21_30(_)));
    assert_eq!(
        as_written.value().parsed_version(),
        FormatVersion::new(1, 21, 30)
    );
    let rewritten = as_written.to_json().unwrap();
    assert_eq!(
        member(&json(&rewritten), "tiers"),
        member(&json(&text), "tiers")
    );
}

#[test]
fn upgrading_a_1_21_30_file_runs_no_step() {
    let text = fixture("cleric_trades_1_26_10.json");
    let as_written = TradeTable::parse_as_written(&path(), text.as_bytes(), &cx()).unwrap();
    let upgraded = history::upgrade(as_written, &cx()).unwrap();
    assert_eq!(upgraded.value(), loads(&text).value());
    assert!(!upgraded.version().upgraded);
}

#[test]
fn a_file_that_is_rejected_when_loaded_is_rejected_as_written_too() {
    for text in [
        "null",
        r#"{"tiers": 3}"#,
        "{",
        r#"{"format_version": "9.0.0", "tiers": []}"#,
    ] {
        let rejected = TradeTable::parse_as_written(&path(), text.as_bytes(), &cx()).unwrap_err();
        assert!(rejected.diagnostics.has_errors(), "{text}");
        assert_eq!(rejected.origin.path, path());
    }
}

#[test]
fn a_rule_of_the_loaded_table_rejects_in_the_upgrade() {
    let empty = TradeTable::parse_as_written(&path(), br#"{"tiers": []}"#, &cx()).unwrap();
    assert!(history::upgrade(empty, &cx()).is_err());
}

/// A legacy document with a member the parser does not read at every level.
const WITH_UNKNOWN: &str = r#"{"note": 1, "tiers": [{"tag": "x", "groups": [{"label": "y", "trades": [
    {"comment": "z",
     "wants": [{"item": "minecraft:wheat", "count": 2, "quanitity": 3}],
     "gives": [{"choice": [{"item": "minecraft:emerald", "amount": 1}], "hint": true}]}]}]}]}"#;

/// The unknown members of [`WITH_UNKNOWN`], by path.
const UNKNOWN: [&str; 8] = [
    "note",
    "tiers/0/tag",
    "tiers/0/groups/0/label",
    "tiers/0/groups/0/trades/0/comment",
    "tiers/0/groups/0/trades/0/wants/0/count",
    "tiers/0/groups/0/trades/0/wants/0/quanitity",
    "tiers/0/groups/0/trades/0/gives/0/hint",
    "tiers/0/groups/0/trades/0/gives/0/choice/0/amount",
];

/// The member names of [`WITH_UNKNOWN`] the parser does not read.
const UNKNOWN_KEYS: [&str; 8] = [
    "note",
    "tag",
    "label",
    "comment",
    "count",
    "quanitity",
    "hint",
    "amount",
];

fn with_unknown_as_written() -> bedrock_addon_core::document::Document<TradeHistory> {
    TradeTable::parse_as_written(&path(), WITH_UNKNOWN.as_bytes(), &cx()).unwrap()
}

#[test]
fn the_unknown_members_of_a_legacy_document_are_told_once_each_as_information() {
    let as_written = with_unknown_as_written();
    let d = as_written.diagnostics();
    for at in UNKNOWN {
        found_at(d, "core/unrecognized_field", Severity::Info, at);
    }
    assert!(above_info(d).is_empty());
}

#[test]
fn the_unknown_members_of_a_legacy_document_are_kept_at_their_object() {
    let as_written = with_unknown_as_written();
    let TradeHistory::V0(legacy) = as_written.value() else {
        panic!("not the legacy struct");
    };
    let trades = &legacy.tiers[0].groups.as_ref().unwrap()[0].trades[0];
    let v0::ItemList::Item(_) = &trades.wants[0] else {
        panic!("not a bare item");
    };
    let v0::ItemList::Choice { .. } = &trades.gives[0] else {
        panic!("not a choice");
    };
    let unknown = as_written.unknown();
    let at = |path: &str| {
        let mut at = bedrock_addon_json::JsonPath::new();
        for segment in path.split('/').filter(|s| !s.is_empty()) {
            match segment.parse::<usize>() {
                Ok(index) => at.push_index(index),
                Err(_) => at.push(segment),
            }
        }
        at
    };
    let trade = "tiers/0/groups/0/trades/0";
    assert_eq!(unknown.get(&at(""), "note"), Some(&json("1")));
    assert_eq!(unknown.get(&at("tiers/0"), "tag"), Some(&json(r#""x""#)));
    assert_eq!(
        unknown.get(&at("tiers/0/groups/0"), "label"),
        Some(&json(r#""y""#))
    );
    assert_eq!(unknown.get(&at(trade), "comment"), Some(&json(r#""z""#)));
    let wheat = at(&format!("{trade}/wants/0"));
    assert_eq!(unknown.get(&wheat, "count"), Some(&json("2")));
    assert_eq!(unknown.get(&wheat, "quanitity"), Some(&json("3")));
    let gives = at(&format!("{trade}/gives/0"));
    assert_eq!(unknown.get(&gives, "hint"), Some(&json("true")));
    assert_eq!(
        unknown.get(&gives.child("choice").index(0), "amount"),
        Some(&json("1"))
    );
    assert_eq!(unknown.len(), 8);
}

#[test]
fn a_legacy_document_with_unknown_members_is_written_back_in_its_own_shape() {
    let as_written = with_unknown_as_written();
    let rewritten = as_written.to_json().unwrap();
    assert_eq!(json(&rewritten), json(WITH_UNKNOWN));
    for key in UNKNOWN_KEYS {
        assert!(rewritten.contains(&format!("\"{key}\"")), "{key}");
    }
}

#[test]
fn reading_the_rewrite_of_a_legacy_document_gives_the_same_struct_and_unknown_members() {
    let as_written = with_unknown_as_written();
    let rewritten = as_written.to_json().unwrap();
    let again = TradeTable::parse_as_written(&path(), rewritten.as_bytes(), &cx()).unwrap();
    assert_eq!(again.value(), as_written.value());
    assert_eq!(again.unknown(), as_written.unknown());
    assert_eq!(again.to_json().unwrap(), rewritten);
}

#[test]
fn the_upgraded_table_drops_the_unknown_members_of_a_legacy_document() {
    // The legacy parser keeps unknown members at their level; a 1.21.30 document cannot
    // carry them (an unknown member is an error there), so the upgraded write leaves them
    // out and the information of the legacy read has said so.
    let document = loads(WITH_UNKNOWN);
    assert_eq!(
        with(
            document.diagnostics(),
            "core/unrecognized_field",
            Severity::Info
        )
        .len(),
        UNKNOWN.len()
    );
    let written = rewritten(document.value());
    for key in UNKNOWN_KEYS {
        assert!(!written.contains(&format!("\"{key}\"")), "{key}");
    }
}

#[test]
fn the_written_upgraded_table_reads_back_without_a_finding() {
    let document = loads(WITH_UNKNOWN);
    let written = rewritten(document.value());
    let again = loads(&written);
    assert!(again.diagnostics().is_empty(), "{:#?}", again.diagnostics());
}

#[test]
fn a_member_named_extra_in_a_legacy_document_is_told_and_written_back_like_any_other() {
    let legacy = r#"{"extra": 1, "tiers": [{"extra": 2, "trades": [{"extra": 3,
        "wants": [{"item": "minecraft:wheat", "extra": 4}],
        "gives": [{"choice": [{"item": "minecraft:emerald"}], "extra": 5}]}]}]}"#;
    let as_written = TradeTable::parse_as_written(&path(), legacy.as_bytes(), &cx()).unwrap();
    assert_eq!(
        with(
            as_written.diagnostics(),
            "core/unrecognized_field",
            Severity::Info
        )
        .len(),
        5
    );
    assert!(above_info(as_written.diagnostics()).is_empty());
    assert_eq!(json(&as_written.to_json().unwrap()), json(legacy));
}

#[test]
fn a_member_named_extra_in_a_stamped_document_is_an_unknown_member_error_at_its_own_path() {
    let stamped = r#"{"format_version": "1.21.30", "tiers": [{"total_exp_required": 0, "extra": 1,
        "groups": [{"trades": [{"wants": [{"item": "minecraft:wheat", "extra": 2}],
        "gives": [{"item": "minecraft:emerald"}]}]}]}]}"#;
    let rejected = TradeTable::parse_as_written(&path(), stamped.as_bytes(), &cx()).unwrap_err();
    let errors: Vec<String> = rejected
        .diagnostics
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| format!("{} {}", f.code.id(), f.location.json_path))
        .collect();
    assert_eq!(
        errors,
        [
            "core/unrecognized_field tiers/0/extra",
            "core/unrecognized_field tiers/0/groups/0/trades/0/wants/0/extra"
        ]
    );
}

/// A legacy blob beside a typed `functions` or `filters` has no form a reader reads back (the
/// legacy shape has no typed members, the newest format no blob the game takes).
#[test]
fn a_legacy_blob_beside_a_typed_member_is_not_representable() {
    let mut item = TradeItem::new(ItemId::new("minecraft:wheat").unwrap());
    item.legacy_functions = Some(json(r#"[{"function": "set_data", "data": 1}]"#));
    item.functions = Some(vec![json(r#"{"function": "set_count", "count": 2}"#)]);
    let table = TradeTable {
        tiers: vec![Tier {
            groups: vec![Group {
                num_to_select: None,
                trades: vec![Trade {
                    wants: vec![ItemList::Item(item)],
                    gives: vec![ItemList::Item(TradeItem::new(
                        ItemId::new("minecraft:emerald").unwrap(),
                    ))],
                    ..Trade::default()
                }],
            }],
            total_exp_required: 0,
        }],
    };
    assert!(matches!(
        table.to_json(),
        Err(EncodeError::NotRepresentable { .. })
    ));
}

/// The game holds a trade's `price_multiplier` as a 32-bit float. A number a float does not
/// hold exactly as written is written as the float: noted at the member. A number a float
/// holds says nothing.
#[test]
fn a_trade_price_multiplier_a_float_does_not_hold_as_written_is_noted_at_the_member() {
    let (found, written) = one_trade_table(
        r#"{"item":"minecraft:emerald","quantity":1,"price_multiplier":0.123456789012}"#,
        "",
    );
    assert_eq!(
        found,
        ["core/lossy_conversion Info at tiers/0/trades/0/wants/0/price_multiplier"]
    );
    assert!(
        written.contains(r#""price_multiplier": 0.12345679"#),
        "{written}"
    );
    let (found, _) = one_trade_table(
        r#"{"item":"minecraft:emerald","quantity":1,"price_multiplier":0.05}"#,
        "",
    );
    assert_eq!(found, [] as [&str; 0]);
}

/// A member of a trade written `null` is the absent member to the legacy parser (jsoncpp's
/// null test), and the table is the one of the file without it: the same value, the same
/// text, nothing owed.
#[test]
fn a_null_trade_member_is_the_absent_member() {
    let with = one_trade_table(
        r#"{"item":"minecraft:emerald","quantity":null,"functions":null}"#,
        r#","max_uses":null,"reward_exp":null"#,
    );
    let without = one_trade_table(r#"{"item":"minecraft:emerald"}"#, "");
    assert_eq!(with.0, [] as [&str; 0]);
    assert_eq!(with, without);
}

/// A `groups` written `null` beside the flat `trades` of a tier is the absent member too: the
/// same value, the same text, nothing owed.
#[test]
fn a_null_groups_beside_the_trades_of_a_tier_is_the_absent_member() {
    let tier = |groups: &str| {
        loaded_and_written(&format!(
            r#"{{"tiers":[{{"trades":[{{"wants":[{{"item":"minecraft:emerald","quantity":1}}],"gives":[{{"item":"minecraft:bread"}}]}}]{groups}}}]}}"#
        ))
    };
    let with = tier(r#","groups":null"#);
    assert_eq!(with.0, [] as [&str; 0]);
    assert_eq!(with, tier(""));
}
