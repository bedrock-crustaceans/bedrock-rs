//! What a function names that nothing checks: the function a `function` line runs, looked up
//! when the line runs.

use bedrock_addon::load::LoadOptions;

use super::super::common::stacks;
use super::common::tells_no_reference;

/// The function a `function` line runs is looked up when the line runs.
#[test]
fn the_function_a_function_line_runs_is_not_checked() {
    let set = stacks(
        &[("functions/start.mcfunction", "function demo/gone\n")],
        &[],
        LoadOptions::default(),
    );
    let functions = set.behavior.functions();
    assert_eq!(functions.len(), 1, "{:#?}", functions.rejected());
    tells_no_reference(functions.diagnostics(), &set.link());
}
