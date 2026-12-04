//! The null rule of an input kind: a `MinecraftDocumentInput` family rejects a member written as
//! `null` (N2), a `JsonCpp` family reads it as absent (N1), and the first run's kind keeps the
//! plain reading; a family whose slices read `null` apart says so per slice.

use bedrock_addon_core::diagnostic::{Code, codes};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::read::NullRule;
use bedrock_addon_core::versioning::{Family, Loaded};

use crate::versioning::common::{
    BETA_TOY_WITH_A_NULL, beta_cx, load_toy, load_with, read_as_absent, the_only_error,
};
use crate::versioning::toy::{Toy, ToyBeta};
use crate::versioning::toy_variants::{Document, JsonCppToy, Mixed};

/// Whether `loaded` is the beta struct with its `beta_only` absent.
fn beta_only_is_absent<F: Family<Beta = ToyBeta>>(loaded: Option<Loaded<F>>) -> Option<bool> {
    loaded.map(|v| matches!(v, Loaded::Beta(b) if b.beta_only.is_none()))
}

#[test]
fn a_document_input_family_refuses_a_null_payload_member() {
    let rejected = load_with::<Document>(BETA_TOY_WITH_A_NULL, &beta_cx());
    assert_eq!(the_only_error(&rejected), Code::from(&codes::INVALID_TYPE));
    assert_eq!(
        rejected
            .diagnostics
            .first_error()
            .map(|e| e.location.json_path.to_string()),
        Some("minecraft:toy/beta_only".to_owned())
    );
}

/// A `JsonCpp` family reads the `null` as absent; the member the write-back writes as its
/// default is marked.
#[test]
fn a_json_cpp_family_reads_a_null_payload_member_as_absent_and_marks_it() {
    let absent = load_with::<JsonCppToy>(BETA_TOY_WITH_A_NULL, &beta_cx());
    assert_eq!(
        beta_only_is_absent(absent.value),
        Some(true),
        "{:?}",
        absent.diagnostics
    );
    assert_eq!(
        read_as_absent(&absent.diagnostics),
        ["minecraft:toy/beta_only"],
        "{:?}",
        absent.diagnostics
    );
}

/// The first run's kind keeps the plain reading: `None`, silently.
#[test]
fn a_first_run_family_reads_a_null_payload_member_as_absent_silently() {
    let first_run = load_with::<Toy>(BETA_TOY_WITH_A_NULL, &beta_cx());
    assert_eq!(
        beta_only_is_absent(first_run.value),
        Some(true),
        "{:?}",
        first_run.diagnostics
    );
    assert_eq!(
        read_as_absent(&first_run.diagnostics),
        Vec::<String>::new(),
        "{:?}",
        first_run.diagnostics
    );
}

/// A toy at 1.2.0 with `component` in its components.
fn with_component(component: &str) -> String {
    format!(
        r#"{{"format_version": "1.2.0", "minecraft:toy": {{"description": {{"identifier": "demo:x"}}, "components": {{{component}}}}}}}"#
    )
}

/// The same through `read_component`: a `null` optional member of a component rejects the
/// document of a `MinecraftDocumentInput` family.
#[test]
fn a_document_input_family_refuses_a_null_component_member() {
    let light = with_component(r#""toy:light": {"condition": null}"#);
    let rejected = load_with::<Document>(&light, &LoadContext::detached());
    assert_eq!(the_only_error(&rejected), Code::from(&codes::INVALID_TYPE));
    let at = rejected.diagnostics.first_error().unwrap();
    assert_eq!(
        at.location.json_path.to_string(),
        "minecraft:toy/components/toy:light/condition"
    );
}

/// A component member written as `null` is absent for a `JsonCpp` family, optional or bare (a
/// bare one takes the struct's default): only the N1 information.
#[test]
fn a_json_cpp_family_reads_a_null_component_member_as_absent() {
    let light = with_component(r#""toy:light": {"condition": null}"#);
    let absent = load_with::<JsonCppToy>(&light, &LoadContext::detached());
    assert!(absent.value.is_some(), "{:?}", absent.diagnostics);
    assert_eq!(
        read_as_absent(&absent.diagnostics),
        ["minecraft:toy/components/toy:light/condition"]
    );
    let glow = with_component(r#""toy:glow": {"level": null}"#);
    let json_cpp = load_with::<JsonCppToy>(&glow, &LoadContext::detached());
    assert!(json_cpp.value.is_some(), "{:?}", json_cpp.diagnostics);
    assert_eq!(
        read_as_absent(&json_cpp.diagnostics),
        ["minecraft:toy/components/toy:glow/level"]
    );
}

/// The first run's kind refuses a bare component member written as `null` as a value of the
/// wrong type.
#[test]
fn a_first_run_family_refuses_a_bare_null_component_member() {
    let first_run = load_toy(&with_component(r#""toy:glow": {"level": null}"#));
    assert_eq!(
        the_only_error(&first_run),
        Code::from(&codes::INVALID_TYPE),
        "the first run's kind refuses the null: {:?}",
        first_run.diagnostics
    );
    assert_eq!(
        first_run
            .diagnostics
            .first_error()
            .map(|e| e.location.json_path.to_string()),
        Some("minecraft:toy/components/toy:glow/level".to_owned())
    );
}

/// A toy at `version` whose light's condition is `null`.
fn with_a_null_condition(version: &str) -> String {
    format!(
        r#"{{"format_version": "{version}", "minecraft:toy": {{"description": {{"identifier": "demo:x"}}, "components": {{"toy:light": {{"condition": null}}}}}}}}"#
    )
}

const FLOOR_WITH_A_NULL: &str = r#"{"format_version": "1.0.0", "minecraft:toy": {"description": {"identifier": "demo:x"}, "old_speed": null}}"#;

/// The null rule is the selected slice's. A family whose file is one input kind but whose slices
/// read `null` apart (the item: N1 below 1.26.30, N2 from it) says so per slice, as it says its
/// error mask: its beta and modern slices are N2.
#[test]
fn a_family_split_by_slice_refuses_a_null_in_its_modern_and_beta_slices() {
    assert_eq!(
        the_only_error(&load_with::<Mixed>(BETA_TOY_WITH_A_NULL, &beta_cx())),
        Code::from(&codes::INVALID_TYPE),
        "the beta slice is N2"
    );
    let modern = load_with::<Mixed>(&with_a_null_condition("1.2.0"), &LoadContext::detached());
    assert_eq!(
        the_only_error(&modern),
        Code::from(&codes::INVALID_TYPE),
        "1.2.0 is N2"
    );
}

/// Below the modern slices the same family reads a `null` as absent.
#[test]
fn a_legacy_slice_of_a_family_split_by_slice_reads_a_null_as_absent() {
    let absent = load_with::<Mixed>(FLOOR_WITH_A_NULL, &LoadContext::detached());
    assert!(
        absent.value.is_some(),
        "1.0.0 is N1: {:?}",
        absent.diagnostics
    );
}

/// A family whose every slice is N2 refuses a `null` in its legacy slice too.
#[test]
fn a_family_whose_every_slice_refuses_null_refuses_it_in_the_legacy_slice() {
    assert_eq!(
        the_only_error(&load_with::<Document>(
            FLOOR_WITH_A_NULL,
            &LoadContext::detached()
        )),
        Code::from(&codes::INVALID_TYPE)
    );
}

/// A rule a context already carries does not leak into a family of the first run's kind:
/// the load sets the slice's rule, `None` included.
#[test]
fn a_first_run_family_ignores_a_rule_the_context_carries() {
    let mut cx = beta_cx();
    cx.null_rule = Some(NullRule::Rejected);
    let outcome = load_with::<Toy>(BETA_TOY_WITH_A_NULL, &cx);
    assert!(outcome.value.is_some(), "{:?}", outcome.diagnostics);
}
