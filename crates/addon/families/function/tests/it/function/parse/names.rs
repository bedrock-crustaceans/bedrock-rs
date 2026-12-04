//! The name of a function: which file path is a function, what the path names it, and whether
//! `/function` can call it.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Severity};
use bedrock_addon_core::document::Content;
use bedrock_addon_core::id::FunctionPath;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_function::Function;

use crate::common::{commands, function, parse};

#[test]
fn only_a_file_at_functions_name_mcfunction_parses_as_a_function() {
    let cx = LoadContext::detached();
    for path in [
        "a.mcfunction",
        "functions/a.txt",
        "functions/a.MCFUNCTION",
        "functions/.mcfunction",
        "Functions/a.mcfunction",
        "other/functions/a.mcfunction",
    ] {
        let rejected =
            Function::parse(&PackPath::new(path).unwrap(), b"say hi\n", &cx).expect_err(path);
        let [finding] = rejected.diagnostics.iter().collect::<Vec<_>>()[..] else {
            panic!("{path}: one finding");
        };
        assert_eq!(finding.severity, Severity::Error, "{path}");
        assert_eq!(
            finding.code,
            Code::from(&core_codes::IGNORED_FILE),
            "{path}"
        );
        assert_eq!(rejected.origin.path.as_str(), path);
    }
}

/// The game keeps `a/` and `a` apart; we do not, because a function path compares by its
/// segments.
#[test]
fn a_name_ending_in_a_slash_equals_the_bare_name() {
    // `functions/a/.mcfunction` is vanilla's function `a/`, distinct from `a`. A function path
    // compares by its segments, so the two are one key here.
    let function = parse("a/", b"say hi\n");
    assert_eq!(function.name.as_str(), "a/");
    assert_eq!(function.name, FunctionPath::parse("a"));
}

#[test]
fn a_function_named_with_a_space_loads_but_cannot_be_called() {
    // `functions/my func.mcfunction`: `/function "my func"` is
    // `commands.function.invalidCharacters`.
    let document = function("name_with_a_space", "p0", "my func");
    assert_eq!(document.name, FunctionPath::parse("my func"));
    assert_eq!(commands(&document), ["say hi"]);
    assert!(!document.is_callable());
    assert!(document.diagnostics().is_empty());
}

/// Whether `/function` accepts a function called `name`.
fn callable(name: &str) -> bool {
    Function::new(FunctionPath::parse(name)).is_callable()
}

#[test]
fn a_name_of_letters_digits_and_six_punctuation_characters_can_be_called() {
    assert!(callable("AZaz09"));
    assert!(callable("a/b"));
    for allowed in ["(", ")", "-", ".", "/", "_", "A", "Z", "a", "z", "0", "9"] {
        assert!(callable(allowed), "{allowed:?}");
        assert!(callable(&format!("x{allowed}y")), "{allowed:?}");
    }
}

#[test]
fn a_name_with_any_other_byte_cannot_be_called() {
    // The neighbours of each accepted range, and the rest of the punctuation between them.
    for rejected in [
        " ", "!", "\"", "#", "$", "%", "&", "'", "*", "+", ",", ":", ";", "<", "=", ">", "?", "@",
        "[", "\\", "]", "^", "`", "{", "|", "}", "~", "\u{7f}", "é",
    ] {
        assert!(!callable(rejected), "{rejected:?}");
        assert!(!callable(&format!("x{rejected}y")), "{rejected:?}");
    }
}
