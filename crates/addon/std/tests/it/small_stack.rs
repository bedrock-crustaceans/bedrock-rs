//! Loads on a thread with a small stack, in whatever profile the test is built with: a world's
//! two stacks and scripts nested to the parser's bound on 1 MiB, a tree feature on three quarters
//! of it.
//!
//! Guards the stack use of a load. A walk of a version chain that kept every step's value of
//! every starting struct in one frame would take 1.5 MiB for the item chain in an unoptimised
//! build with full debug info, and a `StackSet` that carried its caches inline would be 40 KB a
//! copy; either would overflow the 2 MiB stack of a test thread during the sequential load of
//! a base-game install. The item below is in the legacy format, the start of the longest chain
//! of the crate.
//!
//! Guards the size of a `Feature` too. A tree feature that held every trunk and canopy shape by
//! value would make a `Feature` some 17 KB inline, and the dispatch by payload key keeps one
//! result of that size per feature type in its frame (504 016 bytes for 29 types in an
//! unoptimised build), so the load of one tree feature through a sequential `Driver` would take
//! 1 344 to 1 408 KiB of stack: the base game's load would overflow a 1 MiB thread whenever
//! that thread got a stack of exactly the size it asked for.
//!
//! An overflow aborts the process, and glibc hands a new thread the cached stack of a thread
//! that has ended when that stack is at most four times the size asked for: a test here needs a
//! process of its own, which nextest gives each test, so that no other test's thread lends it
//! more stack than it asks for and hides the overflow.
//!
//! Needs no game files.

use std::fs;
use std::path::Path;

use bedrock_addon::families::script::{ScriptBundle, ScriptPath};
use bedrock_addon::load::{LoadOptions, StackOptions};
use bedrock_addon::pack::{PackOrigin, StackSet, WorldPacks};
use bedrock_addon_std::{DirSource, Driver, Options, Strategy};

/// The stack of the loading thread: half the default of a spawned thread.
const SMALL_STACK: usize = 1024 * 1024;

const BEHAVIOR: &str = "5e1f0a3c-3a61-4b1e-9e0e-3c1f5b0a6d21";
const RESOURCE: &str = "6f2a1b4d-4b72-4c2f-8f1f-4d2a6c1b7e32";

/// A manifest with one module of `module_type`.
fn manifest(name: &str, uuid: &str, module_type: &str, module: &str) -> String {
    format!(
        r#"{{
    "format_version": 2,
    "header": {{
        "name": "{name}",
        "description": "",
        "uuid": "{uuid}",
        "version": [1, 0, 0],
        "min_engine_version": [1, 26, 0]
    }},
    "modules": [{{ "type": "{module_type}", "uuid": "{module}", "version": [1, 0, 0] }}]
}}"#
    )
}

fn write(dir: &Path, path: &str, bytes: &[u8]) {
    let path = dir.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

/// A behaviour pack with one item in the legacy format and one in the 1.20.0 format (the
/// oldest component format a pack outside the base game may use), and a resource pack with
/// one material file.
fn small_world(dir: &Path) {
    write(
        dir,
        "ruby_bp/manifest.json",
        manifest(
            "ruby bp",
            BEHAVIOR,
            "data",
            "9a0d3c1e-3f7b-4c55-8a39-5b8e6c1d2f40",
        )
        .as_bytes(),
    );
    write(
        dir,
        "ruby_bp/items/old_ruby.json",
        br#"{"format_version": "1.10", "minecraft:item": {"description": {"identifier": "demo:old_ruby"}, "components": {"minecraft:max_stack_size": 8, "minecraft:hand_equipped": true}}}"#,
    );
    write(
        dir,
        "ruby_bp/items/ruby.json",
        br#"{"format_version": "1.20.0", "minecraft:item": {"description": {"identifier": "demo:ruby"}, "components": {"minecraft:max_stack_size": 16}}}"#,
    );
    write(
        dir,
        "ruby_rp/manifest.json",
        manifest(
            "ruby rp",
            RESOURCE,
            "resources",
            "0b1e4d2f-4a8c-4d66-9b4a-6c9f7d2e3a51",
        )
        .as_bytes(),
    );
    write(
        dir,
        "ruby_rp/materials/ruby.material",
        br#"{"materials": {"version": "1.0.0", "ruby": {"states": ["Blending"], "vertexShader": "shaders/uv.vertex", "fragmentShader": "shaders/texture.fragment"}}}"#,
    );
}

/// Both stacks of the world in `dir`, every collection loaded on the calling thread.
fn load(dir: &Path) -> StackSet {
    let mut driver = Driver::new(Options::default().with_strategy(Strategy::Sequential)).unwrap();
    let repository = driver
        .repository([DirSource::packs(dir.to_path_buf(), PackOrigin::World)])
        .unwrap();
    let world = WorldPacks::parse(
        Some(format!(r#"[{{"pack_id": "{BEHAVIOR}", "version": [1, 0, 0]}}]"#).as_bytes()),
        Some(format!(r#"[{{"pack_id": "{RESOURCE}", "version": [1, 0, 0]}}]"#).as_bytes()),
    )
    .unwrap();
    driver
        .load_stacks(
            repository.stacks(&world, LoadOptions::default()),
            StackOptions::default(),
        )
        .unwrap()
}

#[test]
fn a_world_loads_on_a_thread_with_one_mebibyte_of_stack() {
    let dir = tempfile::tempdir().unwrap();
    small_world(dir.path());
    let root = dir.path().to_path_buf();
    let (items, material_files) = std::thread::Builder::new()
        .stack_size(SMALL_STACK)
        .spawn(move || {
            let set = load(&root);
            (
                set.behavior.items().len(),
                set.resource.materials().files.len(),
            )
        })
        .unwrap()
        .join()
        .expect("the load does not panic");
    assert_eq!(items, 2, "both items load, each through the item chain");
    assert_eq!(material_files, 1);
}

/// A behaviour pack whose script module starts `scripts/main.js`, with `main` as its text.
fn script_world(dir: &Path, main: &str) {
    write(
        dir,
        "script_bp/manifest.json",
        format!(
            r#"{{
    "format_version": 2,
    "header": {{ "name": "deep bp", "description": "", "uuid": "{BEHAVIOR}", "version": [1, 0, 0],
        "min_engine_version": [1, 21, 0] }},
    "modules": [{{ "type": "script", "language": "javascript", "entry": "scripts/main.js",
        "uuid": "9a0d3c1e-3f7b-4c55-8a39-5b8e6c1d2f40", "version": [1, 0, 0] }}],
    "dependencies": [{{ "module_name": "@minecraft/server", "version": "2.0.0" }}]
}}"#
        )
        .as_bytes(),
    );
    write(dir, "script_bp/scripts/main.js", main.as_bytes());
}

/// What the load of the script world came to.
struct Loaded {
    /// The one file of the bundle was parsed.
    parsed: bool,
    /// `ScriptSyntaxNotChecked` files of the bundle, when it was raised.
    not_checked: Option<u32>,
}

/// Loads the world of [`script_world`] with `main` through the real pipeline, on a thread
/// with one mebibyte of stack: an overflow aborts the process.
fn load_script_world(main: &str) -> Loaded {
    let dir = tempfile::tempdir().unwrap();
    script_world(dir.path(), main);
    let root = dir.path().to_path_buf();
    std::thread::Builder::new()
        .stack_size(SMALL_STACK)
        .spawn(move || {
            let mut driver =
                Driver::new(Options::default().with_strategy(Strategy::Sequential)).unwrap();
            let repository = driver
                .repository([DirSource::packs(root, PackOrigin::World)])
                .unwrap();
            let world = WorldPacks::parse(
                Some(format!(r#"[{{"pack_id": "{BEHAVIOR}", "version": [1, 0, 0]}}]"#).as_bytes()),
                None,
            )
            .unwrap();
            let set = driver
                .load_stacks(
                    repository.stacks(&world, LoadOptions::default()),
                    StackOptions::default(),
                )
                .unwrap();
            let bundles = set.behavior.scripts();
            assert_eq!(bundles.len(), 1, "one pack, one bundle");
            let bundle = &bundles[0];
            let file = &bundle.files[&ScriptPath::new("main.js")];
            Loaded {
                parsed: file.content.as_ref().unwrap().parsed,
                not_checked: bundle.findings().find_map(|finding| {
                    finding
                        .code
                        .args_of(&bedrock_addon::diagnostic::codes::SCRIPT_SYNTAX_NOT_CHECKED)
                        .and_then(|args| args.first()?.parse().ok())
                }),
            }
        })
        .unwrap()
        .join()
        .expect("the load does not abort or panic")
}

/// The scripts that nest `levels` deep, in the three families the parser spends most stack on
/// per unit of the bound's weight: a mix
/// of brackets, a template, a ternary, an arrow and an object method; `new (await …)` in an
/// async function; and a class heritage chain.
fn shapes(levels: usize) -> [(&'static str, String); 3] {
    [
        (
            "mixed",
            format!(
                "x = {}1{};",
                "[(a) => { if (b) return c ? d : `${({ m() { return ".repeat(levels),
                "} })}` }]".repeat(levels)
            ),
        ),
        (
            "new await",
            format!(
                "async function f() {{ x = {}a{}; }}",
                "(new (await ".repeat(levels),
                "))".repeat(levels)
            ),
        ),
        (
            "class heritage",
            format!(
                "{}B{}",
                "class A extends ".repeat(levels),
                " {}".repeat(levels)
            ),
        ),
    ]
}

/// The deepest nesting of each of [`shapes`] the bound admits, found by
/// searching with the load itself. A change of the weights moves them: the tests below say
/// when, and the new depths are the ones to put here.
const DEEPEST: [usize; 3] = [6, 19, 62];

#[test]
fn a_script_as_deep_as_the_bound_admits_loads_on_a_thread_with_one_mebibyte_of_stack() {
    for (k, depth) in DEEPEST.into_iter().enumerate() {
        let (name, source) = shapes(depth).into_iter().nth(k).unwrap();
        let loaded = load_script_world(&source);
        // Without `script-syntax` nothing is parsed; with it the file is, so the load went
        // through the parser at the deepest nesting it is given.
        assert_eq!(
            loaded.parsed,
            ScriptBundle::SYNTAX_CHECKED,
            "{name} at {depth} levels"
        );
        assert_eq!(loaded.not_checked, None, "{name} at {depth} levels");
    }
}

#[test]
fn a_script_one_level_past_the_bound_loads_unparsed_and_says_so() {
    for (k, depth) in DEEPEST.into_iter().enumerate() {
        let (name, source) = shapes(depth + 1).into_iter().nth(k).unwrap();
        let loaded = load_script_world(&source);
        assert!(!loaded.parsed, "{name} at {} levels", depth + 1);
        assert_eq!(
            loaded.not_checked,
            ScriptBundle::SYNTAX_CHECKED.then_some(1),
            "{name} at {} levels",
            depth + 1
        );
    }
}

/// The stack of the loading thread: three quarters of the 1 MiB a world load must pass on, so
/// the load of the largest document keeps a quarter of it free.
const THREE_QUARTERS_OF_A_MEBIBYTE: usize = 768 * 1024;

const TREE_BEHAVIOR: &str = "7a3b2c5e-5c83-4d3f-9a2a-5e3b7d2c8f43";

/// A behaviour pack with one tree feature of vanilla's shape (an acacia trunk and a random
/// spread canopy, as `azalea_tree_feature.json` of the base game has them).
fn tree_world(dir: &Path) {
    let manifest = format!(
        r#"{{
    "format_version": 2,
    "header": {{
        "name": "tree bp",
        "description": "",
        "uuid": "{TREE_BEHAVIOR}",
        "version": [1, 0, 0],
        "min_engine_version": [1, 26, 0]
    }},
    "modules": [{{ "type": "data", "uuid": "8b4c3d6f-6d94-4e4a-8b3b-6f4c8e3d9a54", "version": [1, 0, 0] }}]
}}"#
    );
    let feature = r#"{
    "format_version": "1.13.0",
    "minecraft:tree_feature": {
        "description": { "identifier": "demo:azalea_tree_feature" },
        "acacia_trunk": {
            "trunk_width": 1,
            "trunk_height": { "base": 4, "intervals": [2], "min_height_for_canopy": 3 },
            "trunk_block": { "name": "minecraft:log", "states": { "old_log_type": "oak" } },
            "trunk_lean": {
                "allow_diagonal_growth": true,
                "lean_height": { "range_min": 2, "range_max": 3 },
                "lean_steps": { "range_min": 3, "range_max": 4 },
                "lean_length": { "range_min": 1, "range_max": 2 }
            }
        },
        "random_spread_canopy": {
            "canopy_height": 2,
            "canopy_radius": 3,
            "leaf_placement_attempts": 50,
            "leaf_blocks": [["minecraft:azalea_leaves", 3], ["minecraft:azalea_leaves_flowered", 1]]
        },
        "base_block": ["minecraft:dirt_with_roots"],
        "may_grow_on": ["minecraft:dirt", "minecraft:grass"],
        "may_replace": ["minecraft:air"]
    }
}"#;
    for (path, text) in [
        ("tree_bp/manifest.json", manifest.as_str()),
        ("tree_bp/features/azalea_tree_feature.json", feature),
    ] {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

/// The stacks of the world in `dir`, every collection loaded on the calling thread.
fn load_tree_world(dir: &Path) -> StackSet {
    let mut driver = Driver::new(Options::default().with_strategy(Strategy::Sequential)).unwrap();
    let repository = driver
        .repository([DirSource::packs(dir.to_path_buf(), PackOrigin::World)])
        .unwrap();
    let world = WorldPacks::parse(
        Some(format!(r#"[{{"pack_id": "{TREE_BEHAVIOR}", "version": [1, 0, 0]}}]"#).as_bytes()),
        None,
    )
    .unwrap();
    driver
        .load_stacks(
            repository.stacks(&world, LoadOptions::default()),
            StackOptions::default(),
        )
        .unwrap()
}

#[test]
fn a_tree_feature_loads_on_a_thread_with_three_quarters_of_a_mebibyte_of_stack() {
    let dir = tempfile::tempdir().unwrap();
    tree_world(dir.path());
    let root = dir.path().to_path_buf();
    let (features, rejected) = std::thread::Builder::new()
        .stack_size(THREE_QUARTERS_OF_A_MEBIBYTE)
        .spawn(move || {
            let set = load_tree_world(&root);
            let features = set.behavior.features();
            (features.len(), features.rejected().len())
        })
        .unwrap()
        .join()
        .expect("the load does not panic");
    assert_eq!((features, rejected), (1, 0), "the tree feature loads");
}
