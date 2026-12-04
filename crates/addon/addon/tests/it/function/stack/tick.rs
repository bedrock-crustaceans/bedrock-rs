//! `bp.tick_functions()`: the tick lists (`functions/tick.json`, vanilla's `_loadTickFiles` and
//! `_addTickFunctionsFromJson`) of every pack merged, their entries resolved against the
//! stack's functions.

use std::io::ErrorKind;

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::function::codes;
use bedrock_addon::load::{
    Collection, CollectionSet, LoadOptions, RepositoryLoader, RootId, Source, StackLoader,
    StackOptions,
};
use bedrock_addon::pack::{Behavior, OpenOptions, PackOrigin, PackStack, StackSet, WorldPacks};

use crate::function::common::{finding, fixture_stack, rendered};
use crate::function::responder::{Order, Responder, manifest};

/// The names of the stack's tick entries, in run order.
fn tick_names(stack: &PackStack<Behavior>) -> Vec<&str> {
    stack
        .tick_functions()
        .values
        .iter()
        .map(|entry| entry.function.as_str())
        .collect()
}

/// Vanilla's text for a tick entry that names no loaded function.
fn not_found(name: &str) -> String {
    format!("Function listed in tick.json with name {name} not found.")
}

/// Vanilla's text for a tick list without a `values` array.
const NO_VALUES: &str = "Field 'values' not found in tick.json or was found but is not an array, couldn't load tick functions.";

#[test]
fn tick_lists_accumulate_lowest_priority_first() {
    // p0 lists `a`, p1 lists `b`: vanilla reads the tick files from the last pack up.
    let stack = fixture_stack("tick_order");
    assert_eq!(tick_names(&stack), ["b", "a"]);
    assert_eq!(stack.tick_functions().diagnostics().count(), 0);
}

#[test]
fn each_tick_entry_belongs_to_the_pack_that_listed_it() {
    let stack = fixture_stack("tick_order");
    let tick = stack.tick_functions();
    assert_eq!(tick.origin(&0).unwrap().pack.index(), Some(1));
    assert_eq!(tick.origin(&1).unwrap().pack.index(), Some(0));
    assert!(tick.origin(&2).is_none());
    assert_eq!(
        tick.origin(&0).unwrap().path.as_str(),
        "functions/tick.json"
    );
}

#[test]
fn the_layers_are_each_pack_s_tick_list_as_written_top_first() {
    let stack = fixture_stack("tick_order");
    let layers: Vec<(Option<usize>, Vec<&str>)> = stack
        .tick_functions()
        .layers()
        .iter()
        .map(|layer| {
            (
                layer.origin().pack.index(),
                layer.values.iter().map(|e| e.function.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(layers, [(Some(0), vec!["a"]), (Some(1), vec!["b"])]);
}

#[test]
fn a_name_listed_twice_runs_twice() {
    let stack = fixture_stack("tick_duplicate");
    assert_eq!(tick_names(&stack), ["a", "a"]);
    assert_eq!(stack.tick_functions().diagnostics().count(), 0);
}

#[test]
fn a_name_listed_by_two_packs_runs_twice() {
    // p0 and p1 both list `a`, which p1 defines.
    let stack = fixture_stack("tick_two_packs");
    assert_eq!(tick_names(&stack), ["a", "a"]);
    let tick = stack.tick_functions();
    assert_eq!(tick.origin(&0).unwrap().pack.index(), Some(1));
    assert_eq!(tick.origin(&1).unwrap().pack.index(), Some(0));
}

#[test]
fn an_entry_naming_no_function_is_skipped_with_a_warning() {
    // `["missing", 5, "a", ""]`: an entry that is not a string is looked up as the empty name.
    let stack = fixture_stack("tick_unknown");
    let tick = stack.tick_functions();
    assert_eq!(tick_names(&stack), ["a"]);
    // The file's own finding (the entry that is no string) comes before the stack's lookups.
    assert_eq!(
        rendered(tick.diagnostics()),
        [
            finding("function/tick_not_found", Severity::Warning, &not_found("")),
            finding(
                "function/tick_not_found",
                Severity::Warning,
                &not_found("missing")
            ),
            finding("function/tick_not_found", Severity::Warning, &not_found("")),
        ]
    );
    let paths: Vec<String> = tick
        .diagnostics()
        .map(|finding| finding.location.json_path.to_string())
        .collect();
    assert_eq!(paths, ["values/1", "values/0", "values/3"]);
    for finding in tick.diagnostics() {
        let location = &finding.location;
        assert_eq!(
            location.path.as_ref().unwrap().as_str(),
            "functions/tick.json"
        );
        assert_eq!(location.pack.as_ref().unwrap().index(), Some(0));
    }
}

#[test]
fn the_layer_of_a_tick_list_keeps_its_string_entries_found_or_not() {
    // `["missing", 5, "a", ""]`: the file as written keeps its string entries.
    let stack = fixture_stack("tick_unknown");
    let [layer] = stack.tick_functions().layers() else {
        panic!("one layer");
    };
    let written: Vec<&str> = layer.values.iter().map(|e| e.function.as_str()).collect();
    assert_eq!(written, ["missing", "a", ""]);
}

#[test]
fn a_tick_entry_must_match_a_name_byte_for_byte() {
    // `a/b` exists; `A/B`, `a//b` and `a/b/` are other names.
    let stack = fixture_stack("tick_exact_names");
    assert_eq!(tick_names(&stack), ["a/b"]);
    assert_eq!(
        rendered(stack.tick_functions().diagnostics()),
        [
            finding(
                "function/tick_not_found",
                Severity::Warning,
                &not_found("A/B")
            ),
            finding(
                "function/tick_not_found",
                Severity::Warning,
                &not_found("a//b")
            ),
            finding(
                "function/tick_not_found",
                Severity::Warning,
                &not_found("a/b/")
            ),
        ]
    );
}

#[test]
fn a_tick_entry_resolves_against_the_functions_vanilla_creates() {
    // p0 (1.21.0) rejects `broken` and `fallback`; p1 defines `fallback` and, without
    // `min_engine_version`, cannot run `unversioned`. p0 lists all three.
    let stack = fixture_stack("tick_resolution");
    // `fallback` exists through p1, `unversioned` exists in its error state (vanilla skips it
    // when the tick runs); `broken` exists nowhere.
    assert_eq!(tick_names(&stack), ["fallback", "unversioned"]);
    assert_eq!(
        rendered(stack.tick_functions().diagnostics()),
        [finding(
            "function/tick_not_found",
            Severity::Warning,
            &not_found("broken")
        )]
    );
    // The function files' own findings are the function registry's, not the tick list's.
    assert_eq!(stack.functions().rejected().len(), 2);
}

#[test]
fn a_tick_list_without_a_values_array_is_skipped() {
    // p0 `{}`, p1 `{"values": null}`, p2 `{"values": "a"}`, p3 `[]`; p4 lists `a`.
    let stack = fixture_stack("tick_without_values");
    let tick = stack.tick_functions();
    assert_eq!(tick_names(&stack), ["a"]);
    // Bottom-up: p3 first.
    assert_eq!(
        rendered(tick.diagnostics()),
        [
            finding("function/tick_no_values", Severity::Error, NO_VALUES),
            finding("function/tick_values_not_array", Severity::Error, NO_VALUES),
            finding("function/tick_no_values", Severity::Error, NO_VALUES),
            finding("function/tick_no_values", Severity::Error, NO_VALUES),
        ]
    );
    let packs: Vec<Option<usize>> = tick
        .diagnostics()
        .map(|finding| finding.location.pack.as_ref().unwrap().index())
        .collect();
    assert_eq!(packs, [Some(3), Some(2), Some(1), Some(0)]);
    // Only p4's file is a layer.
    assert_eq!(tick.layers().len(), 1);
}

#[test]
fn a_tick_list_that_is_not_json_is_skipped() {
    // p0 `{`, p1 an array nested deeper than the reader goes; p2 lists `a`.
    let stack = fixture_stack("tick_not_json");
    let tick = stack.tick_functions();
    assert_eq!(tick_names(&stack), ["a"]);
    let findings: Vec<_> = tick.diagnostics().collect();
    assert_eq!(findings.len(), 2);
    for finding in findings {
        assert_eq!(finding.severity, Severity::Error);
        let Some(args) = finding.code.args_of(&codes::TICK_NOT_JSON) else {
            panic!("{:?}", finding.code);
        };
        // The file name is the literal `tick.json`; the second argument is the reader's errors.
        let message = args[1].clone();
        assert_eq!(args[..], ["tick.json".to_owned(), message.clone()]);
        assert!(!message.is_empty());
        assert_eq!(
            finding.location.path.as_ref().unwrap().as_str(),
            "functions/tick.json"
        );
    }
    // Bottom-up: p1's file first.
    let packs: Vec<Option<usize>> = tick
        .diagnostics()
        .map(|finding| finding.location.pack.as_ref().unwrap().index())
        .collect();
    assert_eq!(packs, [Some(1), Some(0)]);
    assert_eq!(tick.layers().len(), 1);
}

#[test]
fn a_function_that_cannot_be_called_can_still_tick() {
    let stack = fixture_stack("name_with_a_space");
    assert_eq!(tick_names(&stack), ["my func"]);
    assert_eq!(stack.tick_functions().diagnostics().count(), 0);
}

#[test]
fn only_functions_tick_json_is_a_tick_list() {
    // `tick.json` at the pack root and `functions/sub/tick.json` are not read.
    let stack = fixture_stack("tick_place");
    let tick = stack.tick_functions();
    assert!(tick.values.is_empty());
    assert!(tick.layers().is_empty());
    assert_eq!(tick.diagnostics().count(), 0);
}

#[test]
fn a_stack_without_a_tick_list_runs_nothing() {
    let stack = fixture_stack("nested_name");
    let tick = stack.tick_functions();
    assert!(tick.values.is_empty());
    assert!(tick.layers().is_empty());
    assert_eq!(tick.diagnostics().count(), 0);
}

#[test]
fn a_missing_entry_is_reported_at_its_index_in_its_own_file() {
    // p1's list is not JSON; p0 lists `[1, "missing"]` and defines nothing.
    let stack = fixture_stack("tick_indices");
    let tick = stack.tick_functions();
    assert!(tick.values.is_empty());
    let at: Vec<(Option<usize>, String, Severity)> = tick
        .diagnostics()
        .map(|finding| {
            (
                finding.location.pack.as_ref().unwrap().index(),
                finding.location.json_path.to_string(),
                finding.severity,
            )
        })
        .collect();
    assert_eq!(
        at,
        [
            (Some(1), String::new(), Severity::Error),
            (Some(0), "values/0".to_owned(), Severity::Warning),
            (Some(0), "values/1".to_owned(), Severity::Warning),
        ]
    );
}

// ---- a stack load ----------------------------------------------------------------------------
//
// `bp.tick_functions()` through a `StackLoader`: the tick list asks the stack's function
// registry which names exist, so the function files are read once and a loader finding on one
// of them is listed once.

/// One behaviour pack on disk: a function that loads, one whose file cannot be read, and a
/// tick list naming both.
fn world() -> Responder {
    let mut responder = Responder::new(Order::Issue);
    responder
        .file(1, "bp/manifest.json", manifest(1, "data"))
        .file(1, "bp/functions/ok.mcfunction", &b"say hi\n"[..])
        .file(1, "bp/functions/broken.mcfunction", &b"say hi\n"[..])
        .file(
            1,
            "bp/functions/tick.json",
            &br#"{"values": ["ok", "broken"]}"#[..],
        );
    responder
}

/// The stacks after a stack load of `collections`, completed in `order`.
fn load(order: Order, collections: CollectionSet) -> StackSet {
    let mut responder = world();
    let mut repository = RepositoryLoader::new(
        vec![Source::Directory {
            root: RootId(1),
            origin: PackOrigin::World,
        }],
        OpenOptions::default(),
    );
    let repository = responder.drive(&mut repository);
    let entry = format!(
        r#"[{{"pack_id": "{}", "version": [1, 0, 0]}}]"#,
        uuid::Uuid::from_u128(1)
    );
    let world = WorldPacks::parse(Some(entry.as_bytes()), None).unwrap();
    let set = repository.stacks(&world, LoadOptions::default());
    let mut responder = responder.reordered(order);
    responder.failed(
        1,
        "bp/functions/broken.mcfunction",
        ErrorKind::PermissionDenied,
    );
    let options = StackOptions {
        collections,
        ..StackOptions::default()
    };
    let mut loader = StackLoader::new(set, options);
    responder.drive(&mut loader)
}

/// How many findings of the stack's report are about the unreadable function file.
fn about_the_broken_file(set: &StackSet) -> usize {
    set.behavior
        .report()
        .iter()
        .filter(|f| {
            f.location
                .path
                .as_ref()
                .is_some_and(|path| path.as_str() == "functions/broken.mcfunction")
        })
        .inspect(|f| assert!(f.code.id() == "core/read_error", "{f:?}"))
        .count()
}

#[test]
fn a_stack_load_of_the_tick_list_resolves_against_the_stack_s_functions() {
    for collections in [
        CollectionSet::only([Collection::TickFunctions]),
        CollectionSet::ALL,
    ] {
        for order in Order::ALL {
            let set = load(order, collections);
            let tick = set.behavior.tick_functions();
            let names: Vec<&str> = tick.values.iter().map(|e| e.function.as_str()).collect();
            assert_eq!(names, ["ok"], "{order:?}");
            // `broken` exists in no pack's registry: the not-found warning, and nothing else.
            let found: Vec<&'static str> = tick.diagnostics().map(|f| f.code.id()).collect();
            assert_eq!(found, ["function/tick_not_found"], "{order:?}");
            // The function registry was loaded for it, selected or not.
            assert_eq!(set.behavior.functions().len(), 1, "{order:?}");
            // One read of the file, one finding: the function registry's.
            assert_eq!(about_the_broken_file(&set), 1, "{order:?} {collections:?}");
        }
    }
}
