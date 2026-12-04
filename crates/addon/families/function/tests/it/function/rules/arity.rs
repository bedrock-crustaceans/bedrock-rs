//! The arity of a line against the overloads of the core `vanilla` command table: our lint,
//! which only informs.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Diagnostic, Severity};

use crate::common::{commands, fixture_file, function};

/// The text of each line `findings` point at, through their spans in `file` of pack `pack`.
fn lines_of<'a>(
    fixture: &str,
    pack: &str,
    file: &str,
    findings: impl IntoIterator<Item = &'a Diagnostic>,
) -> Vec<String> {
    let bytes = fixture_file(fixture, pack, file);
    findings
        .into_iter()
        .map(|finding| {
            assert_eq!(finding.severity, Severity::Info);
            assert_eq!(finding.code, Code::from(&core_codes::INVALID_VALUE));
            let span = finding.location.span.expect("a line span");
            let range = span.offset as usize..(span.offset + span.len) as usize;
            String::from_utf8(bytes[range].to_vec()).unwrap()
        })
        .collect()
}

#[test]
fn a_line_no_overload_can_take_is_an_information_and_stays_a_command() {
    // `say`, `list now`, `tp @s ~ ~ ~`, `kill @e[type=cow, r=5]`, `say he said "hi`,
    // `setblock ~ ~ ~`, `TP`, under min_engine_version 1.21.0 (command version 39).
    let document = function("arity", "p0", "new");
    assert_eq!(document.commands.len(), 7);
    assert!(document.dropped.is_empty());
    assert_eq!(
        lines_of(
            "arity",
            "p0",
            "functions/new.mcfunction",
            document.diagnostics()
        ),
        ["say", "list now", "setblock ~ ~ ~", "TP"]
    );
    // The lint decides nothing: the function loads and is listed.
    assert!(document.is_auto_completed());
}

#[test]
fn a_command_with_older_overloads_is_not_judged_under_an_older_command_version() {
    // `setblock ~ ~ ~` and `say` under min_engine_version 1.19.60 (command version 26):
    // `setblock` had other overloads up to 28.
    let document = function("arity", "p1", "old");
    assert_eq!(commands(&document), ["setblock ~ ~ ~", "say"]);
    assert_eq!(
        lines_of(
            "arity",
            "p1",
            "functions/old.mcfunction",
            document.diagnostics()
        ),
        ["say"]
    );
}

#[test]
fn the_lines_of_a_function_without_command_version_are_not_judged() {
    let document = function("arity", "p2", "unversioned");
    assert_eq!(commands(&document), ["say", "list now"]);
    assert!(document.diagnostics().is_empty());
}
