//! Blocks, voxel shapes, items, recipes, loot tables and trade tables.

use bedrock_addon::families::recipe::RecipeNamespace;
use bedrock_addon::id::{Id, VoxelShapeId};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, PackOrigin, PackStack};
use bedrock_addon::storage::PackPath;

use super::common::{
    behavior, behavior_copies, behavior_with, effective, errors_at, from_pack, refused,
    rejected_packs, source,
};

// ---- blocks ------------------------------------------------------------------------------
// The game says nothing about the stack here; for one file, a failure is an error and the block
// is skipped.
// Present behaviour: fallback. The registry is top-wins and a rejected file takes no part in
// it, so the highest *valid* definition is effective.

/// A valid `demo:b`.
const BLOCK: &str = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:b"}, "components": {"minecraft:friction": 0.4}}}"#;
/// `demo:b` refused after its identifier is read: `components` is not an object.
const BLOCK_REFUSED: &str = r#"{"format_version": "1.26.20", "minecraft:block": {"description": {"identifier": "demo:b"}, "components": []}}"#;

#[test]
fn blocks_two_packs_a_refused_top_block_leaves_the_lower_block_effective() {
    let stack = behavior(&[("blocks/x.json", BLOCK_REFUSED), ("blocks/l.json", BLOCK)]);
    let blocks = stack.blocks_server();
    assert_eq!(
        source(blocks.get(&Id::parse("demo:b"))),
        Some(from_pack(1, "blocks/l.json"))
    );
    assert_eq!(
        refused(blocks.rejected()),
        [(Some(0), "blocks/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(blocks.diagnostics(), "top", "blocks/x.json"),
        ["core/invalid_type"]
    );
}

#[test]
fn blocks_three_packs_a_refused_top_block_leaves_the_middle_block_effective() {
    let stack = behavior(&[
        ("blocks/x.json", BLOCK_REFUSED),
        ("blocks/m.json", BLOCK),
        ("blocks/l.json", BLOCK),
    ]);
    let blocks = stack.blocks_server();
    assert_eq!(
        source(blocks.get(&Id::parse("demo:b"))),
        Some(from_pack(1, "blocks/m.json"))
    );
    assert_eq!(
        refused(blocks.rejected()),
        [(Some(0), "blocks/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(blocks.diagnostics(), "top", "blocks/x.json"),
        ["core/invalid_type"]
    );
}

// ---- voxel shapes ---------------------------------------------------------------------------
// A parse failure skips the file and nothing is registered; the walk continues with the next
// file. Per identifier, the last load wins.
// Present behaviour: fallback. The refused top shape binds nothing; the highest valid shape
// below it is effective.

const SHAPE_PATH: &str = "shapes/shape.json";
const SHAPE: &str = r#"{"format_version": "1.21.110", "minecraft:voxel_shape": {"description": {"identifier": "a:shape"}, "shape": {"boxes": [{"min": [0, 0, 0], "max": [16, 8, 16]}]}}}"#;
/// No `shape`: the document names `a:shape` and is refused.
const SHAPE_REFUSED: &str = r#"{"format_version": "1.21.110", "minecraft:voxel_shape": {"description": {"identifier": "a:shape"}}}"#;

fn a_shape() -> VoxelShapeId {
    VoxelShapeId::new("a:shape").unwrap()
}

#[test]
fn voxel_shape_two_packs_a_refused_top_shape_leaves_the_lower_shape_effective() {
    let stack = behavior_copies(SHAPE_PATH, &[SHAPE_REFUSED, SHAPE]);
    let shapes = stack.voxel_shapes();
    assert_eq!(effective(shapes, &a_shape()), Some("low"));
    assert_eq!(rejected_packs(shapes.rejected()), ["top"]);
    assert_eq!(
        errors_at(shapes.diagnostics(), "top", SHAPE_PATH),
        ["core/missing_required_field", "voxel_shape/failed_to_load"]
    );
}

#[test]
fn voxel_shape_three_packs_a_refused_top_shape_leaves_the_middle_shape_effective() {
    let stack = behavior_copies(SHAPE_PATH, &[SHAPE_REFUSED, SHAPE, SHAPE]);
    let shapes = stack.voxel_shapes();
    assert_eq!(effective(shapes, &a_shape()), Some("middle"));
    assert_eq!(rejected_packs(shapes.rejected()), ["top"]);
    assert_eq!(
        errors_at(shapes.diagnostics(), "top", SHAPE_PATH),
        ["core/missing_required_field", "voxel_shape/failed_to_load"]
    );
}

// ---- items, the stable route --------------------------------------------------------------
// The game says nothing about the stack here; a single file that fails leaves the item
// "failed to load" / "not registered".
// Present behaviour: fallback, as for blocks (top-wins registry, a rejected file takes no part).

/// A valid `demo:i`.
const ITEM: &str = r#"{"format_version": "1.26.30", "minecraft:item": {"description": {"identifier": "demo:i"}, "components": {"minecraft:max_stack_size": 8}}}"#;
/// `demo:i` refused after its identifier is read: `components` is not an object.
const ITEM_REFUSED: &str = r#"{"format_version": "1.26.30", "minecraft:item": {"description": {"identifier": "demo:i"}, "components": []}}"#;

#[test]
fn items_two_packs_a_refused_top_item_leaves_the_lower_item_effective() {
    let stack = behavior(&[("items/x.json", ITEM_REFUSED), ("items/l.json", ITEM)]);
    let items = stack.items();
    assert_eq!(
        source(items.get(&Id::parse("demo:i"))),
        Some(from_pack(1, "items/l.json"))
    );
    assert_eq!(
        refused(items.rejected()),
        [(Some(0), "items/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(items.diagnostics(), "top", "items/x.json"),
        ["item/components_not_object"]
    );
}

#[test]
fn items_three_packs_a_refused_top_item_leaves_the_middle_item_effective() {
    let stack = behavior(&[
        ("items/x.json", ITEM_REFUSED),
        ("items/m.json", ITEM),
        ("items/l.json", ITEM),
    ]);
    let items = stack.items();
    assert_eq!(
        source(items.get(&Id::parse("demo:i"))),
        Some(from_pack(1, "items/m.json"))
    );
    assert_eq!(
        refused(items.rejected()),
        [(Some(0), "items/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(items.diagnostics(), "top", "items/x.json"),
        ["item/components_not_object"]
    );
}

// ---- items, the override gate -------------------------------------------------------------
// Vanilla-item override gates are errors and the item is not registered: a `minecraft:` item
// whose document is below 1.16.100 (legacy format), where the vanilla item exists only as a
// 1.16.100+ (component-format) definition. Base-game packs define the vanilla set. The game does
// not say what stays effective.
// Present behaviour: fallback. The gated override is rejected at the combine step and the
// definition below it stays effective: the base-game pack's, or a valid override between.

/// `minecraft:apple` in the component format.
const APPLE: &str = r#"{"format_version": "1.26.30", "minecraft:item": {"description": {"identifier": "minecraft:apple"}, "components": {"minecraft:max_stack_size": 8}}}"#;
/// `minecraft:apple` in the legacy format: valid alone, refused by the gate above a
/// component-format vanilla apple.
const APPLE_LEGACY: &str = r#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "minecraft:apple"}, "components": {"minecraft:max_stack_size": 4}}}"#;

#[test]
fn items_two_packs_a_gated_top_override_leaves_the_base_game_item_effective() {
    let stack = behavior_with(
        &[
            (PackOrigin::User, "items/x.json", APPLE_LEGACY),
            (PackOrigin::Package, "items/l.json", APPLE),
        ],
        LoadOptions::default(),
    );
    let items = stack.items();
    assert_eq!(
        source(items.get(&Id::parse("minecraft:apple"))),
        Some(from_pack(1, "items/l.json"))
    );
    assert_eq!(
        refused(items.rejected()),
        [(Some(0), "items/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(items.diagnostics(), "top", "items/x.json"),
        ["item/vanilla_is_component_based"]
    );
}

#[test]
fn items_three_packs_a_gated_top_override_leaves_the_middle_override_effective() {
    let stack = behavior_with(
        &[
            (PackOrigin::User, "items/x.json", APPLE_LEGACY),
            (PackOrigin::User, "items/m.json", APPLE),
            (PackOrigin::Package, "items/l.json", APPLE),
        ],
        LoadOptions::default(),
    );
    let items = stack.items();
    assert_eq!(
        source(items.get(&Id::parse("minecraft:apple"))),
        Some(from_pack(1, "items/m.json"))
    );
    assert_eq!(
        refused(items.rejected()),
        [(Some(0), "items/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(items.diagnostics(), "top", "items/x.json"),
        ["item/vanilla_is_component_based"]
    );
}

// ---- recipes ------------------------------------------------------------------------------
// A file that fails to load does not reserve its identifier across packs, so a lower pack's
// recipe with the same identifier still loads.
// Present behaviour: fallback (`TopWinsFallback`, silent). The other case, a recipe without
// tags that loads and reserves its identifier ("No tags specified"), is not a refusal and is
// pinned by `recipe::stack::a_top_recipe_without_tags_still_reserves_its_identifier`.

/// A valid shaped `x:y`.
const RECIPE: &str = r##"{"format_version": "1.12", "minecraft:recipe_shaped": {"description": {"identifier": "x:y"}, "tags": ["crafting_table"], "pattern": ["#"], "key": {"#": {"item": "minecraft:stick"}}, "result": {"item": "minecraft:torch"}}}"##;
/// `x:y` refused after its identifier is read: the required `pattern` is missing.
const RECIPE_REFUSED: &str = r##"{"format_version": "1.12", "minecraft:recipe_shaped": {"description": {"identifier": "x:y"}, "tags": ["crafting_table"], "key": {"#": {"item": "minecraft:stick"}}, "result": {"item": "minecraft:torch"}}}"##;

#[test]
fn recipes_two_packs_a_refused_top_recipe_leaves_the_lower_recipe_effective() {
    let stack = behavior(&[
        ("recipes/x.json", RECIPE_REFUSED),
        ("recipes/l.json", RECIPE),
    ]);
    let recipes = stack.recipes();
    assert_eq!(
        source(recipes.get(RecipeNamespace::Crafting, &Id::parse("x:y"))),
        Some(from_pack(1, "recipes/l.json"))
    );
    assert_eq!(
        refused(recipes.rejected()),
        [(Some(0), "recipes/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(recipes.diagnostics(), "top", "recipes/x.json"),
        ["core/missing_required_field"]
    );
}

#[test]
fn recipes_three_packs_a_refused_top_recipe_leaves_the_middle_recipe_effective() {
    let stack = behavior(&[
        ("recipes/x.json", RECIPE_REFUSED),
        ("recipes/m.json", RECIPE),
        ("recipes/l.json", RECIPE),
    ]);
    let recipes = stack.recipes();
    assert_eq!(
        source(recipes.get(RecipeNamespace::Crafting, &Id::parse("x:y"))),
        Some(from_pack(1, "recipes/m.json"))
    );
    assert_eq!(
        refused(recipes.rejected()),
        [(Some(0), "recipes/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(recipes.diagnostics(), "top", "recipes/x.json"),
        ["core/missing_required_field"]
    );
}

// ---- loot tables --------------------------------------------------------------------------
// The path is loaded from the pack stack. If the parse fails or the root is not an object the
// game logs "Loot table for %s is invalid." and caches nothing.
// Present behaviour: taken. The path belongs to the top pack's copy; when that copy is refused
// the path has no table and no lower copy stands in. Unparsable JSON and a root that is not an
// object are one refusal (`MalformedInput`); the family has no other.

/// The path every pack defines.
const LOOT_PATH: &str = "loot_tables/chests/x.json";
/// A valid table.
const LOOT: &str = r#"{"pools": [{"rolls": 1, "entries": [{"type": "empty"}]}]}"#;
/// A refused table: JSON whose root is not an object.
const LOOT_REFUSED: &str = r#"[{"pools": []}]"#;

#[test]
fn loot_tables_two_packs_a_refused_top_copy_leaves_the_path_without_a_table() {
    let stack = behavior_copies(LOOT_PATH, &[LOOT_REFUSED, LOOT]);
    let tables = stack.loot_tables();
    let path = PackPath::new(LOOT_PATH).expect("a pack path");
    assert_eq!(source(tables.get(&path)), None);
    assert_eq!(tables.iter().count(), 0);
    assert_eq!(
        refused(tables.rejected()),
        [(Some(0), LOOT_PATH.to_owned())]
    );
    assert_eq!(
        errors_at(tables.diagnostics(), "top", LOOT_PATH),
        ["loot/invalid_table"]
    );
}

#[test]
fn loot_tables_three_packs_a_refused_top_copy_leaves_the_path_without_a_table() {
    let stack = behavior_copies(LOOT_PATH, &[LOOT_REFUSED, LOOT, LOOT]);
    let tables = stack.loot_tables();
    let path = PackPath::new(LOOT_PATH).expect("a pack path");
    assert_eq!(source(tables.get(&path)), None);
    assert_eq!(tables.iter().count(), 0);
    assert_eq!(
        refused(tables.rejected()),
        [(Some(0), LOOT_PATH.to_owned())]
    );
    assert_eq!(
        errors_at(tables.diagnostics(), "top", LOOT_PATH),
        ["loot/invalid_table"]
    );
}

// ---- trade tables ---------------------------------------------------------------------------
// Nothing is known of how the packs' copies of a path combine, nor of what a failed copy does
// to a lower one.
// Present behaviour: taken. The top pack's copy of the path is the only one looked at; when
// it is refused the path has no table, whatever the lower packs hold.

const TRADE_PATH: &str = "trading/farmer_trades.json";
const TRADE: &str = r#"{"format_version": "1.21.30", "tiers": [{"total_exp_required": 0, "groups": [{"trades": [{"wants": [{"item": "minecraft:carrot"}], "gives": [{"item": "minecraft:emerald"}]}]}]}]}"#;
/// A tier without a trade group: the copy is refused.
const TRADE_REFUSED: &str = r#"{"format_version": "1.21.30", "tiers": [{"groups": []}]}"#;

/// The name of the pack whose copy of the trade table is effective.
fn effective_table(stack: &PackStack<Behavior>) -> Option<&str> {
    stack
        .trade_tables()
        .get(&PackPath::new(TRADE_PATH).unwrap())
        .map(|d| d.origin().pack.name())
}

#[test]
fn trading_two_packs_a_refused_top_copy_leaves_the_path_without_a_table() {
    let stack = behavior_copies(TRADE_PATH, &[TRADE_REFUSED, TRADE]);
    let tables = stack.trade_tables();
    assert_eq!(effective_table(&stack), None);
    assert_eq!(rejected_packs(tables.rejected()), ["top"]);
    assert_eq!(
        errors_at(tables.diagnostics(), "top", TRADE_PATH),
        ["core/missing_required_field"]
    );
}

#[test]
fn trading_three_packs_a_refused_top_copy_leaves_the_path_without_a_table() {
    let stack = behavior_copies(TRADE_PATH, &[TRADE_REFUSED, TRADE, TRADE]);
    let tables = stack.trade_tables();
    assert_eq!(effective_table(&stack), None);
    assert_eq!(rejected_packs(tables.rejected()), ["top"]);
    assert_eq!(
        errors_at(tables.diagnostics(), "top", TRADE_PATH),
        ["core/missing_required_field"]
    );
}
