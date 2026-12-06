//! The check of the validate stage: members gated by the engine (`since_engine`,
//! `until_engine`), a read gated the same way, and the hooks (`rule`, `check_with`).

use bedrock_addon_core::diagnostic::{Code, Diagnostics, Phase, Severity, codes};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{Facts, FromJson, Schema, SchemaCx};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{MemberFailure, Reading};
use bedrock_addon_json::JsonPath;

use super::{Counted, TreeBounds, check, rows, tree_bounds};

/// A member the engine may not have yet, and a hook across the fields and one in place of the
/// walk.
#[derive(Clone, Debug, PartialEq, Schema)]
#[schema(rule = ends_in_order)]
pub struct EngineGated {
    #[schema(since_engine = "1.26.20")]
    pub fresh: Option<bool>,
    #[schema(min = 1, since_engine = "1.26.30")]
    pub newer: Option<Counted>,
    #[schema(check_with = loose)]
    pub inner: Option<TreeBounds>,
    pub low: i32,
    pub high: i32,
}

/// A rule across `low` and `high`, told at the struct's own path.
fn ends_in_order(gated: &mut EngineGated, cx: &mut SchemaCx<'_>) {
    if gated.high < gated.low {
        cx.kept("high", Code::from(&codes::INVALID_VALUE));
        gated.high = gated.low;
    }
}

/// The check of `inner` in place of the walk into its type: it tells itself and leaves the
/// type's own bounds alone.
fn loose(_: &mut TreeBounds, cx: &mut SchemaCx<'_>) {
    cx.error("", Code::from(&codes::INVALID_TYPE));
}

fn engine_gated() -> EngineGated {
    EngineGated {
        fresh: Some(true),
        newer: Some(Counted(1, false)),
        inner: None,
        low: 1,
        high: 2,
    }
}

fn validate_on(engine: FormatVersion, value: &mut EngineGated) -> Diagnostics {
    let mut load = LoadContext::detached();
    load.engine_version = engine;
    load.min_engine_version = None;
    let mut out = Diagnostics::default();
    let mut cx = SchemaCx::validating(
        Reading::DOCUMENT,
        JsonPath::of_keys(["feature"]),
        &load,
        FormatVersion::new(1, 0, 0),
        &mut out,
    );
    value.check(&mut cx);
    out
}

/// `(path, code, severity)` of each finding in `out`.
fn told(out: &Diagnostics) -> Vec<(String, String, Severity)> {
    out.iter()
        .map(|d| {
            (
                d.location.json_path.to_string(),
                d.code.id().to_owned(),
                d.severity,
            )
        })
        .collect()
}

#[test]
fn a_member_newer_than_the_engine_is_not_valid_here() {
    let out = validate_on(FormatVersion::new(1, 26, 10), &mut engine_gated());
    assert_eq!(
        told(&out),
        [
            (
                "feature/fresh".to_owned(),
                "core/child_not_valid".to_owned(),
                Severity::Error
            ),
            (
                "feature/newer".to_owned(),
                "core/child_not_valid".to_owned(),
                Severity::Error
            ),
        ]
    );
}

#[test]
fn a_member_the_engine_has_is_told_as_information_where_the_pack_declares_no_engine() {
    let out = validate_on(FormatVersion::new(1, 26, 30), &mut engine_gated());
    assert_eq!(
        told(&out),
        [
            (
                "feature/fresh".to_owned(),
                "core/field_since_engine".to_owned(),
                Severity::Info
            ),
            (
                "feature/newer".to_owned(),
                "core/field_since_engine".to_owned(),
                Severity::Info
            ),
        ]
    );
}

#[test]
fn an_absent_member_newer_than_the_engine_is_not_told() {
    let mut absent = EngineGated {
        fresh: None,
        newer: None,
        ..engine_gated()
    };
    assert!(validate_on(FormatVersion::new(1, 0, 0), &mut absent).is_empty());
}

#[test]
fn a_member_newer_than_the_engine_is_not_gated_outside_the_validate_stage() {
    assert!(
        check(&mut engine_gated(), MemberFailure::Refuse)
            .0
            .is_empty()
    );
}

/// A member the engine no longer has, from 1.26.45 on.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct EngineRetired {
    #[schema(until_engine = "1.26.45")]
    pub old: Option<bool>,
    #[schema(since_engine = "1.26.20", until_engine = "1.26.60")]
    pub between: Option<bool>,
}

fn told_on(engine: FormatVersion, value: &mut EngineRetired) -> Vec<(String, String)> {
    let mut load = LoadContext::detached();
    load.engine_version = engine;
    load.min_engine_version = None;
    let mut out = Diagnostics::default();
    let mut cx = SchemaCx::validating(
        Reading::DOCUMENT,
        JsonPath::of_keys(["feature"]),
        &load,
        FormatVersion::new(1, 0, 0),
        &mut out,
    );
    value.check(&mut cx);
    // `between`'s `since_engine` information is the other key's: left out.
    out.iter()
        .filter(|d| d.code.id() != "core/field_since_engine")
        .map(|d| (d.location.json_path.to_string(), d.code.id().to_owned()))
        .collect()
}

fn both_retired() -> EngineRetired {
    EngineRetired {
        old: Some(true),
        between: Some(true),
    }
}

#[test]
fn until_engine_is_a_row_fact() {
    assert_eq!(
        Facts::of(rows::<EngineRetired>()[0].ext).engines.until,
        Some(FormatVersion::new(1, 26, 45))
    );
}

#[test]
fn a_member_the_engine_no_longer_has_is_not_valid_here() {
    let not_valid = |at: &str| (format!("feature/{at}"), "core/child_not_valid".to_owned());
    assert_eq!(
        told_on(FormatVersion::new(1, 26, 45), &mut both_retired()),
        [not_valid("old")]
    );
    assert_eq!(
        told_on(FormatVersion::new(1, 26, 60), &mut both_retired()),
        [not_valid("old"), not_valid("between")]
    );
}

#[test]
fn a_member_below_its_until_engine_or_absent_is_not_told() {
    assert_eq!(
        told_on(FormatVersion::new(1, 26, 44), &mut both_retired()),
        []
    );
    assert!(told_on(FormatVersion::new(1, 27, 0), &mut EngineRetired::default()).is_empty());
}

#[test]
fn a_member_the_engine_no_longer_has_is_not_gated_outside_the_validate_stage() {
    assert!(
        check(&mut both_retired(), MemberFailure::Refuse)
            .0
            .is_empty()
    );
}

/// A read that asks for it gates the members by the engine: a member the engine has not got,
/// or no longer has, is an unknown member.
#[test]
fn a_read_by_engine_takes_a_member_outside_its_engines_as_unknown() {
    use bedrock_addon_json::{Value, from_str_jsonc};
    let json: Value = from_str_jsonc(r#"{"old": true, "between": false}"#).unwrap();
    let read_on = |engine: Option<FormatVersion>| {
        let mut found = Diagnostics::default();
        let value = {
            let mut read = Read::new(Reading::DOCUMENT, &mut found);
            if let Some(engine) = engine {
                read = read.engine(engine);
            }
            EngineRetired::from_json(&Node::new(&json, JsonPath::new()), &mut read)
        };
        let told: Vec<String> = found
            .iter()
            .map(|d| format!("{} {}", d.code.id(), d.location.json_path))
            .collect();
        (value, told)
    };
    let both = EngineRetired {
        old: Some(true),
        between: Some(false),
    };
    assert_eq!(read_on(None), (Some(both.clone()), vec![]));
    assert_eq!(
        read_on(Some(FormatVersion::new(1, 26, 44))),
        (Some(both), vec![])
    );
    assert_eq!(
        read_on(Some(FormatVersion::new(1, 26, 45))),
        (
            Some(EngineRetired {
                old: None,
                between: Some(false)
            }),
            vec!["core/unrecognized_field old".to_owned()]
        )
    );
    assert_eq!(
        read_on(Some(FormatVersion::new(1, 26, 0))).1,
        ["core/unrecognized_field between"]
    );
}

#[test]
fn a_gate_comes_before_the_bounds_of_its_member() {
    let mut value = EngineGated {
        newer: Some(Counted(0, false)),
        ..engine_gated()
    };
    let out = validate_on(FormatVersion::new(1, 26, 10), &mut value);
    let ids: Vec<_> = out
        .iter()
        .map(|d| (d.location.json_path.to_string(), d.code.id().to_owned()))
        .collect();
    assert_eq!(
        ids,
        [
            (
                "feature/fresh".to_owned(),
                "core/child_not_valid".to_owned()
            ),
            (
                "feature/newer".to_owned(),
                "core/child_not_valid".to_owned()
            ),
            ("feature/newer".to_owned(), "core/invalid_value".to_owned()),
        ]
    );
}

#[test]
fn a_rule_runs_after_the_fields_at_the_structs_path_and_may_keep_the_value() {
    let mut value = EngineGated {
        high: 0,
        ..engine_gated()
    };
    let out = validate_on(FormatVersion::new(1, 26, 30), &mut value);
    let kept: Vec<_> = out.iter().filter(|d| d.kept).collect();
    let [finding] = kept.as_slice() else {
        panic!("one kept finding: {out:?}")
    };
    assert_eq!(finding.location.json_path.to_string(), "feature/high");
    assert_eq!(finding.phase, Phase::Validate);
    assert_eq!(value.high, 1);
}

#[test]
fn check_with_stands_in_for_the_walk_into_the_field() {
    let mut value = EngineGated {
        inner: Some(TreeBounds {
            count: Counted(0, false),
            ..tree_bounds()
        }),
        ..engine_gated()
    };
    let out = validate_on(FormatVersion::new(1, 26, 30), &mut value);
    // The hook's finding; `count` is below its bound and is not told, the walk being replaced.
    let told: Vec<_> = out
        .iter()
        .filter(|d| d.location.json_path.to_string().ends_with("inner"))
        .map(|d| d.code.id().to_owned())
        .collect();
    assert_eq!(told, ["core/invalid_type"]);
    assert!(
        !out.iter()
            .any(|d| d.location.json_path.to_string().contains("inner/count"))
    );
}
