//! The fixtures of the trim tests, read into plain rows.

#![allow(dead_code, reason = "each test file uses part of the helpers")]

use bedrock_addon_core::document::Registry;
use bedrock_addon_core::id::{ItemId, TrimMaterialId, TrimPatternId};
use bedrock_addon_core::load::{LoadContext, LoadOptions, StackCx, StackPack, WalkFile};
use bedrock_addon_core::pack_identity::{PackOrigin, PackPath, PackSide, PackType};
use bedrock_addon_core::schema::{FromJson, Schema, read_value};
use bedrock_addon_core::version::{BaseGameVersion, SemVersion};
use bedrock_addon_family_item::trim::{ItemTags, MaterialEntry, PatternEntry, TrimData};
use bedrock_addon_family_item::{Item, LOADER};
use bedrock_addon_json::from_str_jsonc;
use bedrock_addon_test_support::packs::stack_pack;

/// `text` read as a `T`.
fn read<T: FromJson>(text: &str) -> T {
    read_value(&from_str_jsonc(text).unwrap()).unwrap()
}

/// `trim/vanilla_table.json`: the tables, in build order.
#[derive(Debug, Schema)]
pub struct Table {
    pub patterns: Vec<PatternRow>,
    pub materials: Vec<MaterialRow>,
}

/// One pattern as text: `(pattern id, template item)`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Schema)]
pub struct PatternRow {
    pub pattern_id: String,
    pub item_name: String,
}

/// One material as text: `(material id, colour, ingredient item)`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Schema)]
pub struct MaterialRow {
    pub material_id: String,
    pub color: String,
    pub item_name: String,
}

/// An item identifier.
pub fn item(text: &str) -> ItemId {
    ItemId::new(text).unwrap()
}

/// The expected vanilla table.
pub fn vanilla_table() -> Table {
    read(include_str!("../../fixtures/trim/vanilla_table.json"))
}

/// The patterns of `data` as text, in its own order.
pub fn pattern_rows(data: &TrimData) -> Vec<PatternRow> {
    data.patterns()
        .map(|pattern| PatternRow {
            pattern_id: pattern.pattern_id.as_str().to_owned(),
            item_name: pattern.item_name.as_str().to_owned(),
        })
        .collect()
}

/// The materials of `data` as text, in its own order.
pub fn material_rows(data: &TrimData) -> Vec<MaterialRow> {
    data.materials()
        .iter()
        .map(|material| MaterialRow {
            material_id: material.material_id.as_str().to_owned(),
            color: material.color.as_str().to_owned(),
            item_name: material.item_name.as_str().to_owned(),
        })
        .collect()
}

/// `trim/trim_data_packet.json`: a decoded `TrimDataPacket` payload, copied unchanged from
/// chorus-kotlin's `files/trim_data.json` (its key names are that dump's; the member order
/// is the wire order: "Item Name", "Pattern Id" and "Material Id", "Color", "Item Name").
#[derive(Debug, Schema)]
pub struct Payload {
    pub patterns: Vec<PayloadPattern>,
    pub materials: Vec<PayloadMaterial>,
}

/// One entry of the payload's "`TrimPattern` List".
#[derive(Debug, Schema)]
pub struct PayloadPattern {
    #[schema(rename = "itemName")]
    pub item_name: String,
    #[schema(rename = "patternId")]
    pub pattern_id: String,
}

/// One entry of the payload's "`TrimMaterial` List".
#[derive(Debug, Schema)]
pub struct PayloadMaterial {
    #[schema(rename = "materialId")]
    pub material_id: String,
    pub color: String,
    #[schema(rename = "itemName")]
    pub item_name: String,
}

/// The decoded payload, as the values `TrimData::from_packet` takes, in the payload's order.
pub fn payload() -> (Vec<PatternEntry>, Vec<MaterialEntry>) {
    let payload: Payload = read(include_str!("../../fixtures/trim/trim_data_packet.json"));
    let patterns = payload
        .patterns
        .iter()
        .map(|entry| pattern_entry(&entry.item_name, &entry.pattern_id))
        .collect();
    let materials = payload
        .materials
        .iter()
        .map(|entry| material_entry(&entry.material_id, &entry.color, &entry.item_name))
        .collect();
    (patterns, materials)
}

/// A payload pattern.
pub fn pattern_entry(template_item: &str, pattern: &str) -> PatternEntry {
    PatternEntry {
        template_item: ItemId::parse(template_item),
        pattern: TrimPatternId::parse(pattern),
    }
}

/// A payload material.
pub fn material_entry(id: &str, color: &str, item: &str) -> MaterialEntry {
    MaterialEntry {
        id: TrimMaterialId::parse(id),
        color: color.to_owned(),
        item: ItemId::parse(item),
    }
}

/// The template item of the pattern `bolt`, the last of the table.
pub const BOLT: &str = "minecraft:bolt_armor_trim_smithing_template";

/// The tag a template item carries.
pub const TRIM_TEMPLATES: &str = "minecraft:trim_templates";

/// The item registry of a stack whose one pack, a base-game pack, has the item files `files`
/// (only a base-game pack, or a pack above one that defines the same item, may define a
/// `minecraft:` item), read and combined by the family's own loader.
fn items_of(files: &[&'static [u8]]) -> Registry<Item> {
    let mut cx = LoadContext::detached();
    cx.is_base_game_pack = true;
    let pack = stack_pack(0, PackType::Behavior);
    let parsed = files
        .iter()
        .enumerate()
        .map(|(index, bytes)| {
            let path = PackPath::new(&format!("items/template_{index}.json")).unwrap();
            let file = WalkFile {
                pack: pack.clone(),
                side: PackSide::Behavior,
                key: path.clone(),
                path,
                bytes: bytes::Bytes::from_static(bytes),
            };
            (LOADER.parse)(&file, &cx)
        })
        .collect();
    let options = LoadOptions::default();
    let packs = [StackPack::new(pack, PackOrigin::Package, cx)];
    (LOADER.combine)(parsed, &StackCx::new(&options, &packs))
}

/// The items of a stack whose one pack defines no item.
pub fn no_pack_items() -> Registry<Item> {
    items_of(&[])
}

/// The items of a stack whose one pack, a base-game pack, defines the item of `file`.
pub fn pack_item(file: &'static [u8]) -> Registry<Item> {
    let items = items_of(&[file]);
    assert_eq!(items.len(), 1, "{:?}", items.rejected());
    items
}

/// The tags `tags`.
pub fn tags(tags: &[&str]) -> ItemTags {
    ItemTags {
        tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
    }
}

/// The built-in items as vanilla has them: every item of the sample packs' item list
/// exists, and the template items of the table carry `minecraft:trim_templates`.
pub fn vanilla_items(id: &ItemId) -> Option<ItemTags> {
    let exists = bedrock_addon_core::vanilla::ids()
        .items
        .iter()
        .any(|known| item(known) == *id);
    exists.then(|| {
        if TrimData::vanilla().pattern_for_item(id).is_some() {
            tags(&[TRIM_TEMPLATES])
        } else {
            tags(&[])
        }
    })
}

/// A world of base-game version `major.minor.patch`.
pub fn world(major: u16, minor: u16, patch: u16) -> BaseGameVersion {
    BaseGameVersion::new(SemVersion::new(major, minor, patch))
}

/// `data` has empty registries, in which every lookup fails, and no finding.
pub fn assert_empty(data: &TrimData) {
    assert_eq!(data.patterns().len(), 0);
    assert!(data.materials().is_empty());
    assert_eq!(data.pattern("ward"), None);
    assert_eq!(
        data.pattern_for_item(&item("minecraft:ward_armor_trim_smithing_template")),
        None
    );
    assert_eq!(data.material("quartz"), None);
    assert_eq!(data.material_for_item(&item("minecraft:quartz")), None);
    assert!(data.diagnostics().is_empty());
}

/// `data` is the whole vanilla table.
pub fn assert_full(data: &TrimData) {
    assert_eq!(pattern_rows(data), vanilla_table().patterns);
    assert_eq!(material_rows(data), vanilla_table().materials);
    assert_eq!(*data, *TrimData::vanilla());
}
