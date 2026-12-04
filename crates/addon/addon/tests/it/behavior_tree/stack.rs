//! `bp.behavior_trees()`: every fixture's stack against its golden files, which file's tree a
//! name gets, the built-in trees beside the packs', the walk, and the accessor.

use bedrock_addon::diagnostic::{Code, Severity, codes};
use bedrock_addon::families::behavior_tree::Node;
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, PackStack};

use super::common::*;

/// The nine trees built into the game, in the order they are registered.
const BUILT_INS: [&str; 9] = [
    "activate_tool",
    "break_block",
    "find_block",
    "fly",
    "get_interaction_position_for_block",
    "look_at",
    "move",
    "move_to",
    "place_block",
];

#[test]
fn every_fixture_s_stack_holds_the_trees_of_its_expected_json() {
    for name in fixture_names() {
        assert_registry(&name, fixture_stack(&name).behavior_trees());
    }
}

#[test]
fn every_fixture_s_stack_reports_the_loading_findings_of_its_expected_toml() {
    for name in fixture_names() {
        assert_findings(&name, fixture_stack(&name).behavior_trees());
    }
}

#[test]
fn the_empty_stack_holds_the_nine_built_in_trees() {
    let stack = fixture_stack("built_ins_only");
    let trees = stack.behavior_trees();
    let names: Vec<&str> = trees.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, BUILT_INS);
    assert_eq!(trees.rejected().len(), 0);
}

#[test]
fn the_vanilla_pack_loads_its_22_trees_beside_the_nine_built_in_ones() {
    let stack = fixture_stack("vanilla_1_26_45");
    let trees = stack.behavior_trees();
    assert_eq!(trees.len(), 31);
    assert_eq!(trees.rejected().len(), 0);
    assert!(trees.diagnostics().next().is_none());
}

/// Ours sends no `AddBehaviorTreePacket` on join, as retail 1.26.45; a development server sends
/// one per tree with a non-empty raw text (31 with vanilla's content). Sending is not this
/// crate's, and the packet is not part of this build: what such a server would send is every
/// tree's `raw`, which this pins.
#[test]
fn every_tree_of_the_stack_has_the_raw_text_a_development_server_would_send() {
    let stack = fixture_stack("vanilla_1_26_45");
    let trees = stack.behavior_trees();
    let payloads: Vec<&str> = trees.iter().map(|(_, tree)| tree.raw.as_str()).collect();
    assert_eq!(payloads.len(), 31);
    assert!(payloads.iter().all(|payload| !payload.is_empty()));
}

#[test]
fn a_tree_is_registered_under_its_name_not_its_file_name() {
    let stack = fixture_stack("name_not_file_name");
    let trees = stack.behavior_trees();
    let bar = trees
        .get(&id("bar"))
        .expect("registered under its minecraft:name");
    assert_eq!(bar.origin().path.as_str(), "behavior_trees/foo.json");
    assert_eq!(bar.origin().pack.index(), Some(0));
    assert!(trees.get(&id("foo")).is_none());
    assert!(matches!(bar.root, Node::ConsumeItem { .. }));
    assert_eq!(
        bar.raw,
        fixture_text("name_not_file_name/pack/behavior_trees/foo.json")
    );
    assert_eq!(trees.rejected().len(), 0);
}

#[test]
fn the_pack_trees_come_before_the_built_in_ones() {
    let stack = fixture_stack("name_not_file_name");
    assert_eq!(stack.behavior_trees().iter().next().unwrap().0, &id("bar"));
}

#[test]
fn the_higher_pack_s_tree_wins_and_the_lower_one_is_shadowed() {
    let stack = fixture_stack("higher_pack_wins");
    let trees = stack.behavior_trees();
    let tree = trees.get(&id("chop_wood")).unwrap();
    assert_eq!(tree.origin().pack.index(), Some(0));
    assert!(matches!(tree.root, Node::WaitTicks { .. }));
    let notices: Vec<_> = trees.diagnostics().collect();
    assert_eq!(notices.len(), 1);
    assert!(notices[0].is(&codes::SHADOWED_DEFINITION));
    assert_eq!(notices[0].severity, Severity::Info);
    // at the replaced tree: p1's
    assert_eq!(
        notices[0]
            .location
            .pack
            .as_ref()
            .and_then(bedrock_addon::pack::PackRef::index),
        Some(1)
    );
}

/// The game says nothing of a name two files of one pack give; ours sorts the paths, so the
/// last one wins, and tells of the replaced file with an information.
#[test]
fn the_last_path_of_a_pack_wins_with_an_information() {
    let stack = fixture_stack("same_pack_duplicate");
    let trees = stack.behavior_trees();
    let tree = trees.get(&id("x")).unwrap();
    assert_eq!(tree.origin().path.as_str(), "behavior_trees/b.json");
    assert!(matches!(tree.root, Node::UseEntity { .. }));
    let notices: Vec<_> = trees.diagnostics().collect();
    assert_eq!(notices.len(), 1);
    assert!(notices[0].is(&codes::DUPLICATE_IDENTIFIER));
    assert_eq!(notices[0].severity, Severity::Info);
    assert_eq!(
        notices[0]
            .location
            .path
            .as_ref()
            .map(bedrock_addon::storage::PackPath::as_str),
        Some("behavior_trees/a.json")
    );
}

#[test]
fn a_built_in_tree_replaces_a_pack_tree_of_its_name() {
    let stack = fixture_stack("built_in_wins");
    let trees = stack.behavior_trees();
    let tree = trees.get(&id("move")).unwrap();
    assert!(tree.origin().pack.is_app_data());
    assert!(matches!(tree.root, Node::Move { .. }));
    let notices: Vec<_> = trees.diagnostics().collect();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].code, Code::from(&codes::SHADOWED_BY_BUILTIN));
    assert_eq!(notices[0].severity, Severity::Info);
    assert_eq!(
        notices[0]
            .location
            .path
            .as_ref()
            .map(bedrock_addon::storage::PackPath::as_str),
        Some("behavior_trees/move.json")
    );
    assert_eq!(
        notices[0]
            .location
            .pack
            .as_ref()
            .and_then(bedrock_addon::pack::PackRef::index),
        Some(0)
    );
    // still nine trees; `move` keeps the place the pack's tree gave it, before the other
    // built-in ones
    let names: Vec<&str> = trees.iter().map(|(name, _)| name.as_str()).collect();
    let mut expected = vec!["move"];
    expected.extend(BUILT_INS.iter().filter(|name| **name != "move"));
    assert_eq!(names, expected);
}

/// The sub-folders of `behavior_trees/` are walked.
#[test]
fn a_tree_in_a_sub_folder_is_read() {
    let stack = fixture_stack("non_json_file");
    let trees = stack.behavior_trees();
    let tree = trees.get(&id("x")).unwrap();
    assert_eq!(tree.origin().path.as_str(), "behavior_trees/sub/x.json");
    assert_eq!(trees.rejected().len(), 0);
}

/// Vanilla reads every file of the folder, so `notes.txt` would log "parse error"; ours
/// ignores a file that is no `.json` file, with an information.
#[test]
fn a_file_that_is_not_json_is_ignored_with_an_information() {
    let stack = fixture_stack("non_json_file");
    let trees = stack.behavior_trees();
    let notices: Vec<_> = trees.diagnostics().collect();
    assert_eq!(notices.len(), 1);
    assert!(notices[0].is(&codes::IGNORED_FILE));
    assert_eq!(notices[0].severity, Severity::Info);
    assert_eq!(
        notices[0]
            .location
            .path
            .as_ref()
            .map(bedrock_addon::storage::PackPath::as_str),
        Some("behavior_trees/notes.txt")
    );
}

const WAIT: &str = r#"{"minecraft:wait": {}}"#;
const ATTACK: &str = r#"{"minecraft:attack": {}}"#;
/// A root with two members: the file names its tree and does not load.
const TWO: &str = r#"{"minecraft:wait": {}, "minecraft:attack": {}}"#;

/// The codes and severities of the registry's findings, sorted.
fn notices(stack: &PackStack<Behavior>) -> Vec<(&'static str, Severity)> {
    let mut found: Vec<_> = stack
        .behavior_trees()
        .diagnostics()
        .map(|d| (d.code.id(), d.severity))
        .collect();
    found.sort_by_key(|(name, _)| *name);
    found
}

/// Vanilla collects the names first, the last file walked overwriting an earlier one, and
/// loads each name's file afterwards: a higher pack's file that names the tree and then fails
/// leaves the name without a tree.
#[test]
fn a_failed_higher_file_still_takes_its_name() {
    let stack = stack_of(vec![
        tree_pack(1, &[("x.json", &tree_text("x", TWO))]),
        tree_pack(2, &[("x.json", &tree_text("x", WAIT))]),
    ]);
    let trees = stack.behavior_trees();
    assert!(trees.get(&id("x")).is_none());
    assert_eq!(trees.len(), 9);
    assert_eq!(trees.rejected().len(), 1);
    assert_eq!(trees.rejected()[0].origin.pack.index(), Some(0));
    // the lower tree is told that it is replaced
    assert_eq!(
        notices(&stack),
        [
            ("core/invalid_root", Severity::Error),
            ("core/shadowed_definition", Severity::Info)
        ]
    );
}

#[test]
fn a_failed_last_file_of_a_pack_still_takes_its_name() {
    let stack = stack_of(vec![tree_pack(
        1,
        &[
            ("a.json", &tree_text("x", WAIT)),
            ("b.json", &tree_text("x", TWO)),
        ],
    )]);
    let trees = stack.behavior_trees();
    assert!(trees.get(&id("x")).is_none());
    assert_eq!(
        notices(&stack),
        [
            // ours, an information
            ("core/duplicate_identifier", Severity::Info),
            ("core/invalid_root", Severity::Error)
        ]
    );
}

/// A file without a usable name, or one that is not JSON, names no tree: the lower pack's
/// tree stays.
#[test]
fn a_higher_file_without_a_name_takes_nothing() {
    let stack = stack_of(vec![
        tree_pack(
            1,
            &[(
                "x.json",
                r#"{"minecraft:behavior_tree": {"minecraft:name": "x""#,
            )],
        ),
        tree_pack(2, &[("x.json", &tree_text("x", WAIT))]),
    ]);
    let trees = stack.behavior_trees();
    assert_eq!(trees.get(&id("x")).unwrap().origin().pack.index(), Some(1));
    assert_eq!(
        notices(&stack),
        [("behavior_tree/parse_error", Severity::Error)]
    );
}

#[test]
fn a_lower_pack_never_replaces_a_higher_one() {
    // three packs, the middle one without the tree: the top one wins over the bottom one
    let stack = stack_of(vec![
        tree_pack(1, &[("x.json", &tree_text("x", ATTACK))]),
        tree_pack(2, &[("y.json", &tree_text("y", WAIT))]),
        tree_pack(3, &[("x.json", &tree_text("x", WAIT))]),
    ]);
    let trees = stack.behavior_trees();
    let x = trees.get(&id("x")).unwrap();
    assert_eq!(x.origin().pack.index(), Some(0));
    assert!(matches!(x.root, Node::Attack { .. }));
    assert_eq!(
        notices(&stack),
        [("core/shadowed_definition", Severity::Info)]
    );
    let finding = trees.diagnostics().next().unwrap();
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .and_then(bedrock_addon::pack::PackRef::index),
        Some(2)
    );
}

#[test]
fn a_built_in_tree_wins_over_a_file_that_failed_under_its_name() {
    let stack = stack_of(vec![tree_pack(1, &[("fly.json", &tree_text("fly", TWO))])]);
    let trees = stack.behavior_trees();
    assert!(trees.get(&id("fly")).unwrap().origin().pack.is_app_data());
    // the failed file is rejected already: nothing of a pack was replaced
    assert_eq!(notices(&stack), [("core/invalid_root", Severity::Error)]);
}

#[test]
fn a_pack_tree_that_is_no_built_in_is_not_shadowed_by_one() {
    let stack = stack_of(vec![tree_pack(1, &[("m.json", &tree_text("mover", WAIT))])]);
    assert!(notices(&stack).is_empty());
    assert_eq!(stack.behavior_trees().len(), 10);
}

/// `keep_shadowed` lists what a name's effective tree replaced, top first.
#[test]
fn the_replaced_trees_are_the_layers_of_their_name() {
    let options = LoadOptions {
        keep_shadowed: true,
        ..LoadOptions::default()
    };
    let packs = vec![
        tree_pack(1, &[("move.json", &tree_text("move", ATTACK))]),
        tree_pack(2, &[("move.json", &tree_text("move", WAIT))]),
    ];
    let stack = PackStack::<Behavior>::of(packs, options).unwrap();
    let layers: Vec<_> = stack
        .behavior_trees()
        .layers(&id("move"))
        .map(|tree| tree.origin().pack.index())
        .collect();
    assert_eq!(layers, [None, Some(0), Some(1)]);
    assert_eq!(
        notices(&stack),
        [
            ("core/shadowed_by_builtin", Severity::Info),
            ("core/shadowed_definition", Severity::Info)
        ]
    );
}

#[test]
fn only_the_extension_json_in_lower_case_is_a_tree_file() {
    let stack = stack_of(vec![tree_pack(
        1,
        &[
            ("upper.JSON", &tree_text("upper", WAIT)),
            ("no_extension", &tree_text("bare", WAIT)),
            ("x.json.bak", &tree_text("bak", WAIT)),
            ("ok.json", &tree_text("ok", WAIT)),
        ],
    )]);
    let trees = stack.behavior_trees();
    assert_eq!(trees.len(), 10);
    assert!(trees.get(&id("ok")).is_some());
    assert_eq!(notices(&stack), [("core/ignored_file", Severity::Info); 3]);
}

#[test]
fn files_outside_behavior_trees_are_not_read() {
    let stack = stack_of(vec![pack(
        1,
        vec![
            (
                "behavior_trees_old/x.json".to_owned(),
                tree_text("x", WAIT).into_bytes(),
            ),
            ("x.json".to_owned(), tree_text("x", WAIT).into_bytes()),
        ],
    )]);
    assert_eq!(stack.behavior_trees().len(), 9);
    assert!(notices(&stack).is_empty());
}

#[test]
fn the_accessor_caches_the_collection() {
    let stack = fixture_stack("name_not_file_name");
    assert!(std::ptr::eq(stack.behavior_trees(), stack.behavior_trees()));
}

/// A file that failed is replaced without a notice: it is rejected already, and nothing of
/// it was a tree.
#[test]
fn a_failed_file_that_is_replaced_gets_no_notice() {
    let same_pack = stack_of(vec![tree_pack(
        1,
        &[
            ("a.json", &tree_text("x", TWO)),
            ("b.json", &tree_text("x", WAIT)),
        ],
    )]);
    assert_eq!(
        same_pack
            .behavior_trees()
            .get(&id("x"))
            .unwrap()
            .origin()
            .path
            .as_str(),
        "behavior_trees/b.json"
    );
    assert_eq!(
        notices(&same_pack),
        [("core/invalid_root", Severity::Error)]
    );
    let two_packs = stack_of(vec![
        tree_pack(1, &[("x.json", &tree_text("x", WAIT))]),
        tree_pack(2, &[("x.json", &tree_text("x", TWO))]),
    ]);
    assert_eq!(
        two_packs
            .behavior_trees()
            .get(&id("x"))
            .unwrap()
            .origin()
            .pack
            .index(),
        Some(0)
    );
    assert_eq!(
        notices(&two_packs),
        [("core/invalid_root", Severity::Error)]
    );
}

// A file below `behavior_trees/` that is no `.json` file is reported from the pack's
// file list; a stack load never asks for its bytes.
#[test]
fn a_stack_load_asks_for_the_json_files_only() {
    use bedrock_addon::load::Collection;

    use crate::behavior_tree::responder::Order;

    let tree = tree_text("x", WAIT);
    let top: &[(&str, &[u8])] = &[
        ("behavior_trees/x.json", tree.as_bytes()),
        ("behavior_trees/x.JSON", tree.as_bytes()),
        ("behavior_trees/deep/note.txt", b"a note"),
        ("behavior_trees_old/y.txt", b"elsewhere"),
    ];
    let base: &[(&str, &[u8])] = &[("behavior_trees/picture.png", b"\x89PNG")];
    for order in Order::ALL {
        let (set, asked) = crate::behavior_tree::requests::stack_load(
            "data",
            &[top, base],
            &[Collection::BehaviorTrees],
            order,
        );
        assert_eq!(asked, ["p0/behavior_trees/x.json"], "{order:?}");
        let trees = set.behavior.behavior_trees();
        assert!(trees.get(&id("x")).is_some(), "{order:?}");
        let ignored: Vec<(Option<usize>, &str)> = trees
            .diagnostics()
            .filter(|f| f.code.id() == "core/ignored_file")
            .map(|f| {
                assert_eq!(f.severity, Severity::Info);
                let pack = f
                    .location
                    .pack
                    .as_ref()
                    .and_then(bedrock_addon::pack::PackRef::index);
                (pack, f.location.path.as_ref().unwrap().as_str())
            })
            .collect();
        assert_eq!(
            ignored,
            [
                (Some(1), "behavior_trees/picture.png"),
                (Some(0), "behavior_trees/deep/note.txt"),
                (Some(0), "behavior_trees/x.JSON"),
            ],
            "{order:?}"
        );
    }
}
