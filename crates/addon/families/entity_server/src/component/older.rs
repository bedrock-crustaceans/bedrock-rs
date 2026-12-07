//! Components as older format versions define them, where the shape differs from the newest:
//! the version chain reads an older document's component with these, then converts it with
//! `From` into the newest type.
//!
//! - [`ApplyKnockbackRulesV1_8_0`]: `apply_knockback_rules` from 1.8.0 to 1.26.20, whose
//!   presets lack the 1.26.30 members.
//! - [`PushableByEntityV1_26_20`]: `pushable_by_entity` in 1.26.20, without members.
//! - [`PushableByEntityV1_26_30`]: `pushable_by_entity` in 1.26.30, whose presets lack
//!   `require_collision_overlap`.
//! - [`TrailV1_26_60`]: `trail` until 1.26.70, which reshapes its members. The document read
//!   reads the trail of every older document with it ([`parse_trail`], the component's row).
//!
//! A member a newer version added is unknown to the older shape: written in an older document,
//! it is kept among the document's unknown members and reported as `UnrecognizedField`.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Diagnostics, Severity};
use bedrock_addon_core::id::BlockId;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::shared::Filter;
use bedrock_addon_core::version::{FormatVersion, known};
use bedrock_addon_core::versioning::ConvertMode;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::JsonSlice;
use bedrock_addon_json::Object;
use bedrock_addon_shared_shapes::BlockDescriptor;

use super::EntityComponent;
use super::movement::{Trail, TrailPlacementChecks, TrailPlacementCondition, TrailShape};
use super::parse::{ComponentCheck, Typed, parse_typed, read};
use super::push::{
    ApplyKnockbackRules, ExtraKnockbackApproach, KnockbackMode, KnockbackPreset, PushMode,
    PushPreset, PushableByEntity,
};
use super::value::{descriptor_tags, tell_partial_vector};
use crate::goal::Vec3;

/// `minecraft:apply_knockback_rules` from 1.8.0 to 1.26.20.
#[doc(alias = "minecraft:apply_knockback_rules")]
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct ApplyKnockbackRulesV1_8_0 {
    /// `presets`: the presets, in order.
    #[schema(default)]
    pub presets: Vec<KnockbackPresetV1_8_0>,
}

/// One preset of [`ApplyKnockbackRulesV1_8_0`].
// The shape follows the game's 1.21.80 `minecraft_apply_knockback_rules_instance.json`.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct KnockbackPresetV1_8_0 {
    /// `filter`: which targets the preset applies to; absent means all.
    pub filter: Option<Filter>,
    /// `horizontal_power`: default 1.
    #[schema(default = 1.0_f32)]
    pub horizontal_power: f32,
    /// `vertical_power`: default 0.4.
    #[schema(default = 0.4_f32)]
    pub vertical_power: f32,
    /// `vertical_velocity_cap`: default 0.4.
    #[schema(default = 0.4_f32)]
    pub vertical_velocity_cap: f32,
    /// `check_if_target_is_immersed_in_water`: default `false`.
    #[schema(default = false)]
    pub check_if_target_is_immersed_in_water: bool,
}

impl ApplyKnockbackRulesV1_8_0 {
    /// Reads the component from its slice in `mode` (the parse the older versions' tables
    /// use) for a file loaded in `cx`; findings relative to the component.
    #[doc(hidden)]
    pub fn read(
        slice: JsonSlice<'_>,
        mode: ConvertMode,
        cx: &LoadContext,
        d: &mut Diagnostics,
    ) -> Option<Self> {
        read::<Self>(slice, mode, cx, d)
    }
}

impl Typed for ApplyKnockbackRulesV1_8_0 {
    fn check(&mut self, cx: &mut ComponentCheck<'_>) {
        // No minimum on `presets` here: vanilla's floor bind has no container constraint.
        let at = JsonPath::new().child("presets");
        for (i, preset) in self.presets.iter().enumerate() {
            if let Some(filter) = &preset.filter {
                cx.extend(filter.check(&at.index(i).child("filter"), cx.unknown()));
            }
        }
    }
}

/// The 1.26.30 upgrade: every preset keeps its members and gets the new ones at the values that
/// preserve the old behaviour (`reapply_default`, `relative_horizontal`, no damage scaling,
/// the default slowdown).
// `apply_knockback_rules` has no custom upgrade hook; the struct defaults apply.
impl From<ApplyKnockbackRulesV1_8_0> for ApplyKnockbackRules {
    fn from(old: ApplyKnockbackRulesV1_8_0) -> Self {
        Self {
            presets: old
                .presets
                .into_iter()
                .map(|p| KnockbackPreset {
                    filter: p.filter,
                    horizontal_power: p.horizontal_power,
                    vertical_power: p.vertical_power,
                    vertical_velocity_cap: p.vertical_velocity_cap,
                    check_if_target_is_immersed_in_water: p.check_if_target_is_immersed_in_water,
                    extra_knockback_approach: ExtraKnockbackApproach::ReapplyDefault,
                    knockback_mode: KnockbackMode::RelativeHorizontal,
                    scale_with_damage: false,
                    slowdown_scale: 0.5,
                })
                .collect(),
        }
    }
}

/// `minecraft:pushable_by_entity` in 1.26.20: other entities push this one; no members.
#[doc(alias = "minecraft:pushable_by_entity")]
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct PushableByEntityV1_26_20 {}

impl PushableByEntityV1_26_20 {
    /// Reads the component from its slice in `mode`; findings relative to the component.
    #[doc(hidden)]
    pub fn read(
        slice: JsonSlice<'_>,
        mode: ConvertMode,
        cx: &LoadContext,
        d: &mut Diagnostics,
    ) -> Option<Self> {
        read::<Self>(slice, mode, cx, d)
    }
}

impl Typed for PushableByEntityV1_26_20 {}

/// The 1.26.30 upgrade: the empty component becomes `{presets: []}`, the built-in behaviour.
// The game's upgrade hook returns without writing the destination.
impl From<PushableByEntityV1_26_20> for PushableByEntityV1_26_30 {
    fn from(_: PushableByEntityV1_26_20) -> Self {
        Self {
            presets: Vec::new(),
        }
    }
}

/// `minecraft:pushable_by_entity` in 1.26.30.
#[doc(alias = "minecraft:pushable_by_entity")]
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct PushableByEntityV1_26_30 {
    /// `presets`: the presets, in order.
    #[schema(default)]
    pub presets: Vec<PushPresetV1_26_30>,
}

/// One preset of [`PushableByEntityV1_26_30`]: [`PushPreset`] without
/// `require_collision_overlap`.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct PushPresetV1_26_30 {
    /// `filters`: absent means all.
    pub filters: Option<Filter>,
    /// `push_mode`: default `default`.
    #[schema(default = PushMode::Default)]
    pub push_mode: PushMode,
    /// `strength_multiplier`: default 0.05.
    #[schema(default = 0.05_f32)]
    pub strength_multiplier: f32,
    /// `min_distance`: default 0.01.
    #[schema(default = 0.01_f32)]
    pub min_distance: f32,
    /// `max_distance`: default the largest `f32`.
    #[schema(default = f32::MAX)]
    pub max_distance: f32,
    /// `push_scale_self`: default 1.
    #[schema(default = 1.0_f32)]
    pub push_scale_self: f32,
    /// `push_scale_other`: default 1.
    #[schema(default = 1.0_f32)]
    pub push_scale_other: f32,
    /// `kick_speed_scale`: default 2.
    #[schema(default = 2.0_f32)]
    pub kick_speed_scale: f32,
    /// `min_kick_speed`: default 0.
    #[schema(default = 0.0_f32)]
    pub min_kick_speed: f32,
    /// `max_kick_speed`: default 0.5.
    #[schema(default = 0.5_f32)]
    pub max_kick_speed: f32,
    /// `vertical_kick_multiplier`: default 0.3.
    #[schema(default = 0.3_f32)]
    pub vertical_kick_multiplier: f32,
    /// `play_sound`: default `false`.
    #[schema(default = false)]
    pub play_sound: bool,
    /// `play_sound_cooldown_in_seconds`: default 0.2.
    #[schema(default = 0.2_f32)]
    pub play_sound_cooldown_in_seconds: f32,
    /// `play_sound_impulse_threshold`: default 0.2.
    #[schema(default = 0.2_f32)]
    pub play_sound_impulse_threshold: f32,
}

impl PushableByEntityV1_26_30 {
    /// Reads the component from its slice in `mode`; findings relative to the component.
    #[doc(hidden)]
    pub fn read(
        slice: JsonSlice<'_>,
        mode: ConvertMode,
        cx: &LoadContext,
        d: &mut Diagnostics,
    ) -> Option<Self> {
        read::<Self>(slice, mode, cx, d)
    }
}

impl Typed for PushableByEntityV1_26_30 {
    fn check(&mut self, cx: &mut ComponentCheck<'_>) {
        let at = JsonPath::new().child("presets");
        for (i, preset) in self.presets.iter().enumerate() {
            if let Some(filters) = &preset.filters {
                let at: JsonPath = at.index(i).child("filters");
                cx.extend(filters.check(&at, cx.unknown()));
            }
        }
    }
}

/// The 1.26.40 upgrade: every
/// carried preset gets `require_collision_overlap: false`, and a component without presets
/// gets `use_default_with_overlap_check: false`, which keep the 1.26.30 behaviour.
impl From<PushableByEntityV1_26_30> for PushableByEntity {
    fn from(old: PushableByEntityV1_26_30) -> Self {
        let use_default_with_overlap_check = old.presets.is_empty().then_some(false);
        Self {
            presets: old
                .presets
                .into_iter()
                .map(|p| PushPreset {
                    filters: p.filters,
                    push_mode: p.push_mode,
                    strength_multiplier: p.strength_multiplier,
                    min_distance: p.min_distance,
                    max_distance: p.max_distance,
                    push_scale_self: p.push_scale_self,
                    push_scale_other: p.push_scale_other,
                    kick_speed_scale: p.kick_speed_scale,
                    min_kick_speed: p.min_kick_speed,
                    max_kick_speed: p.max_kick_speed,
                    vertical_kick_multiplier: p.vertical_kick_multiplier,
                    play_sound: p.play_sound,
                    play_sound_cooldown_in_seconds: p.play_sound_cooldown_in_seconds,
                    play_sound_impulse_threshold: p.play_sound_impulse_threshold,
                    require_collision_overlap: false,
                })
                .collect(),
            use_default_with_overlap_check,
        }
    }
}

/// `minecraft:trail` until 1.26.70.
// `trail`: `block_type` defaults to "air", `spawn_offset` to 0 and `radius` to −1 (within
// −1 ..= 16); the `replaceable_blocks` (empty: air only) and `force_replace_matched_blocks` of
// 1.26.60 are ignored by the legacy reader.
#[doc(alias = "minecraft:trail")]
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct TrailV1_26_60 {
    /// `spawn_filter`: when the block spawns; absent means always.
    pub spawn_filter: Option<Filter>,
    /// `block_type`: the block spawned; default `air`.
    #[schema(molang_with = descriptor_tags, default = BlockDescriptor::block(BlockId::parse("air")))]
    pub block_type: BlockDescriptor,
    /// `spawn_offset`: where the block spawns relative to the entity; default 0, 0, 0.
    #[schema(default = Vec3::new(0.0, 0.0, 0.0))]
    pub spawn_offset: Vec3,
    /// `replaceable_blocks`: the blocks the trail may replace; empty means air only.
    #[schema(molang_with = descriptor_tags, default)]
    pub replaceable_blocks: Vec<BlockDescriptor>,
    /// `radius`: the trail covers a square of `2 × radius + 1` blocks; −1 (the default) is the
    /// legacy four-corner sampling. −1 to 16.
    #[schema(default = -1_i32)]
    pub radius: i32,
    /// `force_replace_matched_blocks`: replaceable blocks are replaced even where placement
    /// rules forbid it; default `false`.
    #[schema(default = false)]
    pub force_replace_matched_blocks: bool,
}

/// The members 1.26.60 adds to `trail`, which the legacy reader does not read.
const TRAIL_NEW_MEMBERS: [&str; 3] = [
    "replaceable_blocks",
    "radius",
    "force_replace_matched_blocks",
];

impl TrailV1_26_60 {
    /// Reads the component from its slice in `mode`; findings relative to the component.
    #[doc(hidden)]
    pub fn read(
        slice: JsonSlice<'_>,
        mode: ConvertMode,
        cx: &LoadContext,
        d: &mut Diagnostics,
    ) -> Option<Self> {
        read::<Self>(slice, mode, cx, d)
    }
}

impl Typed for TrailV1_26_60 {
    /// Below 1.26.60 the legacy reader ignores the new members: they keep their defaults.
    /// The game says nothing; the crate tells each with an information, since the write-back
    /// writes the default where the file has a value.
    fn prepare(json: &mut Object, cx: &mut ComponentCheck<'_>) -> bool {
        tell_partial_vector(json, "spawn_offset", &JsonPath::new(), cx);
        if !matches!(cx.mode(), ConvertMode::Lenient) {
            return false;
        }
        let mut changed = false;
        for member in TRAIL_NEW_MEMBERS {
            if json.remove(member).is_some() {
                cx.push(
                    Code::from(&core_codes::DROPPED_FIELD),
                    Severity::Info,
                    &JsonPath::new().child(member),
                );
                changed = true;
            }
        }
        changed
    }

    fn check(&mut self, cx: &mut ComponentCheck<'_>) {
        if let Some(filter) = &self.spawn_filter {
            cx.extend(filter.check(&JsonPath::new().child("spawn_filter"), cx.unknown()));
        }
        cx.extend(
            self.block_type
                .check(&JsonPath::new().child("block_type"), cx.unknown()),
        );
        let blocks = JsonPath::new().child("replaceable_blocks");
        for (i, block) in self.replaceable_blocks.iter().enumerate() {
            cx.extend(block.check(&blocks.index(i), cx.unknown()));
        }
        // The typed reader bounds `radius` to -1 ..= 16.
        cx.within(
            &JsonPath::new().child("radius"),
            &mut self.radius,
            (-1, 16),
            -1,
        );
    }
}

/// The 1.26.70 upgrade (`TrailComponentDefinition::upgrade`): the members are renamed
/// (`spawn_filter` to `placement_filter`, `spawn_offset` to `offset`); the replaceable blocks
/// become the one placement condition at the placement position (air where there are none); a
/// `radius` other than −1 becomes a `square` of that extent; forcing the replacement turns
/// the placement checks off.
impl From<TrailV1_26_60> for Trail {
    fn from(old: TrailV1_26_60) -> Self {
        let (shape, extent) = if old.radius == -1 {
            (TrailShape::Corners, 0)
        } else {
            (TrailShape::Square, old.radius)
        };
        let mut conditions = TrailPlacementCondition::default_conditions();
        if !old.replaceable_blocks.is_empty()
            && let Some(first) = conditions.first_mut()
        {
            first.block_types = Some(old.replaceable_blocks);
        }
        Self {
            placement_filter: old.spawn_filter,
            block_type: old.block_type,
            offset: old.spawn_offset,
            placement_conditions: conditions,
            shape,
            extent,
            placement_checks: if old.force_replace_matched_blocks {
                TrailPlacementChecks::None
            } else {
                TrailPlacementChecks::Block
            },
            place_only_on_block_position_change: false,
        }
    }
}

/// The first format version whose trail is the 1.26.70 shape.
const TRAIL_RESHAPED: FormatVersion = known::V1_26_70;

/// The row's read of a `trail`: of a document written at 1.26.70 or later (or of none, as the
/// type alone) as it is, below it in the older shape converted to it. `mode` is the row's own:
/// strict from 1.26.60, the lenient conversion below.
pub(crate) fn parse_trail(
    slice: JsonSlice<'_>,
    mode: ConvertMode,
    cx: &LoadContext,
    d: &mut Diagnostics,
) -> Option<EntityComponent> {
    if cx
        .document_format
        .is_none_or(|format| format >= TRAIL_RESHAPED)
    {
        return parse_typed::<Trail>(slice, mode, cx, d);
    }
    let old = read::<TrailV1_26_60>(slice, mode, cx, d)?;
    Some(Trail::from(old).into())
}
