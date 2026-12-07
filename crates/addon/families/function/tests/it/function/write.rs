//! Writing a function back: the Lines level (its command lines only), the lines that cannot be
//! written, and where a function is placed.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::id::FunctionPath;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_function::{Function, FunctionLine, FunctionState};
use bedrock_addon_json::{EncodeError, JsonPath, Unrepresentable, WriteStyle};

use crate::common::{fixture_file, parse, parse_with};

/// Writes `function`, reads the text back and requires the second writing to be identical.
fn rewritten(function: &Function) -> (String, Function) {
    let text = function.to_json().unwrap();
    let again = parse(function.name.as_str(), text.as_bytes());
    assert_eq!(again.to_json().unwrap(), text, "the rewrite differs");
    (text, again)
}

/// The raw texts of `function`'s command lines.
fn raws(function: &Function) -> Vec<&str> {
    function
        .commands
        .iter()
        .map(|line| line.raw.as_str())
        .collect()
}

/// `function` written with a trailing newline or not, after the bytes `kept`.
fn written_after_kept(function: &Function, trailing_newline: bool) -> String {
    let mut out = b"kept".to_vec();
    let style = WriteStyle {
        trailing_newline,
        ..WriteStyle::default()
    };
    function.write_json(&mut out, style).unwrap();
    String::from_utf8(out).unwrap()
}

/// Requires the writing of `function` to fail at command line `index`, appending nothing.
#[track_caller]
fn refused_at(function: &Function, index: usize) {
    let mut out = b"kept".to_vec();
    let error = function
        .write_json(&mut out, WriteStyle::default())
        .expect_err("the writing is refused");
    let EncodeError::NotRepresentable { at, what } = error else {
        panic!("{error:?}");
    };
    assert_eq!(what, Unrepresentable::Unsupported);
    let mut expected = JsonPath::new();
    expected.push("commands");
    expected.push_index(index);
    assert_eq!(at, expected);
    // Nothing is appended on failure.
    assert_eq!(out, b"kept");
}

#[test]
fn a_vanilla_function_round_trips_byte_for_byte() {
    // `functions/scriptevent/tick.mcfunction` of the GDK test asset pack
    // `ArchivedPackLoadingUnbakedAssets/BP`, which has no final line ending.
    let capture = b"scriptevent demo:tickjson message from tick.json";
    let function = parse("scriptevent/tick", capture);
    assert_eq!(function.name, FunctionPath::parse("scriptevent/tick"));
    assert_eq!(function.command_version, Some(57));
    assert_eq!(function.commands.len(), 1);
    assert_eq!(function.commands[0].name(), "scriptevent");
    let style = WriteStyle {
        trailing_newline: false,
        ..WriteStyle::default()
    };
    let mut written = Vec::new();
    function.write_json(&mut written, style).unwrap();
    assert_eq!(written, capture, "the writing differs from the capture");
}

#[test]
fn a_function_is_written_as_its_command_lines() {
    let text = "say a\ntp @s ~ ~1 ~\nsay b\n";
    let function = parse("x", text.as_bytes());
    assert_eq!(function.to_json().unwrap(), text);
    let (_, again) = rewritten(&function);
    assert_eq!(again, function);
}

#[test]
fn comments_and_blank_lines_are_not_written() {
    // `# c`, `   # c`, an empty line, `   `, `say hi`.
    let function = parse(
        "x",
        &fixture_file("comments_and_blank_lines", "p0", "functions/x.mcfunction"),
    );
    let (text, again) = rewritten(&function);
    assert_eq!(text, "say hi\n");
    // The command is the same; its line number is the written file's.
    assert_eq!(raws(&again), raws(&function));
    assert_eq!(function.commands[0].line, 5);
    assert_eq!(again.commands[0].line, 1);
}

#[test]
fn a_line_is_written_as_written_untrimmed() {
    let function = parse("x", b"  say padded  \r\n\tsay tabbed\t\r\n");
    let (text, again) = rewritten(&function);
    // CR LF is written as LF.
    assert_eq!(text, "  say padded  \n\tsay tabbed\t\n");
    assert_eq!(again, function);
}

#[test]
fn dropped_lines_are_not_written() {
    // `say a`, `bogus`, `say b` under min_engine_version 1.15.0.
    let mut cx = LoadContext::detached();
    cx.min_engine_version = Some(MinEngineVersion::new(1, 15, 0));
    let bytes = fixture_file("lenient_1_15", "p0", "functions/x.mcfunction");
    let function = parse_with("x", &bytes, &cx);
    assert_eq!(function.dropped.len(), 1);
    assert_eq!(function.to_json().unwrap(), "say a\nsay b\n");
}

#[test]
fn the_unchecked_lines_of_a_function_without_command_version_are_written() {
    let mut cx = LoadContext::detached();
    cx.min_engine_version = None;
    let function = parse_with("x", b"bogus\nsay hi\n", &cx);
    assert_eq!(function.state(), FunctionState::EngineVersionNotInitialized);
    assert_eq!(function.to_json().unwrap(), "bogus\nsay hi\n");
}

#[test]
fn the_trailing_newline_follows_the_style() {
    let mut function = Function::new(FunctionPath::parse("x"));
    function.commands.push(FunctionLine::new("say a"));
    function.commands.push(FunctionLine::new("say b"));
    assert_eq!(written_after_kept(&function, true), "keptsay a\nsay b\n");
    assert_eq!(written_after_kept(&function, false), "keptsay a\nsay b");
}

#[test]
fn a_function_without_commands_is_an_empty_file_whatever_the_style() {
    let empty = Function::new(FunctionPath::parse("x"));
    assert_eq!(written_after_kept(&empty, true), "kept");
    assert_eq!(written_after_kept(&empty, false), "kept");
}

#[test]
fn a_function_built_in_code_reads_back_as_built() {
    let mut function = Function::new(FunctionPath::parse("a/b"));
    assert_eq!(function.command_version, Some(57));
    assert_eq!(function.state(), FunctionState::Valid);
    function.commands.push(FunctionLine::new("say a"));
    assert_eq!(function.commands[0].line, 0);
    let (_, again) = rewritten(&function);
    assert_eq!(raws(&again), ["say a"]);
    assert_eq!(again.name, function.name);
}

#[test]
fn a_line_that_would_not_read_back_as_one_command_is_not_written() {
    // A line break splits the command; a blank line and a `#` line read back as nothing; a
    // final CR reads back as part of the line ending.
    for bad in ["say a\nsay b", "", "   ", "# say", "  # say", "say a\r"] {
        let mut function = Function::new(FunctionPath::parse("x"));
        function.commands.push(FunctionLine::new("say ok"));
        function.commands.push(FunctionLine::new(bad));
        refused_at(&function, 1);
    }
}

#[test]
fn a_carriage_return_inside_a_line_is_written_as_written() {
    // A CR inside a line is part of the line: it reads back as written.
    let function = parse("x", b"say a\rb\n");
    assert_eq!(raws(&function), ["say a\rb"]);
    assert_eq!(function.to_json().unwrap(), "say a\rb\n");
}

#[test]
fn a_first_line_that_starts_with_a_byte_order_mark_is_not_written() {
    // Read back, the mark would be taken for the file's BOM and the line would lose it.
    let mut function = Function::new(FunctionPath::parse("x"));
    function.commands.push(FunctionLine::new("\u{feff}say a"));
    function.commands.push(FunctionLine::new("say b"));
    refused_at(&function, 0);
}

#[test]
fn a_byte_order_mark_at_the_start_of_a_later_line_is_written_as_written() {
    // On a later line the mark is part of the line and reads back as written.
    let mut function = Function::new(FunctionPath::parse("x"));
    function.commands.push(FunctionLine::new("say b"));
    function.commands.push(FunctionLine::new("\u{feff}say a"));
    let text = function.to_json().unwrap();
    assert_eq!(text, "say b\n\u{feff}say a\n");
    let mut cx = LoadContext::detached();
    cx.min_engine_version = None;
    let again = parse_with("x", text.as_bytes(), &cx);
    assert_eq!(raws(&again), ["say b", "\u{feff}say a"]);
}

#[test]
fn a_function_is_placed_at_functions_name_mcfunction() {
    let function = Function::new(FunctionPath::parse("a/b"));
    assert_eq!(function.default_path().as_str(), "functions/a/b.mcfunction");
    // The path names the function again.
    let again = parse_with("a/b", b"", &LoadContext::detached());
    assert_eq!(again.name, function.name);
}

#[test]
fn a_function_whose_name_no_pack_path_holds_is_placed_at_a_placeholder() {
    let malformed = Function::new(FunctionPath::parse("a:b"));
    assert_eq!(malformed.default_path().as_str(), "functions/_.mcfunction");
}
