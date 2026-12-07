//! The findings about `allowed_modules`.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes::NET_CONFIG_REJECTED;

use crate::script_config::common::{MODULE, permissions};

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
fn an_unknown_member_of_the_server_module_entry_rejects_it() {
    let config = permissions(
        MODULE,
        r#"{"module_permissions": {"@minecraft/server": {"a": 1}}}"#,
    );
    let found: Vec<_> = config
        .diagnostics()
        .iter()
        .map(|d| (d.code.id(), d.location.json_path.to_string()))
        .collect();
    // The entry is rejected, not noted as read by nothing.
    assert_eq!(
        found,
        [(
            "core/net_config_rejected",
            "module_permissions/@minecraft~1server".to_owned()
        )]
    );
    let args = config
        .diagnostics()
        .iter()
        .find_map(|d| d.code.args_of(&NET_CONFIG_REJECTED).map(<[String]>::to_vec))
        .unwrap();
    assert!(args[2].starts_with(" -> a:"), "{args:?}");
}
