//! The game's own rule files: the rules of the vanilla pack `experimental_y_2026_drop_4`, the
//! retail files of 1.26.10 and 1.26.30, and the inputs of the engine's unit tests of 1.26.60.
//! Each loads with nothing above information.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;

use crate::common::*;

/// Loads `text` (named `name`), which must load with no warning or error.
#[track_caller]
fn loads_clean(name: &str, text: &str) {
    let first = load(text, &LoadContext::detached())
        .unwrap_or_else(|r| panic!("{name}: {:#?}", r.diagnostics));
    assert!(
        first
            .diagnostics()
            .iter()
            .all(|d| d.severity < Severity::Warning),
        "{name}: {:#?}",
        first.diagnostics()
    );
}

/// The 51 rules of the vanilla pack `experimental_y_2026_drop_4` of 1.26.60 (formats 1.26.40
/// and 1.26.50, copied under `experimental_y_2026_drop_4/`) load from a base-game pack with nothing
/// above information.
#[test]
fn the_drop_4_rules_load() {
    let mut cx = LoadContext::detached();
    cx.is_base_game_pack = true;
    let mut count = 0;
    let mut names: Vec<_> = std::fs::read_dir(fixtures().join("experimental_y_2026_drop_4"))
        .expect("the drop 4 folder")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    names.sort();
    for name in names {
        let name = name.to_string_lossy().into_owned();
        let document = loads_with(&fixture(&format!("experimental_y_2026_drop_4/{name}")), &cx);
        assert!(
            above_info(document.diagnostics()).is_empty(),
            "{name}: {:#?}",
            document.diagnostics()
        );
        count += 1;
    }
    assert_eq!(count, 51);
}

#[test]
fn the_retail_1_26_10_and_1_26_30_files_load_clean() {
    for path in [SULFUR, DAPPLED] {
        let text = fixture(&format!("retail/{path}"));
        let document = load_at(path, &text, &LoadContext::detached())
            .unwrap_or_else(|r| panic!("{path}: {:#?}", r.diagnostics));
        assert!(
            above_info(document.diagnostics()).is_empty(),
            "{path}: {:#?}",
            document.diagnostics()
        );
    }
}

/// The two 1.13.0 rules with a `distribution` whose `iterations` is a text (an expression):
/// main-1 (a static initialiser's string) and case-11 (three distribution kinds).
#[test]
fn the_engine_s_feature_rules_load_clean() {
    for name in ["main-1.json", "case-11.json"] {
        loads_clean(name, &fixture(&format!("engine/{name}")));
    }
}

/// case-18 is a template (`{}` = the format version) of a rule without a `distribution`;
/// instantiated at the first format and at 1.21.20 it loads.
#[test]
fn the_engine_s_rule_template_without_distribution_loads_clean() {
    for version in ["1.13.0", "1.21.20"] {
        loads_clean(version, &engine_template(version));
    }
}
