//! The 1.10.0 step and the scripts: the string elements of the script lists are kept, and below
//! 1.18.20 every named script is lower-cased, quoted literals included.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_test_support::json::strict as json;

use super::{DESCRIPTION, at, one_step, run_1_10_at, text_at};
use crate::common::*;

#[test]
fn the_1_10_step_keeps_the_string_elements_of_the_script_lists_and_drops_the_rest() {
    let out = run_1_10_at(
        &ghost(
            "1.20.0",
            r#""scripts": {"initialize": ["variable.A = 1;", 2.5], "pre_animation": ["variable.B = 2;", true, "variable.C = 3;"]}"#,
        ),
        FormatVersion::new(1, 20, 0),
    );
    let p = &out.payload;
    assert!(
        text_at(p, "format_version") == Some("1.26.0"),
        "the document is stamped 1.26.0",
    );
    let strings = |name: &str| -> Option<Vec<String>> {
        at(p, &format!("{DESCRIPTION}/scripts/{name}"))?
            .as_array()?
            .iter()
            .map(|v| v.as_str().map(str::to_owned))
            .collect()
    };
    assert!(
        strings("initialize") == Some(vec!["variable.A = 1;".to_owned()]),
        "a string element is kept verbatim and a number is dropped",
    );
    assert!(
        strings("pre_animation")
            == Some(vec![
                "variable.B = 2;".to_owned(),
                "variable.C = 3;".to_owned(),
            ]),
        "a boolean element is dropped",
    );
    assert!(
        out.diagnostics
            .iter()
            .filter(|f| f.code.id() == "core/dropped_field" && f.severity == Severity::Info)
            .count()
            == 2,
        "each dropped element is reported",
    );
}

/// Every named script in mixed case, with a condition and a variable name.
const SCRIPTS: &str = r#""animations": {"Walk": "animation.x.walk"}, "render_controllers": [{"controller.render.X": "Query.Is_Baby"}], "scripts": {"variables": {"variable.Foo": "public"}, "initialize": ["Variable.A = 'Foo';"], "pre_animation": ["Variable.Foo = Query.Is_Baby;"], "scale": "Query.Scale", "scaleX": "Q.X", "parent_setup": "Variable.P = 1;", "should_update_effects_offscreen": "Query.Is_Baby", "animate": [{"Walk": "Query.Is_Baby"}]}"#;

/// The named script `name` of a step's output.
fn script(out: &bedrock_addon_core::versioning::testing::StepOutput, name: &str) -> Option<String> {
    at(&out.payload, &format!("{DESCRIPTION}/scripts/{name}"))
        .and_then(|v| v.as_str().map(str::to_owned))
}

/// Just below 1.18.20 every named script is folded, quoted literals included; conditions and
/// variable names stay as written.
#[test]
fn the_1_10_step_lower_cases_the_named_scripts_below_1_18_20() {
    let below = run_1_10_at(&ghost("1.18.10", SCRIPTS), FormatVersion::new(1, 18, 10));
    assert!(
        script(&below, "pre_animation/0").as_deref() == Some("variable.foo = query.is_baby;"),
        "pre_animation is lower-cased",
    );
    assert!(
        script(&below, "initialize/0").as_deref() == Some("variable.a = 'foo';"),
        "initialize is lower-cased, its literal included",
    );
    assert!(
        script(&below, "scale").as_deref() == Some("query.scale")
            && script(&below, "scaleX").as_deref() == Some("q.x")
            && script(&below, "parent_setup").as_deref() == Some("variable.p = 1;")
            && script(&below, "should_update_effects_offscreen").as_deref()
                == Some("query.is_baby"),
        "every other named script is lower-cased",
    );
    assert!(
        script(&below, "animate/0/Walk").as_deref() == Some("Query.Is_Baby")
            && text_at(
                &below.payload,
                &format!("{DESCRIPTION}/render_controllers/0/controller.render.X"),
            ) == Some("Query.Is_Baby")
            && at(
                &below.payload,
                &format!("{DESCRIPTION}/scripts/variables/variable.Foo"),
            )
            .is_some(),
        "conditions and variable names stay as written",
    );
}

#[test]
fn the_1_10_step_leaves_the_named_scripts_as_written_from_1_18_20() {
    let at_gate = run_1_10_at(&ghost("1.18.20", SCRIPTS), FormatVersion::new(1, 18, 20));
    assert!(
        script(&at_gate, "pre_animation/0").as_deref() == Some("Variable.Foo = Query.Is_Baby;")
            && script(&at_gate, "initialize/0").as_deref() == Some("Variable.A = 'Foo';")
            && script(&at_gate, "scale").as_deref() == Some("Query.Scale"),
        "from 1.18.20 the scripts stay as written",
    );
}

#[test]
fn the_1_10_step_turns_the_fixture_into_the_1_26_0_shape() {
    let before = fixture("types_from_1_10_0_to_1_26_0.before.json");
    let after = fixture("types_from_1_10_0_to_1_26_0.after.json");
    let (stepped, diagnostics) = one_step(&before, &cx());
    assert_eq!(stepped, json(&after));
    silent(&diagnostics);
}

/// A script list and a condition in mixed case.
const UPPER: &str = r#""animations": {"walk": "animation.x.walk"}, "scripts": {"pre_animation": ["Variable.Foo = Query.Is_Baby;"], "animate": [{"walk": "Query.Is_Baby"}]}"#;

#[test]
fn a_document_below_1_18_20_loads_with_its_scripts_lower_cased_and_its_conditions_as_written() {
    let document = loaded(entity(&ghost("1.16.0", UPPER), &cx()));
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    assert_eq!(
        scripts.pre_animation.as_ref().unwrap()[0],
        "variable.foo = query.is_baby;"
    );
    let condition = scripts.animate.as_ref().unwrap()[0].condition().unwrap();
    assert_eq!(condition.source().unwrap().as_str(), "Query.Is_Baby");
    clean(document.diagnostics());
}

#[test]
fn a_document_at_1_18_20_loads_with_its_scripts_as_written() {
    let document = loaded(entity(&ghost("1.18.20", UPPER), &cx()));
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    assert_eq!(
        scripts.pre_animation.as_ref().unwrap()[0],
        "Variable.Foo = Query.Is_Baby;"
    );
}

#[test]
fn a_1_8_0_document_loads_with_its_scripts_lower_cased() {
    let members = r#""scripts": {"pre_animation": ["Variable.X = 1;"], "scale": "Variable.X"}"#;
    let document = loaded(entity(&ghost("1.8.0", members), &cx()));
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    assert_eq!(
        scripts.pre_animation.as_ref().unwrap()[0],
        "variable.x = 1;"
    );
    assert_eq!(
        scripts.scale.as_ref().unwrap().source().unwrap().as_str(),
        "variable.x"
    );
}

/// Vanilla's 1.0.0, the version of a document without one, is below 1.18.20 too.
#[test]
fn a_document_without_a_version_loads_with_its_scripts_lower_cased() {
    let text = r#"{"minecraft:client_entity": {"description": {"identifier": "demo:ghost", "scripts": {"pre_animation": ["Variable.X = 1;"]}}}}"#;
    let document = loaded(entity(text, &cx()));
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    assert_eq!(
        scripts.pre_animation.as_ref().unwrap()[0],
        "variable.x = 1;"
    );
}

#[test]
fn a_quoted_literal_is_lower_cased_below_1_18_20_and_kept_from_it() {
    let members = r#""scripts": {"pre_animation": ["variable.n = 'Foo';"]}"#;
    let old = loaded(entity(&ghost("1.16.0", members), &cx()));
    assert_eq!(old.pre_animation().as_deref(), Some("variable.n = 'foo';"));
    clean(old.diagnostics());
    let new = loaded(entity(&ghost("1.18.20", members), &cx()));
    assert_eq!(new.pre_animation().as_deref(), Some("variable.n = 'Foo';"));
    clean(new.diagnostics());
}

/// Scripts in mixed case, with quoted literals in mixed and in lower case.
const LITERALS: &str = r#""scripts": {"pre_animation": ["Variable.Foo = 1;", "Variable.Title = 'Big Boss';", "Variable.Tag = 'small';"], "scale": "Query.Get_Name == 'Steve' ? 2 : 1", "parent_setup": "Variable.Hidden = 0.0;"}"#;

/// The second `pre_animation` script of a document at `version` and the paths of its
/// `ValueRewritten` findings.
fn literals_read_at(version: &str) -> (String, Vec<String>) {
    let document = loaded(entity(&ghost(version, LITERALS), &cx()));
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    let second = scripts.pre_animation.as_ref().unwrap()[1].clone();
    let told: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| f.code.id() == "core/value_rewritten")
        .map(|f| format!("{:?} {}", f.severity, f.location.json_path))
        .collect();
    (second, told)
}

/// Below 1.18.20 the loader lower-cases a script's whole text, quoted literals included, and
/// the document is written so. A literal whose case that changes is another value than the
/// author's: noted at the script. Names alone (Molang reads them in any case) and a literal
/// already in lower case say nothing.
#[test]
fn a_script_literal_the_lower_casing_changes_is_noted_at_the_script() {
    for version in ["1.10.0", "1.8.0"] {
        let (second, told) = literals_read_at(version);
        assert_eq!(second, "variable.title = 'big boss';", "{version}");
        assert_eq!(
            told,
            [
                "Info minecraft:client_entity/description/scripts/pre_animation/1",
                "Info minecraft:client_entity/description/scripts/scale",
            ],
            "the literal the lower-casing changes is not told: {version}"
        );
    }
}

/// From 1.18.20 nothing is lower-cased and nothing is said.
#[test]
fn a_script_literal_from_1_18_20_is_neither_lower_cased_nor_noted() {
    let (second, told) = literals_read_at("1.18.20");
    assert_eq!(second, "Variable.Title = 'Big Boss';");
    assert_eq!(told, [""; 0]);
}
