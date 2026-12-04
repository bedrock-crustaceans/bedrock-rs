//! Which files of a stack are attachables: the folders read, a file that is a client entity or
//! both, and a file too deep to peek at.

use bedrock_addon::diagnostic::{Code, Kind, Severity};
use bedrock_addon::document::{Document, Registry};
use bedrock_addon::families::attachable::{Attachable, Condition, ItemBindingEntry, ItemBindings};
use bedrock_addon::id::AttachableId;
use bedrock_addon::pack::StackSet;

use crate::attachable::common::*;
use crate::attachable::stacks::*;

fn attachables(set: &StackSet) -> &Registry<Attachable> {
    set.resource.attachables()
}

fn get<'s>(set: &'s StackSet, identifier: &str) -> Option<&'s Document<Attachable>> {
    attachables(set).get(&AttachableId::parse(identifier))
}

/// A 1.10.0 attachable `identifier` with `members`, at `min_engine_version` `mev` when given.
fn named(identifier: &str, mev: Option<&str>, members: &str) -> String {
    let mut parts = vec![format!(r#""identifier": "{identifier}""#)];
    parts.extend(mev.map(|v| format!(r#""min_engine_version": "{v}""#)));
    if !members.is_empty() {
        parts.push(members.to_owned());
    }
    doc("1.10.0", &format!("{{{}}}", parts.join(", ")))
}

/// One binding as `sequence item -> attachable [condition] @pack/file`, `!` when shadowed.
fn shown(entry: &ItemBindingEntry) -> String {
    let condition = match &entry.condition {
        Condition::Always => "always".to_owned(),
        Condition::Molang(source) => format!("`{}`", source.as_str()),
        other => panic!("{other:?}"),
    };
    format!(
        "{} {} -> {} [{condition}] @{}/{}{}",
        entry.sequence,
        entry.item,
        entry.attachable,
        entry.pack.name(),
        entry.file,
        if entry.shadowed { " !" } else { "" }
    )
}

/// The bindings of `item` across the stack, in the order vanilla gathered them.
fn bindings_of(set: &StackSet, item: &str) -> Vec<String> {
    ItemBindings::from_registry(attachables(set))
        .get(item)
        .iter()
        .map(|entry| shown(entry))
        .collect()
}

/// The findings whose code `keep` accepts, as `severity pack/path json_path`.
fn found_by(set: &StackSet, keep: impl Fn(&Code) -> bool) -> Vec<String> {
    attachables(set)
        .diagnostics()
        .filter(|f| keep(&f.code))
        .map(|f| {
            format!(
                "{:?} {}/{} {}",
                f.severity,
                f.location.pack.as_ref().unwrap().name(),
                f.location.path.as_ref().unwrap(),
                f.location.json_path
            )
        })
        .collect()
}

fn found(set: &StackSet, name: &str) -> Vec<String> {
    found_by(set, |code| code.id() == name)
}

const ENTITY: &str = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "example:ghost"}}}"#;

const BOTH: &str = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "example:ghost"}}, "minecraft:attachable": {"description": {"identifier": "example:sword", "item": "example:blade"}}}"#;

#[test]
fn an_attachable_under_entity_is_read_before_every_attachables_folder() {
    let sword = named("example:sword", None, r#""item": "example:blade""#);
    let knife = named("example:knife", None, r#""item": "example:blade""#);
    let axe = named("example:axe", None, r#""item": "example:blade""#);
    // The top pack's `entity/` file is loaded before the bottom pack's `attachables/` file:
    // every `entity/` directory comes before any `attachables/` one.
    let set = stack(&[
        pack(&[
            ("entity/sword.json", &sword),
            ("entity/ghost.entity.json", ENTITY),
            ("attachables/axe.json", &axe),
        ]),
        pack(&[("attachables/knife.json", &knife)]),
    ]);
    assert_eq!(attachables(&set).len(), 3);
    assert_eq!(
        bindings_of(&set, "example:blade"),
        [
            "0 example:blade -> example:sword [always] @pack 1/entity/sword.json",
            "1 example:blade -> example:knife [always] @pack 2/attachables/knife.json",
            "2 example:blade -> example:axe [always] @pack 1/attachables/axe.json",
        ]
    );
    assert_eq!(
        get(&set, "example:sword").unwrap().origin().path.as_str(),
        "entity/sword.json"
    );
    // The client entity beside it is the other family's: nothing is said of it here.
    assert!(attachables(&set).rejected().is_empty());
    assert!(found(&set, "core/ignored_payload").is_empty());
    assert!(found_by(&set, |code| code.kind() == Kind::MissingRequired).is_empty());
    assert!(entities_client(&set).is_none_or(|n| n == 1));
}

#[test]
fn a_file_under_entity_that_is_no_attachable_is_left_to_the_client_entities() {
    // No JSON, an empty root, no payload at all: under `entity/` they are the client entity
    // family's to report; under `attachables/` they are this family's.
    for text in ["{", "{}", r#"{"format_version": "1.10.0"}"#, "[]"] {
        let set = stack(&[pack(&[("entity/x.json", text)])]);
        assert!(attachables(&set).rejected().is_empty(), "{text}");
        assert_eq!(attachables(&set).diagnostics().count(), 0, "{text}");
        let set = stack(&[pack(&[("attachables/x.json", text)])]);
        assert_eq!(attachables(&set).rejected().len(), 1, "{text}");
    }
}

/// A wrong attachable under `entity/` is this family's rejection.
#[test]
fn a_wrong_attachable_under_entity_is_refused_by_the_attachables() {
    let bad = named("example:sword", None, r#""render_distance": 3"#);
    let set = stack(&[pack(&[("entity/sword.json", &bad)])]);
    assert_eq!(attachables(&set).rejected().len(), 1);
}

/// Only `.json` files are read, in sub-folders too.
#[test]
fn only_json_files_are_read_in_sub_folders_too() {
    let sword = named("example:sword", None, "");
    let set = stack(&[pack(&[
        ("attachables/deep/er/sword.json", &sword),
        ("attachables/sword.json5", &sword),
        ("attachables/sword.JSON", &sword),
    ])]);
    assert_eq!(attachables(&set).len(), 1);
    assert_eq!(
        get(&set, "example:sword").unwrap().origin().path.as_str(),
        "attachables/deep/er/sword.json"
    );
    assert!(attachables(&set).rejected().is_empty());
}

#[test]
fn a_file_with_both_payloads_is_the_client_entity_s() {
    // The file is the client entity; the attachable part is ignored, with an information.
    for path in ["entity/both.json", "attachables/both.json"] {
        let set = stack(&[pack(&[(path, BOTH)])]);
        assert!(attachables(&set).is_empty(), "{path}");
        assert!(attachables(&set).rejected().is_empty(), "{path}");
        assert_eq!(
            found(&set, "core/ignored_payload"),
            [format!("Info pack 1/{path} minecraft:attachable")]
        );
        assert_eq!(attachables(&set).diagnostics().count(), 1);
        assert!(ItemBindings::from_registry(attachables(&set)).is_empty());
    }
    // Under `entity/` the client entity loads.
    let set = stack(&[pack(&[("entity/both.json", BOTH)])]);
    assert!(entities_client(&set).is_none_or(|n| n == 1));
}

/// A `minecraft:client_entity` that is no object does not make the file a client entity: it is
/// an attachable then, and loads as one.
#[test]
fn a_client_entity_payload_that_is_no_object_leaves_the_file_an_attachable() {
    let text = BOTH.replace(r#"{"description": {"identifier": "example:ghost"}}"#, "3");
    let set = stack(&[pack(&[("entity/both.json", &text)])]);
    assert!(found(&set, "core/ignored_payload").is_empty());
    assert_eq!(attachables(&set).len(), 1);
    assert!(attachables(&set).rejected().is_empty());
    assert!(get(&set, "example:sword").is_some());
}

#[test]
fn a_client_entity_under_attachables_is_left_to_the_client_entities() {
    // Vanilla loads it as a client entity, whatever the directory, and
    // so does `rp.entities_client()`. The file is no
    // attachable and the attachables say nothing of it, as of an `entity/` file.
    let set = stack(&[pack(&[("attachables/ghost.json", ENTITY)])]);
    assert!(attachables(&set).is_empty());
    assert!(attachables(&set).rejected().is_empty());
    assert_eq!(found(&set, "core/ignored_payload"), Vec::<String>::new());
    assert_eq!(attachables(&set).diagnostics().count(), 0);
    assert!(entities_client(&set).is_none_or(|n| n == 1));
    // The app's own `definitions/attachables` is read the same way, before every pack.
    let set = stack_over(&[], &[("definitions/attachables/ghost.json", ENTITY)]);
    assert!(attachables(&set).is_empty());
    assert_eq!(attachables(&set).diagnostics().count(), 0);
    assert!(entities_client(&set).is_none_or(|n| n == 1));
}

/// `demo:ghost` at 1.26.0 with `member` holding `levels` nested arrays around `inner`.
fn nested(member: &str, levels: usize, inner: &str) -> String {
    ghost(
        "1.26.0",
        &format!(
            r#""{member}": {}{inner}{}"#,
            "[".repeat(levels),
            "]".repeat(levels)
        ),
    )
}

#[test]
fn a_file_nested_beyond_the_limit_is_refused_in_a_stack_before_anything_reads_it() {
    // The walk peeks at every file's root to tell an attachable from a client entity: the
    // depth is checked before that peek, which would overflow the stack.
    let deep = nested("min_engine_version", 100_000, "1");
    let good = ghost("1.26.0", "");
    let set = stack(&[pack(&[
        ("attachables/deep.json", &deep),
        ("attachables/ghost.json", &good),
    ])]);
    let attachables = set.resource.attachables();
    assert_eq!(attachables.len(), 1);
    assert_eq!(attachables.rejected().len(), 1);
    let rejected = &attachables.rejected()[0];
    assert_eq!(rejected.origin.path.as_str(), "attachables/deep.json");
    let found = find(&rejected.diagnostics, "core/syntax", Severity::Error).unwrap();
    assert_eq!(found.code.to_string(), "the JSON nests too deeply");
}

/// The peek that tells an attachable from a client entity reads the root as the load does: in a
/// stack, a client entity followed by content is still a client entity, and its attachable
/// payload is ignored once.
#[test]
fn content_after_the_root_does_not_change_which_payload_a_stack_s_file_is() {
    const BOTH: &str = r#"{"format_version": "1.10.0", "minecraft:client_entity": {"description": {"identifier": "example:ghost"}}, "minecraft:attachable": {"description": {"identifier": "example:sword"}}}"#;
    for trailing in ["", " }", " 5"] {
        let text = format!("{BOTH}{trailing}");
        let set = stack(&[pack(&[("attachables/both.json", &text)])]);
        let attachables = set.resource.attachables();
        assert!(attachables.is_empty(), "{trailing:?}");
        assert!(attachables.rejected().is_empty(), "{trailing:?}");
        assert_eq!(
            attachables
                .diagnostics()
                .filter(|f| f.code.id() == "core/ignored_payload")
                .count(),
            1
        );
    }
}

/// How many client entities the stack loaded; `None` without the `entity_client` feature.
#[cfg(feature = "entity_client")]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same signature as the build without the `entity_client` feature, which counts nothing"
)]
fn entities_client(set: &StackSet) -> Option<usize> {
    Some(set.resource.entities_client().len())
}

/// How many client entities the stack loaded; `None` without the `entity_client` feature.
#[cfg(not(feature = "entity_client"))]
fn entities_client(_: &StackSet) -> Option<usize> {
    None
}
