//! `ui/_global_variables.json` merged across the packs.

use bedrock_addon::families::json_ui::COLOR_VARIABLES;

use crate::json_ui::common::*;

#[test]
fn the_global_variables_of_the_packs_merge() {
    let stack = check("global_variables");
    let ui = stack.ui();
    let origin = ui.origin(&"ui/_global_variables.json".to_owned()).unwrap();
    assert_eq!(origin.pack.index(), Some(0));
    assert_eq!(origin.contributors.len(), 1);
    assert!(ui.global_variables.get("$new").is_some());
}

#[test]
fn the_colour_format_variables_are_read_as_colours() {
    let stack = check("colour_formats");
    let globals = &stack.ui().global_variables;
    assert_eq!(COLOR_VARIABLES.len(), 28);
    let table: Vec<_> = globals.color_format().collect();
    assert_eq!(
        table,
        vec![
            ("$a_color_format", [1.0, 0.0, 0.0, 1.0]),
            ("$coin_color", [1.0, 1.0, 0.0, 1.0]),
        ]
    );
    assert_eq!(globals.color("$b_color_format"), None);
}

#[test]
fn global_variables_whose_lowest_copy_is_no_json_are_none() {
    let stack = check("global_variables_base_no_json");
    assert_eq!(
        stack.ui().origin(&"ui/_global_variables.json".to_owned()),
        None
    );
}

/// The game skips the copy silently; we report it with an information.
#[test]
fn a_global_variables_copy_that_is_no_json_is_skipped_with_an_info() {
    check("global_variables_overlay_no_json");
}
