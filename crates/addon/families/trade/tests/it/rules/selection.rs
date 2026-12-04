//! The findings about `weight` and `num_to_select`.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;

/// The text of the "weight" warning.
const WEIGHT_NO_EFFECT: &str = "\"weight\" key used for a trade without using \"groups\" key or with \"num_to_select\" set to -1. Weight value will have no effect as every trade will be chosen.";

#[test]
fn a_weight_in_a_flat_tier_is_warned_and_the_trade_kept() {
    let document = loads(&doc(None, &flat(&[a_trade(r#""weight": 3, "#)])));
    let finding = only(document.diagnostics());
    assert_eq!(
        (finding.code.id(), finding.severity),
        ("trade/weight_no_effect", Severity::Warning)
    );
    assert_eq!(
        finding.location.json_path.to_string(),
        "tiers/0/trades/0/weight"
    );
    assert_eq!(finding.code.to_string(), WEIGHT_NO_EFFECT);
    let kept = &document.value().tiers[0].groups[0].trades;
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].weight, Some(3));
}

#[test]
fn a_group_that_selects_every_trade_warns_of_a_weight() {
    let weighted = || a_trade(r#""weight": 1, "#);
    // An explicit -1 and a legacy group without `num_to_select` (legacy default -1) warn.
    for group in [r#""num_to_select": -1, "#, ""] {
        let document = loads(&doc(None, &grouped(group, &[weighted()])));
        let finding = only(document.diagnostics());
        assert_eq!(finding.code.id(), "trade/weight_no_effect");
        assert_eq!(
            finding.location.json_path.to_string(),
            "tiers/0/groups/0/trades/0/weight"
        );
    }
}

#[test]
fn a_group_that_picks_does_not_warn_of_a_weight() {
    let weighted = || a_trade(r#""weight": 1, "#);
    for group in [r#""num_to_select": 1, "#, r#""num_to_select": 0, "#] {
        let document = loads(&doc(None, &grouped(group, &[weighted()])));
        assert!(above_info(document.diagnostics()).is_empty());
    }
}

#[test]
fn no_weight_or_a_null_weight_does_not_warn() {
    for extra in ["", r#""weight": null, "#] {
        let document = loads(&doc(None, &flat(&[a_trade(extra)])));
        assert!(above_info(document.diagnostics()).is_empty());
    }
}

#[test]
fn the_weight_finding_is_for_a_num_to_select_of_minus_one_only() {
    // `num_to_select == -1` exactly: -2 and 0 select otherwise.
    // The legacy parser's line is a warning, the typed document's note an information.
    for (version, severity) in [(None, Severity::Warning), (Some("1.21.30"), Severity::Info)] {
        for (selects, warned) in [(-2, false), (-1, true), (0, false)] {
            let document = loads(&doc(
                version,
                &grouped(
                    &format!(r#""num_to_select": {selects}, "#),
                    &[a_trade(r#""weight": 3, "#)],
                ),
            ));
            let found = with(document.diagnostics(), "trade/weight_no_effect", severity);
            assert_eq!(found.len(), usize::from(warned), "{version:?} {selects}");
            assert_eq!(
                above_info(document.diagnostics()).len(),
                usize::from(warned && version.is_none()),
                "{version:?} {selects}"
            );
            assert_eq!(
                document.value().tiers[0].groups[0].num_to_select,
                Some(selects)
            );
        }
    }
}

#[test]
fn from_1_21_30_the_weight_note_is_an_information_with_the_games_text() {
    // The game says it in the legacy parser only; this crate says it in both, and where the
    // game has no line it is an information.
    let weighted = a_trade(r#""weight": 2, "#);
    let document = loads(&doc(
        Some("1.21.30"),
        &grouped(r#""num_to_select": -1, "#, std::slice::from_ref(&weighted)),
    ));
    assert!(above_info(document.diagnostics()).is_empty());
    let [finding] = with(
        document.diagnostics(),
        "trade/weight_no_effect",
        Severity::Info,
    )[..] else {
        panic!(
            "one trade/weight_no_effect information: {}",
            summary(document.diagnostics())
        );
    };
    assert_eq!(finding.code.to_string(), WEIGHT_NO_EFFECT);
}

#[test]
fn a_stamped_group_without_num_to_select_picks_so_a_weight_is_not_noted() {
    // The stamped default is 0.
    let weighted = a_trade(r#""weight": 2, "#);
    let document = loads(&doc(Some("1.21.30"), &grouped("", &[weighted])));
    assert!(above_info(document.diagnostics()).is_empty());
}

#[test]
fn num_to_select_above_the_number_of_trades_is_the_games_error_in_both_formats() {
    // The game has no check in the strict format, and its legacy parser discards the whole
    // table; this crate has one error at both and the file is not loaded.
    for version in [None, Some("1.21.30")] {
        let d = rejects(&doc(
            version,
            &grouped(r#""num_to_select": 3, "#, &[a_trade(""), a_trade("")]),
        ));
        let finding = found_at(
            &d,
            "trade/num_to_select",
            Severity::Error,
            "tiers/0/groups/0/num_to_select",
        );
        assert_eq!(
            finding.code.to_string(),
            "num_to_select[3] must not be greater than the number of trades[2]"
        );
        assert_eq!(above_info(&d).len(), 1);
    }
}

#[test]
fn num_to_select_equal_to_the_number_of_trades_is_accepted() {
    for version in [None, Some("1.21.30")] {
        let document = loads(&doc(
            version,
            &grouped(r#""num_to_select": 2, "#, &[a_trade(""), a_trade("")]),
        ));
        assert!(above_info(document.diagnostics()).is_empty());
    }
}

#[test]
fn legacy_num_to_select_is_compared_with_the_trades_that_were_kept() {
    // The trade with a bad weight is dropped first; two were written, one is left.
    let d = rejects(&doc(
        None,
        &grouped(
            r#""num_to_select": 2, "#,
            &[a_trade(r#""weight": 0, "#), a_trade("")],
        ),
    ));
    let finding = found_at(
        &d,
        "trade/num_to_select",
        Severity::Error,
        "tiers/0/groups/0/num_to_select",
    );
    assert_eq!(
        finding.code.to_string(),
        "num_to_select[2] must not be greater than the number of trades[1]"
    );
}
