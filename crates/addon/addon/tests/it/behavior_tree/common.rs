//! The stack helpers of the behavior-tree tests: the family's fixtures, packs from memory or
//! from a fixture, the stacks of them, and the two golden files of a fixture: `expected.json`
//! (the registry after loading: name → parsed tree and raw text, the nine built-in trees
//! included) and `expected.toml` (the findings: kind, severity, pack, file, path and, for a
//! text of vanilla's, the message).
//!
//! A fixture is `<name>/pack/behavior_trees/…` (one pack) or
//! `<name>/stack/<index>_<pack>/behavior_trees/…` (index 0 is the highest priority); a fixture
//! without either is the empty stack. The `expected.json` files were produced from the
//! family's tables by a second implementation written before the reader; the tests compare
//! the loaded registry against them. Writing a node as `expected.json` does is also a helper
//! of the family crate's tests, which check the node catalogue with it.

#![allow(dead_code, reason = "each test module uses part of the helpers")]

use std::fmt::Write as _;
use std::path::PathBuf;

use bedrock_addon::diagnostic::{Diagnostic, Phase};
use bedrock_addon::document::{Document, Registry};
use bedrock_addon::families::behavior_tree::{BehaviorTree, Node, Param};
use bedrock_addon::id::BehaviorTreeId;
use bedrock_addon::json::{JsonPath, Object, Unknown, Value};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{Behavior, OpenOptions, Pack, PackOrigin, PackStack};
use bedrock_addon::storage::PackPath;
use bedrock_addon_test_support::files_below;
use bytes::Bytes;
use uuid::Uuid;

/// The behavior-tree family's fixtures.
pub fn fixtures() -> PathBuf {
    bedrock_addon_test_support::fixture::of("families/behavior_tree")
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

/// A file naming the tree `name` with the root node `root` (JSON text).
pub fn tree_text(name: &str, root: &str) -> String {
    format!(
        r#"{{"minecraft:behavior_tree": {{"minecraft:name": "{name}", "minecraft:root": {root}}}}}"#
    )
}

/// A behaviour pack `n`, opened from memory, holding `files` (pack-relative paths).
pub fn pack(n: u128, files: Vec<(String, Vec<u8>)>) -> Pack {
    let uuid = Uuid::from_u128(n);
    let module = Uuid::from_u128(n ^ (0xabcd_u128 << 64));
    let manifest = format!(
        r#"{{"format_version": 2, "header": {{"name": "bp {n}", "description": "", "uuid": "{uuid}", "version": [1, 0, 0], "min_engine_version": [1, 21, 0]}}, "modules": [{{"type": "data", "uuid": "{module}", "version": [1, 0, 0]}}]}}"#
    );
    let mut all: Vec<(PackPath, Bytes)> = vec![(
        PackPath::from_static("manifest.json"),
        Bytes::from(manifest),
    )];
    all.extend(
        files
            .into_iter()
            .map(|(path, bytes)| (PackPath::new(&path).unwrap(), Bytes::from(bytes))),
    );
    let options = OpenOptions {
        origin: PackOrigin::Unknown,
        ..OpenOptions::default()
    };
    Pack::from_files(all, &options).expect("the pack opens")
}

/// A pack holding the files `(path below behavior_trees/, text)`.
pub fn tree_pack(n: u128, files: &[(&str, &str)]) -> Pack {
    pack(
        n,
        files
            .iter()
            .map(|(path, text)| (format!("behavior_trees/{path}"), text.as_bytes().to_vec()))
            .collect(),
    )
}

/// The packs of fixture `name`, top first.
pub fn fixture_packs(name: &str) -> Vec<Pack> {
    let fixture = fixtures().join(name);
    let single = fixture.join("pack");
    if single.is_dir() {
        return vec![pack(1, files_below(&single))];
    }
    let stack = fixture.join("stack");
    if !stack.is_dir() {
        return Vec::new();
    }
    let mut roots: Vec<PathBuf> = std::fs::read_dir(&stack)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    roots.sort();
    roots
        .iter()
        .enumerate()
        .map(|(index, root)| {
            let folder = root.file_name().unwrap().to_string_lossy().into_owned();
            assert!(
                folder.starts_with(&format!("{index}_")),
                "{folder}: stack folders are <index>_<pack>, index 0 the highest priority"
            );
            pack(index as u128 + 1, files_below(root))
        })
        .collect()
}

/// A behaviour stack of `packs`, top first.
pub fn stack_of(packs: Vec<Pack>) -> PackStack<Behavior> {
    PackStack::<Behavior>::of(packs, LoadOptions::default()).unwrap()
}

/// The behaviour stack of fixture `name`.
pub fn fixture_stack(name: &str) -> PackStack<Behavior> {
    stack_of(fixture_packs(name))
}

/// The name of every fixture, sorted. The `determinism` folder is the family's fragment of the
/// determinism tests' pack, not a fixture with expected files.
pub fn fixture_names() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(fixtures())
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name != "determinism")
        .collect();
    names.sort();
    names
}

// ---- expected.json ---------------------------------------------------------------------------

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

/// A tree as `expected.json` writes it: `root`, `raw`, and `extra` / `root_extra` when it has
/// unknown members.
pub fn dump_tree(document: &Document<BehaviorTree>) -> Value {
    let unknown = document.unknown();
    let payload = JsonPath::of_keys(["minecraft:behavior_tree"]);
    let mut out = Object::new();
    out.insert(
        "root",
        dump_node_in(&document.root, unknown, &payload.child("minecraft:root")),
    );
    out.insert("raw", document.raw.as_str());
    if let Some(extra) = extra_value(unknown, &payload) {
        out.insert("extra", extra);
    }
    if let Some(root_extra) = extra_value(unknown, &JsonPath::new()) {
        out.insert("root_extra", root_extra);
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

/// The registry as `expected.json` writes it: every effective tree by name.
pub fn dump_registry(registry: &Registry<BehaviorTree>) -> Value {
    let mut out = Object::new();
    for (name, document) in registry {
        assert_eq!(
            name, &document.name,
            "a tree is registered under its minecraft:name"
        );
        out.insert(name.as_str(), dump_tree(document));
    }
    out.into()
}

/// The registry equals fixture `name`'s `expected.json`.
pub fn assert_registry(name: &str, registry: &Registry<BehaviorTree>) {
    let expected: Value =
        bedrock_addon_json::from_str_jsonc(&fixture_text(&format!("{name}/expected.json")))
            .unwrap_or_else(|e| panic!("{name}/expected.json: {e}"));
    let entries = expected.as_object().expect("an object by tree name").len();
    assert_eq!(
        registry.len(),
        entries,
        "{name}: the registry has {} trees, expected.json {entries}: {:?}",
        registry.len(),
        registry
            .iter()
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>()
    );
    let (found, wanted) = (canon(&dump_registry(registry)), canon(&expected));
    assert!(
        found == wanted,
        "{name}: the registry differs from expected.json\n--- loaded ---\n{found}\n--- expected ---\n{wanted}"
    );
}

// ---- expected.toml ---------------------------------------------------------------------------

/// One `[[diagnostic]]` of an `expected.toml`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Finding {
    /// The file, pack-relative.
    pub file: String,
    /// The JSON path, segments joined with `/`.
    pub path: String,
    /// The code's name.
    pub kind: String,
    /// `info`, `warning` or `error`.
    pub severity: String,
    /// The stack index of the pack (0 when the table has no `pack`).
    pub pack: usize,
    /// The message, compared only where the table gives one (a text of vanilla's).
    pub message: Option<String>,
    /// `link` for a finding of the link pass; a loading finding has no `phase`.
    pub link: bool,
}

impl Finding {
    /// What two findings are ordered and compared by; the message only when `with_message`.
    fn key(&self, with_message: bool) -> (&str, &str, &str, &str, usize, Option<&str>) {
        (
            &self.file,
            &self.path,
            &self.kind,
            &self.severity,
            self.pack,
            self.message.as_deref().filter(|_| with_message),
        )
    }
}

/// `found` equals `wanted`, in any order; a message is compared where `wanted` gives one.
pub fn same_findings(found: &mut [Finding], wanted: &mut [Finding]) -> bool {
    found.sort_by(|a, b| a.key(false).cmp(&b.key(false)));
    wanted.sort_by(|a, b| a.key(false).cmp(&b.key(false)));
    found.len() == wanted.len()
        && found.iter().zip(wanted.iter()).all(|(found, wanted)| {
            let with_message = wanted.message.is_some();
            found.key(with_message) == wanted.key(with_message)
        })
}

/// The `[[diagnostic]]` tables of an `expected.toml`: `key = "string"` and `pack = <index>`
/// lines, `#` comments.
pub fn read_findings(toml: &str) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    for line in toml.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[diagnostic]]" {
            out.push(Finding::default());
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .unwrap_or_else(|| panic!("not `key = value`: {line}"));
        let (key, value) = (key.trim(), value.trim());
        let finding = out
            .last_mut()
            .unwrap_or_else(|| panic!("`{line}` before the first [[diagnostic]]"));
        // A TOML basic string has JSON's escapes.
        let string = || -> String {
            let json = bedrock_addon_json::from_str_jsonc(value)
                .unwrap_or_else(|e| panic!("`{line}`: {e}"));
            bedrock_addon_core::schema::read_value::<String>(&json)
                .unwrap_or_else(|| panic!("`{line}`: not a string"))
        };
        match key {
            "kind" => finding.kind = string(),
            "severity" => finding.severity = string(),
            "file" => finding.file = string(),
            "path" => finding.path = string(),
            "message" => finding.message = Some(string()),
            "phase" => {
                assert_eq!(string(), "link", "`{line}`: the only phase written is link");
                finding.link = true;
            }
            "pack" => finding.pack = value.parse().unwrap_or_else(|e| panic!("`{line}`: {e}")),
            other => panic!("unknown key `{other}` in `{line}`"),
        }
    }
    out
}

/// A finding of the registry in `expected.toml`'s terms.
pub fn finding_of(diagnostic: &Diagnostic) -> Finding {
    Finding {
        file: diagnostic
            .location
            .path
            .as_ref()
            .map_or_default(|path| path.as_str().to_owned()),
        path: diagnostic.location.json_path.to_string(),
        kind: diagnostic.code.id().to_owned(),
        severity: diagnostic.severity.to_string(),
        pack: diagnostic
            .location
            .pack
            .as_ref()
            .and_then(bedrock_addon_core::pack_identity::PackRef::index)
            .unwrap_or(usize::MAX),
        message: Some(diagnostic.code.to_string()),
        link: diagnostic.phase == Phase::Link,
    }
}

/// The findings of fixture `name`'s `expected.toml`: the link pass's, or the loading ones.
pub fn expected_findings(name: &str, link: bool) -> Vec<Finding> {
    read_findings(&fixture_text(&format!("{name}/expected.toml")))
        .into_iter()
        .filter(|finding| finding.link == link)
        .collect()
}

/// The registry's findings equal the loading findings of fixture `name`'s `expected.toml`, in
/// any order.
pub fn assert_findings(name: &str, registry: &Registry<BehaviorTree>) {
    let mut wanted = expected_findings(name, false);
    let mut found: Vec<Finding> = registry.diagnostics().map(finding_of).collect();
    assert!(
        same_findings(&mut found, &mut wanted),
        "{name}: the findings differ from expected.toml\n--- loaded ---\n{found:#?}\n--- expected ---\n{wanted:#?}"
    );
}
