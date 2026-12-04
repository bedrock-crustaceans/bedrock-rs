//! Merging the catalogues of a stack on its base: the merge fixtures (`merge/<name>/`: each
//! directory's packs are a stack, index = load order, vanilla first; `merge/items.json` is the
//! item registry, `expected_merge.json` the four categories), and the merge's own rules: groups
//! joined by name, duplicates, aux values, icons.

use bedrock_addon::diagnostic::{DiagnosticDetail, Severity, codes};
use bedrock_addon::families::crafting_catalog;
use bedrock_addon::families::crafting_catalog::{CatalogKey, CategoryName};
use bedrock_addon::id::ItemId;
use bedrock_addon::load::LoadOptions;

use super::super::common::*;
use super::super::stacks::*;

/// Merges the fixture `name` and requires its expected catalogue and no finding.
#[track_caller]
fn merges_cleanly(name: &str) {
    let stack = fixture_stack(name);
    let merged = stack.crafting_catalog();
    assert_eq!(merged.value(), &expected_merge(name), "{name}");
    assert_eq!(found(merged), [], "{name}");
}

#[test]
fn a_group_of_the_same_name_merges() {
    merges_cleanly("same_name_merges");
    let stack = fixture_stack("same_name_merges");
    let group = &stack.crafting_catalog().categories[0].groups[0];
    assert_eq!(group.items, [item("custom:item1"), item("custom:item2")]);
}

#[test]
fn a_merged_group_keeps_its_first_icon() {
    let stack = fixture_stack("same_name_merges");
    let group = &stack.crafting_catalog().categories[0].groups[0];
    let identifier = group.group_identifier.as_ref().unwrap();
    assert_eq!(
        identifier.icon,
        Some(item("custom:my_icon")),
        "pack0's icon"
    );
}

/// The group is pack0's, each item its own pack's.
#[test]
fn each_entry_s_origin_is_the_pack_that_placed_it() {
    let stack = fixture_stack("same_name_merges");
    let merged = stack.crafting_catalog();
    let pack = |key: &CatalogKey| {
        merged
            .origin(key)
            .map(|origin| origin.pack.name().to_owned())
    };
    let group_key = CatalogKey::Group {
        category: CategoryName::Construction,
        name: "custom:g".to_owned(),
    };
    assert_eq!(pack(&group_key).as_deref(), Some("pack0"));
    let item_key = |name: &str| CatalogKey::Item {
        id: ItemId::parse(name),
        aux: 0,
    };
    assert_eq!(pack(&item_key("custom:item1")).as_deref(), Some("pack0"));
    assert_eq!(pack(&item_key("custom:item2")).as_deref(), Some("pack1"));
    assert_eq!(pack(&item_key("custom:item3")), None);
}

#[test]
fn loose_groups_never_merge() {
    merges_cleanly("loose_groups_never_merge");
    let stack = fixture_stack("loose_groups_never_merge");
    let nature = &stack.crafting_catalog().categories[1];
    assert_eq!(nature.category_name, CategoryName::Nature);
    assert_eq!(
        nature.groups,
        [loose(&["custom:item1"]), loose(&["custom:item2"])]
    );
}

#[test]
fn a_new_group_is_appended_and_a_known_one_keeps_its_place() {
    merges_cleanly("new_group_appended");
    let stack = fixture_stack("new_group_appended");
    let names: Vec<&str> = stack.crafting_catalog().categories[3]
        .groups
        .iter()
        .map(|group| group.group_identifier.as_ref().unwrap().name.as_str())
        .collect();
    assert_eq!(names, ["custom:a", "custom:b", "custom:c"]);
}

#[test]
fn the_same_name_in_two_categories_is_two_groups() {
    merges_cleanly("same_name_other_category");
    let stack = fixture_stack("same_name_other_category");
    let merged = stack.crafting_catalog();
    assert_eq!(merged.categories[0].groups.len(), 1);
    assert_eq!(merged.categories[3].groups.len(), 1);
}

#[test]
fn a_duplicate_is_dropped_with_vanilla_s_error_and_the_first_placement_wins() {
    let stack = fixture_stack("duplicate_first_wins");
    let merged = stack.crafting_catalog();
    assert_eq!(merged.value(), &expected_merge("duplicate_first_wins"));
    assert_eq!(
        found(merged),
        [(
            "crafting_catalog/duplicate_item".to_owned(),
            Severity::Error,
            "pack1".to_owned(),
            "You can only add an item to the crafting item catalog once. Found duplicate minecraft:stone"
                .to_owned()
        )]
    );
    let finding = merged.diagnostics().next().unwrap();
    assert!(finding.is(&crafting_catalog::codes::DUPLICATE_ITEM));
    assert_eq!(
        finding
            .location
            .path
            .as_ref()
            .map(bedrock_addon::storage::PackPath::as_str),
        Some(PATH)
    );
    assert_eq!(
        finding.location.json_path.to_string(),
        "minecraft:crafting_items_catalog/categories/0/groups/0/items/0"
    );
}

#[test]
fn duplicates_in_one_file_compare_the_identifier_and_the_aux_value() {
    let stack = fixture_stack("duplicate_same_file");
    let merged = stack.crafting_catalog();
    assert_eq!(merged.value(), &expected_merge("duplicate_same_file"));
    let texts: Vec<String> = found(merged)
        .into_iter()
        .map(|(code, severity, pack, text)| {
            assert_eq!(
                (code.as_str(), severity, pack.as_str()),
                ("crafting_catalog/duplicate_item", Severity::Error, "pack0")
            );
            text
        })
        .collect();
    assert_eq!(
        texts,
        [
            "You can only add an item to the crafting item catalog once. Found duplicate custom:item1",
            "You can only add an item to the crafting item catalog once. Found duplicate custom:item2:0",
        ]
    );
}

// With `item` alone a non-vanilla name that is no item is kept (it may be a
// pack's block), so the drop this test needs takes the block registry in view.
#[cfg(feature = "block_server")]
#[test]
fn an_unknown_item_is_dropped_with_the_game_s_link_error() {
    // The lookup drops it without a message; the game's link pass logs it at the content
    // log's error level.
    let stack = fixture_stack("unknown_item");
    let merged = stack.crafting_catalog();
    assert_eq!(merged.value(), &expected_merge("unknown_item"));
    let findings: Vec<_> = merged.diagnostics().collect();
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(findings[0].is(&crafting_catalog::codes::MISSING_ITEM));
    assert_eq!(
        findings[0].code.to_string(),
        "-> categories[0] -> groups[0] -> items[1]:  Missing referenced asset custom:not_a_valid_item"
    );
    assert_eq!(findings[0].severity, Severity::Error);
    assert_eq!(
        findings[0].location.json_path.to_string(),
        "minecraft:crafting_items_catalog/categories/0/groups/0/items/1"
    );
    assert!(matches!(
        findings[0].detail.as_deref(),
        Some(DiagnosticDetail::Reference { kind: "item", id, hint: None }) if id == "custom:not_a_valid_item"
    ));
}

#[test]
fn a_bad_aux_value_is_dropped_with_vanilla_s_error() {
    let stack = fixture_stack("bad_aux");
    let merged = stack.crafting_catalog();
    assert_eq!(merged.value(), &expected_merge("bad_aux"));
    assert_eq!(
        found(merged),
        [(
            "crafting_catalog/invalid_aux".to_owned(),
            Severity::Error,
            "pack0".to_owned(),
            "Invalid aux value in item ID \"custom:item3:not_an_aux_value\"".to_owned()
        )]
    );
}

#[test]
fn an_icon_keeps_its_aux_value() {
    merges_cleanly("icon_aux");
    let stack = fixture_stack("icon_aux");
    let merged = stack.crafting_catalog();
    let icon = merged.categories[2].groups[0]
        .group_identifier
        .as_ref()
        .and_then(|identifier| identifier.icon.as_ref())
        .unwrap();
    assert_eq!(icon.name.as_str(), "custom:my_icon:1");
    assert_eq!(icon.name.aux(), Some(1));
}

/// The item is placed where the catalogue says; the two warnings about its own
/// `menu_category` are the link pass's.
#[test]
fn an_item_defined_for_another_category_and_group_is_placed_where_the_catalogue_says() {
    merges_cleanly("category_group_warnings");
}

#[test]
fn a_minecraft_item_in_another_group_merges_without_a_finding() {
    merges_cleanly("minecraft_no_warning");
}

/// The game stops on a debug assert and loads no catalogue without a base; we merge the add-on
/// files on an empty one and tell it as an info.
#[test]
fn without_a_base_catalogue_the_add_on_files_merge_with_one_info() {
    let stack = fixture_stack("no_base_catalog");
    let merged = stack.crafting_catalog();
    assert_eq!(merged.value(), &expected_merge("no_base_catalog"));
    let findings: Vec<_> = merged.diagnostics().collect();
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(findings[0].is(&codes::UNRESOLVED_REFERENCE));
    assert_eq!(findings[0].severity, Severity::Info);
    assert!(matches!(
        findings[0].detail.as_deref(),
        Some(DiagnosticDetail::Reference {
            kind: "base crafting item catalog",
            ..
        })
    ));
}

#[test]
fn versioned_vanilla_slices_replace_each_other() {
    merges_cleanly("versioned_slices_replace");
    let stack = fixture_stack("versioned_slices_replace");
    let merged = stack.crafting_catalog();
    // Only `vanilla_1.21.110` (pack1) and the add-on (pack3) were read.
    let layers: Vec<&str> = merged
        .layers()
        .iter()
        .map(|layer| layer.origin().pack.name())
        .collect();
    assert_eq!(layers, ["pack3", "pack1"]);
    let construction: Vec<&str> = merged.categories[0]
        .groups
        .iter()
        .map(|group| group.group_identifier.as_ref().unwrap().name.as_str())
        .collect();
    assert_eq!(construction, ["custom:h"]);
}

/// `vanilla_1.26.40` and `experimental_y_2026_drop_3` of the retail 1.26.45 build, verbatim;
/// the expected catalogue is a reference merge of the two files.
#[test]
fn an_experiment_pack_joins_vanilla_s_groups_by_name() {
    let packs = [
        vanilla("pack0").catalog(&fixture(
            "merge/experiment_joins_vanilla_groups/pack0_vanilla.json",
        )),
        addon("pack1").catalog(&fixture("merge/experiment_joins_vanilla_groups/pack1.json")),
    ];
    let stack = stack_of(&packs, LoadOptions::default());
    let merged = stack.crafting_catalog();
    assert_eq!(found(merged), []);
    assert_eq!(
        merged.value(),
        &expected_merge("experiment_joins_vanilla_groups")
    );
    let groups: Vec<usize> = merged.categories.iter().map(|c| c.groups.len()).collect();
    let items: Vec<usize> = merged
        .categories
        .iter()
        .map(|c| c.groups.iter().map(|g| g.items.len()).sum())
        .collect();
    // 119 vanilla groups and one new; 1700 vanilla items and the pack's 73.
    assert_eq!(groups, [25, 27, 29, 39]);
    assert_eq!(items.iter().sum::<usize>(), 1773);
    let last = merged.categories[3].groups.last().unwrap();
    assert_eq!(
        last.group_identifier.as_ref().unwrap().name,
        "minecraft:itemGroup.name.cushion"
    );
    // The vanilla file alone has the other 119, in the same places.
    let alone = stack_of(&packs[..1], LoadOptions::default());
    let vanilla_names =
        |catalog: &bedrock_addon::families::crafting_catalog::CraftingCatalog| -> Vec<String> {
            catalog
                .categories
                .iter()
                .flat_map(|c| &c.groups)
                .filter_map(|g| g.group_identifier.as_ref().map(|i| i.name.clone()))
                .filter(|name| name != "minecraft:itemGroup.name.cushion")
                .collect()
        };
    assert_eq!(
        vanilla_names(merged.value()),
        vanilla_names(alone.crafting_catalog().value())
    );
}

#[test]
fn a_base_with_all_four_categories_keeps_vanilla_s_order() {
    let stack = stack_of(
        &[
            vanilla("vanilla").catalog(&fixture("all_categories.json")),
            registry_pack(),
        ],
        registry_options(),
    );
    let merged = stack.crafting_catalog();
    assert_eq!(found(merged), []);
    let order: Vec<CategoryName> = merged.categories.iter().map(|c| c.category_name).collect();
    assert_eq!(order, CategoryName::ALL);
    assert_eq!(
        merged.categories[1].groups,
        [named("custom:plants", None, &[])]
    );
    assert_eq!(merged.categories[2].groups[0].items, [item("custom:item3")]);
}

// With `item` alone a non-vanilla name that is no item is kept (it may be a
// pack's block), so the drop this test needs takes the block registry in view.
#[cfg(feature = "block_server")]
#[test]
fn an_unknown_item_is_not_placed_so_a_second_one_is_no_duplicate() {
    let stack = stack_of(
        &[vanilla("base").catalog(&construction(
            "custom:g",
            &[
                "custom:nowhere",
                "custom:nowhere",
                "custom:item9:x",
                "custom:item9:x",
            ],
        ))],
        registry_options(),
    );
    let found = found(stack.crafting_catalog());
    let codes: Vec<&str> = found.iter().map(|f| f.0.as_str()).collect();
    // The game's link-pass error for each miss.
    assert_eq!(
        codes,
        [
            "crafting_catalog/missing_item",
            "crafting_catalog/missing_item",
            "crafting_catalog/invalid_aux",
            "crafting_catalog/invalid_aux"
        ]
    );
}

/// A bad aux value is reported before the name is looked up: one finding, vanilla's.
#[test]
fn a_bad_aux_value_on_an_unknown_name_is_one_error() {
    for name in [
        "custom:nowhere:x",
        "custom:nowhere:",
        "custom:nowhere:1.5",
        "a:b:c:d",
        "::x",
    ] {
        let stack = stack_of(
            &[vanilla("base").catalog(&construction("custom:g", &[name]))],
            registry_options(),
        );
        let found = found(stack.crafting_catalog());
        assert_eq!(found.len(), 1, "{name}: {found:#?}");
        assert_eq!(found[0].0, "crafting_catalog/invalid_aux", "{name}");
        assert_eq!(found[0].1, Severity::Error);
        assert_eq!(
            found[0].3,
            format!("Invalid aux value in item ID \"{name}\"")
        );
    }
}

#[test]
fn an_aux_value_is_a_16_bit_integer() {
    let stack = stack_of(
        &[
            vanilla("base").catalog(&construction(
                "custom:g",
                &[
                    "custom:item1:0",
                    "custom:item1:32767",
                    "custom:item1:-32768",
                    "custom:item1:32768",
                    "custom:item1:-32769",
                ],
            )),
            registry_pack(),
        ],
        registry_options(),
    );
    let merged = stack.crafting_catalog();
    assert_eq!(
        merged.categories[0].groups[0].items,
        [
            item("custom:item1:0"),
            item("custom:item1:32767"),
            item("custom:item1:-32768")
        ]
    );
    let found = found(merged);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found.iter().all(|f| f.0 == "crafting_catalog/invalid_aux"));
}

#[test]
fn a_duplicate_in_another_category_or_file_is_dropped_too() {
    let stack = stack_of(
        &[
            vanilla("base").catalog(&in_category(
                "nature",
                "custom:a",
                None,
                &["custom:item1", "custom:item2:1"],
            )),
            addon("top").catalog(&in_category(
                "items",
                "custom:b",
                None,
                &[
                    "custom:item1:0",
                    "custom:item2",
                    "custom:item2:1",
                    "custom:item3",
                ],
            )),
            registry_pack(),
        ],
        registry_options(),
    );
    let merged = stack.crafting_catalog();
    assert_eq!(
        merged.categories[CategoryName::Items as usize].groups[0].items,
        [item("custom:item2"), item("custom:item3")]
    );
    let found = found(merged);
    let texts: Vec<&str> = found.iter().map(|f| f.3.as_str()).collect();
    assert_eq!(
        texts,
        [
            "You can only add an item to the crafting item catalog once. Found duplicate custom:item1:0",
            "You can only add an item to the crafting item catalog once. Found duplicate custom:item2:1",
        ]
    );
    assert!(found.iter().all(|f| f.2 == "top" && f.1 == Severity::Error));
}

// With `item` alone a non-vanilla name that is no item is kept (it may be a
// pack's block), so the drop this test needs takes the block registry in view.
#[cfg(feature = "block_server")]
#[test]
fn an_unknown_icon_is_an_error_and_the_group_has_no_icon() {
    // The game drops the icon without a message; we report the missing item as for a
    // placement.
    let stack = stack_of(
        &[
            vanilla("base").catalog(&in_category(
                "nature",
                "custom:g",
                Some("custom:nowhere"),
                &["custom:item1"],
            )),
            registry_pack(),
        ],
        registry_options(),
    );
    assert_eq!(
        unresolved(&stack),
        [(
            "custom:nowhere".to_owned(),
            "minecraft:crafting_items_catalog/categories/0/groups/0/group_identifier/icon"
                .to_owned()
        )]
    );
    let merged = stack.crafting_catalog();
    assert_eq!(
        merged.categories[1].groups,
        [named("custom:g", None, &["custom:item1"])]
    );
}

#[test]
fn an_icon_with_a_bad_aux_value_is_vanilla_s_error_and_the_group_has_no_icon() {
    let stack = stack_of(
        &[
            vanilla("base").catalog(&in_category(
                "nature",
                "custom:g",
                Some("custom:my_icon:x"),
                &[],
            )),
            registry_pack(),
        ],
        registry_options(),
    );
    let merged = stack.crafting_catalog();
    let found = found(merged);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        found[0].3,
        "Invalid aux value in item ID \"custom:my_icon:x\""
    );
    assert_eq!(merged.categories[1].groups, [named("custom:g", None, &[])]);
}

/// The icon of a later definition of a group is ignored, so it is not looked up either; an
/// icon is not a placement, so the item itself can still be placed.
#[test]
fn only_the_first_definition_s_icon_is_looked_at() {
    let stack = stack_of(
        &[
            vanilla("base").catalog(&in_category(
                "nature",
                "custom:g",
                Some("custom:item1"),
                &["custom:item1"],
            )),
            addon("top").catalog(&in_category(
                "nature",
                "custom:g",
                Some("custom:nowhere"),
                &[],
            )),
            registry_pack(),
        ],
        registry_options(),
    );
    let merged = stack.crafting_catalog();
    assert_eq!(merged.diagnostics().count(), 0);
    assert_eq!(
        merged.categories[1].groups,
        [named("custom:g", Some("custom:item1"), &["custom:item1"])]
    );
}

#[test]
fn group_names_compare_byte_for_byte() {
    let stack = stack_of(
        &[
            vanilla("base").catalog(&construction("custom:Group", &[])),
            addon("top").catalog(&construction("custom:group", &[])),
        ],
        registry_options(),
    );
    assert_eq!(
        groups(stack.crafting_catalog(), CategoryName::Construction),
        ["custom:Group", "custom:group"]
    );
}

#[test]
fn the_merged_catalogue_holds_no_unknown_members() {
    let text = r#"{"format_version": "1.21.60", "minecraft:crafting_items_catalog": {"note": 1, "categories": [
        {"category_name": "items", "hidden": true, "groups": [{"colour": 1,
            "group_identifier": {"name": "custom:g", "tint": 2, "icon": {"name": "custom:item1", "x": 1}},
            "items": [{"name": "custom:item1", "count": 2}]}]}]}}"#;
    let stack = stack_of(
        &[vanilla("base").catalog(text), registry_pack()],
        registry_options(),
    );
    let merged = stack.crafting_catalog();
    assert_eq!(
        merged.value(),
        &catalog(vec![
            category(CategoryName::Construction, Vec::new()),
            category(CategoryName::Nature, Vec::new()),
            category(CategoryName::Equipment, Vec::new()),
            category(
                CategoryName::Items,
                vec![named("custom:g", Some("custom:item1"), &["custom:item1"])]
            ),
        ])
    );
    // The layer does not keep them either; their warnings are the merged catalogue's.
    assert!(merged.layers()[0].unknown().is_empty());
    let told: Vec<(String, Severity, String)> = merged
        .diagnostics()
        .map(|f| {
            (
                f.code.id().to_owned(),
                f.severity,
                f.location.json_path.to_string(),
            )
        })
        .collect();
    let at = |tail: &str| {
        (
            "core/unrecognized_field".to_owned(),
            Severity::Warning,
            format!("minecraft:crafting_items_catalog/{tail}"),
        )
    };
    assert_eq!(
        told,
        [
            at("note"),
            at("categories/0/hidden"),
            at("categories/0/groups/0/colour"),
            at("categories/0/groups/0/group_identifier/tint"),
            at("categories/0/groups/0/group_identifier/icon/x"),
            at("categories/0/groups/0/items/0/count"),
        ]
    );
}
