//! The constraints of a document stamped 1.21.30 or later.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;

#[test]
fn stamped_trades_wants_and_gives_need_one_element() {
    assert_eq!(
        stamped_error(r#"[{"total_exp_required": 0, "groups": [{"trades": []}]}]"#),
        at("core/invalid_value", "tiers/0/groups/0/trades")
    );
    let wants = r#"{"wants": [], "gives": [{"item": "minecraft:emerald"}]}"#;
    assert_eq!(
        stamped_error(&grouped("", &[wants.to_owned()])),
        at("core/invalid_value", "tiers/0/groups/0/trades/0/wants")
    );
    let gives = r#"{"wants": [{"item": "minecraft:wheat"}], "gives": []}"#;
    assert_eq!(
        stamped_error(&grouped("", &[gives.to_owned()])),
        at("core/invalid_value", "tiers/0/groups/0/trades/0/gives")
    );
}

#[test]
fn a_stamped_tier_may_have_no_groups() {
    let document = loads(&doc(
        Some("1.21.30"),
        r#"[{"total_exp_required": 0, "groups": []}]"#,
    ));
    assert!(above_info(document.diagnostics()).is_empty());
}

#[test]
fn a_stamped_choice_may_be_empty() {
    let empty_choice = r#"{"wants": [{"choice": []}], "gives": [{"item": "minecraft:emerald"}]}"#;
    let document = loads(&doc(
        Some("1.21.30"),
        &grouped("", &[empty_choice.to_owned()]),
    ));
    assert!(above_info(document.diagnostics()).is_empty());
    let kept = &document.value().tiers[0].groups[0].trades[0].wants[0];
    assert!(kept.items().is_empty());
}

#[test]
fn stamped_required_members_are_required() {
    assert_eq!(
        stamped_error(r#"[{"total_exp_required": 0}]"#),
        at("core/missing_required_field", "tiers/0/groups")
    );
    assert_eq!(
        stamped_error(r#"[{"total_exp_required": 0, "groups": [{"num_to_select": 0}]}]"#),
        at("core/missing_required_field", "tiers/0/groups/0/trades")
    );
    let no_wants = r#"{"gives": [{"item": "minecraft:emerald"}]}"#;
    assert_eq!(
        stamped_error(&grouped("", &[no_wants.to_owned()])),
        at(
            "core/missing_required_field",
            "tiers/0/groups/0/trades/0/wants"
        )
    );
    let no_gives = r#"{"wants": [{"item": "minecraft:wheat"}]}"#;
    assert_eq!(
        stamped_error(&grouped("", &[no_gives.to_owned()])),
        at(
            "core/missing_required_field",
            "tiers/0/groups/0/trades/0/gives"
        )
    );
    let no_item = r#"{"wants": [{"quantity": 2}], "gives": [{"item": "minecraft:emerald"}]}"#;
    assert_eq!(
        stamped_error(&grouped("", &[no_item.to_owned()])),
        at(
            "core/missing_required_field",
            "tiers/0/groups/0/trades/0/wants/0/item"
        )
    );
    let no_choice_item =
        r#"{"wants": [{"choice": [{}]}], "gives": [{"item": "minecraft:emerald"}]}"#;
    assert_eq!(
        stamped_error(&grouped("", &[no_choice_item.to_owned()])),
        at(
            "core/missing_required_field",
            "tiers/0/groups/0/trades/0/wants/0/choice/0/item"
        )
    );
}

#[test]
fn a_stamped_weight_is_at_least_one() {
    for weight in [0, -1] {
        let trade = a_trade(&format!(r#""weight": {weight}, "#));
        assert_eq!(
            stamped_error(&grouped("", &[trade])),
            at("core/invalid_value", "tiers/0/groups/0/trades/0/weight")
        );
    }
    let document = loads(&doc(
        Some("1.21.30"),
        &grouped("", &[a_trade(r#""weight": 1, "#)]),
    ));
    assert!(above_info(document.diagnostics()).is_empty());
}

#[test]
fn stamped_trade_scalars_take_their_json_type_only() {
    // A value of another JSON type is `InvalidType`, and so is a number the member's integer
    // type does not hold (the strict wrappers' reading: the member is a `u32` / `i32`, with no
    // constraint of its own to break).
    for (member, path, code) in [
        (r#""trader_exp": "2", "#, "trader_exp", "core/invalid_type"),
        (r#""trader_exp": true, "#, "trader_exp", "core/invalid_type"),
        (r#""trader_exp": 2.5, "#, "trader_exp", "core/invalid_type"),
        (r#""trader_exp": -1, "#, "trader_exp", "core/invalid_type"),
        (
            r#""trader_exp": 4294967296, "#,
            "trader_exp",
            "core/invalid_type",
        ),
        (r#""max_uses": 1.5, "#, "max_uses", "core/invalid_type"),
        (r#""max_uses": "7", "#, "max_uses", "core/invalid_type"),
        (
            r#""max_uses": 2147483648, "#,
            "max_uses",
            "core/invalid_type",
        ),
        (r#""reward_exp": 1, "#, "reward_exp", "core/invalid_type"),
        (
            r#""reward_exp": "true", "#,
            "reward_exp",
            "core/invalid_type",
        ),
        (r#""weight": "1", "#, "weight", "core/invalid_type"),
        (r#""weight": [1], "#, "weight", "core/invalid_type"),
    ] {
        let d = rejects(&doc(Some("1.21.30"), &grouped("", &[a_trade(member)])));
        let errors: Vec<_> = d.iter().filter(|f| f.severity == Severity::Error).collect();
        assert_eq!(errors.len(), 1, "{member}: {}", summary(&d));
        assert_eq!(errors[0].code.id(), code, "{member}");
        assert_eq!(
            errors[0].location.json_path.to_string(),
            format!("tiers/0/groups/0/trades/0/{path}")
        );
    }
}

#[test]
fn stamped_tier_group_and_item_members_take_their_json_type_only() {
    for (tiers, path, code) in [
        (
            r#"[{"total_exp_required": "0", "groups": []}]"#.to_owned(),
            "tiers/0/total_exp_required",
            "core/invalid_type",
        ),
        (
            r#"[{"total_exp_required": -1, "groups": []}]"#.to_owned(),
            "tiers/0/total_exp_required",
            "core/invalid_type",
        ),
        (
            grouped(r#""num_to_select": "1", "#, &[a_trade("")]),
            "tiers/0/groups/0/num_to_select",
            "core/invalid_type",
        ),
        (
            grouped(
                "",
                &[
                    r#"{"wants": [{"item": "minecraft:wheat", "price_multiplier": "0.05"}],
                    "gives": [{"item": "minecraft:emerald"}]}"#
                        .to_owned(),
                ],
            ),
            "tiers/0/groups/0/trades/0/wants/0/price_multiplier",
            "core/invalid_type",
        ),
        (
            grouped(
                "",
                &[r#"{"wants": [{"item": "minecraft:wheat", "functions": {}}],
                    "gives": [{"item": "minecraft:emerald"}]}"#
                    .to_owned()],
            ),
            "tiers/0/groups/0/trades/0/wants/0/functions",
            "core/invalid_type",
        ),
    ] {
        assert_eq!(stamped_error(&tiers), at(code, path), "{tiers}");
    }
}

#[test]
fn a_stamped_item_is_a_string_only() {
    let numbered = r#"{"wants": [{"item": 5}], "gives": [{"item": "minecraft:emerald"}]}"#;
    assert_eq!(
        stamped_error(&grouped("", &[numbered.to_owned()])),
        at(
            "core/invalid_type",
            "tiers/0/groups/0/trades/0/wants/0/item"
        )
    );
}

#[test]
fn a_stamped_filter_is_checked_by_the_shared_filter_type() {
    let trade = r#"{"wants": [{"item": "minecraft:wheat",
        "filters": {"any_of": [{"test": "no_such_test", "value": 1}]}}],
        "gives": [{"item": "minecraft:emerald"}]}"#;
    let document = loads(&doc(Some("1.21.30"), &grouped("", &[trade.to_owned()])));
    let finding = only(document.diagnostics());
    // "Filter test not found" is a level-3 line and the trade is kept: a kept error.
    assert_eq!(finding.severity, Severity::Error);
    assert!(finding.kept);
    assert!(
        finding
            .location
            .json_path
            .to_string()
            .starts_with("tiers/0/groups/0/trades/0/wants/0/filters"),
        "{}",
        finding.location.json_path
    );
    let item = &document.value().tiers[0].groups[0].trades[0].wants[0].items()[0];
    assert!(item.filters.is_some());
}

/// Tables with one member the strict struct does not know, and where it is.
fn tables_with_an_unknown_member() -> Vec<(String, &'static str)> {
    vec![
        (
            r#"[{"total_exp_required": 0, "groups": [], "tag": 1}]"#.to_owned(),
            "tiers/0/tag",
        ),
        (
            grouped(r#""label": 1, "#, &[a_trade("")]),
            "tiers/0/groups/0/label",
        ),
        (
            grouped("", &[a_trade(r#""comment": 1, "#)]),
            "tiers/0/groups/0/trades/0/comment",
        ),
        (
            grouped(
                "",
                &[r#"{"wants": [{"choice": [], "item": "minecraft:wheat"}],
                    "gives": [{"item": "minecraft:emerald"}]}"#
                    .to_owned()],
            ),
            "tiers/0/groups/0/trades/0/wants/0/item",
        ),
        (
            grouped(
                "",
                &[
                    r#"{"wants": [{"item": "minecraft:wheat", "quantity": {"min": 1, "mid": 2}}],
                    "gives": [{"item": "minecraft:emerald"}]}"#
                        .to_owned(),
                ],
            ),
            "tiers/0/groups/0/trades/0/wants/0/quantity/mid",
        ),
    ]
}

#[test]
fn an_unknown_member_from_1_21_30_rejects_the_file() {
    for (tiers, path) in tables_with_an_unknown_member() {
        let d = rejects(&doc(Some("1.21.30"), &tiers));
        found_at(&d, "core/unrecognized_field", Severity::Error, path);
        assert_eq!(above_info(&d).len(), 1, "{}", summary(&d));
    }
}

#[test]
fn the_legacy_parser_tells_the_same_unknown_member_as_information_and_ignores_it() {
    for (tiers, path) in tables_with_an_unknown_member() {
        // The one that is `item` beside `choice` is no unknown member to the legacy parser.
        if path.ends_with("/item") {
            continue;
        }
        let document = loads(&doc(None, &tiers));
        assert_eq!(
            with(
                document.diagnostics(),
                "core/unrecognized_field",
                Severity::Info
            )
            .len(),
            1,
            "{path}"
        );
    }
}

#[test]
fn a_third_root_member_fails_the_envelope_from_1_21_30() {
    let text = format!(
        r#"{{"format_version": "1.21.30", "note": 1, "tiers": {}}}"#,
        grouped("", &[a_trade("")])
    );
    let d = rejects(&text);
    assert_eq!(
        with(&d, "core/document_member_count", Severity::Error).len(),
        1
    );
}

#[test]
fn a_third_root_member_below_1_21_30_is_told_as_information_and_ignored() {
    let text = format!(
        r#"{{"format_version": "1.21.20", "note": 1, "tiers": {}}}"#,
        grouped("", &[a_trade("")])
    );
    let document = loads(&text);
    found_at(
        document.diagnostics(),
        "core/unrecognized_field",
        Severity::Info,
        "note",
    );
}

#[test]
fn an_unknown_member_of_a_bare_stamped_item_is_an_error_too() {
    let trade = r#"{"wants": [{"item": "minecraft:wheat", "biomes": ["plains"]}],
        "gives": [{"item": "minecraft:emerald"}]}"#;
    let d = rejects(&doc(Some("1.21.30"), &grouped("", &[trade.to_owned()])));
    found_at(
        &d,
        "core/unrecognized_field",
        Severity::Error,
        "tiers/0/groups/0/trades/0/wants/0/biomes",
    );
    assert_eq!(above_info(&d).len(), 1);
}

#[test]
fn a_stamped_filter_inside_a_choice_is_checked_at_its_own_path() {
    let trade = r#"{"wants": [{"item": "minecraft:wheat"}],
        "gives": [{"choice": [{"item": "minecraft:emerald"},
            {"item": "minecraft:bread", "filters": {"test": "no_such_test"}}]}]}"#;
    let document = loads(&doc(Some("1.21.30"), &grouped("", &[trade.to_owned()])));
    let finding = only(document.diagnostics());
    assert!(
        finding
            .location
            .json_path
            .to_string()
            .starts_with("tiers/0/groups/0/trades/0/gives/0/choice/1/filters"),
        "{}",
        finding.location.json_path
    );
}

#[test]
fn a_stamped_value_of_the_wrong_json_type_is_an_invalid_type_at_its_own_path() {
    // A wrong JSON type is `InvalidType`, also where the value is a slice the parser reads
    // on its own (the `tiers` payload, a `wants` / `gives` entry, a `choice` element).
    let trade_with = |wants: &str| {
        grouped(
            "",
            &[format!(
                r#"{{"wants": {wants}, "gives": [{{"item": "minecraft:emerald"}}]}}"#
            )],
        )
    };
    let base = "tiers/0/groups/0/trades/0";
    for (tiers, path) in [
        ("{}".to_owned(), "tiers".to_owned()),
        (r#""none""#.to_owned(), "tiers".to_owned()),
        ("[3]".to_owned(), "tiers/0".to_owned()),
        (
            r#"[{"total_exp_required": 0, "groups": {}}]"#.to_owned(),
            "tiers/0/groups".to_owned(),
        ),
        (
            r#"[{"total_exp_required": 0, "groups": [true]}]"#.to_owned(),
            "tiers/0/groups/0".to_owned(),
        ),
        (
            r#"[{"total_exp_required": 0, "groups": [{"trades": ["x"]}]}]"#.to_owned(),
            base.to_owned(),
        ),
        (trade_with("{}"), format!("{base}/wants")),
        (
            trade_with(r#"["minecraft:wheat"]"#),
            format!("{base}/wants/0"),
        ),
        (trade_with("[7]"), format!("{base}/wants/0")),
        (trade_with("[[]]"), format!("{base}/wants/0")),
        (
            trade_with(r#"[{"choice": {}}]"#),
            format!("{base}/wants/0/choice"),
        ),
        (
            trade_with(r#"[{"choice": [3]}]"#),
            format!("{base}/wants/0/choice/0"),
        ),
        (
            trade_with(r#"[{"choice": ["minecraft:wheat"]}]"#),
            format!("{base}/wants/0/choice/0"),
        ),
    ] {
        let d = rejects(&doc(Some("1.21.30"), &tiers));
        let errors: Vec<(String, String)> = d
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .map(|f| (f.code.id().to_owned(), f.location.json_path.to_string()))
            .collect();
        assert_eq!(errors, [at("core/invalid_type", &path)], "{tiers}");
    }
}

#[test]
fn an_array_given_to_a_stamped_scalar_is_an_invalid_type_at_the_member() {
    // The typed parse reports such a value at its first element; the finding is the member's.
    let item_with = |member: &str| {
        grouped(
            "",
            &[format!(
                r#"{{"wants": [{{{member}}}], "gives": [{{"item": "minecraft:emerald"}}]}}"#
            )],
        )
    };
    let trade = "tiers/0/groups/0/trades/0";
    for (tiers, path) in [
        (
            r#"[{"total_exp_required": [0], "groups": []}]"#.to_owned(),
            "tiers/0/total_exp_required".to_owned(),
        ),
        (
            grouped(r#""num_to_select": [1], "#, &[a_trade("")]),
            "tiers/0/groups/0/num_to_select".to_owned(),
        ),
        (
            grouped("", &[a_trade(r#""trader_exp": [1], "#)]),
            format!("{trade}/trader_exp"),
        ),
        (
            grouped("", &[a_trade(r#""max_uses": [7], "#)]),
            format!("{trade}/max_uses"),
        ),
        (
            grouped("", &[a_trade(r#""reward_exp": [true], "#)]),
            format!("{trade}/reward_exp"),
        ),
        (
            grouped("", &[a_trade(r#""weight": [1], "#)]),
            format!("{trade}/weight"),
        ),
        (
            item_with(r#""item": ["minecraft:wheat"]"#),
            format!("{trade}/wants/0/item"),
        ),
        (
            item_with(r#""item": "minecraft:wheat", "price_multiplier": [0.5]"#),
            format!("{trade}/wants/0/price_multiplier"),
        ),
        (
            item_with(r#""item": "minecraft:wheat", "quantity": {"min": [1]}"#),
            format!("{trade}/wants/0/quantity/min"),
        ),
        (
            item_with(r#""item": "minecraft:wheat", "quantity": {"max": [2]}"#),
            format!("{trade}/wants/0/quantity/max"),
        ),
    ] {
        assert_eq!(
            stamped_error(&tiers),
            at("core/invalid_type", &path),
            "{tiers}"
        );
    }
}

/// `__DEP_fnctns` / `__DEP_fltrs` are bound and deprecated by name (`deprecateName`):
/// written in a 1.21.30+ document each is the schema reader's `member "…" is deprecated`, an
/// error in both masks, and the table is rejected.
#[test]
fn an_author_written_dep_member_rejects_the_table() {
    let trade = r#"{"wants": [{"item": "minecraft:wheat",
        "__DEP_fnctns": [{"function": "set_data", "data": 1}],
        "__DEP_fltrs": {"test": "is_daytime"}}],
        "gives": [{"item": "minecraft:emerald"}]}"#;
    let d = rejects(&doc(Some("1.21.30"), &grouped("", &[trade.to_owned()])));
    let base = "tiers/0/groups/0/trades/0/wants/0";
    for member in ["__DEP_fnctns", "__DEP_fltrs"] {
        let finding = found_at(
            &d,
            "core/member_deprecated",
            Severity::Error,
            &format!("{base}/{member}"),
        );
        assert_eq!(
            finding.code.to_string(),
            format!("member \"{member}\" is deprecated")
        );
    }
}

#[test]
fn a_stamped_tier_without_total_exp_required_is_an_error() {
    let d = rejects(&doc(
        Some("1.21.30"),
        r#"[{"groups": [{"trades": [
            {"wants": [{"item": "minecraft:wheat"}], "gives": [{"item": "minecraft:emerald"}]}
        ]}]}]"#,
    ));
    found_at(
        &d,
        "core/missing_required_field",
        Severity::Error,
        "tiers/0/total_exp_required",
    );
}

/// The findings of the strict fixture, which holds members only the legacy parser reads.
fn strict_fixture_findings() -> bedrock_addon_core::diagnostic::Diagnostics {
    rejects(&fixture("butcher_trades_1_26_10_legacy_members.json"))
}

#[test]
fn the_strict_struct_refuses_a_flat_trades_member() {
    let d = strict_fixture_findings();
    found_at(
        &d,
        "core/unrecognized_field",
        Severity::Error,
        "tiers/0/trades",
    );
}

#[test]
fn the_strict_struct_refuses_biomes() {
    let d = strict_fixture_findings();
    found_at(
        &d,
        "core/unrecognized_field",
        Severity::Error,
        "tiers/0/groups/0/trades/0/wants/0/choice/0/biomes",
    );
}

#[test]
fn the_strict_struct_refuses_a_missing_total_exp_required() {
    let d = strict_fixture_findings();
    found_at(
        &d,
        "core/missing_required_field",
        Severity::Error,
        "tiers/1/total_exp_required",
    );
}

#[test]
fn the_strict_fixture_has_no_other_error() {
    let d = strict_fixture_findings();
    assert_eq!(above_info(&d).len(), 3, "{d:#?}");
}

#[test]
fn a_null_trade_member_of_a_stamped_table_is_an_invalid_type() {
    for (extra, path) in [
        (r#""weight": null,"#, "tiers/0/groups/0/trades/0/weight"),
        (r#""max_uses": null,"#, "tiers/0/groups/0/trades/0/max_uses"),
        (
            r#""reward_exp": null,"#,
            "tiers/0/groups/0/trades/0/reward_exp",
        ),
    ] {
        let d = rejects(&cereal(extra));
        found_at(&d, "core/invalid_type", Severity::Error, path);
    }
}

#[test]
fn a_null_num_to_select_of_a_stamped_table_is_an_invalid_type() {
    let group = cereal("").replace(r#""groups": [{"#, r#""groups": [{"num_to_select": null, "#);
    found_at(
        &rejects(&group),
        "core/invalid_type",
        Severity::Error,
        "tiers/0/groups/0/num_to_select",
    );
}

#[test]
fn a_null_quantity_of_a_stamped_table_is_an_invalid_type() {
    let quantity = cereal("").replace(
        r#""wants": [{"item": "minecraft:wheat"}]"#,
        r#""wants": [{"item": "minecraft:wheat", "quantity": null}]"#,
    );
    found_at(
        &rejects(&quantity),
        "core/invalid_type",
        Severity::Error,
        "tiers/0/groups/0/trades/0/wants/0/quantity",
    );
}

#[test]
fn a_null_quantity_bound_of_a_stamped_table_is_an_invalid_type() {
    let bound = cereal("").replace(
        r#""wants": [{"item": "minecraft:wheat"}]"#,
        r#""wants": [{"item": "minecraft:wheat", "quantity": {"min": null, "max": 2}}]"#,
    );
    found_at(
        &rejects(&bound),
        "core/invalid_type",
        Severity::Error,
        "tiers/0/groups/0/trades/0/wants/0/quantity/min",
    );
}

/// The `functions` of a stamped trade item are loot functions the game reads when the trade
/// is made: the table loads without a finding, whatever function or name they hold.
#[test]
fn a_stamped_trade_item_s_functions_are_not_checked_at_load() {
    let table = doc(
        Some("1.21.30"),
        r#"[{"total_exp_required": 0, "groups": [{"trades": [{"wants": [{"item": "minecraft:wheat"}], "gives": [{"item": "minecraft:emerald", "functions": [{"function": "no_such_function"}, {"function": "set_actor_id", "id": "demo:nobody"}, {"function": "fill_container", "loot_table": "loot_tables/none.json"}, {"function": "set_armor_trim", "pattern": "spiral"}]}]}]}]}]"#,
    );
    let document = loads(&table);
    assert!(
        document.diagnostics().is_empty(),
        "{}",
        summary(document.diagnostics())
    );
}
