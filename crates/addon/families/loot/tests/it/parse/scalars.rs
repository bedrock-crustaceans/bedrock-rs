//! Reading single values: integers, floats, booleans, strings, bounds and ranges, and what a value of the wrong type reads as.

use crate::common::{
    conditions, findings, functions, load, load_fixture, paths_of, with_conditions, with_functions,
};
use bedrock_addon_core::shared::RangeForm;
use bedrock_addon_family_loot::{ConditionKind, FunctionKind, RandomValueBounds};

/// The `count` of each `set_count` function of `bounds_shapes.json`.
fn counts() -> Vec<RandomValueBounds> {
    let table = load_fixture("bounds_shapes.json");
    functions(&table)
        .iter()
        .map(|f| match f.kind {
            FunctionKind::SetCount { count } => count.unwrap(),
            ref other => panic!("not set_count: {other:?}"),
        })
        .collect()
}

#[test]
fn bounds_in_every_shape_load_without_findings() {
    let table = load_fixture("bounds_shapes.json");
    assert!(findings(&table).is_empty(), "{:?}", findings(&table));
}

#[test]
fn bounds_are_floats_in_every_shape() {
    assert_eq!(
        counts(),
        [
            RandomValueBounds::Exact(2.0),
            RandomValueBounds::Exact(1.5),
            RandomValueBounds::Range {
                min: Some(1.0),
                max: None
            },
            RandomValueBounds::new(3.0, 1.0),
        ]
    );
}

#[test]
fn a_range_without_a_maximum_resolves_it_to_zero() {
    let counts = counts();
    assert_eq!((counts[2].min(), counts[2].max()), (1.0, 0.0));
}

#[test]
fn a_range_with_its_minimum_above_its_maximum_is_kept_unordered() {
    let counts = counts();
    assert_eq!((counts[3].min(), counts[3].max()), (3.0, 1.0));
}

/// The weights of the entries `entries` read as, and the paths warned as of the wrong type.
fn weights(entries: &str) -> (Vec<Option<i32>>, Vec<String>) {
    let table = load(&format!(
        r#"{{"pools": [{{"rolls": 1, "entries": [{entries}]}}]}}"#
    ));
    let weights = table.pools.as_deref().unwrap()[0]
        .entries()
        .iter()
        .map(|e| e.weight)
        .collect();
    (weights, paths_of(&table, "core/invalid_type"))
}

#[test]
fn an_integer_member_takes_the_whole_i32_range_and_truncates_reals() {
    let (read, wrong) = weights(
        r#"{"type": "empty", "weight": 2147483647}, {"type": "empty", "weight": -2147483648},
           {"type": "empty", "weight": 2.9}, {"type": "empty", "weight": -2.9},
           {"type": "empty", "weight": 2147483647.5}, {"type": "empty", "weight": -2147483648.5},
           {"type": "empty", "weight": 0}"#,
    );
    assert_eq!(
        read,
        [
            Some(i32::MAX),
            Some(i32::MIN),
            Some(2),
            Some(-2),
            Some(i32::MAX),
            Some(i32::MIN),
            Some(0)
        ]
    );
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn a_real_that_lost_a_fraction_is_told_at_the_member() {
    // Ours: an integer, and a real that is a whole number, lose nothing and are not told.
    let table = load(
        r#"{"pools": [{"rolls": 1, "entries": [{"type": "empty", "weight": 2.9},
           {"type": "empty", "weight": 3.0}, {"type": "empty", "weight": 3},
           {"type": "empty", "weight": -2147483648.5}]}]}"#,
    );
    assert_eq!(
        paths_of(&table, "core/invalid_value"),
        ["pools/0/entries/0/weight", "pools/0/entries/3/weight"]
    );
}

#[test]
fn an_integer_member_out_of_range_or_of_another_type_reads_as_absent() {
    let (read, wrong) = weights(
        r#"{"type": "empty", "weight": 2147483648}, {"type": "empty", "weight": -2147483649},
           {"type": "empty", "weight": 3000000000.0}, {"type": "empty", "weight": -3000000000.0},
           {"type": "empty", "weight": true}, {"type": "empty", "weight": null}"#,
    );
    assert_eq!(read, [None; 6]);
    assert_eq!(
        wrong,
        (0..6)
            .map(|i| format!("pools/0/entries/{i}/weight"))
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_float_member_takes_any_finite_number() {
    let table = load(&with_conditions(
        r#"{"condition": "random_chance", "chance": 1},
           {"condition": "random_chance", "chance": -0.5},
           {"condition": "random_chance", "chance": 1e39},
           {"condition": "random_chance", "chance": "0.5"},
           {"condition": "random_chance", "chance": false}"#,
    ));
    assert_eq!(
        conditions(&table),
        [Some(1.0), Some(-0.5), None, None, None]
            .map(|chance| ConditionKind::RandomChance { chance })
    );
    assert_eq!(
        paths_of(&table, "core/invalid_type"),
        [
            "pools/0/conditions/2/chance",
            "pools/0/conditions/3/chance",
            "pools/0/conditions/4/chance"
        ]
    );
}

#[test]
fn bool_and_string_members_take_only_their_own_type() {
    let table = load(&with_conditions(
        r#"{"condition": "bool_property", "domain": "d", "value": false},
           {"condition": "bool_property", "domain": 1, "value": "true"},
           {"condition": "enum_property", "domain": "", "value": true}"#,
    ));
    assert_eq!(
        conditions(&table),
        [
            ConditionKind::BoolProperty {
                domain: Some("d".to_owned()),
                value: Some(false)
            },
            ConditionKind::BoolProperty {
                domain: None,
                value: None
            },
            ConditionKind::EnumProperty {
                domain: Some(String::new()),
                value: None
            },
        ]
    );
    assert_eq!(
        paths_of(&table, "core/invalid_type"),
        [
            "pools/0/conditions/1/domain",
            "pools/0/conditions/1/value",
            "pools/0/conditions/2/value"
        ]
    );
}

#[test]
fn bounds_take_a_number_or_an_object_and_nothing_else() {
    let table = load(
        r#"{"pools": [{"rolls": [1, 2], "bonus_rolls": {}, "entries": []},
                      {"rolls": {"max": 4}, "bonus_rolls": true, "entries": []}]}"#,
    );
    let pools = table.pools.as_deref().unwrap();
    assert_eq!(pools[0].rolls, None);
    assert_eq!(
        pools[0].bonus_rolls,
        Some(RandomValueBounds::Range {
            min: None,
            max: None
        })
    );
    assert_eq!(
        pools[1].rolls,
        Some(RandomValueBounds::Range {
            min: None,
            max: Some(4.0)
        })
    );
    assert_eq!((pools[1].rolls().min(), pools[1].rolls().max()), (0.0, 4.0));
    assert_eq!(pools[1].bonus_rolls, None);
    assert_eq!(
        paths_of(&table, "core/invalid_type"),
        ["pools/0/rolls", "pools/1/bonus_rolls"]
    );
}

#[test]
fn string_lists_take_a_string_or_an_array_and_skip_other_elements() {
    let table = load(&with_functions(
        r#"{"function": "set_lore", "lore": "one line"},
           {"function": "set_lore", "lore": ["a", 5, "b", null]},
           {"function": "set_lore", "lore": {"a": "b"}},
           {"function": "set_lore", "lore": []}"#,
    ));
    let lore: Vec<Option<Vec<String>>> = functions(&table)
        .into_iter()
        .map(|f| match f.kind {
            FunctionKind::SetLore { lore } => lore,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        lore,
        [
            Some(vec!["one line".to_owned()]),
            Some(vec!["a".to_owned(), "b".to_owned()]),
            None,
            Some(Vec::new())
        ]
    );
    assert_eq!(
        paths_of(&table, "core/invalid_type"),
        [
            "pools/0/entries/0/functions/1/lore/1",
            "pools/0/entries/0/functions/1/lore/3",
            "pools/0/entries/0/functions/2/lore"
        ]
    );
}

#[test]
fn int_ranges_take_the_json_util_forms() {
    let table = load(&with_conditions(
        r#"{"condition": "match_tool", "count": 3, "durability": {"range_max": 9}},
           {"condition": "match_tool", "count": "3", "durability": null},
           {"condition": "match_tool", "count": [1], "durability": [1, 2, 3]},
           {"condition": "match_tool", "count": 1.0}"#,
    ));
    let ranges: Vec<_> = conditions(&table)
        .into_iter()
        .map(|kind| match kind {
            ConditionKind::MatchTool {
                count, durability, ..
            } => (
                count.map(|c| (c.resolve(i32::MIN, i32::MAX), c.form)),
                durability.map(|d| (d.resolve(i32::MIN, i32::MAX), d.form)),
            ),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        ranges,
        [
            (
                Some(((3, 3), RangeForm::Scalar)),
                Some(((i32::MIN, 9), RangeForm::RangeMinMax))
            ),
            (None, None),
            (None, Some(((1, 2), RangeForm::Array))),
            (None, None),
        ]
    );
    assert_eq!(
        paths_of(&table, "core/invalid_type"),
        [
            "pools/0/conditions/1/count",
            "pools/0/conditions/1/durability",
            "pools/0/conditions/2/count",
            "pools/0/conditions/3/count"
        ]
    );
}

#[test]
fn tiers_that_are_not_an_object_read_as_absent_and_are_warned() {
    let table = load(r#"{"pools": [{"rolls": 1, "tiers": [1, 2], "entries": []}]}"#);
    assert_eq!(table.pools.as_deref().unwrap()[0].tiers, None);
    assert_eq!(paths_of(&table, "core/invalid_type"), ["pools/0/tiers"]);
}

#[test]
fn match_tool_enchantments_keep_the_objects_and_warn_at_the_rest() {
    let table = load(&with_conditions(
        r#"{"condition": "match_tool", "enchantments": {"a": 1}},
           {"condition": "match_tool", "enchantments": [5, {"enchantment": "x", "levels": 1, "note": true}]}"#,
    ));
    let kinds = conditions(&table);
    let ConditionKind::MatchTool { enchantments, .. } = &kinds[0] else {
        panic!("not match_tool")
    };
    assert_eq!(*enchantments, None);
    let ConditionKind::MatchTool { enchantments, .. } = &kinds[1] else {
        panic!("not match_tool")
    };
    let enchantments = enchantments.as_deref().unwrap();
    assert_eq!(enchantments.len(), 1);
    assert_eq!(enchantments[0].enchantment.as_deref(), Some("x"));
    assert!(enchantments[0].extra.get("note").is_some());
    assert_eq!(
        paths_of(&table, "core/invalid_type"),
        [
            "pools/0/conditions/0/enchantments",
            "pools/0/conditions/1/enchantments/0",
        ]
    );
    assert_eq!(
        paths_of(&table, "core/unrecognized_field"),
        ["pools/0/conditions/1/enchantments/1/note"]
    );
}

#[test]
fn stew_effects_keep_the_objects_and_warn_at_the_rest() {
    let table = load(&with_functions(
        r#"{"function": "set_stew_effect", "effects": {"id": 4}},
           {"function": "set_stew_effect", "effects": [7, {"id": 1.9}, {}]},
           {"function": "set_stew_effect", "effects": "x"}"#,
    ));
    let effects: Vec<Option<Vec<Option<i32>>>> = functions(&table)
        .into_iter()
        .map(|f| match f.kind {
            FunctionKind::SetStewEffect { effects } => {
                effects.map(|e| e.into_iter().map(|e| e.id).collect())
            }
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        effects,
        [
            Some(vec![Some(4)]),
            Some(vec![Some(1), None]),
            Some(Vec::new())
        ]
    );
    assert_eq!(
        paths_of(&table, "core/invalid_type"),
        [
            "pools/0/entries/0/functions/1/effects/0",
            "pools/0/entries/0/functions/2/effects",
        ]
    );
}
