//! The bounds `check` holds a member to (`min`, `max`, `above`, `below`, `multiple_of`, a bound
//! naming another member): what fails the owner under `Refuse`, what resets under
//! `DefaultAndTell`, and the code each finding carries.

use bedrock_addon_core::diagnostic::cereal::NumericRange;
use bedrock_addon_core::diagnostic::{Code, Diagnostics, Severity, codes};
use bedrock_addon_core::schema::{Facts, Schema, SchemaCx};
use bedrock_addon_core::versioning::{MemberFailure, Reading};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::descriptor::{Constraints, Field};

use super::{Boss, BreakDoor, Friction, boss, check, check_worded, paths, rows};

#[test]
fn a_broken_bound_fails_the_owner_under_refuse_and_the_value_stays() {
    let mut refused = Boss {
        radius: -1.0,
        ..boss()
    };
    let (out, failed) = check(&mut refused, MemberFailure::Refuse);
    assert!(failed);
    assert_eq!(refused.radius, -1.0, "the value stays");
    assert_eq!(paths(&out), [("radius".to_owned(), Severity::Error)]);
}

#[test]
fn a_broken_bound_resets_to_the_default_with_an_information_under_default_and_tell() {
    let mut told = Boss {
        radius: -1.0,
        ..boss()
    };
    let (out, failed) = check(&mut told, MemberFailure::DefaultAndTell);
    assert!(!failed);
    assert_eq!(told.radius, 2.0, "the field's default");
    assert_eq!(paths(&out), [("radius".to_owned(), Severity::Info)]);
}

#[test]
fn a_value_within_its_bounds_is_not_told() {
    let mut fine = boss();
    let (out, failed) = check(&mut fine, MemberFailure::Refuse);
    assert!(out.is_empty() && !failed);
}

#[test]
fn an_option_bound_resets_to_absence() {
    let mut door = BreakDoor {
        speed: Some(-2.0),
        ..BreakDoor::default()
    };
    let (out, _) = check(&mut door, MemberFailure::DefaultAndTell);
    assert_eq!(
        door.speed, None,
        "the fallback is never written into the data"
    );
    assert_eq!(door.speed(), 1.0, "absence stands for the fallback");
    assert_eq!(paths(&out), [("speed".to_owned(), Severity::Info)]);
}

#[test]
fn an_absent_member_is_not_checked() {
    let mut absent = BreakDoor::default();
    let (out, _) = check(&mut absent, MemberFailure::Refuse);
    assert!(out.is_empty());
}

#[test]
fn a_transparent_newtype_checks_at_its_owners_path() {
    let mut high = Friction(1.5);
    let (out, _) = check(&mut high, MemberFailure::DefaultAndTell);
    assert_eq!(high, Friction(0.4));
    assert_eq!(paths(&out), [(String::new(), Severity::Info)]);
}

#[test]
fn a_transparent_newtype_defaults_to_its_fields_default() {
    assert_eq!(Friction::default(), Friction(0.4));
}

#[test]
fn a_field_with_two_bounds_is_one_finding_with_no_text_by_default() {
    let mut high = Friction(1.5);
    let (out, failed) = check(&mut high, MemberFailure::Refuse);
    assert!(failed);
    let codes: Vec<&Code> = out.iter().map(|d| &d.code).collect();
    assert_eq!(codes, [&Code::from(&codes::INVALID_VALUE)]);
}

#[test]
fn a_field_with_two_bounds_is_worded_as_one_range_of_both_sides() {
    let mut out = Diagnostics::default();
    let mut cx = SchemaCx::new(Reading::DOCUMENT, JsonPath::new(), &mut out).with_range_text(true);
    Friction(-1.0).check(&mut cx);
    let range = NumericRange::inclusive(0.0, f64::from(0.9_f32));
    let codes: Vec<&Code> = out.iter().map(|d| &d.code).collect();
    assert_eq!(codes, [&range.code()], "the game's range text, both sides");
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Exclusive {
    #[schema(default = 0.5, above = 0.0, below = 1.0)]
    pub chance: f64,
}

#[test]
fn an_exclusive_range_states_its_open_sides() {
    let mut out = Diagnostics::default();
    let mut cx = SchemaCx::new(Reading::DOCUMENT, JsonPath::new(), &mut out).with_range_text(true);
    Exclusive { chance: 1.0 }.check(&mut cx);
    let range = NumericRange {
        exclusive_min: true,
        exclusive_max: true,
        ..NumericRange::inclusive(0.0, 1.0)
    };
    assert_eq!(
        out.iter().map(|d| &d.code).collect::<Vec<_>>(),
        [&range.code()]
    );
}

#[test]
fn nan_fails_every_bound() {
    let mut nan = Friction(f32::NAN);
    let (out, failed) = check(&mut nan, MemberFailure::Refuse);
    assert!(failed);
    let told: Vec<_> = out
        .iter()
        .map(|d| (d.location.json_path.to_string(), d.code.clone()))
        .collect();
    assert_eq!(told, [(String::new(), Code::from(&codes::INVALID_VALUE))]);
    let mut door = BreakDoor {
        speed: Some(f32::NAN),
        ..BreakDoor::default()
    };
    let (out, failed) = check(&mut door, MemberFailure::Refuse);
    assert!(failed, "a NaN is not >= 0");
    assert_eq!(paths(&out), [("speed".to_owned(), Severity::Error)]);
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Span {
    #[schema(default = 0.0)]
    pub low: f32,
    #[schema(default = 1.0, min = low)]
    pub high: f32,
    #[schema(fallback = 2, above = floor)]
    pub top: Option<i32>,
    #[schema(fallback = 1)]
    pub floor: Option<i32>,
}

#[test]
fn a_cross_field_bound_is_a_row_fact_and_no_numeric_constraint() {
    assert_eq!(
        Facts::of(rows::<Span>()[1].ext).field_bounds,
        [("min", "low")]
    );
    assert_eq!(rows::<Span>()[1].constraints, Constraints::NONE);
}

#[test]
fn a_cross_field_bound_compares_with_the_other_member_and_falls_back_to_it() {
    let mut span = Span {
        low: 3.0,
        high: 1.0,
        top: Some(1),
        floor: None,
    };
    let (out, _) = check(&mut span, MemberFailure::DefaultAndTell);
    assert_eq!(span.high, 3.0, "the other member");
    assert_eq!(
        span.top,
        Some(1),
        "the floor's fallback, 1: top is not above it"
    );
    assert_eq!(
        paths(&out),
        [
            ("high".to_owned(), Severity::Info),
            ("top".to_owned(), Severity::Info)
        ]
    );
}

/// The `[0, other]` shape: `value` is at least 0 and at most `limit`, which stands for 10
/// where the document has none. `value` comes first, so the order of the checks is not the
/// order of the fields.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Window {
    #[schema(default = 0, min = 0, max = limit)]
    pub value: i32,
    #[schema(fallback = 10, min = 0)]
    pub limit: Option<i32>,
}

#[test]
fn a_cross_field_bound_compares_with_the_other_member_when_it_is_written() {
    let mut window = Window {
        value: 7,
        limit: Some(5),
    };
    let mut out = Diagnostics::default();
    let reading = Reading::DOCUMENT.with_on_member_failure(MemberFailure::DefaultAndTell);
    let mut cx = SchemaCx::new(reading, JsonPath::new(), &mut out).with_range_text(true);
    window.check(&mut cx);
    assert_eq!(window.value, 5, "the other member");
    let codes: Vec<&Code> = out.iter().map(|d| &d.code).collect();
    assert_eq!(codes, [&NumericRange::inclusive(0.0, 5.0).code()]);
}

#[test]
fn a_cross_field_bound_compares_with_what_an_absent_member_stands_for() {
    let mut window = Window {
        value: 12,
        limit: None,
    };
    let (out, _) = check(&mut window, MemberFailure::DefaultAndTell);
    assert_eq!(window.value, 10, "the other member's fallback");
    assert_eq!(paths(&out), [("value".to_owned(), Severity::Info)]);
}

#[test]
fn the_numeric_side_of_a_cross_field_bound_resets_to_the_fields_own_default() {
    let mut low = Window {
        value: -1,
        limit: None,
    };
    let (_, _) = check(&mut low, MemberFailure::DefaultAndTell);
    assert_eq!(low.value, 0);
}

#[test]
fn a_cross_field_bound_runs_after_the_other_members_own_check() {
    // `limit` breaks its own bound and is reset first; `value` is then within what it stands
    // for, where in field order it would have been compared with -3.
    let mut window = Window {
        value: 7,
        limit: Some(-3),
    };
    let (out, _) = check(&mut window, MemberFailure::DefaultAndTell);
    assert_eq!(window.value, 7);
    assert_eq!(paths(&out), [("limit".to_owned(), Severity::Info)]);
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Needs {
    #[schema(min = 1)]
    pub count: i32,
}

#[test]
fn a_required_field_with_nothing_to_reset_to_fails_its_owner_even_under_default_and_tell() {
    let mut needs = Needs { count: 0 };
    let (out, failed) = check(&mut needs, MemberFailure::DefaultAndTell);
    assert!(failed, "no silent acceptance");
    assert_eq!(needs.count, 0, "the value stays");
    assert_eq!(paths(&out), [("count".to_owned(), Severity::Info)]);
}

/// Dimension's height: a range and a multiple of 16.
#[allow(
    clippy::struct_field_names,
    reason = "the member is the game's `height_range`"
)]
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Height {
    #[schema(default = 256, min = 16, max = 1024, multiple_of = 16)]
    pub height_range: i32,
    #[schema(multiple_of = 16)]
    pub min_y: Option<i32>,
    #[schema(multiple_of = 0.5)]
    pub scale: Option<f32>,
}

fn height(height_range: i32, min_y: Option<i32>) -> Height {
    Height {
        height_range,
        min_y,
        scale: None,
    }
}

/// A step `f64` holds only near: `0.1`.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Tenths {
    #[schema(multiple_of = 0.1)]
    pub x: f64,
}

#[test]
fn a_step_f64_holds_only_near_tells_some_decimal_multiples_of_it() {
    // `0.5 % 0.1` and `1.0 % 0.1` are about 0.1 in `f64`, not 0: the check compares with
    // the remainder. `0.2 % 0.1` is 0.
    for x in [0.5, 1.0] {
        let (out, _) = check(&mut Tenths { x }, MemberFailure::Refuse);
        assert_eq!(paths(&out), [("x".to_owned(), Severity::Error)], "{x}");
    }
    let (out, _) = check(&mut Tenths { x: 0.2 }, MemberFailure::Refuse);
    assert!(out.is_empty(), "{out:?}");
}

#[test]
fn multiple_of_is_a_row_fact() {
    let step = |rows: &[&Field], at: usize| rows[at].constraints.multiple_of;
    assert_eq!(step(&rows::<Height>(), 0), Some(16.0));
    assert_eq!(step(&rows::<Height>(), 1), Some(16.0));
    assert_eq!(step(&rows::<Height>(), 2), Some(0.5));
    assert_eq!(step(&rows::<Boss>(), 2), None);
}

#[test]
fn a_value_off_the_step_is_one_finding_that_fails_the_owner_under_refuse() {
    let (out, failed) = check(&mut height(256, Some(-64)), MemberFailure::Refuse);
    assert!(out.is_empty() && !failed, "{out:?}");

    let mut off = height(40, None);
    let (out, failed) = check(&mut off, MemberFailure::Refuse);
    assert!(failed);
    assert_eq!(paths(&out), [("height_range".to_owned(), Severity::Error)]);
    let codes: Vec<&Code> = out.iter().map(|d| &d.code).collect();
    assert_eq!(codes, [&Code::from(&codes::INVALID_VALUE)]);
    assert_eq!(off.height_range, 40, "the value stays under Refuse");
}

#[test]
fn a_value_off_the_step_is_worded_as_the_game_words_it() {
    // Where the family opts into the range text.
    let (out, _) = check_worded(&mut height(40, None), MemberFailure::Refuse);
    let worded: Vec<Code> = out.iter().map(|d| d.code.clone()).collect();
    assert_eq!(
        worded,
        [bedrock_addon_core::diagnostic::cereal::not_multiple_of(
            40.0, 16.0
        )]
    );
}

#[test]
fn a_value_outside_the_range_is_told_for_the_range_alone() {
    // The range comes first.
    let (out, _) = check_worded(&mut height(2000, None), MemberFailure::Refuse);
    let worded: Vec<Code> = out.iter().map(|d| d.code.clone()).collect();
    assert_eq!(worded, [NumericRange::inclusive(16.0, 1024.0).code()]);
}

#[test]
fn a_value_off_the_step_resets_as_a_broken_bound_does_under_default_and_tell() {
    let mut off = height(40, Some(8));
    let (out, failed) = check(&mut off, MemberFailure::DefaultAndTell);
    assert!(!failed);
    assert_eq!(
        paths(&out),
        [
            ("height_range".to_owned(), Severity::Info),
            ("min_y".to_owned(), Severity::Info),
        ]
    );
    assert_eq!(off, height(256, None));
}

#[test]
fn a_float_steps_by_its_own_literal() {
    let mut scaled = Height {
        scale: Some(1.25),
        ..height(256, None)
    };
    let (out, _) = check(&mut scaled, MemberFailure::Refuse);
    assert_eq!(paths(&out), [("scale".to_owned(), Severity::Error)]);
    let mut stepped = Height {
        scale: Some(1.5),
        ..height(256, None)
    };
    assert!(check(&mut stepped, MemberFailure::Refuse).0.is_empty());
}

/// A bound on a fixed array or a list is the bound of each element.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Offsets {
    #[schema(min = -64.0, max = 64.0)]
    pub view: Option<[f32; 2]>,
    #[schema(min = 0)]
    pub counts: Vec<i32>,
}

#[test]
fn a_bound_on_an_array_or_a_list_is_the_bound_of_each_element_and_tells_the_first_one_outside() {
    let mut inside = Offsets {
        view: Some([-64.0, 64.0]),
        counts: vec![0, 3],
    };
    assert!(check(&mut inside, MemberFailure::Refuse).0.is_empty());
    let mut outside = Offsets {
        view: Some([65.0, -65.0]),
        counts: vec![1, -2, -3],
    };
    let (out, failed) = check(&mut outside, MemberFailure::Refuse);
    assert!(failed);
    assert_eq!(
        paths(&out),
        [
            ("view/0".to_owned(), Severity::Error),
            ("counts/1".to_owned(), Severity::Error)
        ]
    );
}

#[test]
fn an_absent_array_or_an_empty_list_has_no_element_to_check() {
    let mut absent = Offsets {
        view: None,
        counts: Vec::new(),
    };
    assert!(check(&mut absent, MemberFailure::Refuse).0.is_empty());
}

#[test]
fn an_optional_array_with_an_element_outside_resets_whole() {
    let mut told = Offsets {
        view: Some([65.0, 0.0]),
        counts: Vec::new(),
    };
    let (out, failed) = check(&mut told, MemberFailure::DefaultAndTell);
    assert!(!failed);
    assert_eq!(paths(&out), [("view/0".to_owned(), Severity::Info)]);
    assert_eq!(told.view, None);
}

/// A limit written as a double is compared, and worded, as the double it is.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Yaw {
    #[schema(min = -180.0, max = 179.9_f64)]
    pub least: Option<f32>,
    #[schema(min = -180.0, max = 179.9)]
    pub plain: Option<f32>,
}

#[test]
fn a_limit_with_the_f64_suffix_is_compared_and_worded_as_a_double() {
    let mut out = Diagnostics::default();
    let mut cx = SchemaCx::new(Reading::DOCUMENT, JsonPath::new(), &mut out).with_range_text(true);
    Yaw {
        least: Some(180.0),
        plain: Some(180.0),
    }
    .check(&mut cx);
    let double = NumericRange::inclusive(-180.0, 179.9);
    let single = NumericRange::inclusive(-180.0, f64::from(179.9_f32));
    assert_eq!(
        out.iter().map(|d| &d.code).collect::<Vec<_>>(),
        [&double.code(), &single.code()]
    );
    assert_ne!(double.code(), single.code());
    // The field's own 179.9 is below the double 179.9.
    let mut at_the_limit = Yaw {
        least: Some(179.9),
        plain: Some(179.9),
    };
    assert!(check(&mut at_the_limit, MemberFailure::Refuse).0.is_empty());
}
