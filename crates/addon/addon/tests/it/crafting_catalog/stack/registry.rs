//! The item registry the merge resolves the catalogue's names against: the items and blocks
//! every pack of the stack defines, and the built-in items of the host or of the crate.

use bedrock_addon::load::LoadOptions;
#[cfg(feature = "block_server")]
use bedrock_addon::pack::{Behavior, PackStack};

use super::super::common::*;
use super::super::stacks::*;

/// An item definition file for `identifier`.
#[cfg(feature = "block_server")]
fn item_file(identifier: &str) -> String {
    format!(
        r#"{{"format_version": "1.21.60", "minecraft:item": {{"description": {{"identifier": "{identifier}"}}, "components": {{"minecraft:max_stack_size": 64}}}}}}"#
    )
}

// With `item` alone a non-vanilla name that is no item is kept (it may be a
// pack's block), so the drop this test needs takes the block registry in view.
#[cfg(feature = "block_server")]
#[test]
fn an_item_any_pack_of_the_stack_defines_is_registered() {
    let stack = stack_of(
        &[
            // Below the base: its catalogue is not read, its items are registered.
            addon("below").file("items/low.json", item_file("custom:low")),
            vanilla("base").catalog(&construction(
                "custom:g",
                &[
                    "custom:low",
                    "custom:high",
                    "custom:high:2",
                    "custom:nowhere",
                ],
            )),
            addon("above").file("items/deep/high.json", item_file("custom:high")),
        ],
        registry_options(),
    );
    assert_eq!(
        unresolved(&stack),
        [(
            "custom:nowhere".to_owned(),
            "minecraft:crafting_items_catalog/categories/0/groups/0/items/3".to_owned()
        )]
    );
    let merged = stack.crafting_catalog();
    assert_eq!(
        merged.categories[0].groups[0].items,
        [
            item("custom:low"),
            item("custom:high"),
            item("custom:high:2")
        ]
    );
}

// With `item` alone a non-vanilla name that is no item is kept (it may be a
// pack's block), so the drop this test needs takes the block registry in view.
#[cfg(feature = "block_server")]
#[test]
fn an_item_whose_definition_fails_to_load_is_not_registered() {
    let stack = stack_of(
        &[vanilla("base")
            .catalog(&construction("custom:g", &["custom:broken"]))
            .file("items/broken.json", r#"{"format_version": "1.21.60", "minecraft:item": {"description": {"identifier": "custom:broken"}, "components": 5}}"#)],
        registry_options(),
    );
    assert_eq!(unresolved(&stack).len(), 1);
    assert!(
        stack.crafting_catalog().categories[0].groups[0]
            .items
            .is_empty()
    );
}

/// A block has an item of its own name: the blocks the stack's packs define count as
/// registered, as `bp.blocks_server()` has them.
#[cfg(feature = "block_server")]
#[test]
fn a_block_of_the_stack_is_registered() {
    let block = r#"{"format_version": "1.21.60", "minecraft:block": {"description": {"identifier": "custom:ore"}, "components": {}}}"#;
    let stack = stack_of(
        &[
            vanilla("base").catalog(&construction("custom:g", &["custom:ore", "custom:ore2"])),
            addon("blocks").file("blocks/ore.json", block).file(
                "blocks/notes.txt",
                block.replace("custom:ore", "custom:ore2"),
            ),
        ],
        registry_options(),
    );
    assert_eq!(unresolved(&stack).len(), 1, "{:#?}", unresolved(&stack));
    assert_eq!(unresolved(&stack)[0].0, "custom:ore2");
    assert_eq!(
        stack.crafting_catalog().categories[0].groups[0].items,
        [item("custom:ore")]
    );
}

/// The three block files the block family rejects: a `minecraft:` block of an add-on, a
/// `format_version` below the block floor, and components that are no object.
#[cfg(feature = "block_server")]
fn rejected_block_files() -> [(&'static str, String); 3] {
    let block = |version: &str, identifier: &str, components: &str| {
        format!(
            r#"{{"format_version": "{version}", "minecraft:block": {{"description": {{"identifier": "{identifier}"}}, "components": {components}}}}}"#
        )
    };
    [
        (
            "minecraft:fake_ore",
            block("1.21.60", "minecraft:fake_ore", "{}"),
        ),
        ("custom:old", block("1.10.0", "custom:old", "{}")),
        ("custom:broken", block("1.21.60", "custom:broken", "5")),
    ]
}

/// A stack whose add-on defines the one block `file` and whose base catalogue places `name`.
#[cfg(feature = "block_server")]
fn stack_with_block(name: &str, file: String) -> PackStack<Behavior> {
    // Without built-ins of its own the host knows no vanilla name either.
    struct NoBuiltIns;
    impl bedrock_addon::load::BuiltIns for NoBuiltIns {
        fn contains(&self, _: &'static str, _: &str) -> bool {
            false
        }
    }
    stack_of(
        &[
            vanilla("base").catalog(&construction("custom:g", &[name])),
            addon("blocks").file("blocks/block.json", file),
        ],
        LoadOptions {
            built_ins: Some(std::sync::Arc::new(NoBuiltIns)),
            ..LoadOptions::default()
        },
    )
}

/// A block is registered exactly when the block family loads it (`bp.blocks_server()`): a block file
/// it rejects registers nothing, and the catalogue drops its name with the missing-item error. The
/// catalogue's `combine` asks the stack's block registry (`StackCx::registered`).
#[cfg(feature = "block_server")]
#[track_caller]
fn rejected_block_is_not_registered(index: usize) {
    let (name, file) = rejected_block_files().into_iter().nth(index).unwrap();
    let stack = stack_with_block(name, file);
    assert!(
        stack
            .blocks_server()
            .get(&bedrock_addon::id::BlockId::parse(name))
            .is_none(),
        "{name} is not a block of the stack"
    );
    let names: Vec<String> = unresolved(&stack).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, [name], "{name} is unresolved");
    assert!(
        stack.crafting_catalog().categories[0].groups[0]
            .items
            .is_empty(),
        "{name} is dropped"
    );
}

#[cfg(feature = "block_server")]
#[test]
fn a_minecraft_block_of_an_add_on_is_not_registered() {
    rejected_block_is_not_registered(0);
}

#[cfg(feature = "block_server")]
#[test]
fn a_block_below_the_block_floor_is_not_registered() {
    rejected_block_is_not_registered(1);
}

#[cfg(feature = "block_server")]
#[test]
fn a_block_whose_components_are_no_object_is_not_registered() {
    rejected_block_is_not_registered(2);
}

/// Without the `block_server` feature no collection of the stack registers blocks, so the catalogue
/// cannot know a pack's blocks: a name that is no item and could be a pack's block is kept,
/// with no warning. A `minecraft:` name
/// can be no pack's block and is still judged by the built-in items.
#[cfg(not(feature = "block_server"))]
#[test]
fn without_the_block_feature_a_name_that_may_be_a_pack_s_block_is_kept() {
    let block = r#"{"format_version": "1.21.60", "minecraft:block": {"description": {"identifier": "custom:ore"}, "components": {}}}"#;
    let stack = stack_of(
        &[
            vanilla("base").catalog(&construction(
                "custom:g",
                &[
                    "custom:ore",
                    "custom:nothing",
                    "minecraft:stone",
                    "minecraft:no_such_item",
                ],
            )),
            addon("blocks").file("blocks/ore.json", block),
        ],
        LoadOptions::default(),
    );
    let names: Vec<String> = unresolved(&stack).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["minecraft:no_such_item"]);
    assert_eq!(
        stack.crafting_catalog().categories[0].groups[0].items,
        [
            item("custom:ore"),
            item("custom:nothing"),
            item("minecraft:stone")
        ]
    );
}

/// Names resolve with case, as vanilla's lookup of a registered name does: a block file
/// naming `custom:Mixed` registers that spelling only.
#[cfg(feature = "block_server")]
#[test]
fn a_block_identifier_is_compared_with_case() {
    let block = r#"{"format_version": "1.21.60", "minecraft:block": {"description": {"identifier": "custom:Mixed"}, "components": {}}}"#;
    let stack = stack_of(
        &[
            vanilla("base").catalog(&construction(
                "custom:g",
                &["custom:mixed", "custom:Mixed", "custom:MIXED"],
            )),
            addon("blocks").file("blocks/mixed.json", block),
        ],
        registry_options(),
    );
    let names: Vec<String> = unresolved(&stack).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["custom:mixed", "custom:MIXED"]);
    assert_eq!(
        stack.crafting_catalog().categories[0].groups[0].items,
        [item("custom:Mixed")]
    );
}

/// The same for the items of the stack and for the built-in items.
// With `item` alone a non-vanilla name that is no item is kept (it may be a
// pack's block), so the drop this test needs takes the block registry in view.
#[cfg(feature = "block_server")]
#[test]
fn an_item_identifier_is_compared_with_case() {
    let stack = stack_of(
        &[vanilla("base")
            .catalog(&construction(
                "custom:g",
                &[
                    "custom:Thing",
                    "custom:thing",
                    "minecraft:Stone",
                    "Minecraft:stone",
                ],
            ))
            .file("items/thing.json", item_file("custom:thing"))],
        registry_options(),
    );
    let names: Vec<String> = unresolved(&stack).into_iter().map(|(n, _)| n).collect();
    assert_eq!(
        names,
        ["custom:Thing", "minecraft:Stone", "Minecraft:stone"]
    );
    assert_eq!(
        stack.crafting_catalog().categories[0].groups[0].items,
        [item("custom:thing")]
    );
}

/// Without a host, the crate's own table of vanilla's items is read with case too.
#[test]
fn a_vanilla_item_identifier_is_compared_with_case() {
    let stack = stack_of(
        &[vanilla("base").catalog(&construction(
            "custom:g",
            &["minecraft:Stone", "minecraft:stone"],
        ))],
        LoadOptions::default(),
    );
    let names: Vec<String> = unresolved(&stack).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["minecraft:Stone"]);
}

// With `item` alone a non-vanilla name that is no item is kept (it may be a
// pack's block), so the drop this test needs takes the block registry in view.
#[cfg(feature = "block_server")]
#[test]
fn the_host_s_built_in_items_answer_for_vanilla() {
    struct Host;
    impl bedrock_addon::load::BuiltIns for Host {
        fn contains(&self, kind: &'static str, id: &str) -> bool {
            (kind, id) == ("item", "host:item") || (kind, id) == ("block", "host:block")
        }
    }
    let stack = stack_of(
        &[vanilla("base").catalog(&construction(
            "custom:g",
            &["host:item", "host:block", "host:other", "minecraft:stone"],
        ))],
        LoadOptions {
            built_ins: Some(std::sync::Arc::new(Host)),
            ..LoadOptions::default()
        },
    );
    let names: Vec<String> = unresolved(&stack)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    // The host is asked for items (a block that has an item is one of its items), and it is
    // asked instead of the crate's own table: it does not know `minecraft:stone`.
    assert_eq!(names, ["host:block", "host:other", "minecraft:stone"]);
}

#[test]
fn without_built_ins_the_crate_s_vanilla_identifiers_answer() {
    let stack = stack_of(
        &[vanilla("base").catalog(&construction(
            "custom:g",
            &[
                "minecraft:stone",
                "minecraft:apple",
                "minecraft:arrow:6",
                "minecraft:not_an_item",
                // A technical block: the game gives every registered block but air an item of
                // its name.
                "minecraft:fire",
                // An education item and a Drop 4 item the game registers in 1.26.60.
                "minecraft:element_1",
                "minecraft:frostbite_spawn_egg",
            ],
        ))],
        LoadOptions::default(),
    );
    let names: Vec<String> = unresolved(&stack)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names, ["minecraft:not_an_item"]);
}

/// A beta item document (`"format_version": "beta"`) registers its item too.
// With `item` alone a non-vanilla name that is no item is kept (it may be a
// pack's block), so the drop this test needs takes the block registry in view.
#[cfg(feature = "block_server")]
#[test]
fn a_beta_item_is_registered() {
    let beta = item_file("custom:beta_item").replace("\"1.21.60\"", "\"beta\"");
    let stack = stack_of(
        &[vanilla("base")
            .catalog(&construction(
                "custom:g",
                &["custom:beta_item", "custom:other"],
            ))
            .file("items/beta.json", beta)],
        // a JSON beta item needs the Beta APIs, in a base-game pack too
        LoadOptions {
            beta_apis: true,
            ..registry_options()
        },
    );
    let names: Vec<String> = unresolved(&stack)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names, ["custom:other"]);
}
