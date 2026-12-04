//! Loading loot table text outside a stack, and reading the findings.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::diagnostic::{Code, Diagnostic, Severity};
use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::id::ItemId;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::shared::{IntRange, RangeForm};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_loot::{
    BannerPattern, BannerType, ConditionKind, EntryKind, FunctionKind, ItemColor, LootFunction,
    LootTable,
};

/// The folder of the family's fixtures, `tests/fixtures/` of `bedrock_addon_family_loot`.
pub fn fixtures() -> std::path::PathBuf {
    bedrock_addon_test_support::fixture::of("families/loot")
}

/// The bytes of `tests/fixtures/<name>`.
pub fn fixture(name: &str) -> Vec<u8> {
    let path = fixtures().join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The path every test table is loaded from.
pub fn table_path() -> PackPath {
    PackPath::new("loot_tables/test.json").unwrap()
}

/// A detached context at the engine version.
pub fn cx() -> LoadContext {
    LoadContext::detached()
}

/// A detached context with the engine at `major.minor.patch` and Upcoming Creator Features as
/// given.
pub fn cx_at(major: u16, minor: u16, patch: u16, ucf: bool) -> LoadContext {
    let mut cx = LoadContext::detached();
    cx.engine_version = FormatVersion::new(major, minor, patch);
    cx.upcoming_creator_features = ucf;
    cx
}

/// Loads `text` in `cx`.
pub fn load_in(text: &str, cx: &LoadContext) -> Result<Document<LootTable>, Rejected> {
    LootTable::parse(&table_path(), text.as_bytes(), cx)
}

/// Loads `text`; it must load.
pub fn load(text: &str) -> Document<LootTable> {
    load_in(text, &cx()).unwrap_or_else(|rejected| panic!("rejected: {rejected}"))
}

/// Loads a fixture file; it must load.
pub fn load_fixture(name: &str) -> Document<LootTable> {
    let bytes = fixture(name);
    LootTable::parse(&table_path(), &bytes, &cx())
        .unwrap_or_else(|rejected| panic!("{name} rejected: {rejected}"))
}

/// The findings of a document.
pub fn findings(document: &Document<LootTable>) -> Vec<&Diagnostic> {
    document.diagnostics().iter().collect()
}

/// The findings of `severity` or worse.
pub fn at_least(document: &Document<LootTable>, severity: Severity) -> Vec<&Diagnostic> {
    document
        .diagnostics()
        .iter()
        .filter(|d| d.severity >= severity)
        .collect()
}

/// The finding's JSON path as text (`pools/0/entries/1`).
pub fn path(diagnostic: &Diagnostic) -> String {
    diagnostic.location.json_path.to_string()
}

/// The code's text as `Display` renders it (vanilla's text where it has one).
pub fn text(code: &Code) -> String {
    code.to_string()
}

/// A table whose one item entry has `functions`.
pub fn with_functions(functions: &str) -> String {
    format!(
        r#"{{"pools": [{{"rolls": 1, "entries": [{{"type": "item", "name": "minecraft:stick", "functions": [{functions}]}}]}}]}}"#
    )
}

/// A table whose one pool has `conditions`.
pub fn with_conditions(conditions: &str) -> String {
    format!(r#"{{"pools": [{{"rolls": 1, "conditions": [{conditions}], "entries": []}}]}}"#)
}

/// The functions of the first entry.
pub fn functions(table: &Document<LootTable>) -> Vec<LootFunction> {
    match &table.pools.as_deref().unwrap()[0].entries()[0].kind {
        EntryKind::Item { functions, .. } => functions.clone().unwrap_or_default(),
        other => panic!("not an item: {other:?}"),
    }
}

/// The kinds of the conditions of the first pool.
pub fn conditions(table: &Document<LootTable>) -> Vec<ConditionKind> {
    table.pools.as_deref().unwrap()[0]
        .conditions
        .clone()
        .unwrap_or_default()
        .into_iter()
        .map(|c| c.kind)
        .collect()
}

/// `(code name, severity, path)` of every finding.
pub fn summary(table: &Document<LootTable>) -> Vec<(&'static str, Severity, String)> {
    findings(table)
        .into_iter()
        .map(|d| (d.code.id(), d.severity, path(d)))
        .collect()
}

/// The paths of the findings named `name`.
pub fn paths_of(table: &Document<LootTable>, name: &str) -> Vec<String> {
    findings(table)
        .into_iter()
        .filter(|d| d.code.id() == name)
        .map(path)
        .collect()
}

/// The paths of the findings of kind `kind`.
pub fn paths_of_kind(table: &Document<LootTable>, kind: Kind) -> Vec<String> {
    findings(table)
        .into_iter()
        .filter(|d| d.code.kind() == kind)
        .map(path)
        .collect()
}

pub fn texts(found: &[&Diagnostic]) -> Vec<String> {
    found.iter().map(|d| text(&d.code)).collect()
}

pub const F0: &str = "pools/0/entries/0/functions/0";

/// The `type`, `base_color` and `patterns` of a `set_banner_details` function.
pub type Banner = (
    Option<BannerType>,
    Option<ItemColor>,
    Option<Vec<BannerPattern>>,
);

/// The parameters of the `set_banner_details` functions of `table`.
pub fn banners(table: &Document<LootTable>) -> Vec<Banner> {
    functions(table)
        .into_iter()
        .map(|f| match f.kind {
            FunctionKind::SetBannerDetails {
                banner_type,
                base_color,
                patterns,
            } => (banner_type, base_color, patterns),
            other => panic!("{other:?}"),
        })
        .collect()
}

/// A table whose one pool has the entries `entries`.
pub fn with_entries(entries: &str) -> String {
    format!(r#"{{"pools": [{{"rolls": 1, "entries": [{entries}]}}]}}"#)
}

pub fn item(name: &str) -> ItemId {
    ItemId::new(name).unwrap()
}

/// One function of each kind (but the experimental one), every parameter written.
pub const ALL_FUNCTIONS: &str = r#"
        {"function": "set_count", "count": 3},
        {"function": "set_data", "data": {"min": 1, "max": 2}},
        {"function": "set_damage", "damage": 0.5},
        {"function": "looting_enchant", "count": {"min": 0, "max": 1}},
        {"function": "enchant_with_levels", "levels": 30, "treasure": true},
        {"function": "enchant_book_for_trading", "base_cost": 1, "per_level_cost": 2, "base_random_cost": 3, "per_level_random_cost": 4,
         "enchantments": [{"name": "sharpness", "min": 1, "max": 5}]},
        {"function": "enchant_randomly", "treasure": false},
        {"function": "furnace_smelt"},
        {"function": "set_data_from_color_index"},
        {"function": "enchant_random_gear", "chance": 0.25},
        {"function": "random_aux_value", "values": {"min": 0, "max": 6}},
        {"function": "random_block_state", "block_state": "age", "values": {"min": 0, "max": 7}},
        {"function": "random_dye"},
        {"function": "exploration_map", "destination": "buriedtreasure"},
        {"function": "set_banner_details", "type": "default", "base_color": "red",
         "patterns": [{"pattern": "bo", "color": "blue"}]},
        {"function": "explosion_decay"},
        {"function": "set_name", "name": "Excalibur"},
        {"function": "set_lore", "lore": ["one", "two"]},
        {"function": "specific_enchants", "enchants": ["sharpness", {"id": "unbreaking", "level": [1, 3]}]},
        {"function": "fill_container", "loot_table": "loot_tables/chests/x.json"},
        {"function": "set_actor_id", "id": "minecraft:pig"},
        {"function": "set_book_contents", "author": "a", "title": "t", "pages": ["p1", "p2"]},
        {"function": "set_stew_effect", "effects": [{"id": 3}]},
        {"function": "set_ominous_bottle_amplifier", "amplifier": {"min": 0, "max": 4}},
        {"function": "set_armor_trim", "material": "copper", "pattern": "bolt"},
        {"function": "set_potion", "id": "healing"}
        "#;

/// One condition of each kind, every parameter written.
pub const ALL_CONDITIONS: &str = r#"
        {"condition": "killed_by_player"},
        {"condition": "killed_by_player_or_pets"},
        {"condition": "killed_by_entity", "entity_type": "minecraft:skeleton"},
        {"condition": "entity_killed", "entity_type": "minecraft:slime"},
        {"condition": "random_chance", "chance": 0.5},
        {"condition": "random_difficulty_chance", "default_chance": 0.5, "peaceful": 0, "easy": 0.1, "normal": 0.2, "hard": 0.8},
        {"condition": "random_chance_with_looting", "chance": 0.025, "looting_multiplier": 0.01},
        {"condition": "random_regional_difficulty_chance", "max_chance": 0.15},
        {"condition": "has_mark_variant", "value": -1},
        {"condition": "has_variant", "value": 2},
        {"condition": "match_tool", "item": "minecraft:shears", "count": {"range_min": 1, "range_max": 2}, "durability": 5,
         "enchantments": [{"enchantment": "silk_touch", "levels": {"range_min": 1}}],
         "minecraft:match_tool_filter_any": ["minecraft:is_pickaxe"],
         "minecraft:match_tool_filter_all": ["minecraft:is_tool"],
         "minecraft:match_tool_filter_none": ["minecraft:is_axe"]},
        {"condition": "damaged_by_entity", "entity_type": "minecraft:fireball"},
        {"condition": "passenger_of_entity", "entity_type": "minecraft:chicken"},
        {"condition": "is_baby"},
        {"condition": "has_property", "domain": "minecraft:p"},
        {"condition": "bool_property", "domain": "minecraft:has_flower", "value": true},
        {"condition": "int_property", "domain": "minecraft:i", "value": 3},
        {"condition": "float_property", "domain": "minecraft:f", "value": 0.5},
        {"condition": "enum_property", "domain": "minecraft:e", "value": "red"},
        {"condition": "biome_has_tag", "tag": "overworld"}
        "#;

/// An integer range of `form`.
pub fn range(min: i32, max: i32, form: RangeForm) -> IntRange {
    IntRange::new(min, max, form)
}
