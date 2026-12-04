//! The findings about a stamped quantity.

use crate::common::*;
use bedrock_addon_core::diagnostic::Severity;

#[test]
fn a_stamped_string_or_array_quantity_is_a_type_error() {
    for quantity in [r#""2-4""#, "[2, 4]"] {
        let d = rejects(&doc(
            Some("1.21.30"),
            &format!(
                r#"[{{"total_exp_required": 0, "groups": [{{"trades": [{{
                    "wants": [{{"item": "minecraft:wheat", "quantity": {quantity}}}],
                    "gives": [{{"item": "minecraft:emerald"}}]}}]}}]}}]"#
            ),
        ));
        let at = "tiers/0/groups/0/trades/0/wants/0/quantity";
        found_at(&d, "core/invalid_type", Severity::Error, at);
    }
}

/// Both forms of a stamped quantity carry `min(1)`: zero or a negative integer breaks the
/// constraint whether it is the quantity or one of its bounds, and a value that is no `u32` at
/// all is of the wrong type in both. The finding is the one error, at the member that breaks it.
#[test]
fn a_stamped_quantity_or_bound_that_breaks_min_1_or_is_no_u32_is_refused_at_its_own_path() {
    let quantity = "tiers/0/groups/0/trades/0/wants/0/quantity";
    for (text, code, path) in [
        ("-1", "core/invalid_value", quantity.to_owned()),
        (
            r#"{"min": -1}"#,
            "core/invalid_value",
            format!("{quantity}/min"),
        ),
        (
            r#"{"max": -1}"#,
            "core/invalid_value",
            format!("{quantity}/max"),
        ),
        (
            r#"{"min": 2, "max": -3}"#,
            "core/invalid_value",
            format!("{quantity}/max"),
        ),
        ("0", "core/invalid_value", quantity.to_owned()),
        (
            r#"{"min": 0}"#,
            "core/invalid_value",
            format!("{quantity}/min"),
        ),
        (
            r#"{"min": 0, "max": 2}"#,
            "core/invalid_value",
            format!("{quantity}/min"),
        ),
        (
            r#"{"max": 0}"#,
            "core/invalid_value",
            format!("{quantity}/max"),
        ),
        (
            r#"{"min": 1, "max": 0}"#,
            "core/invalid_value",
            format!("{quantity}/max"),
        ),
        ("true", "core/invalid_type", quantity.to_owned()),
        ("4294967296", "core/invalid_type", quantity.to_owned()),
        (
            r#"{"min": 4294967296}"#,
            "core/invalid_type",
            format!("{quantity}/min"),
        ),
        (
            r#"{"max": 4294967296}"#,
            "core/invalid_type",
            format!("{quantity}/max"),
        ),
        (r#""1""#, "core/invalid_type", quantity.to_owned()),
        (
            r#"{"min": "1"}"#,
            "core/invalid_type",
            format!("{quantity}/min"),
        ),
        (
            r#"{"max": [1]}"#,
            "core/invalid_type",
            format!("{quantity}/max"),
        ),
        ("1.5", "core/invalid_type", quantity.to_owned()),
        (
            r#"{"max": 1.5}"#,
            "core/invalid_type",
            format!("{quantity}/max"),
        ),
    ] {
        let d = rejects(&doc(
            Some("1.21.30"),
            &format!(
                r#"[{{"total_exp_required": 0, "groups": [{{"trades": [{{
                    "wants": [{{"item": "minecraft:wheat", "quantity": {text}}}],
                    "gives": [{{"item": "minecraft:emerald"}}]}}]}}]}}]"#
            ),
        ));
        let errors: Vec<_> = d
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .map(|f| (f.code.id().to_owned(), f.location.json_path.to_string()))
            .collect();
        assert_eq!(errors, [(code.to_owned(), path)], "{text}");
    }
}

#[test]
fn the_largest_u32_is_a_stamped_quantity_in_both_forms() {
    for text in ["4294967295", r#"{"min": 1, "max": 4294967295}"#] {
        let document = loads(&doc(
            Some("1.21.30"),
            &format!(
                r#"[{{"total_exp_required": 0, "groups": [{{"trades": [{{
                    "wants": [{{"item": "minecraft:wheat", "quantity": {text}}}],
                    "gives": [{{"item": "minecraft:emerald"}}]}}]}}]}}]"#
            ),
        ));
        assert!(above_info(document.diagnostics()).is_empty(), "{text}");
    }
}
