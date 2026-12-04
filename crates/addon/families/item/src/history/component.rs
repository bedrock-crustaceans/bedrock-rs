//! The components of the older item formats: the newest types where the shape did not change,
//! and the old shapes below.
use bedrock_addon_json::Object;
use std::any::TypeId;

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Diagnostic, Severity};
use bedrock_addon_core::document::CustomComponent;
use bedrock_addon_core::molang::{MolangFields, MolangVisitor};
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::UnknownRule;
use bedrock_addon_core::shared::{EventTrigger, IntRange};
use bedrock_addon_derive::Components;
use bedrock_addon_json::descriptor::Kind;
use bedrock_addon_json::{Described, Descriptor, descriptor_of};
use bedrock_addon_shared_shapes::{BlockDescriptor, ItemDescriptor};
use indexmap::IndexMap;

use crate::component::{
    AllowOffHand, BlockPlacer, BundleInteraction, CanDestroyInCreative, Compostable, Cooldown,
    Damage, DamageAbsorption, Digger, DisplayName, Durability, DurabilitySensor, Dyeable,
    Enchantable, EntityPlacer, FireResistant, Food, Fuel, Glint, HandEquipped, HoverTextColor,
    Icon, InteractButton, KineticWeapon, LiquidClipped, MaxStackSize, PiercingWeapon, Projectile,
    Rarity, Record, Repairable, Shooter, ShouldDespawn, StackedByData, StorageItem,
    StorageWeightLimit, StorageWeightModifier, SwingDuration, SwingSounds, Tags, Throwable,
    UseAnimation, UseModifiers, Wearable,
};
use crate::component::{
    ValueComponent, visit_block_descriptor, visit_item_descriptors, visit_optional_item_descriptor,
};
use bedrock_addon_core::schema::{ElementFailure, FromJson, Schema, read_each, read_list};
use bedrock_addon_json::Value;

/// One component of an older item format: a component of the newest format whose shape it
/// already had, an old shape, a custom component or a key the format does not bind.
#[derive(Clone, Debug, PartialEq, Components)]
#[component(from_only, custom = Custom, unknown = Unknown)]
#[allow(
    clippy::large_enum_variant,
    reason = "a component map holds few, and boxing every variant would cost each access"
)]
#[non_exhaustive]
#[allow(
    missing_docs,
    reason = "each variant holds the component type of its name"
)]
pub enum Component {
    AllowOffHand(AllowOffHand),
    BlockPlacer(BlockPlacer),
    BundleInteraction(BundleInteraction),
    CanDestroyInCreative(CanDestroyInCreative),
    Compostable(Compostable),
    Cooldown(Cooldown),
    Damage(Damage),
    DamageAbsorption(DamageAbsorption),
    Digger(Digger),
    DisplayName(DisplayName),
    Durability(Durability),
    DurabilitySensor(DurabilitySensor),
    Dyeable(Dyeable),
    Enchantable(Enchantable),
    EntityPlacer(EntityPlacer),
    FireResistant(FireResistant),
    Food(Food),
    Fuel(Fuel),
    Glint(Glint),
    HandEquipped(HandEquipped),
    HoverTextColor(HoverTextColor),
    Icon(Icon),
    InteractButton(InteractButton),
    KineticWeapon(KineticWeapon),
    LiquidClipped(LiquidClipped),
    MaxStackSize(MaxStackSize),
    PiercingWeapon(PiercingWeapon),
    Projectile(Projectile),
    Rarity(Rarity),
    Record(Record),
    Repairable(Repairable),
    Shooter(Shooter),
    ShouldDespawn(ShouldDespawn),
    StackedByData(StackedByData),
    StorageItem(StorageItem),
    StorageWeightLimit(StorageWeightLimit),
    StorageWeightModifier(StorageWeightModifier),
    SwingDuration(SwingDuration),
    SwingSounds(SwingSounds),
    Tags(Tags),
    Throwable(Throwable),
    UseAnimation(UseAnimation),
    UseModifiers(UseModifiers),
    Wearable(Wearable),
    // ---- old shapes ----
    Armor(Armor),
    Chargeable(Chargeable),
    OnUse(OnUse),
    OnUseOn(OnUseOn),
    RenderOffsets(RenderOffsets),
    Weapon(Weapon),
    UseDuration(UseDuration),
    LegacyFood(LegacyFoodComponent),
    LegacyDurability(LegacyDurability),
    LegacyRepairable(LegacyRepairable),
    LegacyDigger(LegacyDigger),
    LegacyIcon(LegacyIcon),
    LegacyStorageItem(LegacyStorageItem),
    CustomComponentList(CustomComponentList),
    CustomComponents(CustomComponents),
    Custom(CustomComponent),
    Unknown(Value),
}

/// `minecraft:armor` (up to 1.20.0): a marker vanilla's component binds no member of; the
/// 1.20.20 upgrade reads `protection` into `minecraft:wearable`.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Armor {
    /// The armour points (JSON `protection`).
    pub protection: Option<i32>,
    /// The armour texture (JSON `texture_type`); dropped by the upgrade.
    pub texture_type: Option<String>,
}

/// `minecraft:chargeable` (up to 1.20.40).
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Chargeable {
    /// The movement speed factor while charging (JSON `movement_modifier`).
    pub movement_modifier: Option<f32>,
    /// The trigger when charged (JSON `on_complete`).
    pub on_complete: Option<EventTrigger>,
}

/// `minecraft:on_use` (up to 1.20.30).
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct OnUse {
    /// The trigger (JSON `on_use`).
    pub on_use: Option<EventTrigger>,
}

/// `minecraft:on_use_on` (up to 1.20.30).
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct OnUseOn {
    /// The trigger (JSON `on_use_on`).
    pub on_use_on: Option<EventTrigger>,
}

/// `minecraft:render_offsets` (up to 1.20.30): hand → person → `{position, rotation, scale}`,
/// or a string vanilla reads and ignores; kept as written.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderOffsets {
    /// The value as written.
    pub value: Value,
}

/// Any JSON value, as written.
impl Described for RenderOffsets {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "bedrock_addon_family_item::history::RenderOffsets",
        type_id: TypeId::of::<Self>,
        kind: Kind::Value,
        ..Descriptor::EMPTY
    };
}

impl FromJson for RenderOffsets {
    fn from_json(node: &Node<'_>, read: &mut Read<'_>) -> Option<Self> {
        Value::from_json(node, read).map(|value| Self { value })
    }
}

/// `minecraft:weapon` (up to 1.20.30).
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct Weapon {
    /// The trigger on hurting an entity (JSON `on_hurt_entity`).
    pub on_hurt_entity: Option<EventTrigger>,
    /// The trigger on hitting an entity without hurting it (JSON `on_not_hurt_entity`).
    pub on_not_hurt_entity: Option<EventTrigger>,
    /// The trigger on hitting a block (JSON `on_hit_block`).
    pub on_hit_block: Option<EventTrigger>,
}

/// `minecraft:use_duration` (up to 1.20.40): seconds, `{"value": n}` or `n`.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct UseDuration {
    /// The use duration in seconds (JSON `value`).
    #[schema(default, min = 0.0)]
    pub value: f32,
}

impl ValueComponent for UseDuration {
    type Scalar = f32;
    fn from_scalar(value: f32) -> Self {
        Self { value }
    }
}

/// `minecraft:food` up to 1.20.20: an `on_consume` trigger, and (below 1.18.0) a named
/// `saturation_modifier`.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct LegacyFoodComponent {
    /// JSON `nutrition`.
    pub nutrition: Option<i32>,
    /// JSON `saturation_modifier`: a number, or a name below 1.18.0.
    pub saturation_modifier: Option<Value>,
    /// JSON `can_always_eat`.
    pub can_always_eat: Option<bool>,
    /// JSON `using_converts_to`.
    #[schema(molang_with = visit_optional_item_descriptor)]
    pub using_converts_to: Option<ItemDescriptor>,
    /// JSON `on_consume`.
    pub on_consume: Option<EventTrigger>,
}

/// `minecraft:durability` of 1.16.100: `max_damage` before the 1.18 rename.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct LegacyDurability {
    /// JSON `max_damage` (below 1.18.0).
    pub max_damage: Option<i32>,
    /// JSON `max_durability`.
    pub max_durability: Option<i32>,
    /// JSON `damage_chance`.
    pub damage_chance: Option<IntRange>,
}

/// `minecraft:repairable` of 1.16.100: `repair_items` may be a list of item names (removed by
/// the 1.18 fixer), as written.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct LegacyRepairable {
    /// JSON `repair_items`, as written.
    pub repair_items: Option<Value>,
}

/// `minecraft:digger` up to 1.20.40: `on_dig` triggers.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct LegacyDigger {
    /// JSON `destroy_speeds`.
    #[schema(default, omit_empty)]
    pub destroy_speeds: Vec<LegacyDestroySpeed>,
    /// JSON `use_efficiency`.
    pub use_efficiency: Option<bool>,
    /// JSON `on_dig`.
    pub on_dig: Option<EventTrigger>,
}

/// One entry of a [`LegacyDigger`].
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct LegacyDestroySpeed {
    /// JSON `block` (required).
    #[schema(molang_with = visit_block_descriptor)]
    pub block: BlockDescriptor,
    /// JSON `speed` (required).
    pub speed: i32,
    /// JSON `on_dig`.
    pub on_dig: Option<EventTrigger>,
}

/// `minecraft:icon` up to 1.20.50: one texture key, `{"texture": key}` or `key`.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct LegacyIcon {
    /// JSON `texture`.
    #[schema(default)]
    pub texture: String,
}

impl ValueComponent for LegacyIcon {
    type Scalar = String;
    fn from_scalar(texture: String) -> Self {
        Self { texture }
    }
}

/// `minecraft:storage_item` of 1.21.30–1.21.50: the weight members before the 1.21.60 split.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct LegacyStorageItem {
    /// JSON `max_slots`.
    #[schema(default = 64, max = 64)]
    pub max_slots: i32,
    /// JSON `allow_nested_storage_items`.
    #[schema(default = true)]
    pub allow_nested_storage_items: bool,
    /// JSON `banned_items`.
    #[schema(default, omit_empty, molang_with = visit_item_descriptors)]
    pub banned_items: Vec<ItemDescriptor>,
    /// JSON `allowed_items`.
    #[schema(default, omit_empty, molang_with = visit_item_descriptors)]
    pub allowed_items: Vec<ItemDescriptor>,
    /// JSON `max_weight_limit` (default 64).
    #[schema(default = 64, max = 64)]
    pub max_weight_limit: i32,
    /// JSON `weight_in_storage_item` (default 4).
    #[schema(default = 4, min = 0)]
    pub weight_in_storage_item: i32,
}

/// `minecraft:custom_components` of 1.20.80–1.21.50: a list of names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomComponentList {
    /// The names, in order.
    pub names: Vec<String>,
}

/// An array of names.
impl Described for CustomComponentList {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "bedrock_addon_family_item::history::CustomComponentList",
        type_id: TypeId::of::<Self>,
        kind: Kind::List(descriptor_of::<String>),
        ..Descriptor::EMPTY
    };
}

/// The list of names. An element that is no string but a number or a `null` is the name the typed reader
/// makes of it (`7` is `"7"`, `null` is `""`), told at the element as an information of the
/// crate's own (it is not known whether the game's non-strict reader coerces it or fails).
impl FromJson for CustomComponentList {
    fn from_json(node: &Node<'_>, read: &mut Read<'_>) -> Option<Self> {
        read_each(node, read, |element, read| {
            let value = element.value();
            if let Some(name) = value.as_str() {
                return Some(name.to_owned());
            }
            if !(value.is_number() || value.is_null()) {
                read.wrong_type(element);
                return None;
            }
            let mut finding = Diagnostic::of(&core_codes::INVALID_TYPE)
                .severity(Severity::Info)
                .at(element.path().clone());
            finding.location.span = element.span();
            read.push(finding);
            Some(if value.is_null() {
                String::new()
            } else {
                bedrock_addon_json::compact_text(value).unwrap_or_default()
            })
        })
        .map(|names| Self { names })
    }
}

/// `minecraft:custom_components` of 1.21.60–1.26.0: `[name]` or `[{name, data}]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomComponents {
    /// The entries, in order.
    pub components: Vec<CustomComponentEntry>,
}

/// One entry of [`CustomComponents`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomComponentEntry {
    /// The name, `ns:name`.
    pub name: String,
    /// The parameters (`{}` when written as a name).
    pub data: Value,
}

/// An array whose elements are a name or `{name, data}`, which the descriptor does not say.
impl Described for CustomComponents {
    const DESCRIPTOR: &'static Descriptor = &Descriptor {
        name: "bedrock_addon_family_item::history::CustomComponents",
        type_id: TypeId::of::<Self>,
        ..Descriptor::EMPTY
    };
}

/// A list of entries, each a name or `{name, data}`; one that is neither is a type error that
/// refuses the item, and the others are read.
impl FromJson for CustomComponents {
    fn from_json(node: &Node<'_>, read: &mut Read<'_>) -> Option<Self> {
        read_list(node, read, ElementFailure::Drop, |entry, read| {
            let read_entry = CustomComponentEntry::read(entry, read);
            if read_entry.is_none() {
                let mut finding =
                    Diagnostic::of(&core_codes::INVALID_TYPE).at(entry.path().clone());
                finding.location.span = entry.span();
                read.push(finding);
            }
            read_entry
        })
        .map(|components| Self { components })
    }
}

impl CustomComponentEntry {
    /// An entry written as its name, or as `{name, data}`; any other member of the object has
    /// no place in it, and is told where it is (a member the schema does not know).
    fn read(node: &Node<'_>, read: &mut Read<'_>) -> Option<Self> {
        let empty = || Value::from(Object::new());
        if let Some(name) = node.value().as_str() {
            return Some(Self {
                name: name.to_owned(),
                data: empty(),
            });
        }
        if !node.value().is_object() {
            return None;
        }
        let members = read.object(node)?;
        let name = members.get("name")?.value().as_str()?.to_owned();
        let data = members
            .get("data")
            .map_or_else(empty, |data| data.value().clone());
        for (key, member) in members.iter() {
            if !["name", "data"].contains(&key) {
                read.unknown_member(&member, UnknownRule::NotKept);
            }
        }
        Some(Self { name, data })
    }
}

impl CustomComponents {
    /// The list as JSON: `[{"name", "data"}]`.
    pub(crate) fn to_value(&self) -> Value {
        let mut array = Vec::new();
        for entry in &self.components {
            let mut object = Object::new();
            object.insert("name", Value::from(entry.name.as_str()));
            object.insert("data", entry.data.clone());
            array.push(Value::from(object));
        }
        Value::from(array)
    }
}

impl MolangFields for Component {
    fn visit_molang(&mut self, visitor: &mut MolangVisitor<'_>) {
        match self {
            Self::BlockPlacer(c) => c.visit_molang(visitor),
            Self::Digger(c) => c.visit_molang(visitor),
            Self::EntityPlacer(c) => c.visit_molang(visitor),
            Self::Food(c) => c.visit_molang(visitor),
            Self::Repairable(c) => c.visit_molang(visitor),
            Self::Shooter(c) => c.visit_molang(visitor),
            Self::StorageItem(c) => c.visit_molang(visitor),
            Self::LegacyFood(c) => c.visit_molang(visitor),
            Self::LegacyDigger(c) => c.visit_molang(visitor),
            Self::LegacyStorageItem(c) => c.visit_molang(visitor),
            _ => {}
        }
    }
}

/// The components of an older format by key, in file order.
pub type Components = IndexMap<String, Component>;
