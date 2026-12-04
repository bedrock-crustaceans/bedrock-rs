//! The beta document and its `environment_attributes`.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::{
    BETA, base_game, beta_apis, beta_with_attributes, document, has_at, load_beta, one_error, texts,
};

/// A beta document is read, with its attributes, from a base-game pack or with the Beta APIs.
#[test]
fn a_beta_document_reads_its_environment_attributes() {
    let text = document("beta", BETA);
    for cx in [beta_apis(), base_game()] {
        let loaded = load_beta(&text, &cx).unwrap_or_else(|r| panic!("{r}"));
        assert!(loaded.version().beta);
        let attributes = loaded.environment_attributes.as_ref().unwrap();
        assert_eq!(
            attributes.experimental_float_attr_1.as_ref().unwrap().value,
            1.0
        );
    }
}

/// The findings of a beta document with `attributes`, which must be refused.
fn refused(attributes: &str) -> bedrock_addon_core::diagnostic::Diagnostics {
    load_beta(&beta_with_attributes(attributes), &beta_apis())
        .unwrap_err()
        .diagnostics
}

#[test]
fn an_environment_attribute_without_an_operation_is_refused() {
    let missing = refused(r#""minecraft:experimental_bool_attr": {"value": true}"#);
    assert!(
        has_at(
            &missing,
            |c| matches!(c.id(), "core/missing_required_field"),
            Severity::Error,
            "/minecraft:client_biome/environment_attributes/minecraft:experimental_bool_attr/operation",
        ),
        "{:?}",
        texts(&missing)
    );
}

/// An operation is a value of its attribute's enum: `minimum` is no colour operation, `xor` no
/// float one.
#[test]
fn an_operation_outside_the_attribute_s_enum_is_refused() {
    for (attribute, body) in [
        (
            "minecraft:experimental_color_attr",
            r##"{"value": "#FFFFFFFF", "operation": "minimum"}"##,
        ),
        (
            "minecraft:experimental_float_attr_1",
            r#"{"value": 0.5, "operation": "xor"}"#,
        ),
    ] {
        let found = refused(&format!(r#""{attribute}": {body}"#));
        one_error(
            &found,
            |c| matches!(c.id(), "core/invalid_enum_value"),
            &format!("minecraft:client_biome/environment_attributes/{attribute}/operation"),
        );
    }
}

/// `minimum` is a float operation and `xor` a bool one.
#[test]
fn each_attribute_reads_the_operations_of_its_own_kind() {
    load_beta(
        &beta_with_attributes(
            r#""minecraft:experimental_float_attr_2": {"value": 0.5, "operation": "minimum"},
               "minecraft:experimental_bool_attr": {"value": true, "operation": "xor"}"#,
        ),
        &beta_apis(),
    )
    .unwrap();
}

/// An unknown attribute is an unknown member of the beta struct: an error under its strict
/// mask (0xfffc), and the document is refused.
#[test]
fn an_unknown_environment_attribute_is_refused() {
    let unknown = refused(r#""minecraft:other": {"value": 1, "operation": "add"}"#);
    assert!(has_at(
        &unknown,
        |c| matches!(c.id(), "core/unrecognized_field"),
        Severity::Error,
        "/minecraft:client_biome/environment_attributes/minecraft:other",
    ));
}
