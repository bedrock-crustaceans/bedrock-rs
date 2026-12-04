//! `shorthand = scalar`: `versioning::read_component` reads a bare scalar of a
//! one-member payload as that member, and leaves an untagged enum's or a transparent newtype's
//! read as it was; the shape test a family holds over its rows.

use std::convert::Infallible;

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::read::{NullRule, ScalarRules, Scalars};
use bedrock_addon_core::schema::{
    ShorthandRows, ShorthandShape, misshapen_shorthand_rows, shorthand_shape,
};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    ComponentTable, ConvertMode, Family, Loaded, MemberFailure, NoStable, NullHandling, Reading,
    UpgradeCx, VersionChain, read_component,
};
use bedrock_addon_derive::Components;
use bedrock_addon_json::Span;
use bedrock_addon_json::{JsonSlice, Value};

struct Toy;

enum ToyHistory {}

impl VersionChain<Toy> for ToyHistory {
    const VERSIONS: &'static [FormatVersion] = &[];

    fn parse(
        _: JsonSlice<'_>,
        _: FormatVersion,
        _: &LoadContext,
        _: &mut Diagnostics,
    ) -> Option<Self> {
        None
    }

    fn upgrade_to_end(self, _: &mut UpgradeCx<'_>) -> Loaded<Toy> {
        match self {}
    }
}

impl Family for Toy {
    const NAME: &'static str = "toy";
    const PAYLOAD_KEY: &'static str = "minecraft:toy";
    const FLOOR: FormatVersion = FormatVersion::new(1, 16, 0);
    type Latest = NoStable;
    type Beta = Infallible;
    type Component = Shorthands;
    type History = ToyHistory;

    fn components() -> &'static ComponentTable<Self> {
        Shorthands::TABLE
    }
}

/// `{"value": n}`, or `n`.
#[derive(Clone, Debug, PartialEq, bedrock_addon_core::schema::Schema)]
pub struct Damage {
    #[schema(default)]
    pub value: i32,
}

/// `true`, `false` or `{"resistance": x}`.
#[derive(Clone, Debug, PartialEq, bedrock_addon_core::schema::Schema)]
#[schema(untagged)]
#[repr(u8)]
pub enum Explode {
    Enabled(bool),
    Params(Params),
}

#[derive(Clone, Debug, PartialEq, bedrock_addon_core::schema::Schema)]
pub struct Params {
    pub resistance: f32,
}

/// A bare number.
#[derive(Clone, Debug, PartialEq, bedrock_addon_core::schema::Schema)]
#[schema(transparent)]
pub struct Friction(pub f32);

#[derive(Clone, Debug, PartialEq, Components)]
#[component(family = Toy, unknown = Unknown)]
pub enum Shorthands {
    #[component(name = "minecraft:damage", shorthand = scalar, parse = read_component::<Damage, Shorthands>)]
    Damage(Damage),
    #[component(name = "minecraft:explode", shorthand = scalar, parse = read_component::<Explode, Shorthands>)]
    Explode(Explode),
    #[component(name = "minecraft:friction", shorthand = scalar, parse = read_component::<Friction, Shorthands>)]
    Friction(Friction),
    Unknown(Value),
}

/// The same payloads, no row with a shorthand: the reads as they are without it.
#[derive(Clone, Debug, PartialEq, Components)]
#[component(from_only, unknown = Unknown)]
pub enum Plain {
    Damage(Damage),
    Explode(Explode),
    Friction(Friction),
    Unknown(Value),
}

/// `{"count": n}`, or `n`.
#[derive(Clone, Debug, PartialEq, bedrock_addon_core::schema::Schema)]
pub struct Count {
    pub count: u8,
}

/// A payload of two members, which no bare scalar stands for.
#[derive(Clone, Debug, PartialEq, bedrock_addon_core::schema::Schema)]
pub struct Pair {
    pub a: i32,
    pub b: i32,
}

struct Other;

enum OtherHistory {}

impl VersionChain<Other> for OtherHistory {
    const VERSIONS: &'static [FormatVersion] = &[];

    fn parse(
        _: JsonSlice<'_>,
        _: FormatVersion,
        _: &LoadContext,
        _: &mut Diagnostics,
    ) -> Option<Self> {
        None
    }

    fn upgrade_to_end(self, _: &mut UpgradeCx<'_>) -> Loaded<Other> {
        match self {}
    }
}

impl Family for Other {
    const NAME: &'static str = "other";
    const PAYLOAD_KEY: &'static str = "minecraft:other";
    const FLOOR: FormatVersion = FormatVersion::new(1, 16, 0);
    type Latest = NoStable;
    type Beta = Infallible;
    type Component = Misshapen;
    type History = OtherHistory;

    fn components() -> &'static ComponentTable<Self> {
        Misshapen::TABLE
    }
}

#[derive(Clone, Debug, PartialEq, Components)]
#[component(family = Other, unknown = Unknown)]
pub enum Misshapen {
    #[component(name = "minecraft:count", shorthand = scalar, parse = read_component::<Count, Misshapen>)]
    Count(Count),
    #[component(name = "minecraft:pair", shorthand = scalar, parse = read_component::<Pair, Misshapen>)]
    Pair(Pair),
    #[component(name = "minecraft:blast", shorthand = scalar, parse = read_component::<Blast, Misshapen>)]
    Blast(Blast),
    #[component(name = "minecraft:maybe", shorthand = scalar, parse = read_component::<Maybe, Misshapen>)]
    Maybe(Maybe),
    Unknown(Value),
}

/// `{"value": n}`, `{}` or `n`: a one-member payload whose member is optional.
#[derive(Clone, Debug, PartialEq, bedrock_addon_core::schema::Schema)]
pub struct Maybe {
    pub value: Option<i32>,
}

/// One finding as the test compares it.
type Told = (String, String, Severity, Option<Span>);

/// `text` placed at offset 30 of a file, read as `T` of `C` under `rules`.
fn read<T, C>(text: &str, rules: ScalarRules) -> (Option<C>, Vec<Told>)
where
    T: bedrock_addon_core::schema::FromJson + bedrock_addon_json::Described + Into<C>,
    C: ShorthandRows,
{
    read_under::<T, C>(text, rules, None)
}

/// [`read`] under the slice's null rule `null`.
fn read_under<T, C>(
    text: &str,
    rules: ScalarRules,
    null: Option<NullRule>,
) -> (Option<C>, Vec<Told>)
where
    T: bedrock_addon_core::schema::FromJson + bedrock_addon_json::Described + Into<C>,
    C: ShorthandRows,
{
    let file = format!("{}{text}", " ".repeat(30));
    let slice = JsonSlice {
        text: &file[30..],
        offset: 30,
    };
    let mut cx = LoadContext::detached();
    cx.null_rule = null;
    // The slice's reading the rules and the null rule stand for.
    let null = match null {
        None => NullHandling::Own,
        Some(NullRule::Absent) => NullHandling::Absent,
        Some(_) => NullHandling::Rejected,
    };
    let failure = if rules.default_and_tell {
        MemberFailure::DefaultAndTell
    } else {
        MemberFailure::Refuse
    };
    cx.reading = Reading::OWN
        .with_scalars(rules.scalars)
        .with_beyond_width(rules.beyond_width)
        .with_null(null)
        .with_on_member_failure(failure);
    let mut found = Diagnostics::default();
    let value = read_component::<T, C>(slice, ConvertMode::Strict, &cx, &mut found);
    let told = found
        .iter()
        .map(|d| {
            (
                d.location.json_path.to_string(),
                d.code.id().to_owned(),
                d.severity,
                d.location.span,
            )
        })
        .collect();
    (value, told)
}

const STRICT: ScalarRules = ScalarRules::PLAIN.with_scalars(Scalars::Strict);

fn at(offset: u32, len: u32) -> Span {
    Span { offset, len }
}

fn told(path: &str, code: &str, severity: Severity, span: Option<Span>) -> Told {
    (path.to_owned(), code.to_owned(), severity, span)
}

#[test]
fn every_shorthand_row_has_one_of_the_shapes() {
    assert_eq!(
        Shorthands::SHORTHAND_PAYLOADS
            .iter()
            .map(|(key, shape)| (*key, shorthand_shape(shape)))
            .collect::<Vec<_>>(),
        [
            (
                "minecraft:damage",
                Some(ShorthandShape::OneField { key: "value" })
            ),
            ("minecraft:explode", Some(ShorthandShape::Untagged)),
            ("minecraft:friction", Some(ShorthandShape::Transparent)),
        ]
    );
}

#[test]
fn a_shorthand_row_of_a_payload_no_scalar_stands_for_is_misshapen() {
    assert!(misshapen_shorthand_rows::<Shorthands>().is_empty());
    assert_eq!(misshapen_shorthand_rows::<Misshapen>(), ["minecraft:pair"]);
}

#[test]
fn a_from_only_enum_has_no_shorthand_rows() {
    assert!(Plain::SHORTHAND_PAYLOADS.is_empty());
}

#[test]
fn a_bare_scalar_of_a_one_member_payload_is_that_member() {
    let damage = |n| Some(Shorthands::Damage(Damage { value: n }));
    assert_eq!(read::<Damage, Shorthands>("5", STRICT), (damage(5), vec![]));
    assert_eq!(
        read::<Damage, Shorthands>(" /* bare */ 7 // trailing", STRICT),
        (damage(7), vec![])
    );
}

#[test]
fn the_object_form_of_a_shorthand_payload_reads_as_without_the_shorthand() {
    let object = r#"{"value": 5, "x": 1}"#;
    let (value, told) = read::<Damage, Shorthands>(object, STRICT);
    assert_eq!(value, Some(Shorthands::Damage(Damage { value: 5 })));
    let (_, plain) = read::<Damage, Plain>(object, STRICT);
    assert_eq!(told, plain);
}

#[test]
fn what_is_told_of_the_member_of_a_bare_scalar_is_told_at_the_component() {
    // The scalar's span is the file's.
    assert_eq!(
        read::<Damage, Shorthands>(r#""5""#, ScalarRules::PLAIN),
        (
            Some(Shorthands::Damage(Damage { value: 5 })),
            vec![told(
                "",
                "core/invalid_type",
                Severity::Error,
                Some(at(30, 3))
            )]
        )
    );
    assert_eq!(
        read::<Damage, Shorthands>("true", STRICT),
        (
            None,
            vec![told(
                "",
                "core/invalid_type",
                Severity::Error,
                Some(at(30, 4))
            )]
        )
    );
}

/// The payload's read expects an object, and a bare scalar is no JSON object.
#[test]
fn without_the_shorthand_a_bare_scalar_is_no_struct() {
    assert_eq!(
        read::<Damage, Plain>("5", STRICT),
        (
            None,
            vec![told("", "core/syntax", Severity::Error, Some(at(30, 1)))]
        )
    );
}

#[test]
fn an_untagged_enum_reads_its_scalar_as_without_the_shorthand() {
    for text in ["true", "5", r#"{"resistance": 2}"#, r#""no""#, "null"] {
        let (value, told) = read::<Explode, Shorthands>(text, STRICT);
        let (plain_value, plain_told) = read::<Explode, Plain>(text, STRICT);
        assert_eq!(told, plain_told, "{text}");
        assert_eq!(
            value.map(|v| format!("{v:?}")),
            plain_value.map(|v| format!("{v:?}").replace("Plain", "Shorthands")),
            "{text}"
        );
    }
}

#[test]
fn a_transparent_newtype_reads_its_scalar_as_without_the_shorthand() {
    for text in ["0.5", r#""x""#] {
        let (value, told) = read::<Friction, Shorthands>(text, STRICT);
        let (plain_value, plain_told) = read::<Friction, Plain>(text, STRICT);
        assert_eq!(told, plain_told, "{text}");
        assert_eq!(value.is_some(), plain_value.is_some(), "{text}");
    }
}

/// `{"mode": …}`, or the mode bare: a one-member payload whose member is an untagged enum.
#[derive(Clone, Debug, PartialEq, bedrock_addon_core::schema::Schema)]
pub struct Blast {
    pub mode: Explode,
}

#[test]
fn a_bare_scalar_no_arm_of_the_member_takes_is_refused_at_the_component() {
    let (value, told) = read::<Blast, Misshapen>(r#""no""#, STRICT);
    assert_eq!(value, None);
    assert_eq!(
        told,
        [(
            String::new(),
            "core/invalid_type".to_owned(),
            Severity::Error,
            Some(at(30, 4))
        )],
        "a refusal is told at the component, spanning the scalar"
    );
}

#[test]
fn a_bare_scalar_an_arm_of_the_member_takes_is_that_arm() {
    assert_eq!(
        read::<Blast, Misshapen>("true", STRICT).0,
        Some(Misshapen::Blast(Blast {
            mode: Explode::Enabled(true)
        }))
    );
}

#[test]
fn under_rejected_a_bare_null_is_refused_as_the_member_s_null_is() {
    let rejected = Some(NullRule::Rejected);
    // The object form, for the parity: the typed read fails at the member's value.
    assert_eq!(
        read_under::<Damage, Shorthands>(r#"{"value": null}"#, STRICT, rejected),
        (
            None,
            vec![told(
                "value",
                "core/invalid_type",
                Severity::Error,
                Some(at(40, 4))
            )]
        )
    );
    // The bare `null`: the same, at the component and spanning the text.
    assert_eq!(
        read_under::<Damage, Shorthands>("null", STRICT, rejected),
        (
            None,
            vec![told(
                "",
                "core/invalid_type",
                Severity::Error,
                Some(at(30, 4))
            )]
        )
    );
}

#[test]
fn under_absent_a_bare_null_is_the_member_left_out() {
    let damage = |n| Some(Shorthands::Damage(Damage { value: n }));
    let absent = Some(NullRule::Absent);
    // The object form, for the parity.
    assert_eq!(
        read_under::<Damage, Shorthands>(r#"{"value": null}"#, STRICT, absent),
        (
            damage(0),
            vec![told(
                "value",
                "core/value_rewritten",
                Severity::Info,
                Some(at(40, 4))
            )]
        )
    );
    // The bare `null`: the same, at the component and spanning the text.
    assert_eq!(
        read_under::<Damage, Shorthands>("null", STRICT, absent),
        (
            damage(0),
            vec![told(
                "",
                "core/value_rewritten",
                Severity::Info,
                Some(at(30, 4))
            )]
        )
    );
}

#[test]
fn an_optional_single_member_reads_a_bare_scalar_as_its_value() {
    assert_eq!(
        read::<Maybe, Misshapen>("5", STRICT),
        (Some(Misshapen::Maybe(Maybe { value: Some(5) })), vec![])
    );
}

#[test]
fn an_optional_single_member_refuses_a_bare_null_under_rejected() {
    assert_eq!(
        read_under::<Maybe, Misshapen>("null", STRICT, Some(NullRule::Rejected)),
        (
            None,
            vec![told(
                "",
                "core/invalid_type",
                Severity::Error,
                Some(at(30, 4))
            )]
        )
    );
}

#[test]
fn an_optional_single_member_reads_a_bare_null_as_absent_under_absent() {
    assert_eq!(
        read_under::<Maybe, Misshapen>("null", STRICT, Some(NullRule::Absent)),
        (
            Some(Misshapen::Maybe(Maybe { value: None })),
            vec![told(
                "",
                "core/value_rewritten",
                Severity::Info,
                Some(at(30, 4))
            )]
        )
    );
}

#[test]
fn under_default_and_tell_a_wrong_typed_bare_scalar_keeps_the_component_with_its_default() {
    let rules = STRICT.with_default_and_tell(true);
    let (value, found) = read::<Damage, Shorthands>("true", rules);
    assert_eq!(value, Some(Shorthands::Damage(Damage { value: 0 })));
    // Told as the member's defaulted scalar is, at the component.
    assert_eq!(
        found,
        [told(
            "",
            "core/invalid_value",
            Severity::Info,
            Some(at(30, 4))
        )]
    );
}
