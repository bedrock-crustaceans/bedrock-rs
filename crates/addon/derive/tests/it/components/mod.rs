//! `#[derive(Components)]` on toy families. This module holds the toy family the conversion, map
//! and table tests share; the modules below it hold the rest by subject.

mod conversions;
mod map;
mod molang;
pub mod schema_keys;
pub mod shorthand;
mod table;
pub mod write;

use std::convert::Infallible;

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::CustomComponent;
use bedrock_addon_core::load::{Experiment, LoadContext, LoadRequirement};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    ComponentMeta, ComponentTable, ConvertMode, Family, Loaded, NoStable, UpgradeCx, VersionChain,
};
use bedrock_addon_derive::Components;
use bedrock_addon_json::{JsonSlice, Value};

/// A load requirement to put in `requires`.
const REQUIREMENT: LoadRequirement =
    LoadRequirement::Experiment(Experiment::UpcomingCreatorFeatures);

/// The toy family the component enum belongs to.
struct Toy;

/// The toy family's chain: uninhabited, the tests never load a document.
enum ToyHistory {}

impl VersionChain<Toy> for ToyHistory {
    const VERSIONS: &'static [FormatVersion] = &[];

    fn parse(
        _payload: JsonSlice<'_>,
        _v: FormatVersion,
        _cx: &LoadContext,
        _d: &mut Diagnostics,
    ) -> Option<Self> {
        None
    }

    fn upgrade_to_end(self, _cx: &mut UpgradeCx<'_>) -> Loaded<Toy> {
        match self {}
    }
}

impl Family for Toy {
    const NAME: &'static str = "toy";
    const PAYLOAD_KEY: &'static str = "minecraft:toy";
    const FLOOR: FormatVersion = version(1, 16, 0);
    type Latest = NoStable;
    type Beta = Infallible;
    type Component = ToyComponent;
    type History = ToyHistory;

    fn components() -> &'static ComponentTable<Self> {
        ToyComponent::TABLE
    }
}

/// `minecraft:friction`.
#[derive(Clone, Debug, PartialEq, bedrock_addon_derive::Json)]
struct Friction(f32);

/// `minecraft:light_emission`.
#[derive(Clone, Debug, PartialEq, bedrock_addon_derive::Json)]
struct LightEmission(u8);

/// `minecraft:glint`.
#[derive(Clone, Debug, PartialEq, bedrock_addon_derive::Json)]
struct Glint(bool);

/// `minecraft:display_name`.
#[derive(Clone, Debug, PartialEq, bedrock_addon_derive::Json)]
struct DisplayName(String);

/// The toy family's component enum. Variants are deliberately out of name order.
#[derive(Components, Clone, Debug, PartialEq)]
#[component(family = Toy, custom = Custom, unknown = Unknown, dynamic = Dynamic)]
enum ToyComponent {
    #[component(name = "minecraft:light_emission", parse = parse_light_emission)]
    LightEmission(LightEmission),
    #[component(
        name = "minecraft:glint",
        released = "1.20.20",
        deprecated_since = "1.26.0",
        deprecated_message = "minecraft:glint is gone in format versions 1.26.0 and above",
        supersedes = "minecraft:foil",
        requires = [REQUIREMENT],
        area = Vanilla,
        fields = [
            { name = "", since_engine = "1.20.20" },
            { name = "value.shimmer", since_engine = "1.21.10" },
        ],
        parse = parse_glint,
    )]
    Glint(Glint),
    #[component(name = "minecraft:friction", released = "1.19.20", parse = parse_friction)]
    Friction(Friction),
    #[component(name = "minecraft:display_name", area = Internal, parse = parse_display_name)]
    DisplayName(DisplayName),
    Custom(CustomComponent),
    Unknown(Value),
    #[component(name = "minecraft:health", released = "1.8.0", parse = keep_json)]
    #[component(name = "minecraft:ageable", parse = keep_json)]
    Dynamic(Value),
}

const fn version(major: u16, minor: u16, patch: u16) -> FormatVersion {
    FormatVersion {
        major,
        minor,
        patch,
    }
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "the signature is the function type of `ComponentMeta::parse`"
)]
fn parse_friction(
    _: JsonSlice<'_>,
    _: ConvertMode,
    _: &LoadContext,
    _: &mut Diagnostics,
) -> Option<ToyComponent> {
    Some(Friction(0.4).into())
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "the signature is the function type of `ComponentMeta::parse`"
)]
fn parse_light_emission(
    _: JsonSlice<'_>,
    _: ConvertMode,
    _: &LoadContext,
    _: &mut Diagnostics,
) -> Option<ToyComponent> {
    Some(LightEmission(15).into())
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "the signature is the function type of `ComponentMeta::parse`"
)]
fn parse_glint(
    _: JsonSlice<'_>,
    _: ConvertMode,
    _: &LoadContext,
    _: &mut Diagnostics,
) -> Option<ToyComponent> {
    Some(Glint(true).into())
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "the signature is the function type of `ComponentMeta::parse`"
)]
fn parse_display_name(
    _: JsonSlice<'_>,
    _: ConvertMode,
    _: &LoadContext,
    _: &mut Diagnostics,
) -> Option<ToyComponent> {
    Some(DisplayName(String::from("toy")).into())
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "the signature is the function type of `ComponentMeta::parse`"
)]
fn keep_json(
    _: JsonSlice<'_>,
    _: ConvertMode,
    _: &LoadContext,
    _: &mut Diagnostics,
) -> Option<ToyComponent> {
    Some(ToyComponent::Dynamic(Value::from(0)))
}

/// The function type of `ComponentMeta::parse` for the toy family.
type ParseFn =
    fn(JsonSlice<'_>, ConvertMode, &LoadContext, &mut Diagnostics) -> Option<ToyComponent>;

/// The table row of `name`, found by binary search.
fn meta(name: &str) -> &'static ComponentMeta<Toy> {
    let table = Toy::components().0;
    let index = table
        .binary_search_by(|meta| meta.name.cmp(name))
        .unwrap_or_else(|_| panic!("`{name}` is not in the table"));
    &table[index]
}

/// A custom component the game does not know, as a pack writes it.
fn custom_glow() -> CustomComponent {
    CustomComponent {
        name: String::from("demo:glow"),
        parameters: Value::from(1),
        from_v1_list: false,
    }
}
