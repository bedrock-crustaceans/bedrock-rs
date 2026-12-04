//! Entities and what drives them: entities, spawn rules, POI types, dialogue scenes, behavior
//! trees, and the behaviour pack's animations and animation controllers.

use bedrock_addon::id::{AnimationRef, BehaviorTreeId, DialogueSceneTag, Id, PoiTypeId};
use bedrock_addon::load::{Experiment, Experiments, LoadOptions};
use bedrock_addon::pack::{Behavior, PackStack};

use super::common::{
    behavior, behavior_copies, behavior_copies_with, effective, errors_at, from_pack, refused,
    rejected_packs, source,
};

// ---- entities -----------------------------------------------------------------------------
// The game says nothing about the stack here; for one file, the entity is skipped.
// Present behaviour: fallback (top-wins registry, a rejected file takes no part). The refused
// file closes with the game's `ERROR: Entity '{}' failed to load from JSON: {}`
// (`DocumentRejected`) after its own error.

/// A valid `demo:e`.
const ENTITY: &str = r#"{"format_version": "1.26.50", "minecraft:entity": {"description": {"identifier": "demo:e"}, "components": {"minecraft:health": {"value": 3}}}}"#;
/// `demo:e` refused after its identifier is read: `components` is not an object.
const ENTITY_REFUSED: &str = r#"{"format_version": "1.26.50", "minecraft:entity": {"description": {"identifier": "demo:e"}, "components": []}}"#;

#[test]
fn entities_two_packs_a_refused_top_entity_leaves_the_lower_entity_effective() {
    let stack = behavior(&[
        ("entities/x.json", ENTITY_REFUSED),
        ("entities/l.json", ENTITY),
    ]);
    let entities = stack.entities_server();
    assert_eq!(
        source(entities.get(&Id::parse("demo:e"))),
        Some(from_pack(1, "entities/l.json"))
    );
    assert_eq!(
        refused(entities.rejected()),
        [(Some(0), "entities/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(entities.diagnostics(), "top", "entities/x.json"),
        ["core/invalid_type", "entity_server/failed_to_load"]
    );
}

#[test]
fn entities_three_packs_a_refused_top_entity_leaves_the_middle_entity_effective() {
    let stack = behavior(&[
        ("entities/x.json", ENTITY_REFUSED),
        ("entities/m.json", ENTITY),
        ("entities/l.json", ENTITY),
    ]);
    let entities = stack.entities_server();
    assert_eq!(
        source(entities.get(&Id::parse("demo:e"))),
        Some(from_pack(1, "entities/m.json"))
    );
    assert_eq!(
        refused(entities.rejected()),
        [(Some(0), "entities/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(entities.diagnostics(), "top", "entities/x.json"),
        ["core/invalid_type", "entity_server/failed_to_load"]
    );
}

// ---- spawn rules --------------------------------------------------------------------------
// A later document with the same identifier replaces the earlier one; with the pack stack read
// bottom to top the top pack wins (inferred). Nothing is known about a top document that fails.
// Present behaviour: fallback (top-wins registry, a rejected file takes no part). The only
// error-level refusal the family has is the version gate; its other "not registered" case
// (an empty or unknown `population_control`) is a warning on a
// document that loads and is not pinned here.

/// Valid rules of `x:pig`.
const SPAWN: &str = r#"{"format_version": "1.8.0", "minecraft:spawn_rules": {"description": {"identifier": "x:pig", "population_control": "animal"}, "conditions": [{"minecraft:weight": {"default": 9}}]}}"#;
/// Rules of `x:pig` refused by the version gate: no parser for 9.9.9.
const SPAWN_REFUSED: &str = r#"{"format_version": "9.9.9", "minecraft:spawn_rules": {"description": {"identifier": "x:pig", "population_control": "animal"}, "conditions": [{"minecraft:weight": {"default": 9}}]}}"#;

#[test]
fn spawn_rules_two_packs_a_refused_top_file_leaves_the_lower_rule_effective() {
    let stack = behavior(&[
        ("spawn_rules/x.json", SPAWN_REFUSED),
        ("spawn_rules/l.json", SPAWN),
    ]);
    let rules = stack.spawn_rules();
    assert_eq!(
        source(rules.get(&Id::parse("x:pig"))),
        Some(from_pack(1, "spawn_rules/l.json"))
    );
    assert_eq!(
        refused(rules.rejected()),
        [(Some(0), "spawn_rules/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(rules.diagnostics(), "top", "spawn_rules/x.json"),
        ["core/no_parser_for_version", "spawn_rules/failed_rules"]
    );
}

#[test]
fn spawn_rules_three_packs_a_refused_top_file_leaves_the_middle_rule_effective() {
    let stack = behavior(&[
        ("spawn_rules/x.json", SPAWN_REFUSED),
        ("spawn_rules/m.json", SPAWN),
        ("spawn_rules/l.json", SPAWN),
    ]);
    let rules = stack.spawn_rules();
    assert_eq!(
        source(rules.get(&Id::parse("x:pig"))),
        Some(from_pack(1, "spawn_rules/m.json"))
    );
    assert_eq!(
        refused(rules.rejected()),
        [(Some(0), "spawn_rules/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(rules.diagnostics(), "top", "spawn_rules/x.json"),
        ["core/no_parser_for_version", "spawn_rules/failed_rules"]
    );
}

// ---- POI types ------------------------------------------------------------------------------
//
// A failing file is skipped and the walk continues. Across packs the last load wins per
// identifier, with the stack walked lowest priority first.
// Present behaviour: fallback. The refused top type registers nothing; the highest valid type
// below it is effective.

const POI_PATH: &str = "poi/blocks/forge.json";
const POI: &str = r#"{"format_version": "1.26.40", "minecraft:poi_block": {"description": {"identifier": "test:forge"}, "blocks": ["minecraft:anvil"]}}"#;
/// No `blocks`: the document names `test:forge` and is refused.
const POI_REFUSED: &str = r#"{"format_version": "1.26.40", "minecraft:poi_block": {"description": {"identifier": "test:forge"}}}"#;

/// The stack with the `poi` experiment on (without it no POI file is read).
fn poi_stack(texts: &[&str]) -> PackStack<Behavior> {
    let mut experiments = Experiments::new();
    experiments.insert(Experiment::Poi);
    let options = LoadOptions {
        experiments,
        ..LoadOptions::default()
    };
    behavior_copies_with(POI_PATH, texts, options)
}

fn forge() -> PoiTypeId {
    PoiTypeId::parse("test:forge")
}

#[test]
fn poi_two_packs_a_refused_top_type_leaves_the_lower_type_effective() {
    let stack = poi_stack(&[POI_REFUSED, POI]);
    let poi = stack.poi();
    assert_eq!(effective(&poi.types, &forge()), Some("low"));
    assert_eq!(rejected_packs(poi.types.rejected()), ["top"]);
    assert_eq!(
        errors_at(poi.diagnostics(), "top", POI_PATH),
        // The cause, then the loader's closing line "Failed to load POI Type".
        ["core/missing_required_field", "poi/failed_to_load"]
    );
}

#[test]
fn poi_three_packs_a_refused_top_type_leaves_the_middle_type_effective() {
    let stack = poi_stack(&[POI_REFUSED, POI, POI]);
    let poi = stack.poi();
    assert_eq!(effective(&poi.types, &forge()), Some("middle"));
    assert_eq!(rejected_packs(poi.types.rejected()), ["top"]);
    assert_eq!(
        errors_at(poi.diagnostics(), "top", POI_PATH),
        // The cause, then the loader's closing line "Failed to load POI Type".
        ["core/missing_required_field", "poi/failed_to_load"]
    );
}

// ---- dialogue scenes ------------------------------------------------------------------------
//
// A tag that is already stored is rejected with a message, so across packs the first visited,
// i.e. the lowest-priority pack, keeps the scene. Scene errors skip that scene.
// Present behaviour: fallback. A skipped scene of the lowest pack stores nothing, so the tag
// goes to the next pack above it that has a valid scene; a valid scene above that one gets
// the "already exists" error (`DuplicateIdentifier`).

const DIALOGUE_PATH: &str = "dialogue/a.json";
const DIALOGUE: &str = r#"{"format_version": "1.14.0", "minecraft:npc_dialogue": {"scenes": [{"scene_tag": "a", "text": "x"}]}}"#;
/// No `text`: the scene names the tag `a` and is skipped.
const DIALOGUE_REFUSED: &str =
    r#"{"format_version": "1.14.0", "minecraft:npc_dialogue": {"scenes": [{"scene_tag": "a"}]}}"#;

fn scene_a() -> DialogueSceneTag {
    DialogueSceneTag::parse("a")
}

#[test]
fn dialogue_two_packs_a_skipped_lowest_scene_leaves_the_higher_scene_effective() {
    let stack = behavior_copies(DIALOGUE_PATH, &[DIALOGUE, DIALOGUE_REFUSED]);
    let scenes = stack.dialogue();
    assert_eq!(effective(scenes, &scene_a()), Some("top"));
    assert_eq!(rejected_packs(scenes.rejected()), ["low"]);
    assert_eq!(
        errors_at(scenes.diagnostics(), "low", DIALOGUE_PATH),
        ["dialogue/no_text"]
    );
}

#[test]
fn dialogue_three_packs_a_skipped_lowest_scene_leaves_the_middle_scene_effective() {
    let stack = behavior_copies(DIALOGUE_PATH, &[DIALOGUE, DIALOGUE, DIALOGUE_REFUSED]);
    let scenes = stack.dialogue();
    assert_eq!(effective(scenes, &scene_a()), Some("middle"));
    assert_eq!(rejected_packs(scenes.rejected()), ["low"]);
    assert_eq!(
        errors_at(scenes.diagnostics(), "low", DIALOGUE_PATH),
        ["dialogue/no_text"]
    );
    // The top pack's scene is told that the middle one keeps the tag.
    assert_eq!(
        errors_at(scenes.diagnostics(), "top", DIALOGUE_PATH),
        ["dialogue/duplicate"]
    );
}

// ---- behavior trees -------------------------------------------------------------------------
//
// The tree's name is assigned into a map of name to path and pack, overwriting the path and
// pack unconditionally; for every map entry the file is read again and loaded as a tree. A
// `minecraft:root` that is missing, not an object, or not exactly one member leaves the tree
// not registered, with no message; a JSON syntax error skips the file.
// Present behaviour, two kinds. A top file that names its tree and then fails: taken (the
// name has no tree, whatever the lower packs hold). A top file that is refused before it
// names a tree (not JSON): fallback (the highest valid tree below it is effective).

const TREE_PATH: &str = "behavior_trees/x.json";
const TREE: &str = r#"{"minecraft:behavior_tree": {"minecraft:name": "x", "minecraft:root": {"minecraft:wait": {}}}}"#;
/// A root of two nodes: the file names the tree `x` and is refused.
const TREE_REFUSED: &str = r#"{"minecraft:behavior_tree": {"minecraft:name": "x", "minecraft:root": {"minecraft:wait": {}, "minecraft:attack": {}}}}"#;
/// Not JSON: the file is refused before it names a tree.
const TREE_UNREADABLE: &str = r#"{"minecraft:behavior_tree": {"minecraft:name": "x""#;

fn tree_x() -> BehaviorTreeId {
    BehaviorTreeId::parse("x")
}

#[test]
fn behavior_tree_two_packs_a_refused_top_tree_takes_the_name_from_the_lower_tree() {
    let stack = behavior_copies(TREE_PATH, &[TREE_REFUSED, TREE]);
    let trees = stack.behavior_trees();
    assert_eq!(effective(trees, &tree_x()), None);
    assert_eq!(rejected_packs(trees.rejected()), ["top"]);
    assert_eq!(
        errors_at(trees.diagnostics(), "top", TREE_PATH),
        ["core/invalid_root"]
    );
}

#[test]
fn behavior_tree_three_packs_a_refused_top_tree_takes_the_name_from_both_lower_trees() {
    let stack = behavior_copies(TREE_PATH, &[TREE_REFUSED, TREE, TREE]);
    let trees = stack.behavior_trees();
    assert_eq!(effective(trees, &tree_x()), None);
    assert_eq!(rejected_packs(trees.rejected()), ["top"]);
    assert_eq!(
        errors_at(trees.diagnostics(), "top", TREE_PATH),
        ["core/invalid_root"]
    );
}

#[test]
fn behavior_tree_two_packs_an_unreadable_top_file_leaves_the_lower_tree_effective() {
    let stack = behavior_copies(TREE_PATH, &[TREE_UNREADABLE, TREE]);
    let trees = stack.behavior_trees();
    assert_eq!(effective(trees, &tree_x()), Some("low"));
    assert_eq!(rejected_packs(trees.rejected()), ["top"]);
    assert_eq!(
        errors_at(trees.diagnostics(), "top", TREE_PATH),
        ["behavior_tree/parse_error"]
    );
}

#[test]
fn behavior_tree_three_packs_an_unreadable_top_file_leaves_the_middle_tree_effective() {
    let stack = behavior_copies(TREE_PATH, &[TREE_UNREADABLE, TREE, TREE]);
    let trees = stack.behavior_trees();
    assert_eq!(effective(trees, &tree_x()), Some("middle"));
    assert_eq!(rejected_packs(trees.rejected()), ["top"]);
    assert_eq!(
        errors_at(trees.diagnostics(), "top", TREE_PATH),
        ["behavior_tree/parse_error"]
    );
}

// ---- behaviour-pack animations --------------------------------------------------------------
//
// Every failure skips the whole file (invalid JSON, a version rejection, a failed upgrade, any
// schema error including an unknown member); nothing loads with defaults, and an earlier
// pack's entry with the same identifier survives.
// Present behaviour: fallback. The highest valid animation below the refused file is
// effective.

const ANIMATION_PATH: &str = "animations/x.json";
const ANIMATION: &str =
    r#"{"format_version": "1.8.0", "animations": {"animation.x": {"animation_length": 1.0}}}"#;
/// An unknown member of the animation: the whole file is refused.
const ANIMATION_REFUSED: &str = r#"{"format_version": "1.8.0", "animations": {"animation.x": {"animation_length": 1.0, "foo": 1}}}"#;

fn animation_x() -> AnimationRef {
    AnimationRef::parse("animation.x")
}

#[test]
fn animation_two_packs_a_refused_top_file_leaves_the_lower_animation_effective() {
    let stack = behavior_copies(ANIMATION_PATH, &[ANIMATION_REFUSED, ANIMATION]);
    let animations = stack.animations();
    assert_eq!(effective(animations, &animation_x()), Some("low"));
    assert_eq!(rejected_packs(animations.rejected()), ["top"]);
    assert_eq!(
        errors_at(animations.diagnostics(), "top", ANIMATION_PATH),
        ["core/child_not_valid"]
    );
}

#[test]
fn animation_three_packs_a_refused_top_file_leaves_the_middle_animation_effective() {
    let stack = behavior_copies(ANIMATION_PATH, &[ANIMATION_REFUSED, ANIMATION, ANIMATION]);
    let animations = stack.animations();
    assert_eq!(effective(animations, &animation_x()), Some("middle"));
    assert_eq!(rejected_packs(animations.rejected()), ["top"]);
    assert_eq!(
        errors_at(animations.diagnostics(), "top", ANIMATION_PATH),
        ["core/child_not_valid"]
    );
}

// ---- behaviour-pack animation controllers ---------------------------------------------------
//
// As for animations (both loaders): every failure skips the whole file, and an earlier pack's
// entry with the same identifier survives.
// Present behaviour: fallback. The highest valid controller below the refused file is
// effective.

const CONTROLLER_PATH: &str = "animation_controllers/x.json";
const CONTROLLER: &str = r#"{"format_version": "1.10.0", "animation_controllers": {"controller.animation.x": {"states": {"default": {}}}}}"#;
/// An unknown member of the controller: the whole file is refused.
const CONTROLLER_REFUSED: &str = r#"{"format_version": "1.10.0", "animation_controllers": {"controller.animation.x": {"states": {"default": {}}, "foo": 1}}}"#;

fn controller_x() -> AnimationRef {
    AnimationRef::parse("controller.animation.x")
}

#[test]
fn animation_controller_two_packs_a_refused_top_file_leaves_the_lower_controller_effective() {
    let stack = behavior_copies(CONTROLLER_PATH, &[CONTROLLER_REFUSED, CONTROLLER]);
    let controllers = stack.animation_controllers();
    assert_eq!(effective(controllers, &controller_x()), Some("low"));
    assert_eq!(rejected_packs(controllers.rejected()), ["top"]);
    assert_eq!(
        errors_at(controllers.diagnostics(), "top", CONTROLLER_PATH),
        ["core/child_not_valid"]
    );
}

#[test]
fn animation_controller_three_packs_a_refused_top_file_leaves_the_middle_controller_effective() {
    let stack = behavior_copies(
        CONTROLLER_PATH,
        &[CONTROLLER_REFUSED, CONTROLLER, CONTROLLER],
    );
    let controllers = stack.animation_controllers();
    assert_eq!(effective(controllers, &controller_x()), Some("middle"));
    assert_eq!(rejected_packs(controllers.rejected()), ["top"]);
    assert_eq!(
        errors_at(controllers.diagnostics(), "top", CONTROLLER_PATH),
        ["core/child_not_valid"]
    );
}
