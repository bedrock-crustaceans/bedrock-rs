//! An untagged enum: `check`, the trigger list and the Molang walk of its active variant.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::molang::{
    Molang, MolangFieldSpec, MolangVersionSource, visit_fields_under,
};
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::shared::EventTrigger;
use bedrock_addon_core::versioning::MemberFailure;
use bedrock_addon_json::JsonPath;

use super::{Inner, check, inner, paths};

/// Block's `minecraft:destructible_by_explosion` in the shape of an untagged enum: a bool, a
/// bare number, an object, and a unit read as its name.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(untagged)]
#[repr(u8)]
#[allow(clippy::large_enum_variant, reason = "a toy, built a few times")]
pub enum Explosion {
    Enabled(bool),
    Resistance(#[schema(min = 0.0)] f32),
    Params {
        #[schema(default = 0.0, min = 0.0)]
        explosion_resistance: f32,
        #[schema(rename = "on_boom")]
        on_explode: Option<EventTrigger>,
        cond: Option<Molang>,
        #[schema(fallback = 1, min = 1)]
        count: Option<i32>,
        inner: Option<Inner>,
    },
    Off,
}

fn params(explosion_resistance: f32, count: Option<i32>, x: i32) -> Explosion {
    Explosion::Params {
        explosion_resistance,
        on_explode: None,
        cond: Some(Molang::Const(1.0)),
        count,
        inner: Some(inner(x)),
    }
}

#[test]
fn an_untagged_variant_without_bounds_is_not_told() {
    let (out, failed) = check(&mut Explosion::Enabled(true), MemberFailure::Refuse);
    assert!(out.is_empty() && !failed);
    let (out, _) = check(&mut Explosion::Off, MemberFailure::Refuse);
    assert!(out.is_empty());
}

#[test]
fn an_untagged_newtype_variant_checks_its_value_at_the_owners_path() {
    let mut bare = Explosion::Resistance(-1.0);
    let (out, failed) = check(&mut bare, MemberFailure::Refuse);
    assert!(failed);
    assert_eq!(paths(&out), [(String::new(), Severity::Error)]);
}

#[test]
fn an_untagged_newtype_variant_has_nothing_to_reset_to_and_fails_its_owner() {
    let mut bare = Explosion::Resistance(-1.0);
    let (out, failed) = check(&mut bare, MemberFailure::DefaultAndTell);
    assert!(failed);
    assert_eq!(paths(&out), [(String::new(), Severity::Info)]);
    assert_eq!(bare, Explosion::Resistance(-1.0));
}

#[test]
fn an_untagged_struct_variant_checks_its_members_at_their_paths() {
    let mut object = params(-2.0, Some(0), 12);
    let (out, failed) = check(&mut object, MemberFailure::Refuse);
    assert!(failed);
    assert_eq!(
        paths(&out),
        [
            ("explosion_resistance".to_owned(), Severity::Error),
            ("count".to_owned(), Severity::Error),
            ("inner/x".to_owned(), Severity::Error),
        ]
    );
}

#[test]
fn an_untagged_struct_variant_resets_its_members_under_default_and_tell() {
    let mut object = params(-2.0, Some(0), 12);
    let (_, failed) = check(&mut object, MemberFailure::DefaultAndTell);
    assert!(!failed);
    assert_eq!(object, params(0.0, None, 0));
}

#[test]
fn an_untagged_enum_lists_every_variants_triggers() {
    assert_eq!(Explosion::triggers(), ["on_boom", "inner.on_y"]);
}

#[test]
fn an_untagged_enum_walks_the_molang_of_the_active_variant() {
    const FAMILY: MolangFieldSpec =
        MolangFieldSpec::DEFAULT.version(MolangVersionSource::FormatVersion);
    let walked = |value: &mut Explosion| {
        let mut seen = Vec::new();
        visit_fields_under(value, &JsonPath::new(), &FAMILY, |field| {
            seen.push(field.path.to_string());
        });
        seen
    };
    assert_eq!(walked(&mut params(1.0, None, 0)), ["cond"]);
    assert!(walked(&mut Explosion::Enabled(false)).is_empty());
}

/// Two untagged arms that share a trigger member list it once.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(untagged)]
#[repr(u8)]
#[allow(clippy::large_enum_variant, reason = "a toy, built a few times")]
pub enum Either {
    Short { on_y: Option<EventTrigger> },
    Long { on_y: Option<EventTrigger>, n: i32 },
    Nested(Inner),
}

#[test]
fn a_trigger_two_arms_share_is_one_member() {
    assert_eq!(Either::triggers(), ["on_y"]);
}
