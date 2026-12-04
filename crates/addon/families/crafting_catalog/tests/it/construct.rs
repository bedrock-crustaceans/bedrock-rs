//! Building a catalogue by hand  and the inherent helpers, `Placed` and the
//! content constants.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::id::ItemId;
use bedrock_addon_core::pack_identity::PackSide;
use bedrock_addon_family_crafting_catalog::{
    CatalogItem, CatalogKey, Category, CategoryName, CraftingCatalog, Group, GroupIdentifier,
};
use bedrock_addon_shared_shapes::CreativeCategory;

use super::common::*;

#[test]
fn a_catalogue_built_with_the_constructors_equals_the_parsed_one() {
    let built = CraftingCatalog {
        categories: vec![
            Category {
                groups: vec![Group {
                    group_identifier: Some(GroupIdentifier {
                        icon: Some(CatalogItem::new(ItemId::from_static("custom:item1"))),
                        ..GroupIdentifier::new("custom:building")
                    }),
                    items: vec![
                        ItemId::from_static("custom:item1").into(),
                        CatalogItem::new(ItemId::from_static("custom:item2")),
                    ],
                }],
                ..Category::new(CategoryName::Construction)
            },
            Category {
                groups: vec![Group {
                    group_identifier: Some(GroupIdentifier {
                        icon: Some(ItemId::from_static("custom:my_icon:1").into()),
                        ..GroupIdentifier::new("custom:tools")
                    }),
                    items: vec![ItemId::from_static("custom:item3").into()],
                }],
                ..Category::new(CategoryName::Equipment)
            },
            Category {
                groups: vec![Group {
                    items: vec![
                        ItemId::from_static("custom:item4").into(),
                        ItemId::from_static("minecraft:stone").into(),
                    ],
                    ..Group::loose()
                }],
                ..Category::new(CategoryName::Items)
            },
            Category {
                groups: vec![Group::named("custom:plants")],
                ..Category::new(CategoryName::Nature)
            },
        ],
    };
    assert_eq!(built, all_categories());
}

#[test]
fn the_constructors_build_empty_values() {
    assert_eq!(CraftingCatalog::new(), CraftingCatalog::default());
    assert!(CraftingCatalog::new().categories.is_empty());
    assert_eq!(Group::loose(), Group::default());
    assert!(Group::loose().group_identifier.is_none());
    assert!(Group::loose().items.is_empty());
    let category = Category::new(CategoryName::Nature);
    assert_eq!(category.category_name, CategoryName::Nature);
    assert!(category.groups.is_empty());
    let identifier = GroupIdentifier::new("custom:g");
    assert_eq!(identifier.name, "custom:g");
    assert!(identifier.icon.is_none());
    let named = Group::named("custom:g");
    assert_eq!(named.group_identifier, Some(identifier));
    assert!(named.items.is_empty());
}

/// A catalogue with the group name `custom:a` twice in `items` and once in `nature`.
fn with_repeated_group_names() -> CraftingCatalog {
    catalog(vec![
        category(
            CategoryName::Items,
            vec![named("custom:a", None, &["x:1"]), loose(&["x:2"])],
        ),
        category(
            CategoryName::Nature,
            vec![named("custom:a", None, &["x:3"])],
        ),
        category(
            CategoryName::Items,
            vec![
                named("custom:b", None, &[]),
                named("custom:a", None, &["x:4"]),
            ],
        ),
    ])
}

#[test]
fn a_group_s_name_is_its_identifier_s_and_a_loose_group_has_none() {
    assert_eq!(Group::named("custom:a").name(), Some("custom:a"));
    assert_eq!(Group::loose().name(), None);
}

#[test]
fn the_groups_of_a_category_are_listed_from_every_entry_of_it_in_order() {
    let catalog = with_repeated_group_names();
    let names: Vec<Option<&str>> = catalog
        .groups(CategoryName::Items)
        .map(Group::name)
        .collect();
    assert_eq!(
        names,
        [Some("custom:a"), None, Some("custom:b"), Some("custom:a")]
    );
    assert_eq!(catalog.groups(CategoryName::Nature).count(), 1);
    assert_eq!(catalog.groups(CategoryName::Equipment).count(), 0);
}

#[test]
fn a_group_is_found_as_the_first_of_its_name_in_its_category() {
    let catalog = with_repeated_group_names();
    let first = catalog.group(CategoryName::Items, "custom:a").unwrap();
    assert_eq!(first.items, [item("x:1")]);
    assert_eq!(
        catalog
            .group(CategoryName::Nature, "custom:a")
            .unwrap()
            .items,
        [item("x:3")]
    );
    assert!(catalog.group(CategoryName::Nature, "custom:b").is_none());
    assert!(catalog.group(CategoryName::Items, "custom:A").is_none());
}

#[test]
fn items_compare_by_the_name_as_written() {
    assert_eq!(item("custom:a"), item("custom:a"));
    // `ItemId` alone ignores the aux value; a catalogue item does not.
    assert_eq!(ItemId::parse("custom:a:1"), ItemId::parse("custom:a:2"));
    assert_ne!(item("custom:a:1"), item("custom:a:2"));
    assert_ne!(item("custom:a"), item("custom:a:0"));
    assert_ne!(item("custom:a"), item("custom:b"));
}

#[test]
fn the_category_names_are_vanilla_s_in_its_order() {
    let names: Vec<&str> = CategoryName::ALL.iter().map(CategoryName::name).collect();
    assert_eq!(names, ["construction", "nature", "equipment", "items"]);
    for (value, category) in CategoryName::ALL.into_iter().enumerate() {
        assert_eq!(category as usize, value, "vanilla's enum value");
        assert_eq!(category.to_string(), category.name());
    }
    assert!(CategoryName::Construction < CategoryName::Nature);
    assert!(CategoryName::Equipment < CategoryName::Items);
}

#[test]
fn a_category_is_found_by_its_name_with_case() {
    for category in CategoryName::ALL {
        assert_eq!(CategoryName::from_name(category.name()), Some(category));
    }
    assert_eq!(CategoryName::from_name("Construction"), None);
    assert_eq!(CategoryName::from_name("none"), None);
}

/// The creative category of an item definition is vanilla's value + 1.
#[test]
fn a_category_s_creative_category_is_the_item_definitions_one() {
    assert_eq!(
        CategoryName::ALL.map(CategoryName::creative_category),
        [
            CreativeCategory::Construction,
            CreativeCategory::Nature,
            CreativeCategory::Equipment,
            CreativeCategory::Items,
        ]
    );
    for category in CategoryName::ALL {
        assert_eq!(category.creative_category() as u8, category as u8 + 1);
    }
}

#[test]
fn the_catalogue_is_a_behaviour_pack_file_at_one_path() {
    assert_eq!(<CraftingCatalog as Content>::NAME, "crafting item catalog");
    assert_eq!(<CraftingCatalog as Content>::SIDES, [PackSide::Behavior]);
    assert_eq!(
        CraftingCatalog::new().default_path().as_str(),
        "item_catalog/crafting_item_catalog.json"
    );
    assert_eq!(all_categories().default_path().as_str(), PATH);
}

#[test]
fn catalog_keys_compare_the_identifier_without_its_aux_text() {
    let key = |name: &str, aux| CatalogKey::Item {
        id: ItemId::parse(name),
        aux,
    };
    assert_eq!(key("custom:a:3", 3), key("custom:a", 3));
    assert_ne!(key("custom:a", 3), key("custom:a", 0));
    assert_ne!(key("custom:a", 0), key("custom:b", 0));
    let group = |category, name: &str| CatalogKey::Group {
        category,
        name: name.to_owned(),
    };
    assert_ne!(
        group(CategoryName::Items, "custom:g"),
        group(CategoryName::Nature, "custom:g")
    );
    assert_eq!(
        group(CategoryName::Items, "custom:g"),
        group(CategoryName::Items, "custom:g")
    );
}
