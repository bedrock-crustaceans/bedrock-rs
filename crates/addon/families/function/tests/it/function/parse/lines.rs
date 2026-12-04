//! The lines of a function file (vanilla's `_processFunctionEntry`): which lines are commands,
//! how a line is trimmed and split, and the file's encoding and line endings.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::id::FunctionPath;
use bedrock_addon_family_function::{Function, FunctionLine, FunctionState};

use crate::common::{function, line, rendered, unknown};

#[test]
fn comments_and_blank_lines_are_not_commands() {
    // `# c`, `   # c`, an empty line, `   `, then `say hi` on line 5.
    let document = function("comments_and_blank_lines", "p0", "x");
    assert_eq!(
        *document.value(),
        Function {
            name: FunctionPath::parse("x"),
            command_version: Some(39),
            commands: vec![line(5, "say hi")],
            dropped: Vec::new(),
        }
    );
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_function_without_a_dropped_line_is_auto_completed() {
    assert!(function("comments_and_blank_lines", "p0", "x").is_auto_completed());
}

#[test]
fn a_bom_and_crlf_file_loads_like_the_lf_file() {
    // `crlf` is the bytes of `lf` behind a UTF-8 BOM, every line ended by CR LF.
    let crlf = function("crlf_and_bom", "p0", "crlf");
    let lf = function("crlf_and_bom", "p0", "lf");
    assert_eq!(lf.commands, [line(1, "say a"), line(4, "say b")]);
    assert_eq!(crlf.commands, lf.commands);
    assert!(crlf.dropped.is_empty());
    assert!(crlf.diagnostics().is_empty());
    assert!(lf.diagnostics().is_empty());
}

#[test]
fn a_line_is_trimmed_of_ascii_whitespace_and_split_at_the_first_space() {
    // Under 1.15.0, so every line is read:
    // 1 `say<TAB>hi`: only a space ends the first word;
    // 2 `<TAB>say tabbed<TAB>`, 3 `  say padded  `, 6 `<VT>say vt<FF>`: trimmed for the check,
    //   kept as written;
    // 4 `say hi # not a comment`: only a leading `#` is a comment;
    // 5 `<NBSP>say nbsp`: a no-break space is not trimmed.
    let document = function("words", "p0", "x");
    assert_eq!(
        document.commands,
        [
            line(2, "\tsay tabbed\t"),
            line(3, "  say padded  "),
            line(4, "say hi # not a comment"),
            line(6, "\u{b}say vt\u{c}"),
        ]
    );
    assert_eq!(
        document.dropped,
        [line(1, "say\thi"), line(5, "\u{a0}say nbsp")]
    );
    assert_eq!(
        rendered(document.diagnostics())[1..],
        [
            unknown(
                Severity::Warning,
                "Error on line 1: unknown or invalid command 'say\thi'"
            ),
            unknown(
                Severity::Warning,
                "Error on line 5: unknown or invalid command '\u{a0}say'"
            ),
        ]
    );
    // The command and its name are the trimmed line and its first word.
    assert_eq!(document.commands[0].command(), "say tabbed");
    assert_eq!(document.commands[0].name(), "say");
    assert_eq!(document.commands[2].command(), "say hi # not a comment");
    assert_eq!(document.dropped[0].name(), "say\thi");
}

#[test]
fn the_six_ascii_whitespace_characters_are_trimmed_and_nothing_else() {
    // Space, tab, line feed, vertical tab, form feed and carriage return, at either end.
    let all = FunctionLine::new(" \t\n\u{b}\u{c}\rsay hi \t\n\u{b}\u{c}\r");
    assert_eq!(all.command(), "say hi");
    assert_eq!(all.name(), "say");
    for space in [' ', '\t', '\n', '\u{b}', '\u{c}', '\r'] {
        let line = FunctionLine::new(format!("{space}list{space}"));
        assert_eq!(line.command(), "list", "{space:?}");
        assert_eq!(line.name(), "list", "{space:?}");
    }
    // Other white space is part of the command: a no-break space, a line separator.
    for other in ['\u{a0}', '\u{2028}', '\u{3000}'] {
        let raw = format!("{other}list{other}");
        assert_eq!(FunctionLine::new(raw.clone()).command(), raw, "{other:?}");
    }
}

/// The game keeps the bytes of a line that is not UTF-8; we read the line as a `String`, which
/// cannot hold them, so they become replacement characters and an information says so.
#[test]
fn a_file_that_is_not_utf8_loads_with_replacement_characters_and_an_information() {
    // `say caf<0xE9>`, `say ok`.
    let document = function("not_utf8", "p0", "x");
    assert_eq!(
        document.commands,
        [line(1, "say caf\u{fffd}"), line(2, "say ok")]
    );
    let [information] = document.diagnostics().iter().collect::<Vec<_>>()[..] else {
        panic!("one finding, not {}", document.diagnostics().len());
    };
    assert_eq!(information.severity, Severity::Info);
    assert!(information.code.is(&core_codes::SYNTAX));
}

#[test]
fn an_empty_or_comment_only_file_is_a_function_without_commands() {
    for name in ["empty", "comments"] {
        let document = function("file_shapes", "p0", name);
        assert!(document.commands.is_empty(), "{name}");
        assert_eq!(document.state(), FunctionState::Valid, "{name}");
        assert!(document.is_auto_completed(), "{name}");
        assert!(document.diagnostics().is_empty(), "{name}");
    }
}

#[test]
fn the_last_line_needs_no_line_ending() {
    let document = function("file_shapes", "p0", "no_newline");
    assert_eq!(document.commands, [line(1, "say a"), line(2, "say b")]);
    assert!(document.diagnostics().is_empty());
}
