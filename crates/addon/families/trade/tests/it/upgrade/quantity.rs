//! The legacy quantity forms and how the upgrade clamps them.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_trade::Quantity;

/// The `quantity` path of the `n`th wanted entry of the first trade of the fixture.
fn wants(n: usize) -> String {
    format!("tiers/0/trades/0/wants/{n}/quantity")
}

/// Loads an unstamped one-trade table whose wanted item has `quantity` (JSON); the quantity,
/// its range and the codes of the findings.
fn legacy(quantity: &str) -> (Option<Quantity>, (u32, u32), Vec<&'static str>) {
    let document = loads(&doc(
        None,
        &format!(
            r#"[{{"trades": [{{"wants": [{{"item": "minecraft:wheat", "quantity": {quantity}}}],
                "gives": [{{"item": "minecraft:emerald"}}]}}]}}]"#
        ),
    ));
    let item = document.value().tiers[0].groups[0].trades[0].wants[0].items()[0].clone();
    let codes = document
        .diagnostics()
        .iter()
        .map(|f| {
            assert_eq!(f.severity, Severity::Info);
            assert_eq!(
                f.location.json_path.to_string(),
                "tiers/0/trades/0/wants/0/quantity"
            );
            f.code.id()
        })
        .collect();
    (item.quantity, item.quantity_range(), codes)
}

/// `{"min", "max"}` as written.
fn range(min: Option<u32>, max: Option<u32>) -> Quantity {
    Quantity::Range { min, max }
}

#[test]
fn every_legacy_quantity_form_reads_as_the_games_range_parser_does() {
    let document = loads(&fixture("quantity_forms.json"));
    let ranges: Vec<(u32, u32)> = trade(document.value(), 0, 0, 0)
        .wants
        .iter()
        .map(|list| list.items()[0].quantity_range())
        .collect();
    assert_eq!(
        ranges,
        [(3, 3), (2, 4), (2, 5), (5, 5), (1, 1), (1, 1), (1, 1)]
    );
}

#[test]
fn the_quantity_forms_fixture_tells_what_it_raises_and_what_it_clamps() {
    let document = loads(&fixture("quantity_forms.json"));
    let d = document.diagnostics();
    // The array swaps and the object raises `max`: information of this crate, where the game
    // is silent.
    found_at(d, "core/clamped_value", Severity::Info, &wants(2));
    found_at(d, "core/clamped_value", Severity::Info, &wants(3));
    // A bound of 0 or less becomes 1, told the same way.
    found_at(d, "core/invalid_value", Severity::Info, &wants(4));
    found_at(d, "core/invalid_value", Severity::Info, &wants(5));
    assert_eq!(d.len(), 4, "{d:#?}");
}

#[test]
fn a_legacy_bound_below_one_becomes_one_and_is_told_as_information() {
    // The game clamps silently.
    assert_eq!(legacy("1"), (Some(Quantity::Exact(1)), (1, 1), vec![]));
    assert_eq!(
        legacy("0"),
        (Some(Quantity::Exact(1)), (1, 1), vec!["core/invalid_value"])
    );
    assert_eq!(
        legacy(r#"{"min": 0, "max": 3}"#),
        (
            Some(range(Some(1), Some(3))),
            (1, 3),
            vec!["core/invalid_value"]
        )
    );
    assert_eq!(
        legacy(r#"{"min": 1, "max": 3}"#),
        (Some(range(Some(1), Some(3))), (1, 3), vec![])
    );
    assert_eq!(
        legacy(r#""-2-3""#),
        (
            Some(range(Some(1), Some(3))),
            (1, 3),
            vec!["core/invalid_value"]
        )
    );
    assert_eq!(
        legacy("[]"),
        (
            Some(range(Some(1), Some(1))),
            (1, 1),
            vec!["core/invalid_value"]
        )
    );
    // `max` alone below 1: it is below `min` too, so it is raised as well.
    assert_eq!(
        legacy(r#"{"min": 2, "max": 0}"#),
        (
            Some(range(Some(2), Some(2))),
            (2, 2),
            vec!["core/invalid_value", "core/clamped_value"]
        )
    );
    assert_eq!(
        legacy(r#"{"max": 0}"#),
        (
            Some(range(None, Some(1))),
            (1, 1),
            vec!["core/invalid_value"]
        )
    );
}

#[test]
fn a_legacy_min_above_max_is_swapped_or_raised_and_told_as_information() {
    // The game is silent. The array swaps, the others raise `max`.
    assert_eq!(
        legacy("[5, 2]"),
        (
            Some(range(Some(2), Some(5))),
            (2, 5),
            vec!["core/clamped_value"]
        )
    );
    assert_eq!(
        legacy("[2, 5]"),
        (Some(range(Some(2), Some(5))), (2, 5), vec![])
    );
    assert_eq!(
        legacy("[3, 3]"),
        (Some(range(Some(3), Some(3))), (3, 3), vec![])
    );
    assert_eq!(
        legacy(r#"{"min": 5, "max": 2}"#),
        (
            Some(range(Some(5), Some(5))),
            (5, 5),
            vec!["core/clamped_value"]
        )
    );
    assert_eq!(
        legacy(r#"{"min": 5, "max": 5}"#),
        (Some(range(Some(5), Some(5))), (5, 5), vec![])
    );
    assert_eq!(
        legacy(r#""4-2""#),
        (
            Some(range(Some(4), Some(4))),
            (4, 4),
            vec!["core/clamped_value"]
        )
    );
    assert_eq!(
        legacy(r#""2-4""#),
        (Some(range(Some(2), Some(4))), (2, 4), vec![])
    );
}

#[test]
fn a_legacy_object_quantity_without_a_bound_reads_one_for_it() {
    // The game reads an uninitialised int; this crate reads 1, the newest default, and the
    // bound stays absent.
    assert_eq!(
        legacy(r#"{"max": 3}"#),
        (Some(range(None, Some(3))), (1, 3), vec![])
    );
    assert_eq!(legacy("{}"), (Some(range(None, None)), (1, 1), vec![]));
    // `max` follows a larger `min`; nothing the author wrote was changed, so no warning.
    assert_eq!(
        legacy(r#"{"min": 4}"#),
        (Some(range(Some(4), Some(4))), (4, 4), vec![])
    );
}

#[test]
fn a_lone_number_in_a_string_is_a_quantity_of_that_number() {
    assert_eq!(
        legacy(r#""5""#),
        (Some(range(Some(5), Some(5))), (5, 5), vec![])
    );
}

#[test]
fn a_real_quantity_reads_as_its_whole_part_and_is_told_when_it_has_a_fraction() {
    assert_eq!(
        legacy("2.7"),
        (Some(Quantity::Exact(2)), (2, 2), vec!["core/invalid_value"])
    );
    assert_eq!(legacy("2.0"), (Some(Quantity::Exact(2)), (2, 2), vec![]));
}

#[test]
fn a_bound_beyond_the_type_is_clamped_to_its_largest_value_and_told() {
    // Beyond the newest form's `u32`, or beyond an `int`.
    assert_eq!(
        legacy("4294967296"),
        (
            Some(Quantity::Exact(u32::MAX)),
            (u32::MAX, u32::MAX),
            vec!["core/invalid_value"]
        )
    );
    assert_eq!(
        legacy(r#"{"min": 1, "max": 1e39}"#),
        (
            Some(range(Some(1), Some(2_147_483_647))),
            (1, 2_147_483_647),
            vec!["core/invalid_value"]
        )
    );
}

#[test]
fn a_one_element_array_reads_as_zero_to_that_number_raised_to_one() {
    // The game reads `[1]` as 0.
    assert_eq!(
        legacy("[5]"),
        (
            Some(range(Some(1), Some(5))),
            (1, 5),
            vec!["core/invalid_value", "core/clamped_value"]
        )
    );
}

#[test]
fn a_string_that_is_no_range_reads_as_one_and_is_told() {
    // The game is silent; this crate says it.
    assert_eq!(
        legacy(r#""many""#),
        (
            Some(range(Some(1), Some(1))),
            (1, 1),
            vec!["core/invalid_value"]
        )
    );
}

#[test]
fn a_quantity_of_a_type_the_range_parser_does_not_read_is_one_and_told_as_a_type() {
    assert_eq!(legacy("true"), (None, (1, 1), vec!["core/invalid_type"]));
}

/// A quantity written as a text is one of the forms of the legacy quantity; its value is held
/// and written (`{"min": 2, "max": 5}`), and spaces and a sign in the text are its spelling,
/// as white space is anywhere else: the table of `"2-5"`, nothing owed.
#[test]
fn a_trade_quantity_text_with_spaces_and_a_sign_is_the_range_it_spells() {
    let spelled = one_trade_table(r#"{"item":"minecraft:emerald","quantity":" +2 - 5 "}"#, "");
    let plain = one_trade_table(r#"{"item":"minecraft:emerald","quantity":"2-5"}"#, "");
    assert_eq!(spelled.0, [] as [&str; 0]);
    assert_eq!(spelled, plain);
    assert!(
        spelled.1.contains(r#""quantity": { "min": 2, "max": 5 }"#),
        "{}",
        spelled.1
    );
}
