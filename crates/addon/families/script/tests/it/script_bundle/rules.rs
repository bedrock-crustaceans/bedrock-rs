//! The findings of a bundle scanned outside a stack, for the rules no fixture pack reaches and
//! both sides of the ones a fixture shows one side of: severities by reachability, the hints,
//! the native-module answers of a host, the entry.

use std::fmt::Write as _;

use bedrock_addon_core::diagnostic::{DiagnosticDetail, NotFoundHint, Severity};
use bedrock_addon_family_script::{
    ImportKind, Resolution, ScanOptions, ScriptBundle, ScriptPath, ScriptSyntaxKind,
};

use super::common::{
    Host, INVALID_UTF8, NOT_FOUND, SYNTAX_IDS, finding_of, findings, found, scan, scan_with,
};

#[test]
fn a_non_literal_dynamic_import_is_a_note_at_its_site() {
    let bundle = scan(&[(
        "scripts/main.js",
        b"const n = \"./a.js\";\nimport(n);\nimport(\"./\" + n);\n",
    )]);
    assert_eq!(
        findings(&bundle),
        [
            found("core/script_import_not_checked", "info", "scripts/main.js"),
            found("core/script_import_not_checked", "info", "scripts/main.js"),
        ]
    );
    let main = bundle.main().unwrap();
    assert_eq!(main.imports()[0].kind, ImportKind::DynamicNonLiteral);
    assert_eq!(main.imports()[0].resolution, Resolution::NotChecked);
    assert_eq!((main.imports()[0].line, main.imports()[0].column), (2, 1));
    assert_eq!((main.imports()[1].line, main.imports()[1].column), (3, 1));
    // The span of a finding is its site's offset.
    let offsets: Vec<u32> = bundle
        .findings()
        .map(|finding| finding.location.span.expect("a span").offset)
        .collect();
    assert_eq!(offsets, [20, 31]);
}

/// A pack's `scripts/main.js` and three `.js` files outside `scripts/`, one of them with
/// the extension in upper case.
const OUTSIDE_SCRIPTS: [(&str, &[u8]); 4] = [
    ("scripts/main.js", b""),
    ("src/a.js", b""),
    ("b.js", b""),
    ("src/c.JS", b""),
];

#[test]
fn a_js_file_outside_scripts_is_a_note_per_file_of_a_pack_with_a_module() {
    assert_eq!(
        findings(&scan(&OUTSIDE_SCRIPTS)),
        [
            found("core/script_file_not_loadable", "info", "b.js"),
            found("core/script_file_not_loadable", "info", "src/a.js"),
        ]
    );
}

/// Without a module nothing runs at all: one note for the pack, none per file.
#[test]
fn without_a_module_a_js_file_outside_scripts_gets_no_note_of_its_own() {
    let without = scan_with(&OUTSIDE_SCRIPTS, None, ScanOptions::default());
    assert_eq!(
        findings(&without),
        [found("core/script_file_not_loadable", "info", "")]
    );
}

#[test]
fn the_scripts_of_a_pack_without_a_module_are_one_note_and_none_without_script_files() {
    let two = scan_with(
        &[("scripts/a.js", b""), ("scripts/b.js", b"")],
        None,
        ScanOptions::default(),
    );
    assert_eq!(
        findings(&two),
        [found("core/script_file_not_loadable", "info", "")]
    );
    assert_eq!(two.entry, None);
    assert_eq!(two.graph, None);
    let none = scan_with(&[("scripts/readme.txt", b"")], None, ScanOptions::default());
    assert_eq!(findings(&none), []);
}

/// An entry with a missing import and an import that ends the engine's process, and another
/// file with a missing import.
const UNSOUND_IMPORTS: [(&str, &[u8]); 2] = [
    (
        "scripts/main.js",
        b"import \"./missing.js\";\nimport(\"./\");\n",
    ),
    ("scripts/other.js", b"import \"./missing.js\";\n"),
];

#[test]
fn with_the_imports_not_scanned_the_bundle_says_so_once_and_resolves_nothing() {
    let off = scan_with(
        &UNSOUND_IMPORTS,
        Some(&Host::default()),
        ScanOptions::default().with_imports(false),
    );
    assert_eq!(
        findings(&off),
        [found("core/scripts_not_checked", "info", "")]
    );
    assert_eq!(off.graph, None);
    assert!(off.entry.is_some());
    assert!(
        off.imports()
            .all(|(_, site)| site.resolution == Resolution::NotChecked)
    );
}

#[test]
fn the_imports_are_scanned_by_default() {
    assert_eq!(
        ScanOptions::default(),
        ScanOptions::default().with_imports(true)
    );
}

#[test]
fn with_imports_scanned_the_bundle_has_its_graph_and_its_findings() {
    let on = scan_with(
        &UNSOUND_IMPORTS,
        Some(&Host::default()),
        ScanOptions::default(),
    );
    assert!(on.graph.is_some());
    assert_eq!(
        findings(&on),
        [
            found(NOT_FOUND, "error", "scripts/main.js"),
            found(
                "core/script_import_crashes_engine",
                "error",
                "scripts/main.js"
            ),
        ]
    );
}

/// A file with something wrong in it, reached statically, through `import()` only, and not
/// at all.
fn by_reach(broken: &[u8]) -> Vec<(String, String, String)> {
    let bundle = scan(&[
        (
            "scripts/main.js",
            b"import \"./s.js\";\nimport(\"./d.js\");\n",
        ),
        ("scripts/s.js", broken),
        ("scripts/d.js", broken),
        ("scripts/u.js", broken),
    ]);
    let graph = bundle.graph.as_ref().expect("a graph");
    let names = |set: &std::collections::BTreeSet<ScriptPath>| -> Vec<String> {
        set.iter().map(|n| n.as_str().to_owned()).collect()
    };
    assert_eq!(names(&graph.reachable_static), ["main.js", "s.js"]);
    assert_eq!(names(&graph.reachable_dynamic), ["d.js"]);
    assert!(graph.reaches(&ScriptPath::new("d.js")));
    assert!(graph.reaches(&ScriptPath::new("s.js")));
    assert!(!graph.reaches(&ScriptPath::new("u.js")));
    findings(&bundle)
}

#[test]
fn invalid_utf8_is_an_error_where_the_entry_reaches_and_a_note_elsewhere() {
    assert_eq!(
        by_reach(b"export const v = \"\xff\";"),
        [
            found(INVALID_UTF8, "error", "scripts/d.js"),
            found(INVALID_UTF8, "error", "scripts/s.js"),
            found("script/unread_not_utf8", "info", "scripts/u.js"),
        ]
    );
}

/// The findings about the syntax of `file` in `bundle`: severity and text, in order.
fn syntax_of(bundle: &ScriptBundle, file: &str) -> Vec<(String, String)> {
    bundle
        .findings()
        .map(finding_of)
        .filter(|finding| SYNTAX_IDS.contains(&finding.code.as_str()) && finding.file == file)
        .map(|finding| (finding.severity, finding.text))
        .collect()
}

// The engine's sentence for invalid UTF-8 was probed once, for a main file with the
// byte on line 1. A file nothing imports is never read by the engine, so
// the note about it is ours and does not quote the engine.
#[test]
fn invalid_utf8_in_a_file_nothing_reaches_does_not_carry_the_engine_s_sentence() {
    let bundle = scan(&[
        ("scripts/main.js", b"import \"@minecraft/server\";\n"),
        ("scripts/sub/u.js", b"// one\n// two\nconst v = \"\xff\";\n"),
    ]);
    assert_eq!(
        syntax_of(&bundle, "scripts/sub/u.js"),
        [(
            "info".to_owned(),
            "sub/u.js is not UTF-8 at line 3; nothing imports the file, so the engine never \
             reads it"
                .to_owned()
        )]
    );
}

// For a file the entry reaches the sentence is the engine's. That it names a member of
// a sub-folder by its path below `scripts/`, and a line other than 1 by the line of the bad
// byte, is inferred from the one probe (`main.js:1`).
#[test]
fn invalid_utf8_in_a_reached_file_names_the_member_and_the_line_of_the_byte() {
    let bundle = scan(&[
        ("scripts/main.js", b"import \"./sub/s.js\";\n"),
        ("scripts/sub/s.js", b"// one\n// two\nconst v = \"\xff\";\n"),
    ]);
    assert_eq!(
        syntax_of(&bundle, "scripts/sub/s.js"),
        [(
            "error".to_owned(),
            "SyntaxError: invalid UTF-8 sequence    at sub/s.js:3".to_owned()
        )]
    );
}

// The engine stops at a file's first error. A string its line ends inside, before the
// byte that is no UTF-8, is that first error: the file gets the syntax finding, and the
// finding about the byte does not quote a sentence the engine would not print.
#[test]
fn invalid_utf8_behind_an_earlier_syntax_error_does_not_carry_the_engine_s_sentence() {
    let bundle = scan(&[
        ("scripts/main.js", b"import \"./s.js\";\n"),
        ("scripts/s.js", b"const a = \"open\nconst v = \"\xff\";\n"),
    ]);
    assert_eq!(
        syntax_of(&bundle, "scripts/s.js"),
        [
            (
                "error".to_owned(),
                "s.js is not UTF-8 at line 2; a syntax error comes before it".to_owned()
            ),
            (
                "error".to_owned(),
                "syntax error in a script file".to_owned()
            ),
        ]
    );
    let content = bundle.files[&ScriptPath::new("s.js")]
        .content
        .as_ref()
        .unwrap();
    assert_eq!(
        content
            .syntax
            .as_ref()
            .map(|syntax| (&syntax.kind, syntax.at.offset)),
        Some((&ScriptSyntaxKind::UnterminatedString, 10))
    );
    assert_eq!(
        content.utf8.map_err(|error| (error.offset, error.line)),
        Err((27, 2))
    );
}

/// A string, a template or a comment still open where the bytes stop being UTF-8 is no error
/// of its own: the engine's first error is the byte.
#[test]
fn a_literal_still_open_where_the_bytes_stop_being_utf8_is_no_error_of_its_own() {
    for open in [
        &b"const v = \"\xff\";\n"[..],
        b"const v = `one\ntwo \xff`;\n",
        b"/* one\n \xff */\n",
    ] {
        let bundle = scan(&[
            ("scripts/main.js", b"import \"./s.js\";\n"),
            ("scripts/s.js", open),
        ]);
        assert_eq!(
            findings(&bundle),
            [found(INVALID_UTF8, "error", "scripts/s.js")],
            "{open:?}"
        );
    }
}

#[test]
fn a_lexical_error_is_an_error_in_the_static_graph_and_a_note_elsewhere() {
    assert_eq!(
        by_reach(b"export const v = \"open\n"),
        [
            found("core/script_syntax_error", "info", "scripts/d.js"),
            found("core/script_syntax_error", "error", "scripts/s.js"),
            found("core/script_syntax_error", "info", "scripts/u.js"),
        ]
    );
    let bundle = scan(&[("scripts/main.js", b"import \"./a.js\";\n/* open")]);
    let syntax = bundle
        .main()
        .unwrap()
        .content
        .as_ref()
        .unwrap()
        .syntax
        .clone()
        .expect("the error");
    assert_eq!(syntax.kind, ScriptSyntaxKind::UnterminatedComment);
    assert_eq!(
        (syntax.at.line, syntax.at.column, syntax.at.offset),
        (2, 1, 17)
    );
    // The site before the error is kept and resolved.
    assert_eq!(bundle.main().unwrap().imports().len(), 1);
}

#[test]
fn import_attributes_fail_the_file_they_are_in_by_its_reach() {
    assert_eq!(
        by_reach(b"import \"@minecraft/server\" with { type: \"json\" };"),
        [
            found("script/script_expecting_semicolon", "info", "scripts/d.js"),
            found("script/script_expecting_semicolon", "error", "scripts/s.js"),
        ]
    );
    // Without attributes the same import is nothing.
    assert_eq!(by_reach(b"import \"@minecraft/server\";"), []);
}

#[test]
fn a_missing_import_is_an_error_when_static_in_the_static_graph_and_a_note_otherwise() {
    assert_eq!(
        by_reach(b"import \"./gone.js\";\nimport(\"./gone.js\");\nexport * from \"./gone2.js\";\n"),
        [
            // Reached through `import()` only: all three reject that one promise.
            found(NOT_FOUND, "info", "scripts/d.js"),
            found(NOT_FOUND, "info", "scripts/d.js"),
            found(NOT_FOUND, "info", "scripts/d.js"),
            // Linked with the entry: the static import and the re-export fail the plugin.
            found(NOT_FOUND, "error", "scripts/s.js"),
            found(NOT_FOUND, "info", "scripts/s.js"),
            found(NOT_FOUND, "error", "scripts/s.js"),
        ]
    );
}

#[test]
fn unknown_and_restricted_modules_are_told_by_how_they_are_imported() {
    let host = Host {
        restricted: &["@minecraft/server-bindings"],
        ..Host::default()
    };
    let source = b"import \"@minecraft/nope\";\nimport(\"@minecraft/nope\");\n\
        import \"@minecraft/server-bindings\";\nimport(\"@minecraft/server-bindings\");\n\
        import \"@minecraft/server\";\n";
    let bundle = scan_with(
        &[("scripts/main.js", source)],
        Some(&host),
        ScanOptions::default(),
    );
    assert_eq!(
        findings(&bundle),
        [
            found(
                "core/script_module_unrecognized",
                "error",
                "scripts/main.js"
            ),
            found("core/script_module_unrecognized", "info", "scripts/main.js"),
            found("core/script_module_restricted", "error", "scripts/main.js"),
            found("core/script_module_restricted", "info", "scripts/main.js"),
        ]
    );
    let restricted = bundle.findings().nth(2).unwrap();
    assert_eq!(
        restricted.code,
        bedrock_addon_core::diagnostic::codes::SCRIPT_MODULE_RESTRICTED
            .with(["@minecraft/server-bindings", "main.js"])
    );
    assert_eq!(
        bundle.main().unwrap().imports()[4].resolution,
        Resolution::Native {
            name: "@minecraft/server".to_owned()
        }
    );
}

#[test]
fn a_native_name_wins_over_a_file_and_an_at_name_falls_back_to_a_file() {
    let host = Host {
        available: &["@minecraft/server", "plain-native"],
        ..Host::default()
    };
    let bundle = scan_with(
        &[
            (
                "scripts/main.js",
                b"import \"plain-native\";\nimport \"@scope/file.js\";\nimport \"@scope/gone.js\";\nimport \"\";\n",
            ),
            ("scripts/plain-native.js", b""),
            ("scripts/@scope/file.js", b""),
        ],
        Some(&host),
        ScanOptions::default(),
    );
    let resolutions: Vec<&Resolution> = bundle
        .main()
        .unwrap()
        .imports()
        .iter()
        .map(|site| &site.resolution)
        .collect();
    assert_eq!(
        resolutions,
        [
            // The exact name of a native module is returned as written, before any file.
            &Resolution::Native {
                name: "plain-native".to_owned()
            },
            // An `@` name the context does not have is loaded as a file of that exact name.
            &Resolution::File(ScriptPath::new("@scope/file.js")),
            &Resolution::Unrecognized {
                name: "@scope/gone.js".to_owned()
            },
            // The empty specifier is looked up as the empty name.
            &Resolution::NotFound {
                looked_up: String::new(),
                hint: None,
                near: None
            },
        ]
    );
}

#[test]
fn eval_and_import_meta_are_told_in_reached_files_only() {
    let source: &[u8] = b"eval(\"1\");\nimport.meta.url;\nimport.meta;\n";
    let files: [(&str, &[u8]); 3] = [
        ("scripts/main.js", b"import \"./s.js\";\n"),
        ("scripts/s.js", source),
        ("scripts/u.js", source),
    ];
    let bundle = scan(&files);
    assert_eq!(
        findings(&bundle),
        [
            found(
                "core/script_eval_without_capability",
                "info",
                "scripts/s.js"
            ),
            found("core/script_import_meta_empty", "info", "scripts/s.js"),
        ]
    );
    let capable = Host {
        script_eval: true,
        ..Host::default()
    };
    let bundle = scan_with(&files, Some(&capable), ScanOptions::default());
    assert_eq!(
        findings(&bundle),
        [found(
            "core/script_import_meta_empty",
            "info",
            "scripts/s.js"
        )]
    );
}

#[test]
fn a_static_import_of_an_overlong_path_is_an_error_too() {
    let long = "a".repeat(1100);
    let source = format!("import \"{long}\";\nimport \"./{long}\";\n");
    let bundle = scan(&[("scripts/main.js", source.as_bytes())]);
    assert_eq!(
        findings(&bundle),
        [
            found(NOT_FOUND, "error", "scripts/main.js"),
            found(NOT_FOUND, "error", "scripts/main.js"),
        ]
    );
    let looked_up: Vec<String> = bundle
        .findings()
        .map(|finding| {
            match finding
                .code
                .args_of(&bedrock_addon_core::diagnostic::codes::SCRIPT_IMPORT_NOT_FOUND)
            {
                Some([specifier]) => specifier.clone(),
                _ => panic!("{:?}", finding.code),
            }
        })
        .collect();
    assert_eq!(looked_up, [".js", ""]);
    // One byte under the limit is an ordinary missing import: an error.
    let fits = "a".repeat(1023);
    let source = format!("import \"{fits}\";\n");
    let bundle = scan(&[("scripts/main.js", source.as_bytes())]);
    assert_eq!(
        findings(&bundle),
        [found(NOT_FOUND, "error", "scripts/main.js")]
    );
}

#[test]
fn a_crash_specifier_is_an_error_in_a_file_nothing_reaches() {
    let crashing: &[u8] =
        b"import(\"..\");\nexport * from \"./\";\nimport \"./ok.js\";\nimport \"./gone.js\";\n";
    let files: [(&str, &[u8]); 3] = [
        ("scripts/main.js", b""),
        ("scripts/unreached.js", crashing),
        ("scripts/ok.js", b""),
    ];
    let bundle = scan(&files);
    assert_eq!(
        findings(&bundle),
        [
            found(
                "core/script_import_crashes_engine",
                "error",
                "scripts/unreached.js"
            ),
            found(
                "core/script_import_crashes_engine",
                "error",
                "scripts/unreached.js"
            ),
        ]
    );
    let sites = &bundle.files[&ScriptPath::new("unreached.js")].imports();
    assert_eq!(sites[0].resolution, Resolution::CrashesEngine);
    assert_eq!(sites[1].resolution, Resolution::CrashesEngine);
    // The other imports of a file nothing reaches are not looked at, missing or not.
    assert_eq!(sites[2].resolution, Resolution::NotChecked);
    assert_eq!(sites[3].resolution, Resolution::NotChecked);
    // In a pack without a module nothing runs: the one note for the pack.
    let without = scan_with(&files, None, ScanOptions::default());
    assert_eq!(
        findings(&without),
        [found("core/script_file_not_loadable", "info", "")]
    );
}

#[test]
fn a_missing_import_carries_each_hint_and_the_file_it_points_at() {
    let specs = [
        (
            "scripts/lib/b.js",
            Some(NotFoundHint::ScriptsPrefix),
            Some("lib/b.js"),
        ),
        (
            "scripts/lib/nope.js",
            Some(NotFoundHint::ScriptsPrefix),
            None,
        ),
        ("../up.js", Some(NotFoundHint::EscapesRoot), None),
        (
            "./LIB/B.js",
            Some(NotFoundHint::CaseMismatch),
            Some("lib/b.js"),
        ),
        (
            "./dir",
            Some(NotFoundHint::DirectoryIndex),
            Some("dir/index.js"),
        ),
        (
            "./dir.js",
            Some(NotFoundHint::DirectoryIndex),
            Some("dir/index.js"),
        ),
        ("./conf.json", Some(NotFoundHint::ImportedAsJson), None),
        ("./mod.mjs", Some(NotFoundHint::AppendedJs), None),
        ("./lib/../lib/b.js", Some(NotFoundHint::MidPathDots), None),
        ("lodash", Some(NotFoundHint::BarePackage), None),
        // A bare path with a folder is a path, not a package; a relative miss is just missing.
        ("lib/nope.js", None, None),
        ("./nope.js", None, None),
        ("./nope", None, None),
    ];
    let mut source = String::new();
    for (spec, _, _) in specs {
        writeln!(source, "import(\"{spec}\");").unwrap();
    }
    let bundle = scan(&[
        ("scripts/main.js", source.as_bytes()),
        ("scripts/lib/b.js", b""),
        ("scripts/dir/index.js", b""),
    ]);
    for ((spec, hint, near), site) in specs.iter().zip(bundle.main().unwrap().imports()) {
        match &site.resolution {
            Resolution::NotFound {
                hint: found,
                near: file,
                ..
            } => {
                assert_eq!(found, hint, "{spec}");
                assert_eq!(file.as_ref().map(ScriptPath::as_str), *near, "{spec}");
            }
            other => panic!("{spec}: {other:?}"),
        }
    }
    // The finding carries the hint; its text is vanilla's alone.
    let first = bundle.findings().next().unwrap();
    assert_eq!(
        first.code,
        bedrock_addon_core::diagnostic::codes::SCRIPT_IMPORT_NOT_FOUND.with(["scripts/lib/b.js"])
    );
    assert_eq!(
        first.detail.as_deref(),
        Some(&DiagnosticDetail::NotFound(NotFoundHint::ScriptsPrefix))
    );
    assert_eq!(
        first.code.to_string(),
        "ReferenceError: Import [scripts/lib/b.js] not found."
    );
    assert_eq!(first.severity, Severity::Info);
}

#[test]
fn the_entry_rules_run_in_vanilla_s_order() {
    // The extension is tested before the file set: a `.ts` entry that exists is still not supported.
    let host = Host {
        entry: Some("scripts/main.ts"),
        ..Host::default()
    };
    let bundle = scan_with(
        &[("scripts/main.ts", b"")],
        Some(&host),
        ScanOptions::default(),
    );
    assert_eq!(
        findings(&bundle),
        [found(
            "script/plugin_entry_not_supported_invalid_value",
            "error",
            ""
        )]
    );
    assert_eq!(bundle.graph, None);
    // An entry without the prefix whose file is missing is a missing main file alone, never
    // the note of an entry outside the root.
    let host = Host {
        entry: Some("main.js"),
        ..Host::default()
    };
    let bundle = scan_with(
        &[("scripts/other.js", b"")],
        Some(&host),
        ScanOptions::default(),
    );
    assert_eq!(
        findings(&bundle),
        [found("script/plugin_missing_main_file", "error", "")]
    );
    let entry = bundle.entry.as_ref().expect("the entry as written");
    assert_eq!(
        (
            entry.raw.as_str(),
            entry.main.as_str(),
            entry.prefix_stripped
        ),
        ("main.js", "main.js", false)
    );
    // With the prefix and the file: nothing, and the prefix is recorded.
    let bundle = scan(&[("scripts/main.js", b"")]);
    assert_eq!(findings(&bundle), []);
    assert!(bundle.entry.as_ref().unwrap().prefix_stripped);
    // The prefix is matched byte for byte: `Scripts/` is no prefix.
    let host = Host {
        entry: Some("Scripts/main.js"),
        ..Host::default()
    };
    let bundle = scan_with(
        &[("scripts/main.js", b"")],
        Some(&host),
        ScanOptions::default(),
    );
    assert_eq!(
        findings(&bundle),
        [found("script/plugin_missing_main_file", "error", "")]
    );
    assert_eq!(
        bundle.entry.as_ref().unwrap().main.as_str(),
        "Scripts/main.js"
    );
}
