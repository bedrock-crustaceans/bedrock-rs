//! The unknown members a struct keeps (`UnknownMembers`) and the `Extra` marker: where they are
//! written, and the names they may not take.

use bedrock_addon_json::{Extra, UnknownMembers, Unknowns, Unrepresentable, Value, Writing};
use bedrock_addon_macros::Json;

use super::{both_backends_with, kept, refusal};

#[test]
fn unknown_members_come_after_the_objects_own() {
    // The unknown members follow the object's own, not a member of their own.
    let kept = kept(&[("z", 9), ("b", 8), ("absent", 7)]);
    assert_eq!(
        both_backends_with(&kept, Writing::REAL),
        r#"{"k":1,"a":2,"b":3,"after":4,"z":9,"absent":7}"#
    );
}

#[test]
fn an_unknown_member_named_like_a_field_is_refused_by_none_named_known() {
    let writing = Writing::REAL.unknown(Unknowns::NoneNamedKnown);
    let refused = refusal(&kept(&[("z", 9), ("absent", 7)]), writing);
    assert_eq!(refused, ("absent".to_owned(), Unrepresentable::Unsupported));
}

#[test]
fn none_named_known_writes_an_unknown_member_no_field_names() {
    let writing = Writing::REAL.unknown(Unknowns::NoneNamedKnown);
    assert_eq!(
        both_backends_with(&kept(&[("z", 9)]), writing),
        r#"{"k":1,"a":2,"b":3,"after":4,"z":9}"#
    );
}

#[test]
fn refused_unknowns_refuse_every_unknown_member() {
    let refused = refusal(&kept(&[("z", 9)]), Writing::REAL.unknown(Unknowns::Refused));
    assert_eq!(refused, ("z".to_owned(), Unrepresentable::Unsupported));
}

#[derive(Debug, Default, Json)]
struct Held {
    a: i32,
    #[schema(skip)]
    private: i32,
    rest: UnknownMembers,
    marker: Extra,
}

/// [`Held`] with one unknown member, `name`.
fn held(name: &str) -> Held {
    Held {
        rest: [(name.to_owned(), Value::from(1))].into_iter().collect(),
        ..Held::default()
    }
}

#[test]
fn the_unknown_members_field_and_the_marker_declare_no_name() {
    let writing = Writing::REAL.unknown(Unknowns::NoneNamedKnown);
    // The names of the two fields that hold what no field takes are free names.
    assert_eq!(
        both_backends_with(&held("rest"), writing),
        r#"{"a":0,"rest":1}"#
    );
    assert_eq!(
        both_backends_with(&held("marker"), writing),
        r#"{"a":0,"marker":1}"#
    );
}

#[test]
fn a_skipped_field_keeps_its_name_from_the_unknown_members() {
    // A field that is not written is the owner's still: its name stays taken.
    let refused = refusal(
        &held("private"),
        Writing::REAL.unknown(Unknowns::NoneNamedKnown),
    );
    assert_eq!(
        refused,
        ("private".to_owned(), Unrepresentable::Unsupported)
    );
}

#[derive(Debug, Json)]
#[schema(tag = "kind")]
#[repr(u8)]
enum Holding {
    Named {
        a: Option<i32>,
        rest: UnknownMembers,
    },
}

#[derive(Debug, Json)]
enum HoldingOuter {
    Named {
        a: Option<i32>,
        rest: UnknownMembers,
    },
}

#[test]
fn a_struct_variant_declares_its_own_field_names() {
    let writing = Writing::REAL.unknown(Unknowns::NoneNamedKnown);
    let rest: UnknownMembers = [("a".to_owned(), Value::from(1))].into_iter().collect();
    let refused = refusal(
        &Holding::Named {
            a: None,
            rest: rest.clone(),
        },
        writing,
    );
    assert_eq!(refused, ("a".to_owned(), Unrepresentable::Unsupported));
    let refused = refusal(&HoldingOuter::Named { a: None, rest }, writing);
    assert_eq!(
        refused,
        ("Named/a".to_owned(), Unrepresentable::Unsupported)
    );
}

#[derive(Debug, Default, Json)]
struct Marked {
    a: i32,
    extra: Extra,
}

#[test]
fn an_extra_marker_writes_nothing() {
    // The marker writes nothing.
    assert_eq!(
        both_backends_with(&Marked::default(), Writing::REAL),
        r#"{"a":0}"#
    );
}
