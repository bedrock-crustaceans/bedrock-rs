//! The helpers of the behavior-tree tests: the fixtures, a file read alone, the trees built
//! into the game, the findings, and a node as the fixtures' `expected.json` writes it.
//!
//! A fixture is `<name>/pack/behavior_trees/…` (one pack) or
//! `<name>/stack/<index>_<pack>/behavior_trees/…` (index 0 is the highest priority); a fixture
//! without either is the empty stack. Its `expected.json` (the registry after loading) and
//! `expected.toml` (the findings) are checked against a stack by `bedrock_addon`'s tests.

#![allow(dead_code, reason = "each test module uses part of the helpers")]
use bedrock_addon_json::Object;
use bedrock_addon_test_support::files_below;
use std::fmt::Write as _;
use std::path::PathBuf;

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity};
use bedrock_addon_core::document::{Content, Document, Registry, Rejected};
use bedrock_addon_core::id::BehaviorTreeId;
use bedrock_addon_core::load::{LoadContext, LoadOptions, StackCx};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_behavior_tree::{BehaviorTree, LOADER, Node, Param};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::Unknown;
use bedrock_addon_json::Value;

/// The fixture directory of the family.
pub fn fixtures() -> PathBuf {
    bedrock_addon_test_support::fixture::root(env!("CARGO_MANIFEST_DIR"))
}

/// The text of fixture file `path` (relative to the family's fixture directory).
pub fn fixture_text(path: &str) -> String {
    let bytes = std::fs::read(fixtures().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    String::from_utf8(bytes).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// A tree name.
pub fn id(text: &str) -> BehaviorTreeId {
    BehaviorTreeId::parse(text)
}

/// A parameter of `literal` and `key`.
pub fn param<T>(literal: T, key: &str) -> Param<T> {
    Param {
        literal,
        key: key.to_owned(),
    }
}

/// The file `behavior_trees/<file>` of fixture `fixture`'s one pack, parsed alone.
pub fn parse_fixture(fixture: &str, file: &str) -> Result<Document<BehaviorTree>, Rejected> {
    let path = format!("behavior_trees/{file}");
    let bytes = std::fs::read(fixtures().join(fixture).join("pack").join(&path))
        .unwrap_or_else(|e| panic!("{fixture}/{path}: {e}"));
    let path = PackPath::new(&path).unwrap();
    BehaviorTree::parse(&path, &bytes, &LoadContext::detached())
}

/// The file `behavior_trees/<file>` of fixture `fixture`, which must load.
pub fn loaded_fixture(fixture: &str, file: &str) -> Document<BehaviorTree> {
    parse_fixture(fixture, file)
        .unwrap_or_else(|rejected| panic!("rejected:\n{:#?}", rejected.diagnostics))
}

/// The file `behavior_trees/<file>` of fixture `fixture`, which must be rejected.
pub fn rejected_fixture(fixture: &str, file: &str) -> Rejected {
    match parse_fixture(fixture, file) {
        Ok(document) => panic!("loaded:\n{:#?}", document.value()),
        Err(rejected) => rejected,
    }
}

/// The root node of fixture `fixture`'s file `behavior_trees/<file>`, which must load, and its
/// findings.
pub fn fixture_root(fixture: &str, file: &str) -> (Node, Diagnostics) {
    let document = loaded_fixture(fixture, file);
    (document.root.clone(), document.diagnostics().clone())
}

/// Every tree file of every fixture that loads alone, as `(fixture/path, document)`: the files
/// of a fixture's one pack and of each pack of its stack, sorted.
pub fn fixture_trees() -> Vec<(String, Document<BehaviorTree>)> {
    let mut trees = Vec::new();
    for fixture in bedrock_addon_test_support::pack_roots(&fixtures()) {
        let packs = [fixture.join("pack")]
            .into_iter()
            .filter(|pack| pack.is_dir())
            .chain(bedrock_addon_test_support::pack_roots(
                &fixture.join("stack"),
            ));
        for pack in packs {
            for (path, bytes) in files_below(&pack) {
                let tree_file = path.starts_with("behavior_trees/")
                    && std::path::Path::new(&path)
                        .extension()
                        .is_some_and(|extension| extension == "json");
                if !tree_file {
                    continue;
                }
                let label = format!("{}/{path}", fixture.file_name().unwrap().to_string_lossy());
                let pack_path = PackPath::new(&path).unwrap();
                if let Ok(document) =
                    BehaviorTree::parse(&pack_path, &bytes, &LoadContext::detached())
                {
                    trees.push((label, document));
                }
            }
        }
    }
    trees
}

/// The nine trees built into the game: the family's registry of a stack without a tree file.
pub fn built_in_trees() -> Registry<BehaviorTree> {
    let options = LoadOptions::default();
    (LOADER.combine)(Vec::new(), &StackCx::new(&options, &[]))
}

/// Parses `text` as `behavior_trees/test.json`, a file outside any stack.
pub fn parse(text: &str) -> Result<Document<BehaviorTree>, Rejected> {
    let path = PackPath::from_static("behavior_trees/test.json");
    BehaviorTree::parse(&path, text.as_bytes(), &LoadContext::detached())
}

/// `text`, which must load.
pub fn loaded(text: &str) -> Document<BehaviorTree> {
    parse(text).unwrap_or_else(|rejected| panic!("rejected:\n{:#?}", rejected.diagnostics))
}

/// `text`, which must be rejected.
pub fn rejected(text: &str) -> Rejected {
    match parse(text) {
        Ok(document) => panic!(
            "loaded:\n{:#?}\n{:#?}",
            document.value(),
            document.diagnostics()
        ),
        Err(rejected) => rejected,
    }
}

/// A file naming the tree `name` with the root node `root` (JSON text).
pub fn tree_text(name: &str, root: &str) -> String {
    format!(
        r#"{{"minecraft:behavior_tree": {{"minecraft:name": "{name}", "minecraft:root": {root}}}}}"#
    )
}

/// The root node of the tree `{"<node type>": <body>}`, which must load.
pub fn root_of(node: &str) -> (Node, Diagnostics) {
    let document = loaded(&tree_text("t", node));
    (document.root.clone(), document.diagnostics().clone())
}

// ---- findings --------------------------------------------------------------------------------

/// The JSON path of the root node's body members: `…/minecraft:root/<type>`.
pub const ROOT: &str = "minecraft:behavior_tree/minecraft:root";

/// The findings with code `kind` at JSON path `path`.
pub fn at<'d>(diagnostics: &'d Diagnostics, kind: &str, path: &str) -> Vec<&'d Diagnostic> {
    diagnostics
        .iter()
        .filter(|d| d.code.id() == kind && d.location.json_path.to_string() == path)
        .collect()
}

/// Exactly one finding with code `kind` at `path`, at `severity`; returns it.
pub fn one<'d>(
    diagnostics: &'d Diagnostics,
    kind: &str,
    severity: Severity,
    path: &str,
) -> &'d Diagnostic {
    let found = at(diagnostics, kind, path);
    assert_eq!(
        found.len(),
        1,
        "expected one {kind} at `{path}`, found {}:\n{diagnostics:#?}",
        found.len()
    );
    assert_eq!(found[0].severity, severity, "{:#?}", found[0]);
    found[0]
}

/// No finding at all.
pub fn silent(diagnostics: &Diagnostics) {
    assert!(
        diagnostics.is_empty(),
        "unexpected findings:\n{diagnostics:#?}"
    );
}

/// The codes of `diagnostics`, in order.
pub fn kinds(diagnostics: &Diagnostics) -> Vec<&'static str> {
    diagnostics.iter().map(|d| d.code.id()).collect()
}

// ---- a node as `expected.json` writes it -----------------------------------------------------

fn dump_param<T>(param: &Param<T>, literal: impl Fn(&T) -> Value) -> Value {
    let mut out = Object::new();
    out.insert("literal", literal(&param.literal));
    out.insert("key", param.key.as_str());
    out.into()
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "passed as the `Fn(&T)` of `dump_param`"
)]
fn int(value: &i32) -> Value {
    Value::from(i64::from(*value))
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "passed as the `Fn(&T)` of `dump_param`"
)]
fn float(value: &f32) -> Value {
    Value::from(f64::from(*value))
}

#[allow(clippy::ptr_arg, reason = "the literal of a `Param<String>`")]
fn text(value: &String) -> Value {
    Value::from(value.as_str())
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "passed as the `Fn(&T)` of `dump_param`"
)]
fn boolean(value: &bool) -> Value {
    Value::from(*value)
}

fn block_pos(value: &[i32; 3]) -> Value {
    value.iter().map(int).collect::<Vec<_>>().into()
}

fn vec3(value: &[f32; 3]) -> Value {
    value.iter().map(float).collect::<Vec<_>>().into()
}

/// The unknown members the document keeps for the object at `at`, when it keeps any.
fn extra_value(unknown: &Unknown, at: &JsonPath) -> Option<Value> {
    let mut out = Object::new();
    for (key, value) in unknown.members_at(at) {
        out.insert(key, value.clone());
    }
    (!out.is_empty()).then(|| out.into())
}

fn optional_node(node: Option<&Node>, unknown: &Unknown, at: &JsonPath) -> Value {
    node.map_or(Value::NULL, |node| dump_node_in(node, unknown, at))
}

/// [`dump_node_in`] of a node outside a document: it has no unknown members.
pub fn dump_node(node: &Node) -> Value {
    dump_node_in(node, &Unknown::new(), &JsonPath::new())
}

/// A node as `expected.json` writes it: `type`, then the variant's fields by their Rust names,
/// a parameter as `{"literal": …, "key": …}`, and `extra` when the node has unknown members
/// (those `unknown` keeps for its body; `at` is the node's object).
#[allow(clippy::too_many_lines, reason = "one arm per node type")]
pub fn dump_node_in(node: &Node, unknown: &Unknown, at: &JsonPath) -> Value {
    let body = at.child(node.type_name());
    let mut out = Object::new();
    let mut put = |key: &str, value: Value| {
        out.insert(key, value);
    };
    match node {
        Node::Sequence { children } | Node::Selector { children } => {
            put(
                "type",
                Value::from(if matches!(node, Node::Sequence { .. }) {
                    "minecraft:sequence"
                } else {
                    "minecraft:selector"
                }),
            );
            put(
                "children",
                children.as_ref().map_or(Value::NULL, |children| {
                    children
                        .iter()
                        .enumerate()
                        .map(|(index, node)| {
                            dump_node_in(node, unknown, &body.child("children").index(index))
                        })
                        .collect::<Vec<_>>()
                        .into()
                }),
            );
        }
        Node::RepeatUntilSuccess {
            child,
            max_attempts,
        } => {
            put("type", "minecraft:repeat_until_success".into());
            put("max_attempts", dump_param(max_attempts, int));
            put(
                "child",
                optional_node(child.as_deref(), unknown, &body.child("child")),
            );
        }
        Node::RepeatUntilFailure { child } => {
            put("type", "minecraft:repeat_until_failure".into());
            put(
                "child",
                optional_node(child.as_deref(), unknown, &body.child("child")),
            );
        }
        Node::Inverter { child } => {
            put("type", "minecraft:inverter".into());
            put(
                "child",
                optional_node(child.as_deref(), unknown, &body.child("child")),
            );
        }
        Node::Subtree {
            subtree_id,
            data_items,
        } => {
            put("type", "minecraft:subtree".into());
            put("subtree_id", subtree_id.as_str().into());
            let items: Vec<Value> = data_items
                .iter()
                .map(|(from, to)| vec![Value::from(from.as_str()), Value::from(to.as_str())].into())
                .collect();
            put("data_items", items.into());
        }
        Node::ActivateTool { block_pos: pos } => {
            put("type", "minecraft:activate_tool".into());
            put("block_pos", dump_param(pos, block_pos));
        }
        Node::Attack { ticks } => {
            put("type", "minecraft:attack".into());
            put("ticks", dump_param(ticks, int));
        }
        Node::BreakBlock {
            block_pos: pos,
            ticks,
        } => {
            put("type", "minecraft:break_block".into());
            put("block_pos", dump_param(pos, block_pos));
            put("ticks", dump_param(ticks, int));
        }
        Node::ConsumeItem {} => {
            put("type", "minecraft:consume_item".into());
        }
        Node::FindBlock {
            block_name,
            search_radius,
        } => {
            put("type", "minecraft:find_block".into());
            put("block_name", dump_param(block_name, text));
            put("search_radius", dump_param(search_radius, int));
        }
        Node::FindEntity {
            entity_name,
            search_radius,
        } => {
            put("type", "minecraft:find_entity".into());
            put("entity_name", dump_param(entity_name, text));
            put("search_radius", dump_param(search_radius, int));
        }
        Node::Fly {
            should_be_flying,
            throw_if_no_change,
        } => {
            put("type", "minecraft:fly".into());
            put("should_be_flying", dump_param(should_be_flying, boolean));
            put(
                "throw_if_no_change",
                dump_param(throw_if_no_change, boolean),
            );
        }
        Node::GetInteractionPositionForBlock {
            target,
            anchor,
            facing,
            max_search_distance,
        } => {
            put(
                "type",
                "minecraft:get_interaction_position_for_block".into(),
            );
            put("target", dump_param(target, block_pos));
            put("anchor", dump_param(anchor, block_pos));
            put("facing", dump_param(facing, text));
            put("max_search_distance", dump_param(max_search_distance, int));
        }
        Node::Interact { ticks } => {
            put("type", "minecraft:interact".into());
            put("ticks", dump_param(ticks, int));
        }
        Node::LookAt { block_pos: pos } => {
            put("type", "minecraft:look_at".into());
            put("block_pos", dump_param(pos, block_pos));
        }
        Node::LookAtEntity {
            entity_name,
            search_radius,
        } => {
            put("type", "minecraft:look_at_entity".into());
            put("entity_name", dump_param(entity_name, text));
            put("search_radius", dump_param(search_radius, int));
        }
        Node::Move {
            direction,
            second_direction,
            ticks,
        } => {
            put("type", "minecraft:move".into());
            put("direction", dump_param(direction, text));
            put("second_direction", dump_param(second_direction, text));
            put("ticks", dump_param(ticks, int));
        }
        Node::MoveTo {
            pos,
            distance_epsilon,
        } => {
            put("type", "minecraft:move_to".into());
            put("pos", dump_param(pos, vec3));
            put("distance_epsilon", dump_param(distance_epsilon, float));
        }
        Node::PlaceBlock {} => {
            put("type", "minecraft:place_block".into());
        }
        Node::ShootBow { shots } => {
            put("type", "minecraft:shoot_bow".into());
            put("shots", dump_param(shots, int));
        }
        Node::UseEntity {} => {
            put("type", "minecraft:use_entity".into());
        }
        Node::Wait { seconds } => {
            put("type", "minecraft:wait".into());
            put("seconds", dump_param(seconds, int));
        }
        Node::WaitTicks { ticks } => {
            put("type", "minecraft:wait_ticks".into());
            put("ticks", dump_param(ticks, int));
        }
        other => panic!("a node type the dump does not know: {other:?}"),
    }
    if let Some(extra) = extra_value(unknown, &body) {
        put("extra", extra);
    }
    out.into()
}

/// `value` as text with object members sorted and every number as a float, so two values
/// compare by content.
pub fn canon(value: &Value) -> String {
    fn write(value: &Value, indent: usize, out: &mut String) {
        let pad = "  ".repeat(indent);
        if value.is_null() {
            out.push_str("null");
        } else if let Some(flag) = value.as_bool() {
            out.push_str(&flag.to_string());
        } else if let Some(number) = value.as_number() {
            write!(out, "{:?}", number.as_f64()).unwrap();
        } else if let Some(text) = value.as_str() {
            write!(out, "{text:?}").unwrap();
        } else if let Some(array) = value.as_array() {
            out.push('[');
            for element in array {
                write!(out, "\n{pad}  ").unwrap();
                write(element, indent + 1, out);
                out.push(',');
            }
            write!(out, "\n{pad}]").unwrap();
        } else if let Some(object) = value.as_object() {
            let mut members: Vec<(&str, &Value)> = object
                .iter()
                .map(|(key, value)| (key.as_str(), value))
                .collect();
            members.sort_by_key(|(key, _)| *key);
            out.push('{');
            for (key, member) in members {
                write!(out, "\n{pad}  {key:?}: ").unwrap();
                write(member, indent + 1, out);
                out.push(',');
            }
            write!(out, "\n{pad}}}").unwrap();
        } else {
            panic!("not a JSON value: {value:?}");
        }
    }
    let mut out = String::new();
    write(value, 0, &mut out);
    out
}
