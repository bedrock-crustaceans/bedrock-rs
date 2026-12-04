//! Reading a pack's script files into a bundle outside a stack: which files are members,
//! the facts of each file, the import graph, and the cost of building it.

use std::fmt::Write as _;

use bedrock_addon_core::pack_identity::{PackPath, PackRef};
use bedrock_addon_family_script::{ScanOptions, ScriptBundle, ScriptPath, ScriptRoot};

use super::common::{Host, case_files, findings, scan};

#[test]
fn script_files_are_the_dot_js_files_below_scripts() {
    let name = |path: &str| {
        ScriptPath::of_pack_path(&PackPath::new(path).unwrap()).map(|name| name.as_str().to_owned())
    };
    assert_eq!(name("scripts/main.js").as_deref(), Some("main.js"));
    assert_eq!(name("scripts/lib/a.b.js").as_deref(), Some("lib/a.b.js"));
    assert_eq!(name("scripts/.hidden.js").as_deref(), Some(".hidden.js"));
    for other in [
        "scripts/main.JS",
        "scripts/main.mjs",
        "scripts/main.cjs",
        "scripts/main.ts",
        "scripts/data.json",
        "scripts/main.js.map",
        "scripts/noext",
        "scripts/js",
        "main.js",
        "other/scripts/main.js",
        "Scripts/main.js",
    ] {
        assert_eq!(name(other), None, "{other}");
    }
    assert_eq!(ScriptRoot.as_str(), "scripts/");
    assert_eq!(ScriptRoot.to_string(), "scripts/");
}

#[test]
fn a_bundle_outside_a_stack_sorts_its_files_and_is_no_pack_s() {
    let bundle = scan(&[
        ("scripts/z.js", b""),
        ("scripts/main.js", b"import \"./z.js\";"),
        ("scripts/notes.txt", b"n"),
        ("scripts/a.ts", b"t"),
        ("textures/x.png", b"p"),
    ]);
    let names: Vec<&str> = bundle.files.keys().map(ScriptPath::as_str).collect();
    assert_eq!(names, ["main.js", "z.js"]);
    let others: Vec<&str> = bundle.others.iter().map(PackPath::as_str).collect();
    assert_eq!(others, ["scripts/a.ts", "scripts/notes.txt"]);
    assert_eq!(bundle.pack, PackRef::app_data());
    assert_eq!(findings(&bundle), []);
    assert_eq!(
        bundle.files[&ScriptPath::new("z.js")].path.as_str(),
        "scripts/z.js"
    );
}

#[test]
fn re_exports_link_statically_and_a_dynamic_file_s_static_imports_stay_dynamic() {
    let bundle = scan(&[
        (
            "scripts/main.js",
            b"export * from \"./a.js\";\nimport(\"./d.js\");\n",
        ),
        ("scripts/a.js", b"export { x } from \"./b.js\";\n"),
        (
            "scripts/b.js",
            b"export const x = 1;\nimport(\"./a.js\");\n",
        ),
        ("scripts/d.js", b"import \"./e.js\";\nimport \"./b.js\";\n"),
        ("scripts/e.js", b"import(\"./f.js\");\n"),
        ("scripts/f.js", b""),
        ("scripts/g.js", b""),
    ]);
    let graph = bundle.graph.as_ref().expect("a graph");
    let names = |set: &std::collections::BTreeSet<ScriptPath>| -> Vec<String> {
        set.iter().map(|n| n.as_str().to_owned()).collect()
    };
    assert_eq!(names(&graph.reachable_static), ["a.js", "b.js", "main.js"]);
    assert_eq!(names(&graph.reachable_dynamic), ["d.js", "e.js", "f.js"]);
    assert!(!graph.reaches(&ScriptPath::new("g.js")));
    assert_eq!(findings(&bundle), []);
}

/// The bundle of the fixture pack `case` outside a stack, run by [`Host::default`].
fn scan_case(case: &str) -> ScriptBundle {
    let files = case_files(case);
    let files: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
        .collect();
    scan(&files)
}

#[test]
fn a_byte_order_mark_is_a_fact_of_the_file_and_no_column() {
    let bundle = scan_case("bom_entry");
    let main = bundle.main().expect("the main file");
    assert!(main.content.as_ref().unwrap().bom);
    assert_eq!(main.content.as_ref().unwrap().utf8, Ok(()));
    // The first line's columns do not count the mark: `"@minecraft/server"` opens at 23.
    assert_eq!((main.imports()[0].line, main.imports()[0].column), (1, 23));
    assert_eq!(main.imports()[0].offset, 25);
}

#[test]
fn a_file_that_is_not_utf8_names_the_offset_and_line_of_the_byte() {
    let bundle = scan_case("latin1_entry");
    let main = bundle.main().expect("the main file");
    assert!(!main.content.as_ref().unwrap().bom);
    // `console.warn("[latin1_entry] caf` is 32 bytes.
    assert_eq!(
        main.content
            .as_ref()
            .unwrap()
            .utf8
            .map_err(|error| (error.offset, error.line)),
        Err((32, 1))
    );
    assert!(main.imports().is_empty());
}

/// A 20 MiB comment in a file the entry imports. The file is built here, not kept
/// in the repository.
#[test]
fn a_file_of_20_mib_is_read_whole_without_a_finding() {
    let mut big = b"/*".to_vec();
    big.resize(20 * 1024 * 1024, b'x');
    big.extend_from_slice(b"*/\nexport const v = \"big ok\";\n");
    let bundle = scan(&[
        (
            "scripts/main.js",
            b"import(\"./big.js\").then((m) => console.warn(m.v));\n",
        ),
        ("scripts/big.js", &big),
    ]);
    assert_eq!(bundle.findings().count(), 0);
    let big_js = &bundle.files[&ScriptPath::new("big.js")];
    assert_eq!(big_js.content.as_ref().unwrap().size, big.len() as u64);
    assert_eq!(big_js.content.as_ref().unwrap().syntax, None);
    let graph = bundle.graph.as_ref().expect("the graph");
    assert!(graph.reachable_dynamic.contains(&ScriptPath::new("big.js")));
}

/// A bundle of `n` files in a ring of static imports, each with a dynamic import of the
/// entry and one of a missing file whose name differs from a member in case only.
fn ring(n: usize) -> Vec<(PackPath, Vec<u8>)> {
    let mut files: Vec<(PackPath, Vec<u8>)> = (0..n)
        .map(|index| {
            let next = (index + 1) % n;
            let source = format!(
                "import {{ v }} from \"./f{next}.js\";\nimport(\"./main.js\");\nimport(\"./F{index}.js\");\nexport const w = 1;\n"
            );
            (PackPath::new(&format!("scripts/f{index}.js")).unwrap(), source.into_bytes())
        })
        .collect();
    files.push((
        PackPath::new("scripts/main.js").unwrap(),
        b"import \"./f0.js\";\n".to_vec(),
    ));
    files
}

#[test]
fn building_a_bundle_is_linear_in_its_files() {
    super::cost::assert_linear_at("script bundle, a ring of files", 2_000, ring, |files| {
        ScriptBundle::scan(
            files.iter().map(|(path, bytes)| (path, bytes.as_slice())),
            Some(&Host::default()),
            ScanOptions::default(),
        )
    });
}

/// One file with `n` imports: each kind, found and missing with each hint.
fn many_imports(n: usize) -> Vec<(PackPath, Vec<u8>)> {
    let mut source = String::new();
    for index in 0..n {
        writeln!(
            source,
            "import \"./lib/f{index}.js\"; import(\"./LIB/F{index}.js\"); import(\"./gone{index}\"); import(\"pkg{index}\"); export * from \"./dir{index}\";"
        )
        .unwrap();
    }
    let mut files = vec![(
        PackPath::new("scripts/main.js").unwrap(),
        source.into_bytes(),
    )];
    for index in 0..n {
        files.push((
            PackPath::new(&format!("scripts/lib/f{index}.js")).unwrap(),
            Vec::new(),
        ));
        files.push((
            PackPath::new(&format!("scripts/dir{index}/index.js")).unwrap(),
            Vec::new(),
        ));
    }
    files
}

#[test]
fn building_a_bundle_is_linear_in_the_imports_of_one_file() {
    super::cost::assert_linear_at(
        "script bundle, many imports",
        2_000,
        many_imports,
        |files| {
            ScriptBundle::scan(
                files.iter().map(|(path, bytes)| (path, bytes.as_slice())),
                Some(&Host::default()),
                ScanOptions::default(),
            )
        },
    );
}
