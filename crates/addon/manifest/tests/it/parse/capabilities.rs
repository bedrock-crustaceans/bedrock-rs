//! The capabilities, checked against the registry the caller passes.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_manifest::{
    Capability, CapabilityRegistry, CapabilityValidation, Manifest, TrustLevel,
};

use crate::common::{format_2, has, loads};

/// A manifest asking for chemistry, `script_eval` and an experimental capability.
fn three_capabilities() -> String {
    format_2(
        "",
        ",\n  \"capabilities\": [\"chemistry\", \"script_eval\", \"experimental_custom_ui\"]",
    )
}

#[test]
fn a_capability_the_registry_refuses_is_an_information_and_kept() {
    let document = loads(&three_capabilities());
    assert!(has(
        document.diagnostics(),
        Severity::Info,
        "capabilities/0",
        |c| matches!(c.id(), "core/invalid_capability")
    ));
    assert!(has(
        document.diagnostics(),
        Severity::Info,
        "capabilities/2",
        |c| matches!(c.id(), "core/invalid_capability")
    ));
    assert_eq!(
        document.capabilities[2],
        Capability::Other("experimental_custom_ui".to_owned())
    );
}

/// With the education toggle on, chemistry is granted, trusted.
#[test]
fn chemistry_is_granted_with_the_education_toggle_on() {
    let text = three_capabilities();
    let education = Manifest::parse(
        &PackPath::from_static("manifest.json"),
        text.as_bytes(),
        &CapabilityRegistry::server(true),
    )
    .unwrap();
    assert!(
        education
            .diagnostics()
            .iter()
            .all(|d| d.location.json_path.to_string() != "capabilities/0"),
        "{:#?}",
        education.diagnostics()
    );
    assert_eq!(education.capabilities[0], Capability::Chemistry);
}

#[test]
fn a_registry_lists_the_names_inserted_into_it() {
    let mut registry = CapabilityRegistry::empty();
    registry.insert("pbr", |_| CapabilityValidation::Succeeded {
        trust: TrustLevel::Trusted,
    });
    assert_eq!(registry.names().collect::<Vec<_>>(), ["pbr"]);
}
