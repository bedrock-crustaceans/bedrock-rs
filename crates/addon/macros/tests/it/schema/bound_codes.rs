//! A bound's own codes (`low_code`, `high_code`), a bound `kept` by the game, and the bounds of a
//! map's values.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity, codes};
use bedrock_addon_core::schema::{Schema, SchemaCx};
use bedrock_addon_core::versioning::{MemberFailure, Reading};
use bedrock_addon_json::JsonPath;
use indexmap::IndexMap;

fn negative() -> bedrock_addon_core::diagnostic::Code {
    codes::INVALID_VALUE_WORDED.with(["negative"])
}

/// A priority: 0 to 100, a value below 0 told as its own line and the game keeping a value of 1
/// or more.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Priorities {
    #[schema(min = 0, max = 100, low_code = negative())]
    pub each: Option<IndexMap<String, i32>>,
    #[schema(min = 0, max = 100, low_code = negative(), fallback = 1)]
    pub default: Option<i32>,
    /// Below 1, told as a kept error.
    #[schema(below = 1.0, high_code = negative(), kept)]
    pub ratio: Option<f32>,
}

fn priorities() -> Priorities {
    Priorities {
        each: None,
        default: None,
        ratio: None,
    }
}

fn told(value: &mut Priorities, failure: MemberFailure) -> Vec<String> {
    let mut out = Diagnostics::default();
    let reading = Reading::DOCUMENT.with_on_member_failure(failure);
    let mut cx = SchemaCx::new(reading, JsonPath::new(), &mut out).with_range_text(true);
    value.check(&mut cx);
    out.iter()
        .map(|d| {
            format!(
                "{:?}{} {} {}",
                d.severity,
                if d.kept { " kept" } else { "" },
                d.code.id(),
                d.location.json_path
            )
        })
        .collect()
}

#[test]
fn an_end_with_a_code_of_its_own_is_told_under_it() {
    let mut value = Priorities {
        default: Some(-1),
        ..priorities()
    };
    assert_eq!(
        told(&mut value, MemberFailure::Refuse),
        ["Error core/invalid_value_worded default"]
    );
    value.default = Some(100);
    assert!(told(&mut value, MemberFailure::Refuse).is_empty());
}

#[test]
fn an_end_without_a_code_of_its_own_is_told_under_the_ranges() {
    let mut value = Priorities {
        default: Some(101),
        ..priorities()
    };
    assert_eq!(
        told(&mut value, MemberFailure::Refuse),
        ["Error core/outside_accepted_range default"]
    );
}

/// A map with a value below, within and above the bounds.
fn priorities_by_key() -> Priorities {
    Priorities {
        each: Some(IndexMap::from([
            ("a".to_owned(), -1),
            ("b".to_owned(), 5),
            ("c".to_owned(), 200),
            ("d".to_owned(), -2),
        ])),
        ..priorities()
    }
}

#[test]
fn the_bounds_of_a_map_apply_to_each_value_at_its_key() {
    assert_eq!(
        told(&mut priorities_by_key(), MemberFailure::Refuse),
        [
            "Error core/invalid_value_worded each/a",
            "Error core/outside_accepted_range each/c",
            "Error core/invalid_value_worded each/d",
        ]
    );
}

#[test]
fn a_map_with_a_value_outside_its_bounds_resets_whole_under_default_and_tell() {
    // As a list's does.
    let mut value = priorities_by_key();
    assert_eq!(
        told(&mut value, MemberFailure::DefaultAndTell).len(),
        3,
        "every value is told"
    );
    assert_eq!(value.each, None);
}

#[test]
fn a_kept_bound_is_a_kept_error_that_neither_fails_the_owner_nor_resets() {
    let mut value = Priorities {
        ratio: Some(1.5),
        ..priorities()
    };
    assert_eq!(
        told(&mut value, MemberFailure::DefaultAndTell),
        ["Error kept core/invalid_value_worded ratio"]
    );
    assert_eq!(value.ratio, Some(1.5));
    let mut out = Diagnostics::default();
    let mut cx = SchemaCx::new(Reading::DOCUMENT, JsonPath::new(), &mut out);
    value.check(&mut cx);
    assert!(!cx.failed());
    assert!(out.iter().all(|d| d.severity == Severity::Error));
}
