//! `bp.functions()`: which files of a pack are functions, what they are called, which pack's
//! copy the stack keeps, and where the registry keeps a rejected file and its findings.

use bedrock_addon::families::function::FunctionState;
use bedrock_addon::id::FunctionPath;

use crate::function::common::{commands, fixture_stack, function, function_names, rendered};

#[test]
fn a_nested_file_is_named_by_its_path_below_functions() {
    let stack = fixture_stack("nested_name");
    assert_eq!(function_names(&stack), ["a/b"]);
    let document = function(&stack, "a/b");
    assert_eq!(document.name, FunctionPath::parse("a/b"));
    assert_eq!(document.origin().path.as_str(), "functions/a/b.mcfunction");
    assert!(stack.functions().rejected().is_empty());
    assert_eq!(stack.functions().diagnostics().count(), 0);
}

#[test]
fn a_name_keeps_its_case_and_is_looked_up_exactly() {
    let stack = fixture_stack("case_kept");
    assert_eq!(function_names(&stack), ["Foo/Bar"]);
    let functions = stack.functions();
    assert!(functions.contains(&FunctionPath::parse("Foo/Bar")));
    // `/function foo/bar` is `commands.function.functionNameNotFound`: no such function.
    assert!(functions.get(&FunctionPath::parse("foo/bar")).is_none());
    assert!(functions.get(&FunctionPath::parse("FOO/BAR")).is_none());
}

#[test]
fn only_the_exact_mcfunction_extension_is_a_function() {
    // `functions/x.MCFUNCTION` and `functions/y.txt`: ignored without a word.
    let stack = fixture_stack("extension_case");
    let functions = stack.functions();
    assert!(functions.is_empty());
    assert!(functions.rejected().is_empty());
    assert_eq!(functions.diagnostics().count(), 0);
    // Nothing but the stack's own info for a pack without an icon.
    let report = stack.report();
    let names: Vec<&str> = report.iter().map(|f| f.code.id()).collect();
    assert_eq!(names, ["core/pack_icon_missing"]);
}

#[test]
fn a_file_with_an_empty_name_is_not_a_function() {
    // `functions/.mcfunction`: vanilla's name is empty, and an empty name is ignored.
    let stack = fixture_stack("empty_name");
    assert_eq!(function_names(&stack), ["a"]);
    assert!(stack.functions().rejected().is_empty());
    assert_eq!(stack.functions().diagnostics().count(), 0);
}

#[test]
fn the_first_pack_of_the_stack_wins_without_a_message() {
    let stack = fixture_stack("first_pack_wins");
    let document = function(&stack, "x");
    assert_eq!(commands(document), ["say p0"]);
    assert_eq!(document.origin().pack.index(), Some(0));
    assert_eq!(stack.functions().len(), 1);
    assert_eq!(stack.functions().diagnostics().count(), 0);
}

#[test]
fn a_pack_without_a_min_engine_version_still_shadows_the_name() {
    // p0 has no `min_engine_version`, p1 is 1.21.0; both define `x`.
    let stack = fixture_stack("shadow_without_min_engine_version");
    let document = function(&stack, "x");
    assert_eq!(document.origin().pack.index(), Some(0));
    assert_eq!(document.command_version, None);
    assert_eq!(document.state(), FunctionState::EngineVersionNotInitialized);
    assert_eq!(stack.functions().len(), 1);
}

#[test]
fn a_file_named_with_a_space_is_a_function_of_the_pack() {
    // `functions/my func.mcfunction`: `/function "my func"` is
    // `commands.function.invalidCharacters`.
    let stack = fixture_stack("name_with_a_space");
    assert_eq!(function_names(&stack), ["my func"]);
    assert_eq!(stack.functions().diagnostics().count(), 0);
}

#[test]
fn the_registry_lists_the_top_packs_functions_first() {
    // Vanilla walks the stack from index 0: p0 defines `a`, p1 defines `b`.
    let stack = fixture_stack("tick_order");
    assert_eq!(function_names(&stack), ["a", "b"]);
}

#[test]
fn the_registry_lists_a_rejected_function_file_with_its_findings() {
    // Under min_engine_version 1.16.0 (command version 12) `bogus` rejects the file.
    let stack = fixture_stack("strict_1_16");
    let functions = stack.functions();
    assert!(functions.get(&FunctionPath::parse("x")).is_none());
    assert!(functions.is_empty());
    let [rejected] = functions.rejected() else {
        panic!("one rejected file, not {}", functions.rejected().len());
    };
    assert_eq!(rejected.origin.path.as_str(), "functions/x.mcfunction");
    // The registry reports the rejected file's findings.
    assert_eq!(
        rendered(functions.diagnostics()),
        rendered(&rejected.diagnostics)
    );
    assert_eq!(functions.diagnostics().count(), 2);
}

#[test]
fn a_line_finding_names_the_pack_of_its_file() {
    // A BOM, `say a` CR LF, `  bogus  ` CR LF, `say b`, under 1.15.0.
    let stack = fixture_stack("line_span");
    let document = function(&stack, "x");
    let [_, bogus] = document.diagnostics().iter().collect::<Vec<_>>()[..] else {
        panic!("two findings, not {}", document.diagnostics().len());
    };
    assert_eq!(bogus.location.pack.as_ref().unwrap().index(), Some(0));
}
