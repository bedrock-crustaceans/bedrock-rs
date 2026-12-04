//! The findings about `allowed_modules`.

use bedrock_addon_core::diagnostic::Severity;

use crate::script_config::common::permissions;

#[test]
fn a_module_name_that_is_no_near_miss_has_no_finding() {
    // `@minecraft/server-editor` is in the shipped file and not in the catalog; an unknown
    // name with a suffix is left alone too.
    let config = permissions(
        "default",
        r#"{"allowed_modules": ["@minecraft/server-editor", "@acme/tool@1.0.0", "@minecraft/server"]}"#,
    );
    assert!(
        config.diagnostics().is_empty(),
        "{:?}",
        config.diagnostics()
    );
}

#[test]
fn a_wildcard_beside_other_modules_is_an_information() {
    let config = permissions(
        "default",
        r#"{"allowed_modules": ["@minecraft/server", "*"]}"#,
    );
    let findings: Vec<_> = config.diagnostics().iter().collect();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].code.id(), "core/no_effect");
    assert_eq!(findings[0].severity, Severity::Info);
    assert_eq!(
        findings[0].location.json_path.to_string(),
        "allowed_modules/1"
    );
}

#[test]
fn a_wildcard_alone_has_no_finding() {
    assert!(
        permissions("default", r#"{"allowed_modules": ["*"]}"#)
            .diagnostics()
            .is_empty()
    );
}
