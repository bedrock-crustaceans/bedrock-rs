//! Expansion tests for the writer a component enum gets: its `ToJson` impl, which writes each
//! typed variant through its payload's `ToJson` (or the enum's `write_with` function), the
//! custom one as its parameters, the unknown and dynamic ones as written.

use std::convert::Infallible;

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::CustomComponent;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    ComponentTable, ConvertMode, Family, Loaded, NoStable, UpgradeCx, VersionChain, write_payload,
};
use bedrock_addon_derive::{Components, Json};
use bedrock_addon_json::{EncodeError, JsonSlice, Value, WriteStyle};
use bedrock_addon_json::{JsonPath, ToJson, Unrepresentable, Writing, to_text_with};

/// What the derived writer writes of `value`, on one line.
fn new<T: ToJson + ?Sized>(value: &T) -> Result<String, EncodeError> {
    to_text_with(value, WriteStyle::COMPACT, Writing::REAL)
}

/// A toy family with a typed, a custom, an unknown and a dynamic variant.
macro_rules! toy_family {
    ($family:ident, $history:ident, $component:ident) => {
        struct $family;

        enum $history {}

        impl VersionChain<$family> for $history {
            const VERSIONS: &'static [FormatVersion] = &[];

            fn parse(
                _: JsonSlice<'_>,
                _: FormatVersion,
                _: &LoadContext,
                _: &mut Diagnostics,
            ) -> Option<Self> {
                None
            }

            fn upgrade_to_end(self, _: &mut UpgradeCx<'_>) -> Loaded<$family> {
                match self {}
            }
        }

        impl Family for $family {
            const NAME: &'static str = stringify!($family);
            const PAYLOAD_KEY: &'static str = "minecraft:toy";
            const FLOOR: FormatVersion = FormatVersion::new(1, 16, 0);
            type Latest = NoStable;
            type Beta = Infallible;
            type Component = $component;
            type History = $history;

            fn components() -> &'static ComponentTable<Self> {
                $component::TABLE
            }
        }
    };
}

fn parse_any<C>(
    _: JsonSlice<'_>,
    _: ConvertMode,
    _: &LoadContext,
    _: &mut Diagnostics,
) -> Option<C> {
    None
}

/// `minecraft:friction`: a bare number.
#[derive(Clone, Debug, PartialEq, Json)]
#[schema(transparent)]
pub struct Friction(pub f32);

/// `minecraft:climate`: an object of an optional member.
#[derive(Clone, Debug, PartialEq, Json)]
pub struct Climate {
    pub downfall: Option<f32>,
    pub scale: f32,
}

toy_family!(Toy, ToyHistory, ToyComponent);

#[derive(Clone, Debug, PartialEq, Components)]
#[component(family = Toy, custom = Custom, unknown = Unknown, dynamic = Dynamic)]
pub enum ToyComponent {
    #[component(name = "minecraft:friction", parse = parse_any::<ToyComponent>)]
    Friction(Friction),
    #[component(name = "minecraft:climate", parse = parse_any::<ToyComponent>)]
    Climate(Climate),
    Custom(CustomComponent),
    Unknown(Value),
    #[component(name = "minecraft:health", parse = parse_any::<ToyComponent>)]
    Dynamic(Value),
}

#[test]
fn a_component_writes_each_variant_by_its_role() -> Result<(), EncodeError> {
    let custom = CustomComponent {
        name: "toy:custom".to_owned(),
        parameters: Value::from(7),
        from_v1_list: false,
    };
    let cases = [
        (ToyComponent::Friction(Friction(0.1)), "0.1"),
        (
            ToyComponent::Climate(Climate {
                downfall: None,
                scale: 1.0,
            }),
            r#"{"scale":1.0}"#,
        ),
        (ToyComponent::Custom(custom), "7"),
        (ToyComponent::Unknown(Value::from("u")), r#""u""#),
        (ToyComponent::Dynamic(Value::from(3)), "3"),
    ];
    for (component, text) in &cases {
        assert_eq!(new(component)?, *text, "{component:?}");
    }
    Ok(())
}

#[test]
fn a_component_refused_is_refused_at_its_path() {
    let map = [(
        "minecraft:friction",
        ToyComponent::Friction(Friction(f32::NAN)),
    )]
    .into_iter()
    .collect::<indexmap::IndexMap<_, _>>();
    let Err(EncodeError::NotRepresentable { at, what }) = new(&map) else {
        panic!("written");
    };
    assert_eq!(
        (at, what),
        (
            JsonPath::of_keys(["minecraft:friction"]),
            Unrepresentable::NaN
        )
    );
}

/// A writer that marks what it wrote, standing in for biome's null-stripping `written`.
fn written<T: bedrock_addon_json::ToJson>(component: &T) -> Result<Value, EncodeError> {
    let json = write_payload(component)?;
    Ok(Value::from(format!("written {json:?}").as_str()))
}

/// A writer that refuses, at a path of its own.
fn refusing<T: bedrock_addon_json::ToJson>(_: &T) -> Result<Value, EncodeError> {
    Err(EncodeError::NotRepresentable {
        at: JsonPath::of_keys(["inside"]),
        what: Unrepresentable::Unsupported,
    })
}

/// `minecraft:weather`: the biome toy's component.
#[derive(Clone, Debug, PartialEq, Json)]
pub struct Weather {
    pub downfall: Option<f32>,
}

/// `minecraft:rain`: the refusing toy's component.
#[derive(Clone, Debug, PartialEq, Json)]
pub struct Rain {
    pub amount: f32,
}

toy_family!(ToyBiome, ToyBiomeHistory, BiomeComponent);

#[derive(Clone, Debug, PartialEq, Components)]
#[component(family = ToyBiome, unknown = Unknown, write_with = written)]
pub enum BiomeComponent {
    #[component(name = "minecraft:weather", parse = parse_any::<BiomeComponent>)]
    Weather(Weather),
    Unknown(Value),
}

#[test]
fn write_with_writes_every_typed_variant_through_its_function() -> Result<(), EncodeError> {
    let weather = Weather {
        downfall: Some(0.5),
    };
    let component = BiomeComponent::Weather(weather.clone());
    assert_eq!(new(&component)?, new(&written(&weather)?)?);
    assert_eq!(new(&BiomeComponent::Unknown(Value::from(1)))?, "1");
    Ok(())
}

toy_family!(ToyRefusing, ToyRefusingHistory, RefusingComponent);

#[derive(Clone, Debug, PartialEq, Components)]
#[component(family = ToyRefusing, unknown = Unknown, write_with = refusing)]
pub enum RefusingComponent {
    #[component(name = "minecraft:rain", parse = parse_any::<RefusingComponent>)]
    Rain(Rain),
    Unknown(Value),
}

#[test]
fn a_write_with_refusal_is_put_below_the_components_path() {
    let component = RefusingComponent::Rain(Rain { amount: 0.0 });
    let map = [("minecraft:rain", component)]
        .into_iter()
        .collect::<indexmap::IndexMap<_, _>>();
    let Err(EncodeError::NotRepresentable { at, what }) = new(&map) else {
        panic!("written");
    };
    assert_eq!(
        (at.to_string(), what),
        (
            "minecraft:rain/inside".to_owned(),
            Unrepresentable::Unsupported
        )
    );
}

#[test]
fn a_write_with_refusal_in_an_array_is_put_at_the_element() {
    let list = vec![
        RefusingComponent::Unknown(Value::from(1)),
        RefusingComponent::Rain(Rain { amount: 0.0 }),
    ];
    let Err(EncodeError::NotRepresentable { at, .. }) = new(&list) else {
        panic!("written");
    };
    assert_eq!(at.to_string(), "1/inside");
}
