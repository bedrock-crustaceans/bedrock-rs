//! `#[component(molang)]`: the Molang walk of a component enum forwards to the variants that
//! carry the flag, and only to them.

use std::convert::Infallible;

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::document::ComponentMap;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::molang::{
    Molang, MolangFieldSpec, MolangFields, MolangVisitor, visit_fields,
};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    ComponentTable, ConvertMode, Family, Loaded, NoStable, UpgradeCx, VersionChain,
};
use bedrock_addon_json::{JsonPath, JsonSlice, Value};
use bedrock_addon_macros::Components;

use super::{Friction, ToyComponent};

/// A family whose components hold Molang fields (`#[component(molang)]`).
struct Lit;

/// `Lit`'s chain: uninhabited.
enum LitHistory {}

impl VersionChain<Lit> for LitHistory {
    const VERSIONS: &'static [FormatVersion] = &[];

    fn parse(
        _payload: JsonSlice<'_>,
        _v: FormatVersion,
        _cx: &LoadContext,
        _d: &mut Diagnostics,
    ) -> Option<Self> {
        None
    }

    fn upgrade_to_end(self, _cx: &mut UpgradeCx<'_>) -> Loaded<Lit> {
        match self {}
    }
}

impl Family for Lit {
    const NAME: &'static str = "lit";
    const PAYLOAD_KEY: &'static str = "minecraft:lit";
    const FLOOR: FormatVersion = FormatVersion::new(1, 16, 0);
    type Latest = NoStable;
    type Beta = Infallible;
    type Component = LitComponent;
    type History = LitHistory;

    fn components() -> &'static ComponentTable<Self> {
        LitComponent::TABLE
    }
}

/// `minecraft:condition`: one Molang field.
#[derive(Clone, Debug, PartialEq, bedrock_addon_macros::Json)]
struct Condition(Option<Molang>);

impl MolangFields for Condition {
    fn visit_molang(&mut self, visitor: &mut MolangVisitor<'_>) {
        visitor.field("value", &MolangFieldSpec::DEFAULT, &mut self.0);
    }
}

/// `minecraft:dim`: no Molang.
#[derive(Clone, Debug, PartialEq, bedrock_addon_macros::Json)]
struct Dim(u8);

/// `Lit`'s component enum: one flagged variant, one without Molang.
#[derive(Components, Clone, Debug, PartialEq)]
#[component(family = Lit, unknown = Unknown)]
enum LitComponent {
    #[component(name = "minecraft:condition", molang, parse = parse_nothing)]
    Condition(Condition),
    #[component(name = "minecraft:dim", parse = parse_nothing)]
    Dim(Dim),
    Unknown(Value),
}

fn parse_nothing(
    _: JsonSlice<'_>,
    _: ConvertMode,
    _: &LoadContext,
    _: &mut Diagnostics,
) -> Option<LitComponent> {
    None
}

/// The paths the Molang walk reaches below `components`.
fn molang_paths<T: MolangFields>(value: &mut T) -> Vec<String> {
    let mut base = JsonPath::new();
    base.push("components");
    let mut paths = Vec::new();
    visit_fields(value, &base, |field| paths.push(field.path.to_string()));
    paths
}

/// A condition component holding a constant.
fn condition() -> LitComponent {
    LitComponent::Condition(Condition(Some(Molang::Const(1.0))))
}

#[test]
fn the_molang_walk_forwards_to_a_flagged_variant() {
    assert_eq!(molang_paths(&mut condition()), ["components/value"]);
}

#[test]
fn the_molang_walk_skips_a_variant_without_the_flag() {
    assert!(molang_paths(&mut LitComponent::Dim(Dim(2))).is_empty());
    // An enum without flagged variants walks nothing.
    let mut toy = ToyComponent::Friction(Friction(0.4));
    assert!(molang_paths(&mut toy).is_empty());
}

#[test]
fn the_molang_walk_of_a_component_map_reaches_each_component_below_its_key() {
    let mut map: ComponentMap<LitComponent> = [condition(), LitComponent::Dim(Dim(2))]
        .into_iter()
        .collect();
    assert_eq!(
        molang_paths(&mut map),
        ["components/minecraft:condition/value"]
    );
}

#[test]
fn the_molang_flag_adds_no_table_row() {
    let table = Lit::components();
    assert_eq!(table.0.len(), 2);
    assert!(std::ptr::fn_addr_eq(
        table.get("minecraft:condition").unwrap().parse,
        parse_nothing as fn(_, _, _, _) -> _
    ));
}
