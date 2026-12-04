//! The unknown command, vanilla's own check of a line's first word against the command table:
//! its texts and hints, the lines it names, and the words it knows.

use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, DiagnosticDetail, Severity};
use bedrock_addon_core::document::{Content, Rejected};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::vanilla;
use bedrock_addon_core::version::MinEngineVersion;
use bedrock_addon_family_function::{Function, FunctionLine};
use std::fmt::Write as _;

use crate::common::{
    Rendered, commands, finding, fixture_file, function, header, line, rejected, rejected_findings,
    rendered, unknown,
};

/// The errors of `rejected`, each as its code, its arguments and the file it names.
fn errors(rejected: &Rejected) -> Vec<(&'static str, Vec<String>, String)> {
    rejected
        .diagnostics
        .iter()
        .filter(|finding| finding.severity == Severity::Error)
        .map(|finding| {
            let path = finding.location.path.as_ref().expect("a file");
            (
                finding.code.id(),
                finding.code.args().to_vec(),
                path.as_str().to_owned(),
            )
        })
        .collect()
}

/// An error of code `code` with `args`, in `file`.
fn error(code: &'static str, args: &[&str], file: &str) -> (&'static str, Vec<String>, String) {
    let args = args.iter().map(|arg| (*arg).to_owned()).collect();
    (code, args, file.to_owned())
}

/// The unknown-command error with the comment hint and `text`.
fn unknown_comment(severity: Severity, text: &str) -> Rendered {
    finding("function/unknown_command_comment", severity, text)
}

/// The unknown-command error with the slash hint and `text`.
fn unknown_slash(severity: Severity, text: &str) -> Rendered {
    finding("function/unknown_command_slash", severity, text)
}

#[test]
fn a_double_slash_line_gets_the_comment_hint() {
    // `// note` under min_engine_version 1.16.0.
    assert_eq!(
        rejected_findings("double_slash", "x"),
        [
            finding("function/failed_header", Severity::Error, &header("x")),
            unknown_comment(
                Severity::Error,
                "Error on line 1: unknown or invalid command '//' (If you intended to make a comment use '#' instead of '//')"
            ),
        ]
    );
}

#[test]
fn a_leading_slash_gets_the_slash_hint() {
    // `/say hi` under min_engine_version 1.16.0.
    assert_eq!(
        rejected_findings("leading_slash", "x"),
        [
            finding("function/failed_header", Severity::Error, &header("x")),
            unknown_slash(
                Severity::Error,
                "Error on line 1: unknown or invalid command '/say' (Commands in functions may not begin with '/')"
            ),
        ]
    );
}

#[test]
fn a_lone_slash_gets_no_hint() {
    // `/ say hi`: the first word is `/`, one byte.
    assert_eq!(
        rejected_findings("lone_slash", "x"),
        [
            finding("function/failed_header", Severity::Error, &header("x")),
            unknown(
                Severity::Error,
                "Error on line 1: unknown or invalid command '/'"
            ),
        ]
    );
}

#[test]
fn the_hints_look_at_the_first_word_only() {
    // `//note x`, `/x`, `/`, `say // no`, `say /no`, `x//`, `x/` under 1.15.0: every line is
    // read, the bad ones dropped.
    let document = function("hints", "p0", "x");
    assert_eq!(
        rendered(document.diagnostics())[1..],
        [
            unknown_comment(
                Severity::Warning,
                "Error on line 1: unknown or invalid command '//note' (If you intended to make a comment use '#' instead of '//')"
            ),
            unknown_slash(
                Severity::Warning,
                "Error on line 2: unknown or invalid command '/x' (Commands in functions may not begin with '/')"
            ),
            unknown(
                Severity::Warning,
                "Error on line 3: unknown or invalid command '/'"
            ),
            unknown(
                Severity::Warning,
                "Error on line 6: unknown or invalid command 'x//'"
            ),
            unknown(
                Severity::Warning,
                "Error on line 7: unknown or invalid command 'x/'"
            ),
        ]
    );
    assert_eq!(
        document.commands,
        [line(4, "say // no"), line(5, "say /no")]
    );
}

#[test]
fn an_error_names_the_physical_line() {
    // A blank line, a comment, then `bogus` on line 3.
    assert_eq!(
        rejected_findings("line_numbers", "x"),
        [
            finding("function/failed_header", Severity::Error, &header("x")),
            unknown(
                Severity::Error,
                "Error on line 3: unknown or invalid command 'bogus'"
            ),
        ]
    );
}

#[test]
fn every_line_naming_no_command_is_reported_after_one_header() {
    // `bogus`, `say ok`, `worse`.
    assert_eq!(
        rejected_findings("every_error_reported", "a/b"),
        [
            finding("function/failed_header", Severity::Error, &header("a/b")),
            unknown(
                Severity::Error,
                "Error on line 1: unknown or invalid command 'bogus'"
            ),
            unknown(
                Severity::Error,
                "Error on line 3: unknown or invalid command 'worse'"
            ),
        ]
    );
}

#[test]
fn a_line_finding_carries_the_span_of_its_line() {
    // A BOM, `say a` CR LF, `  bogus  ` CR LF, `say b`, under 1.15.0.
    let document = function("line_span", "p0", "x");
    let bytes = fixture_file("line_span", "p0", "functions/x.mcfunction");
    let [header, bogus] = document.diagnostics().iter().collect::<Vec<_>>()[..] else {
        panic!("two findings, not {}", document.diagnostics().len());
    };
    assert_eq!(header.location.span, None);
    let span = bogus.location.span.expect("the line's span");
    assert_eq!((span.offset, span.len), (10, 9));
    let range = span.offset as usize..(span.offset + span.len) as usize;
    assert_eq!(&bytes[range], b"  bogus  ");
    assert_eq!(
        bogus.location.path.as_ref().unwrap().as_str(),
        "functions/x.mcfunction"
    );
}

#[test]
fn a_command_is_found_by_name_or_alias_whatever_its_case() {
    // `SAY upper`, `tp @s ~ ~ ~`, `? say`, `Tp @s ~ ~ ~` under 1.21.0.
    let document = function("case_and_alias", "p0", "x");
    assert_eq!(document.commands.len(), 4);
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_namespaced_first_word_is_kept_with_an_information() {
    // `demo:custom arg` then `say hi` under 1.21.0: only a script can register a namespaced
    // command, which nothing here can know, so the line is kept and the function loads.
    let document = function("custom_command", "p0", "x");
    assert_eq!(
        document.commands,
        [line(1, "demo:custom arg"), line(2, "say hi")]
    );
    assert!(document.dropped.is_empty());
    let [information] = document.diagnostics().iter().collect::<Vec<_>>()[..] else {
        panic!("one finding, not {}", document.diagnostics().len());
    };
    assert_eq!(information.severity, Severity::Info);
    assert_eq!(
        information.code,
        Code::from(&core_codes::UNRESOLVED_REFERENCE)
    );
    assert_eq!(
        information.detail.as_deref(),
        Some(&DiagnosticDetail::Reference {
            kind: "command",
            id: "demo:custom".to_owned(),
            hint: None,
        })
    );
    assert!(document.is_auto_completed());
}

/// The commands vanilla registers only with a world feature the public command table does not
/// cover (education, developer builds).
const FEATURE_GATED: [&str; 7] = [
    "ability",
    "agent",
    "immutableworld",
    "worldbuilder",
    "classroommode",
    "code",
    "summon_noai",
];

/// The game knows these commands when the world has their feature; the command table we check
/// against does not list them, so we keep their lines with an information instead of telling
/// an unknown command.
#[test]
fn a_feature_gated_command_is_kept_with_an_information() {
    // One line per gated command, then `say hi`: `new` under min_engine_version 1.21.0 (command
    // version 39, where an unknown command rejects the function) and `old` under 1.15.0 (11,
    // where it drops the line). Vanilla's `isValidCommand` knows these names when the world
    // has the feature; the table does not, so neither rule may fire.
    for (pack, name, version) in [("p0", "new", 39), ("p1", "old", 11)] {
        let document = function("feature_gated_commands", pack, name);
        assert_eq!(document.command_version, Some(version), "{name}");
        assert_eq!(document.commands.len(), 8, "{name}");
        assert!(document.dropped.is_empty(), "{name}");
        let informed: Vec<&str> = document
            .diagnostics()
            .iter()
            .map(|finding| {
                assert_eq!(finding.severity, Severity::Info, "{name}");
                assert_eq!(
                    finding.code,
                    Code::from(&core_codes::UNRESOLVED_REFERENCE),
                    "{name}"
                );
                assert!(finding.location.span.is_some(), "{name}");
                let Some(DiagnosticDetail::Reference { kind, id, hint }) =
                    finding.detail.as_deref()
                else {
                    panic!("{name}: no reference detail");
                };
                assert_eq!(*kind, "feature-gated command", "{name}");
                assert_eq!(*hint, None, "{name}");
                id.as_str()
            })
            .collect();
        assert_eq!(informed, FEATURE_GATED, "{name}");
        assert!(document.is_auto_completed(), "{name}");
    }
}

#[test]
fn a_word_that_only_resembles_a_feature_gated_command_is_unknown() {
    // `agents`, `Agent x` and `abilit` under 1.21.0: the list is exact names, case folded as
    // the table's are.
    let rejected = rejected("near_feature_gated_commands", "p0", "near");
    // The header, the two errors, then the information for `Agent`, a feature-gated command
    // named as written.
    assert_eq!(
        rendered(&rejected.diagnostics)[..3],
        [
            finding("function/failed_header", Severity::Error, &header("near")),
            unknown(
                Severity::Error,
                "Error on line 1: unknown or invalid command 'agents'"
            ),
            unknown(
                Severity::Error,
                "Error on line 3: unknown or invalid command 'abilit'"
            ),
        ]
    );
    let [_, _, _, gated] = &rejected.diagnostics.iter().collect::<Vec<_>>()[..] else {
        panic!("four findings, not {}", rejected.diagnostics.len());
    };
    assert_eq!(gated.severity, Severity::Info);
    assert_eq!(gated.code, Code::from(&core_codes::UNRESOLVED_REFERENCE));
    assert_eq!(
        gated.detail.as_deref(),
        Some(&DiagnosticDetail::Reference {
            kind: "feature-gated command",
            id: "Agent".to_owned(),
            hint: None,
        })
    );
}

#[test]
fn the_unknown_command_check_reads_the_core_command_table() {
    // Every command of the table, by its name and by each alias, is a known first word: a
    // file with one line per name loads with every line kept, under the current command
    // version (where one unknown word would reject it) and under 11 (where it would be dropped).
    let names: Vec<&str> = vanilla::commands()
        .iter()
        .flat_map(|command| std::iter::once(command.name).chain(command.aliases.iter().copied()))
        .collect();
    assert_eq!(vanilla::commands().len(), 84);
    assert!(names.len() > 84, "the aliases are run too");
    assert!(names.contains(&"tp") && names.contains(&"?"));
    let text = names.iter().fold(String::new(), |mut out, name| {
        writeln!(out, "{name} x").unwrap();
        out
    });
    let path = PackPath::new("functions/every.mcfunction").unwrap();
    let mut old = LoadContext::detached();
    old.min_engine_version = Some(MinEngineVersion::new(1, 15, 0));
    for cx in [LoadContext::detached(), old] {
        let document = Function::parse(&path, text.as_bytes(), &cx)
            .unwrap_or_else(|rejected| panic!("{rejected}"));
        let words: Vec<&str> = document.commands.iter().map(FunctionLine::name).collect();
        assert_eq!(words, names);
        assert!(document.dropped.is_empty());
        // Nothing but the arity lint may speak.
        for finding in document.diagnostics() {
            assert_eq!(finding.code, Code::from(&core_codes::INVALID_VALUE));
        }
    }
    // The same file with one word outside the table is rejected for that word.
    let bad = format!("{text}bogus x\n");
    let rejected = Function::parse(&path, bad.as_bytes(), &LoadContext::detached())
        .expect_err("a word outside the table");
    let file = "functions/every.mcfunction";
    let last = (names.len() + 1).to_string();
    assert_eq!(
        errors(&rejected),
        [
            error("function/failed_header", &["every"], file),
            error("function/unknown_command", &[&last, "bogus"], file),
        ]
    );
}

/// A host whose provider has no `say`: the first word is asked of the context's provider, so
/// a `say` line is an unknown command, rejected under the current command version as a word
/// outside the table is.
struct NoSay;

impl bedrock_addon_core::load::BuiltIns for NoSay {
    fn contains(&self, _kind: &'static str, _id: &str) -> bool {
        false
    }
    fn command(&self, name: &str) -> Option<&vanilla::Command> {
        if name.eq_ignore_ascii_case("say") {
            None
        } else {
            vanilla::GeneratedBuiltIns.command(name)
        }
    }
}

#[test]
fn the_unknown_command_check_asks_the_context_s_provider() {
    let path = PackPath::new("functions/hello.mcfunction").unwrap();
    let text = b"say hi\ntp @s ~ ~ ~\n";
    let tables = Function::parse(&path, text, &LoadContext::detached())
        .unwrap_or_else(|rejected| panic!("{rejected}"));
    assert_eq!(commands(&tables), ["say hi", "tp @s ~ ~ ~"]);
    let mut hosted = LoadContext::detached();
    hosted.set_built_ins(Some(std::sync::Arc::new(NoSay)));
    let rejected = Function::parse(&path, text, &hosted).expect_err("no `say`");
    let file = "functions/hello.mcfunction";
    assert_eq!(
        errors(&rejected),
        [
            error("function/failed_header", &["hello"], file),
            error("function/unknown_command", &["1", "say"], file),
        ]
    );
    // Below command version 12 the line is dropped and the function kept.
    hosted.min_engine_version = Some(MinEngineVersion::new(1, 15, 0));
    let kept =
        Function::parse(&path, text, &hosted).unwrap_or_else(|rejected| panic!("{rejected}"));
    assert_eq!(commands(&kept), ["tp @s ~ ~ ~"]);
    assert_eq!(kept.dropped.len(), 1);
}
