//! The engine versions a configuration needs: a member newer than the engine it runs on.

use bedrock_addon_core::diagnostic::codes::FIELD_SINCE_ENGINE;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_family_server_config::ScriptConfig;

use crate::script_config::common::{config, permissions, seen};

#[test]
fn the_websocket_payload_size_is_newer_than_an_older_engine() {
    let config = config("net_websocket_payload_size");
    let since = FormatVersion::new(1, 26, 36);
    for older in [FormatVersion::new(1, 26, 20), FormatVersion::new(1, 26, 35)] {
        assert_newer_than(
            &config,
            older,
            since,
            "module_permissions/@minecraft~1server-net/max_websocket_payload_size",
        );
    }
    assert!(
        config
            .engine_findings(FormatVersion::new(1, 26, 50))
            .is_empty()
    );
}

#[test]
fn a_server_net_entry_without_the_payload_size_is_known_to_every_engine() {
    let old = FormatVersion::new(1, 26, 20);
    assert!(config("net_every_member").engine_findings(old).is_empty());
}

/// `config` told against `older`: one information that `path` of the default folder's
/// `permissions.json` needs `since`; and nothing against `since` itself.
#[track_caller]
fn assert_newer_than(
    config: &ScriptConfig,
    older: FormatVersion,
    since: FormatVersion,
    path: &str,
) {
    let findings = config.engine_findings(older);
    let found = seen(&findings);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].code, "core/field_since_engine");
    // The crate's prediction of an older engine: an information.
    assert_eq!(found[0].severity, "info");
    assert_eq!(found[0].file, "config/default/permissions.json");
    assert_eq!(found[0].path, path);
    assert_eq!(
        findings
            .iter()
            .next()
            .unwrap()
            .code
            .args_of(&FIELD_SINCE_ENGINE),
        Some(&[since.to_string()][..])
    );
    assert!(config.engine_findings(since).is_empty());
}

#[test]
fn a_lone_star_is_newer_than_an_older_engine() {
    let config = permissions(
        "default",
        r#"{"module_permissions": {"@minecraft/server-net": {"allowed_uris": ["*", "https://example.com/"]}}}"#,
    );
    assert_newer_than(
        &config,
        FormatVersion::new(1, 26, 60),
        FormatVersion::new(1, 26, 70),
        "module_permissions/@minecraft~1server-net/allowed_uris/0",
    );
    // A star that is part of a longer element is no wildcard on any engine.
    let literal = permissions(
        "default",
        r#"{"module_permissions": {"@minecraft/server-net": {"allowed_uris": ["https://example.com/*"]}}}"#,
    );
    assert!(
        literal
            .engine_findings(FormatVersion::new(1, 26, 60))
            .is_empty()
    );
}

#[test]
fn the_server_module_maximum_is_newer_than_an_older_engine() {
    assert_newer_than(
        &config("server_module_max_level"),
        FormatVersion::new(1, 26, 60),
        FormatVersion::new(1, 26, 70),
        "module_permissions/@minecraft~1server/max_player_command_permission_level",
    );
}

/// An engine before 1.26.70 reads no `@minecraft/server` entry: one that fails to load here is
/// no error there, so the entry itself is the information.
#[test]
fn a_rejected_server_module_entry_is_newer_than_an_older_engine() {
    let config = permissions(
        "default",
        r#"{"module_permissions": {"@minecraft/server": {"unknown": 1}}}"#,
    );
    assert_newer_than(
        &config,
        FormatVersion::new(1, 26, 60),
        FormatVersion::new(1, 26, 70),
        "module_permissions/@minecraft~1server",
    );
}
