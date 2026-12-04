//! What the catalogue stack tests share: the family's fixture files, loading one catalogue and
//! the typed values a merged catalogue is compared with.

use bedrock_addon_core::document::{Content, Document, Rejected};
use bedrock_addon_core::id::ItemId;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_crafting_catalog::{
    CatalogItem, Category, CategoryName, CraftingCatalog, Group, GroupIdentifier,
};

/// The fixture folder of the family, which the family's crate owns.
pub fn fixtures() -> std::path::PathBuf {
    bedrock_addon_test_support::fixture::of("families/crafting_catalog")
}

/// The one path a catalogue is read from.
pub const PATH: &str = "item_catalog/crafting_item_catalog.json";

/// The text of the fixture file `path` (relative to the family's fixture folder).
pub fn fixture(path: &str) -> String {
    std::fs::read_to_string(fixtures().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Loads `json` as a pack's catalogue file.
pub fn load(json: &str) -> Result<Document<CraftingCatalog>, Rejected> {
    CraftingCatalog::parse(
        &PackPath::from_static(PATH),
        json.as_bytes(),
        &LoadContext::detached(),
    )
}

/// Loads `json`, which must load.
#[track_caller]
pub fn loads(json: &str) -> Document<CraftingCatalog> {
    match load(json) {
        Ok(document) => document,
        Err(rejected) => panic!("rejected: {:#?}", rejected.diagnostics),
    }
}

/// An item written as `name`.
pub fn item(name: &str) -> CatalogItem {
    CatalogItem {
        name: ItemId::parse(name),
    }
}

/// A named group.
pub fn named(name: &str, icon: Option<&str>, items: &[&str]) -> Group {
    Group {
        group_identifier: Some(GroupIdentifier {
            name: name.to_owned(),
            icon: icon.map(item),
        }),
        items: items.iter().copied().map(item).collect(),
    }
}

/// A group of loose items.
pub fn loose(items: &[&str]) -> Group {
    Group {
        group_identifier: None,
        items: items.iter().copied().map(item).collect(),
    }
}

/// One `categories` entry.
pub fn category(category_name: CategoryName, groups: Vec<Group>) -> Category {
    Category {
        category_name,
        groups,
    }
}

/// A catalogue of `categories`.
pub fn catalog(categories: Vec<Category>) -> CraftingCatalog {
    CraftingCatalog { categories }
}
