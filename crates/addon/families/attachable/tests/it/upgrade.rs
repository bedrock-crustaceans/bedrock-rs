//! An older attachable upgraded step by step to the 1.26.0 shape: the 1.8 step's refusals, the
//! 1.10 step's conversion and lower-casing, and documents read as written and upgraded.

use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::document::JsonDocument as _;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::vanilla::ActorType;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::testing::{Checks, Run, StepOutput, step_output};
use bedrock_addon_core::versioning::{Upgrade, UpgradeCx, VersionStruct};
use bedrock_addon_family_attachable::Attachable;
use bedrock_addon_family_attachable::history::{self, AttachableHistory, v1_8_0, v1_10_0};
use bedrock_addon_json::Value;

use crate::common::*;
use bedrock_addon_family_attachable::Condition;
use bedrock_addon_test_support::json::strict as json;

/// The text of a binding's Molang condition.
fn condition_text(condition: &Condition) -> &str {
    match condition {
        Condition::Molang(source) => source.as_str(),
        other => panic!("{other:?}"),
    }
}

const PRE_ANIMATION: &str =
    r#""scripts": {"pre_animation": ["Variable.Charge = Query.Is_Using_Item;"]}"#;

/// The value at a `/`-separated path.
fn at<'v>(value: &'v Value, path: &str) -> Option<&'v Value> {
    let mut value = value;
    for step in path.split('/') {
        value = match step.parse::<usize>() {
            Ok(index) if value.is_array() => value.as_array()?.get(index)?,
            _ => value.as_object()?.get(step)?,
        };
    }
    Some(value)
}

fn text_at<'v>(value: &'v Value, path: &str) -> Option<&'v str> {
    at(value, path)?.as_str()
}

const DESCRIPTION: &str = "minecraft:attachable/description";

fn checks() -> Checks<'static> {
    Checks {
        load: cx(),
        identifier: "demo:x",
        actor_type: ActorType::Mob,
    }
}

/// Runs the 1.10 step on `text` as a document of `version`.
fn step_1_10(text: &str, version: FormatVersion) -> StepOutput {
    step_output::<v1_10_0::Attachable>(
        &json(text),
        Run {
            original_version: Some(version),
            skip_section_a: false,
        },
        &checks(),
    )
    .expect("the step runs")
}

/// Runs the 1.8 step on `text` as a 1.8.0 document.
fn step_1_8(text: &str) -> StepOutput {
    step_output::<v1_8_0::Attachable>(&json(text), Run::default(), &checks())
        .expect("the step runs")
}

#[test]
fn the_1_10_step_keeps_the_string_elements_of_a_script_list_and_drops_the_rest() {
    let out = step_1_10(
        &ghost(
            "1.20.0",
            r#""scripts": {"initialize": ["variable.A = 1;", 2.5], "pre_animation": ["variable.B = 2;", true, "variable.C = 3;"]}"#,
        ),
        FormatVersion::new(1, 20, 0),
    );
    let p = &out.payload;
    assert_eq!(text_at(p, "format_version"), Some("1.26.0"));
    let strings = |name: &str| -> Option<Vec<String>> {
        at(p, &format!("{DESCRIPTION}/scripts/{name}"))?
            .as_array()?
            .iter()
            .map(|v| v.as_str().map(str::to_owned))
            .collect()
    };
    assert_eq!(
        strings("initialize"),
        Some(vec!["variable.A = 1;".to_owned()]),
        "a string element is kept verbatim and a number is dropped"
    );
    assert_eq!(
        strings("pre_animation"),
        Some(vec![
            "variable.B = 2;".to_owned(),
            "variable.C = 3;".to_owned(),
        ]),
        "a boolean element is dropped"
    );
    assert_eq!(
        out.diagnostics
            .iter()
            .filter(|f| f.code.id() == "core/dropped_field" && f.severity == Severity::Info)
            .count(),
        2,
        "each dropped element is reported"
    );
}

const SCRIPTS: &str = r#""animations": {"Walk": "animation.x.walk"}, "render_controllers": [{"controller.render.X": "Query.Is_Baby"}], "scripts": {"variables": {"variable.Foo": "public"}, "initialize": ["Variable.A = 'Foo';"], "pre_animation": ["Variable.Foo = Query.Is_Baby;"], "scale": "Query.Scale", "scaleX": "Q.X", "parent_setup": "Variable.P = 1;", "should_update_effects_offscreen": "Query.Is_Baby", "animate": [{"Walk": "Query.Is_Baby"}]}"#;

#[test]
fn the_1_10_step_lowercases_every_named_script_below_1_18_20_and_nothing_else() {
    let script = |out: &StepOutput, name: &str| {
        at(&out.payload, &format!("{DESCRIPTION}/scripts/{name}"))
            .and_then(|v| v.as_str().map(str::to_owned))
    };
    // Just below 1.18.20 every named script is folded, quoted literals included.
    let below = step_1_10(&ghost("1.18.10", SCRIPTS), FormatVersion::new(1, 18, 10));
    assert_eq!(
        script(&below, "pre_animation/0").as_deref(),
        Some("variable.foo = query.is_baby;")
    );
    assert_eq!(
        script(&below, "initialize/0").as_deref(),
        Some("variable.a = 'foo';"),
        "a literal is folded too"
    );
    assert_eq!(script(&below, "scale").as_deref(), Some("query.scale"));
    assert_eq!(script(&below, "scaleX").as_deref(), Some("q.x"));
    assert_eq!(
        script(&below, "parent_setup").as_deref(),
        Some("variable.p = 1;")
    );
    assert_eq!(
        script(&below, "should_update_effects_offscreen").as_deref(),
        Some("query.is_baby")
    );
    // Conditions and variable names stay as written.
    assert_eq!(
        script(&below, "animate/0/Walk").as_deref(),
        Some("Query.Is_Baby")
    );
    assert_eq!(
        text_at(
            &below.payload,
            &format!("{DESCRIPTION}/render_controllers/0/controller.render.X"),
        ),
        Some("Query.Is_Baby")
    );
    assert!(
        at(
            &below.payload,
            &format!("{DESCRIPTION}/scripts/variables/variable.Foo"),
        )
        .is_some()
    );
    // At 1.18.20 nothing is folded.
    let at_gate = step_1_10(&ghost("1.18.20", SCRIPTS), FormatVersion::new(1, 18, 20));
    assert_eq!(
        script(&at_gate, "pre_animation/0").as_deref(),
        Some("Variable.Foo = Query.Is_Baby;")
    );
    assert_eq!(
        script(&at_gate, "initialize/0").as_deref(),
        Some("Variable.A = 'Foo';")
    );
    assert_eq!(script(&at_gate, "scale").as_deref(), Some("Query.Scale"));
}

#[test]
fn the_1_10_step_carries_item_over_as_written() {
    for (item, path, expected) in [
        (r#""item": "Demo:Wand""#, "item", "Demo:Wand"),
        (
            r#""item": {"Demo:Wand": "Query.Is_Sneaking"}"#,
            "item/Demo:Wand",
            "Query.Is_Sneaking",
        ),
    ] {
        // Below 1.18.20, where the named scripts are lower-cased: `item` is not.
        let out = step_1_10(&ghost("1.10.0", item), FormatVersion::new(1, 10, 0));
        assert_eq!(
            text_at(&out.payload, &format!("{DESCRIPTION}/{path}")),
            Some(expected)
        );
        assert!(out.diagnostics.is_empty(), "nothing is reported");
    }
}

#[test]
fn the_1_8_step_stamps_the_version_and_reports_nothing_without_a_controller_list() {
    let out = step_1_8(&ghost(
        "1.8.0",
        r#""animations": {"hold": "animation.x.hold"}"#,
    ));
    assert_eq!(text_at(&out.payload, "format_version"), Some("1.10.0"));
    assert_eq!(
        text_at(&out.payload, &format!("{DESCRIPTION}/animations/hold")),
        Some("animation.x.hold")
    );
    assert!(out.diagnostics.is_empty(), "nothing is reported");
}

/// Parses `text` as written and runs the one step from its struct: the next struct written,
/// and what the step reported.
fn one_step(text: &str, cx: &LoadContext) -> (Value, Diagnostics) {
    let written = loaded(Attachable::parse_as_written(
        &PackPath::from_static(PATH),
        text.as_bytes(),
        cx,
    ));
    let original_version = written.version().effective;
    let mut diagnostics = Diagnostics::default();
    let mut upgrade = UpgradeCx {
        load: cx,
        original_version,
        identifier: "",
        actor_type: ActorType::Mob,
        skip_section_a: false,
        reading: cx.reading,
        diagnostics: &mut diagnostics,
    };
    let value = match written.into_value() {
        AttachableHistory::V1_8_0(entity) => entity.upgrade(&mut upgrade).write(),
        AttachableHistory::V1_10_0(entity) => entity.upgrade(&mut upgrade).write(),
        AttachableHistory::V1_26_0(entity) => entity.write(),
    };
    (value.unwrap(), diagnostics)
}

#[test]
fn the_1_10_step_turns_a_1_10_0_document_into_the_1_26_0_shape() {
    let before = fixture("upgrade_from_1_10_0.before.json");
    let after = fixture("upgrade_from_1_10_0.after.json");
    let (stepped, diagnostics) = one_step(&before, &cx());
    assert_eq!(stepped, json(&after));
    silent(&diagnostics);
}

const UPPER: &str = r#""animations": {"walk": "animation.x.walk"}, "scripts": {"pre_animation": ["Variable.Foo = Query.Is_Baby;"], "animate": [{"walk": "Query.Is_Baby"}]}"#;

#[test]
fn a_statement_is_lower_cased_below_1_18_20_and_a_condition_is_not() {
    let document = loaded(attachable(&ghost("1.16.0", UPPER), &cx()));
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
fn a_1_8_0_or_versionless_document_is_lower_cased() {
    let members = r#""scripts": {"pre_animation": ["Variable.X = 1;"], "scale": "Variable.X"}"#;
    let document = loaded(attachable(&ghost("1.8.0", members), &cx()));
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    assert_eq!(
        scripts.pre_animation.as_ref().unwrap()[0],
        "variable.x = 1;"
    );
    assert_eq!(
        scripts.scale.as_ref().unwrap().source().unwrap().as_str(),
        "variable.x"
    );
    // So does a document without a version (vanilla's 1.0.0 is below 1.18.20 too).
    let text = r#"{"minecraft:attachable": {"description": {"identifier": "demo:ghost", "scripts": {"pre_animation": ["Variable.X = 1;"]}}}}"#;
    let document = loaded(attachable(text, &cx()));
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    assert_eq!(
        scripts.pre_animation.as_ref().unwrap()[0],
        "variable.x = 1;"
    );
}

/// Upgraded from the struct it was read as, a document is what `parse` gives.
#[test]
fn a_document_read_as_written_upgrades_to_what_parse_gives() {
    let before = fixture("vanilla/diamond_helmet.json");
    let written = loaded(Attachable::parse_as_written(
        &PackPath::from_static(PATH),
        before.as_bytes(),
        &cx(),
    ));
    let upgraded = loaded(history::upgrade(written, &cx()));
    let direct = loaded(attachable(&before, &cx()));
    assert_eq!(upgraded.value(), direct.value());
    assert_eq!(upgraded.version(), direct.version());
}

const CONTROLLERS_AT: &str = "minecraft:attachable/description/animation_controllers";

#[test]
fn animation_controllers_in_a_1_8_0_attachable_fails_the_file() {
    // Vanilla does not convert it (its converter only visits minecraft:client_entity) and
    // then rejects it by the strict v1_10 schema: the same rejection, raised by the step.
    let before = fixture("upgrade_from_1_8_0.before.json");
    let with = before.replace(
        r#""render_controllers""#,
        r#""animation_controllers": [ { "hold": "controller.animation.wand.hold" } ],
      "render_controllers""#,
    );
    assert_ne!(with, before);
    let d = rejected(attachable(&with, &cx()));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'animation_controllers' not valid here.",
    );
    expect_at(&d, "core/child_not_valid", Severity::Error, CONTROLLERS_AT);
    assert_eq!(d.len(), 1, "{}", lines(&d).join("\n"));
    // With or without `animations` beside it, and for an empty list too: the member is
    // what 1.10.0 lacks.
    for members in [
        r#""animation_controllers": [{"hold": "controller.animation.wand.hold"}]"#,
        r#""animation_controllers": []"#,
        r#""animations": {}, "animation_controllers": []"#,
    ] {
        for version in ["1.8.0", "1.9.9"] {
            let d = rejected(attachable(&ghost(version, members), &cx()));
            expect_at(&d, "core/child_not_valid", Severity::Error, CONTROLLERS_AT);
        }
    }
    // A document without a version is a 1.8.0 one.
    let text = r#"{"minecraft:attachable": {"description": {"identifier": "demo:ghost", "animation_controllers": []}}}"#;
    let d = rejected(attachable(text, &cx()));
    expect_at(&d, "core/child_not_valid", Severity::Error, CONTROLLERS_AT);
}

#[test]
fn animation_controllers_is_checked_by_the_1_8_schema_before_the_step_refuses_it() {
    // The v1_8 schema declares the member: a wrong shape in it is that schema's finding.
    let d = rejected(attachable(
        &ghost("1.8.0", r#""animation_controllers": [{"my:hold": "x"}]"#),
        &cx(),
    ));
    expect(
        &d,
        "core/child_not_valid",
        Severity::Error,
        "child 'my:hold' not valid here.",
    );
    let d = rejected(attachable(
        &ghost("1.8.0", r#""animation_controllers": {}"#),
        &cx(),
    ));
    expect(
        &d,
        "core/unknown_child_option",
        Severity::Error,
        "unknown child schema option type.  Allowed types: array",
    );
    expect_at(
        &d,
        "core/unknown_child_option",
        Severity::Error,
        CONTROLLERS_AT,
    );
}

#[test]
fn without_animation_controllers_the_1_8_step_only_stamps_the_version() {
    let before = fixture("upgrade_from_1_8_0.before.json");
    let after = fixture("upgrade_from_1_8_0.after.json");
    let path = PackPath::from_static(PATH);
    let written = loaded(Attachable::parse_as_written(
        &path,
        before.as_bytes(),
        &cx(),
    ));
    let AttachableHistory::V1_8_0(old) = written.value().clone() else {
        panic!("{:?}", written.value());
    };
    // As written, it is the before-document.
    assert_eq!(old.write().unwrap(), json(&before));
    let mut diagnostics = bedrock_addon_core::diagnostic::Diagnostics::default();
    let mut upgrade = bedrock_addon_core::versioning::UpgradeCx {
        load: &cx(),
        original_version: FormatVersion::new(1, 8, 0),
        identifier: "example:wand",
        actor_type: bedrock_addon_core::vanilla::ActorType::Mob,
        skip_section_a: false,
        reading: bedrock_addon_core::versioning::Reading::OWN,
        diagnostics: &mut diagnostics,
    };
    let stepped = bedrock_addon_core::versioning::Upgrade::upgrade(old, &mut upgrade);
    // Vanilla stamps "1.10"; a version is written in full (as the client entity step does).
    assert_eq!(stepped.write().unwrap(), json(&after));
    silent(&diagnostics);
}

/// The whole load goes on to 1.26.0 and converts nothing: no `controller__` animation, no
/// `animate`.
#[test]
fn a_1_8_0_attachable_without_controllers_upgrades_to_1_26_0_converting_nothing() {
    let before = fixture("upgrade_from_1_8_0.before.json");
    let written = loaded(Attachable::parse_as_written(
        &PackPath::from_static(PATH),
        before.as_bytes(),
        &cx(),
    ));
    let document = loaded(history::upgrade(written, &cx()));
    clean(document.diagnostics());
    assert_eq!(document.format_version, FormatVersion::new(1, 26, 0));
    let animations = document.description.slots.animations.as_ref().unwrap();
    assert_eq!(animations.len(), 1);
    assert_eq!(animations["hold"].as_str(), "animation.wand.hold");
    let scripts = document.description.slots.scripts.as_ref().unwrap();
    assert_eq!(scripts.animate, None);
    assert!(scripts.parent_setup.is_some());
}

/// An unknown member put in the table of a document as written (an edit) is upgraded with its
/// object, and the upgrade's steps see it as they see a member of a parse.
#[test]
fn an_upgrade_keeps_the_unknown_members_of_a_document_read_as_written() {
    use bedrock_addon_json::JsonPath;
    let before = fixture("upgrade_from_1_8_0.before.json");
    let path = PackPath::from_static(PATH);
    let mut written = loaded(Attachable::parse_as_written(
        &path,
        before.as_bytes(),
        &cx(),
    ));
    let description = JsonPath::of_keys(["minecraft:attachable", "description"]);
    written.unknown_mut().put(
        &description,
        "zz_description",
        bedrock_addon_json::Value::from(1i64),
    );
    let expected = written.unknown().clone();
    let upgraded = loaded(history::upgrade(written, &cx()));
    assert_eq!(upgraded.unknown(), &expected);
}

#[test]
fn statements_are_lower_cased_below_1_18_20_only() {
    // Just below 1.18.20 the stored text is lower-cased, as the loader does before it parses.
    let below = loaded(attachable(&ghost("1.18.10", PRE_ANIMATION), &cx()));
    assert_eq!(
        below.pre_animation().as_deref(),
        Some("variable.charge = query.is_using_item;")
    );
    clean(below.diagnostics());
    // At 1.18.20 it is kept as written.
    let at = loaded(attachable(&ghost("1.18.20", PRE_ANIMATION), &cx()));
    assert_eq!(
        at.pre_animation().as_deref(),
        Some("Variable.Charge = Query.Is_Using_Item;")
    );
    // (`InvalidMolang` too when the `molang` feature is on.) Molang names
    // compare without case, so the text compiles as written.
    clean(at.diagnostics());
    // A quoted literal is kept as written too.
    let members = r#""scripts": {"pre_animation": ["variable.n = 'Foo';"]}"#;
    let new = loaded(attachable(&ghost("1.18.20", members), &cx()));
    assert_eq!(new.pre_animation().as_deref(), Some("variable.n = 'Foo';"));
    clean(new.diagnostics());
}

#[test]
fn an_item_condition_is_not_lower_cased() {
    // Script lowercasing: the `item` value goes straight to the expression.
    let members = r#""item": {"Example:Wand": "Query.Is_Sneaking"}"#;
    let document = loaded(attachable(&ghost("1.10.0", members), &cx()));
    let (item, condition) = document.binding().unwrap();
    assert_eq!(item.as_str(), "Example:Wand");
    assert_eq!(condition_text(&condition), "Query.Is_Sneaking");
}

/// Below 1.18.20 the loader lower-cases a named script's whole text, quoted literals
/// included. The client entity notes a literal whose case that changes
/// (`entity_client/steps.rs`); the attachable folds it and says nothing.
#[test]
fn a_script_literal_the_lower_casing_changes_is_folded_silently() {
    let members = r#""scripts": {"pre_animation": ["Variable.Foo = 1;", "Variable.Title = 'Big Boss';", "Variable.Tag = 'small';"], "scale": "Query.Get_Name == 'Steve' ? 2 : 1", "parent_setup": "Variable.Hidden = 0.0;"}"#;
    for version in ["1.10.0", "1.8.0"] {
        let document = loaded(attachable(&ghost(version, members), &cx()));
        clean(document.diagnostics());
        let scripts = document.description.slots.scripts.as_ref().unwrap();
        assert_eq!(
            scripts.pre_animation.as_ref().unwrap()[1],
            "variable.title = 'big boss';",
            "{version}"
        );
        assert!(
            document
                .diagnostics()
                .iter()
                .all(|f| f.code.kind() != Kind::Rewritten)
        );
    }
}

/// A quoted literal is folded with the rest of the text below 1.18.20, and nothing is said.
#[test]
fn a_quoted_literal_is_lower_cased_below_1_18_20() {
    let members = r#""scripts": {"pre_animation": ["variable.n = 'Foo';"]}"#;
    let old = loaded(attachable(&ghost("1.16.0", members), &cx()));
    assert_eq!(old.pre_animation().as_deref(), Some("variable.n = 'foo';"));
    clean(old.diagnostics());
}
