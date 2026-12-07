//! The writers the derive cannot state: the types whose JSON is not their fields in declaration
//! order, or holds a name as written. Everything else a table holds writes through its own
//! derived `ToJson`.

use super::function::{FunctionKind, SpecificEnchant};
use super::{Entry, EntryKind, LootFunction};
use bedrock_addon_json::Members;
use bedrock_addon_json::{EncodeError, ToJson, Writer};

/// Writes the member `key` of the object `members` records when `value` holds one.
fn put<'a, T: ToJson>(
    members: &mut Members<'a>,
    w: &mut Writer,
    key: &'a str,
    value: Option<&T>,
) -> Result<(), EncodeError> {
    if let Some(value) = value {
        members.key(w, key)?;
        w.write(value)?;
    }
    Ok(())
}

/// Writes the member `key` as the text `value`.
fn text<'a>(
    members: &mut Members<'a>,
    w: &mut Writer,
    key: &'a str,
    value: &str,
) -> Result<(), EncodeError> {
    members.key(w, key)?;
    w.str(value)
}

/// An entry: its `type` and what the type adds, then `weight`, `quality`, the functions an item
/// holds, the conditions and the inline pools. The derive would write the flattened kind after
/// the entry's own members.
pub(crate) fn entry(entry: &Entry, w: &mut Writer) -> Result<(), EncodeError> {
    w.begin_object()?;
    let mut o = Members::new(true);
    let functions = match &entry.kind {
        EntryKind::Item { name, functions } => {
            text(&mut o, w, "type", "item")?;
            put(&mut o, w, "name", name.as_ref())?;
            functions.as_ref()
        }
        EntryKind::LootTable { name } => {
            text(&mut o, w, "type", "loot_table")?;
            put(&mut o, w, "name", name.as_ref())?;
            None
        }
        _ => {
            text(&mut o, w, "type", "empty")?;
            None
        }
    };
    put(&mut o, w, "weight", entry.weight.as_ref())?;
    put(&mut o, w, "quality", entry.quality.as_ref())?;
    put(&mut o, w, "functions", functions)?;
    put(&mut o, w, "conditions", entry.conditions.as_ref())?;
    put(&mut o, w, "pools", entry.pools.as_ref())?;
    o.unknown(entry.extra.iter());
    o.finish(w, &["type", "weight", "quality", "conditions", "pools"])?;
    w.end_object()
}

/// A function: its name as written (with the namespace), the parameters its kind reads under
/// their keys, then the conditions.
pub(crate) fn function(function: &LootFunction, w: &mut Writer) -> Result<(), EncodeError> {
    w.begin_object()?;
    let mut o = Members::new(true);
    text(&mut o, w, "function", &function.function_name())?;
    parameters(&mut o, w, &function.kind)?;
    put(&mut o, w, "conditions", function.conditions.as_ref())?;
    o.unknown(function.extra.iter());
    o.finish(w, &["function", "conditions"])?;
    w.end_object()
}

/// The parameters of a function, under the keys its parser reads.
fn parameters<'a>(
    o: &mut Members<'a>,
    w: &mut Writer,
    kind: &'a FunctionKind,
) -> Result<(), EncodeError> {
    match kind {
        FunctionKind::SetCount { count } | FunctionKind::LootingEnchant { count } => {
            put(o, w, "count", count.as_ref())
        }
        FunctionKind::SetData(data) | FunctionKind::RandomAuxValue(data) => {
            put(o, w, "data", data.data.as_ref())?;
            put(o, w, "values", data.values.as_ref())
        }
        FunctionKind::SetDamage { damage } => put(o, w, "damage", damage.as_ref()),
        FunctionKind::EnchantWithLevels { levels, treasure } => {
            put(o, w, "levels", levels.as_ref())?;
            put(o, w, "treasure", treasure.as_ref())
        }
        FunctionKind::EnchantBookForTrading {
            base_cost,
            per_level_cost,
            base_random_cost,
            per_level_random_cost,
            enchantments,
        } => {
            put(o, w, "base_cost", base_cost.as_ref())?;
            put(o, w, "per_level_cost", per_level_cost.as_ref())?;
            put(o, w, "base_random_cost", base_random_cost.as_ref())?;
            put(
                o,
                w,
                "per_level_random_cost",
                per_level_random_cost.as_ref(),
            )?;
            put(o, w, "enchantments", enchantments.as_ref())
        }
        FunctionKind::EnchantRandomly { treasure } => put(o, w, "treasure", treasure.as_ref()),
        FunctionKind::EnchantRandomGear { chance } => put(o, w, "chance", chance.as_ref()),
        FunctionKind::RandomBlockState {
            block_state,
            values,
        } => {
            put(o, w, "block_state", block_state.as_ref())?;
            put(o, w, "values", values.as_ref())
        }
        FunctionKind::ExplorationMap { destination } => {
            put(o, w, "destination", destination.as_ref())
        }
        FunctionKind::SetBannerDetails {
            banner_type,
            base_color,
            patterns,
        } => {
            put(o, w, "type", banner_type.as_ref())?;
            put(o, w, "base_color", base_color.as_ref())?;
            put(o, w, "patterns", patterns.as_ref())
        }
        FunctionKind::SetName { name } => put(o, w, "name", name.as_ref()),
        FunctionKind::SetLore { lore } => put(o, w, "lore", lore.as_ref()),
        FunctionKind::SpecificEnchants { enchants } => put(o, w, "enchants", enchants.as_ref()),
        FunctionKind::FillContainer { loot_table } => put(o, w, "loot_table", loot_table.as_ref()),
        FunctionKind::SetActorId { id } => put(o, w, "id", id.as_ref()),
        FunctionKind::SetPotion { id } => put(o, w, "id", id.as_ref()),
        FunctionKind::SetBookContents {
            author,
            title,
            pages,
        } => {
            put(o, w, "author", author.as_ref())?;
            put(o, w, "title", title.as_ref())?;
            put(o, w, "pages", pages.as_ref())
        }
        FunctionKind::SetStewEffect { effects } => put(o, w, "effects", effects.as_ref()),
        FunctionKind::SetOminousBottleAmplifier { amplifier } => {
            put(o, w, "amplifier", amplifier.as_ref())
        }
        FunctionKind::SetArmorTrim { material, pattern } => {
            put(o, w, "material", material.as_ref())?;
            put(o, w, "pattern", pattern.as_ref())
        }
        FunctionKind::CarryOverBlockEntityData {
            dynamic_properties,
            entity_storage,
        } => {
            put(o, w, "dynamic_properties", dynamic_properties.as_ref())?;
            put(o, w, "entity_storage", entity_storage.as_ref())
        }
        // The kinds without parameters, and any a later version adds.
        _ => Ok(()),
    }
}

/// An enchantment: the string form when it has no level and no other member, else the object.
pub(crate) fn specific_enchant(
    enchant: &SpecificEnchant,
    w: &mut Writer,
) -> Result<(), EncodeError> {
    if enchant.level.is_none() && enchant.extra.is_empty() {
        return w.str(&enchant.id);
    }
    w.begin_object()?;
    let mut o = Members::new(true);
    text(&mut o, w, "id", &enchant.id)?;
    put(&mut o, w, "level", enchant.level.as_ref())?;
    o.unknown(enchant.extra.iter());
    o.finish(w, &["id", "level"])?;
    w.end_object()
}
