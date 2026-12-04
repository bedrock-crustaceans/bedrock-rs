//! The command version a function carries, from its pack's `min_engine_version`: below 12 a line
//! naming no command is dropped, from 12 on it rejects the function, and without a
//! `min_engine_version` no line is checked and the function cannot run.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::FunctionPath;
use bedrock_addon_family_function::{Function, FunctionState};

use crate::common::{finding, function, header, line, rejected, rendered, unknown};

#[test]
fn a_function_of_a_pack_with_a_min_engine_version_can_run() {
    let document = function("first_pack_wins", "p0", "x");
    assert_eq!(document.command_version, Some(39));
    assert_eq!(document.state(), FunctionState::Valid);
}

#[test]
fn below_command_version_12_a_line_naming_no_command_is_dropped_and_the_function_kept() {
    // min_engine_version 1.15.0 (command version 11): `say a`, `bogus`, `say b`.
    let document = function("lenient_1_15", "p0", "x");
    assert_eq!(
        *document.value(),
        Function {
            name: FunctionPath::parse("x"),
            command_version: Some(11),
            commands: vec![line(1, "say a"), line(3, "say b")],
            dropped: vec![line(2, "bogus")],
        }
    );
}

#[test]
fn below_command_version_12_the_errors_of_a_dropped_line_are_warnings() {
    // The errors are still logged, at vanilla's level (Warning), header first.
    let document = function("lenient_1_15", "p0", "x");
    assert_eq!(
        rendered(document.diagnostics()),
        [
            finding(
                "function/failed_header_dropped",
                Severity::Warning,
                &header("x")
            ),
            unknown(
                Severity::Warning,
                "Error on line 2: unknown or invalid command 'bogus'"
            ),
        ]
    );
}

#[test]
fn a_function_with_a_dropped_line_is_not_auto_completed() {
    // A function kept despite errors is not in the `FunctionName` soft enum.
    assert!(!function("lenient_1_15", "p0", "x").is_auto_completed());
}

#[test]
fn from_command_version_12_a_line_naming_no_command_rejects_the_function() {
    // The file read below 12 above, under min_engine_version 1.16.0 (command version 12).
    let rejected = rejected("strict_1_16", "p0", "x");
    assert_eq!(rejected.origin.path.as_str(), "functions/x.mcfunction");
    // The same errors as below 12; the function is not created, so they are errors here.
    assert_eq!(
        rendered(&rejected.diagnostics),
        [
            finding("function/failed_header", Severity::Error, &header("x")),
            unknown(
                Severity::Error,
                "Error on line 2: unknown or invalid command 'bogus'",
            ),
        ]
    );
}

#[test]
fn without_a_min_engine_version_no_line_is_checked() {
    // `bogus`, `say hi`, `// x` in a pack without `min_engine_version`: vanilla never reads the
    // file. The lines are kept, unchecked, for write-back.
    let document = function("no_min_engine_version", "p0", "x");
    assert_eq!(
        *document.value(),
        Function {
            name: FunctionPath::parse("x"),
            command_version: None,
            commands: vec![line(1, "bogus"), line(2, "say hi"), line(3, "// x")],
            dropped: Vec::new(),
        }
    );
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_function_of_a_pack_without_a_min_engine_version_cannot_run() {
    // `/function x` is `commands.function.noEngineVersionSpecified`.
    let document = function("no_min_engine_version", "p0", "x");
    assert_eq!(document.state(), FunctionState::EngineVersionNotInitialized);
}

#[test]
fn a_function_of_a_pack_without_a_min_engine_version_is_not_auto_completed() {
    assert!(!function("no_min_engine_version", "p0", "x").is_auto_completed());
}
