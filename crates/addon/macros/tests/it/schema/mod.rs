//! `#[derive(Schema)]`: what the derive emits (the descriptor's rows, `check` under the slice's
//! rule, the Molang walk, the trigger members, `Default`, the getters, a string enum's names, the
//! read) and the JSON names it uses. This module holds the toys and helpers several subjects
//! share.

mod bound_codes;
mod bounds;
mod descriptor;
mod enum_codes;
mod generics;
mod getters;
mod map_unknowns;
mod molang;
mod read;
mod string_enums;
mod tree_wording;
mod triggers;
mod untagged;
mod validate;
mod walk;

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::molang::{Molang, MolangFieldSpec};
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{Bounded, End, FromJson, Schema, SchemaCx, TreeWording};
use bedrock_addon_core::shared::EventTrigger;
use bedrock_addon_core::shared::IntRange;
use bedrock_addon_core::versioning::{MemberFailure, Reading};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::descriptor::{Described, Field};
use bedrock_addon_json::{Descriptor, EncodeError, ToJson, Writer};
use indexmap::IndexMap;

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Boss {
    #[schema(default = 55)]
    pub hud_range: i32,
    #[schema(default = true)]
    pub should_darken_sky: bool,
    #[schema(default = 2.0, min = 0.0)]
    pub radius: f32,
    pub on_x: Option<EventTrigger>,
    pub cond: Option<Molang>,
    pub color: Color,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Schema)]
#[schema(rename_all = "snake_case")]
#[repr(u8)]
pub enum EquipmentSlot {
    Head,
    Chest,
    Legs,
    Feet,
    MainHand,
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct BreakDoor {
    #[schema(fallback = 0)]
    pub priority: Option<i32>,
    pub control_flags: Option<Vec<String>>,
    #[schema(fallback = 1.0, min = 0.0)]
    pub speed: Option<f32>,
    pub slot: Option<EquipmentSlot>,
}

#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(transparent)]
pub struct Friction(#[schema(default = 0.4, min = 0.0, max = 0.9)] pub f32);

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Inner {
    #[schema(default = 0, max = 9)]
    pub x: i32,
    pub on_y: Option<EventTrigger>,
    #[schema(foreign_event)]
    pub on_spawn: Option<EventTrigger>,
}

#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Outer {
    pub list: Vec<Inner>,
    pub by_name: IndexMap<String, Inner>,
    pub events: Option<Vec<EventTrigger>>,
    #[schema(flatten)]
    pub shared: Inner,
}

/// The fields of `T` a document can carry, in declaration order: its `skip` fields left out.
fn rows<T: Described>() -> Vec<&'static Field> {
    T::DESCRIPTOR
        .fields()
        .iter()
        .filter(|field| !(field.skip_read && field.skip_write))
        .collect()
}

fn check<T: Schema>(value: &mut T, failure: MemberFailure) -> (Diagnostics, bool) {
    let mut out = Diagnostics::default();
    let reading = Reading::DOCUMENT.with_on_member_failure(failure);
    let failed = {
        let mut cx = SchemaCx::new(reading, JsonPath::new(), &mut out);
        value.check(&mut cx);
        cx.failed()
    };
    (out, failed)
}

/// The findings of `value`'s check under `failure`, with the game's range text.
fn check_worded<T: Schema>(value: &mut T, failure: MemberFailure) -> (Diagnostics, bool) {
    let mut out = Diagnostics::default();
    let reading = Reading::DOCUMENT.with_on_member_failure(failure);
    let failed = {
        let mut cx = SchemaCx::new(reading, JsonPath::new(), &mut out).with_range_text(true);
        value.check(&mut cx);
        cx.failed()
    };
    (out, failed)
}

fn paths(out: &Diagnostics) -> Vec<(String, Severity)> {
    out.iter()
        .map(|d| (d.location.json_path.to_string(), d.severity))
        .collect()
}

/// The JSON paths of the findings in `out`, in order.
fn at(out: &Diagnostics) -> Vec<String> {
    out.iter()
        .map(|d| d.location.json_path.to_string())
        .collect()
}

fn boss() -> Boss {
    Boss {
        hud_range: 55,
        should_darken_sky: true,
        radius: 2.0,
        on_x: Some(EventTrigger::new("x")),
        cond: Some(Molang::Const(1.0)),
        color: Color { r: 1, g: 2, b: 3 },
    }
}

/// An [`Inner`] with `x`, no trigger set.
fn inner(x: i32) -> Inner {
    Inner {
        x,
        on_y: None,
        on_spawn: None,
    }
}

const TAGS: MolangFieldSpec = MolangFieldSpec::DEFAULT.tags();

/// An integer that keeps whether it was written as a real (`2.0`): a wrapper a bound sees
/// through.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counted(pub i32, pub bool);

impl Bounded for Counted {
    type Number = i32;

    fn numbers(&self) -> impl IntoIterator<Item = (End, i32)> {
        [(End::Only, self.0)]
    }
}

impl FromJson for Counted {
    fn from_json(node: &Node<'_>, read: &mut Read<'_>) -> Option<Self> {
        i32::from_json(node, read).map(|n| Counted(n, false))
    }
}

/// Written as its number.
impl ToJson for Counted {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.i64(self.0.into())
    }
}

/// A leaf: it reads and writes itself.
impl Described for Counted {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "Counted",
        type_id: std::any::TypeId::of::<Self>,
        ..Descriptor::EMPTY
    };
}

bedrock_addon_core::impl_schema_leaf!(Counted);
bedrock_addon_core::impl_no_molang!(Counted);

/// What the game's older schema tree bounds: a wrapped integer, a range, a list.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct TreeBounds {
    #[schema(min = 1)]
    pub count: Counted,
    #[schema(min = 0, max = 4)]
    pub span: Option<IntRange>,
    #[schema(min_len = 1, max_len = 2)]
    pub items: Option<Vec<i32>>,
    #[schema(min = 1)]
    pub steps: Option<Vec<Counted>>,
    #[schema(min = 0.0, max = 1.0)]
    pub chance: Option<f32>,
}

fn tree_bounds() -> TreeBounds {
    TreeBounds {
        count: Counted(1, false),
        span: Some(IntRange::new(0, 4, schema_range_form())),
        items: Some(vec![1]),
        steps: Some(vec![Counted(1, false)]),
        chance: Some(0.5),
    }
}

fn schema_range_form() -> bedrock_addon_core::shared::RangeForm {
    bedrock_addon_core::shared::RangeForm::MinMax
}

// The family's own lines for the two ends of a range.
static TEST_RANGE_MIN: bedrock_addon_core::diagnostic::CodeDef<3> =
    bedrock_addon_core::diagnostic::CodeDef::new(
        "test/range_min",
        bedrock_addon_core::diagnostic::Kind::InvalidValue,
        bedrock_addon_core::diagnostic::Class::Error,
        "range_min {} is outside [{}, {}]",
    );
static TEST_RANGE_MAX: bedrock_addon_core::diagnostic::CodeDef<3> =
    bedrock_addon_core::diagnostic::CodeDef::new(
        "test/range_max",
        bedrock_addon_core::diagnostic::Kind::InvalidValue,
        bedrock_addon_core::diagnostic::Class::Error,
        "range_max {} is outside [{}, {}]",
    );

const TREE_WORDING: TreeWording = TreeWording {
    range_min: &TEST_RANGE_MIN,
    range_max: &TEST_RANGE_MAX,
};
