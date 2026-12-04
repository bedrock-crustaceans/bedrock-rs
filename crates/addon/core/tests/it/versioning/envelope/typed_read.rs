//! Members the typed read refuses: the document is rejected at the member, under either mask and
//! for either input kind; a kept error is an error that keeps the document.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::load::LoadContext;

use crate::versioning::common::{codes_at, load_toy, load_with};
use crate::versioning::toy_variants::{Document, DocumentStrict, JsonCppToy};

#[test]
fn a_failed_typed_parse_rejects_the_document_at_the_member() {
    let outcome = load_toy(
        r#"{"format_version": "1.0.0", "minecraft:toy": {"description": {"identifier": "demo:x"}, "old_speed": "fast"}}"#,
    );
    assert!(outcome.value.is_none());
    let error = outcome.diagnostics.first_error().expect("an error");
    assert!(error.code.id() == "core/invalid_type", "{:?}", error.code);
    assert_eq!(
        error.location.json_path.to_string(),
        "minecraft:toy/old_speed"
    );
    let span = error.location.span.expect("a span");
    assert!(
        span.offset > 30,
        "a file offset inside the payload: {span:?}"
    );
}

/// A toy at 1.2.0 with a speed and `component` in its components.
fn with_component(component: &str) -> String {
    format!(
        r#"{{"format_version": "1.2.0", "minecraft:toy": {{"description": {{"identifier": "demo:x"}}, "components": {{"toy:speed": {{"value": 1.0}}, {component}}}}}}}"#
    )
}

/// A component whose typed read fails and one whose required member is missing, with the code
/// and path each is refused at.
fn failing_components() -> [(String, &'static str, &'static str); 2] {
    [
        (
            with_component(r#""toy:glow": {"level": "bright"}"#),
            "core/invalid_type",
            "minecraft:toy/components/toy:glow/level",
        ),
        (
            with_component(r#""toy:needs": {}"#),
            "core/missing_required_field",
            "minecraft:toy/components/toy:needs/amount",
        ),
    ]
}

/// In a cereal slice of a `MinecraftDocumentInput` family a component whose typed read fails
/// or whose required member is missing rejects the whole document under both masks.
#[test]
fn a_component_that_fails_its_typed_read_rejects_a_document_input_under_both_masks() {
    for (text, code, at) in failing_components() {
        for (mask, outcome) in [
            (
                "unstrict",
                codes_at(&load_with::<Document>(&text, &LoadContext::detached())),
            ),
            (
                "strict",
                codes_at(&load_with::<DocumentStrict>(
                    &text,
                    &LoadContext::detached(),
                )),
            ),
        ] {
            assert!(
                !outcome.0,
                "{mask}: the document is rejected: {:?}",
                outcome.1
            );
            assert_eq!(
                outcome.1,
                [(code.to_owned(), Severity::Error, at.to_owned())],
                "{mask}"
            );
        }
    }
}

/// A `JsonCpp` family rejects the same documents, as the game's JSON schema readers fail them
/// the same way.
#[test]
fn a_component_that_fails_its_typed_read_rejects_a_json_cpp_document() {
    for (text, code, at) in failing_components() {
        let json_cpp = codes_at(&load_with::<JsonCppToy>(&text, &LoadContext::detached()));
        assert!(
            !json_cpp.0,
            "JsonCpp: the document is rejected: {:?}",
            json_cpp.1
        );
        assert_eq!(
            json_cpp.1,
            [(code.to_owned(), Severity::Error, at.to_owned())],
            "JsonCpp"
        );
    }
}

/// A toy at 1.2.0 with `components`.
fn with_components(components: &str) -> String {
    format!(
        r#"{{"format_version": "1.2.0", "minecraft:toy": {{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}}}}}"#
    )
}

/// A kept error is an error-level finding (the gate counts it) that keeps the document.
#[test]
fn a_kept_error_loads_the_document() {
    let kept = load_with::<Document>(
        &with_components(r#""toy:kept": {}"#),
        &LoadContext::detached(),
    );
    assert!(
        kept.value.is_some(),
        "the document is kept: {:?}",
        kept.diagnostics
    );
    let errors: Vec<_> = kept
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert_eq!(errors.len(), 1, "{:?}", kept.diagnostics);
    assert!(errors[0].kept, "the error is marked kept");
    assert_eq!(
        errors[0].location.json_path.to_string(),
        "minecraft:toy/components/toy:kept"
    );
    assert!(
        !kept.diagnostics.has_errors(),
        "a kept error rejects nothing"
    );
}

/// A plain error beside a kept one still rejects the document.
#[test]
fn a_plain_error_beside_a_kept_one_still_rejects() {
    let rejected = load_with::<Document>(
        &with_components(r#""toy:kept": {}, "toy:glow": {"level": "bright"}"#),
        &LoadContext::detached(),
    );
    assert!(rejected.value.is_none(), "{:?}", rejected.diagnostics);
}
