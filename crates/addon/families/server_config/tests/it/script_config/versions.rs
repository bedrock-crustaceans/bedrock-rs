//! The engine versions a configuration needs: a member newer than the engine it runs on.

use bedrock_addon_core::diagnostic::codes::FIELD_SINCE_ENGINE;
use bedrock_addon_core::version::FormatVersion;

use crate::script_config::common::{config, seen};

#[test]
fn the_websocket_payload_size_is_newer_than_an_older_engine() {
    let config = config("net_websocket_payload_size");
    let since = FormatVersion::new(1, 26, 36);
    for older in [FormatVersion::new(1, 26, 20), FormatVersion::new(1, 26, 35)] {
        let findings = config.engine_findings(older);
        let found = seen(&findings);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].code, "core/field_since_engine");
        // The crate's prediction of an older engine: an information.
        assert_eq!(found[0].severity, "info");
        assert_eq!(found[0].file, "config/default/permissions.json");
        assert_eq!(
            found[0].path,
            "module_permissions/@minecraft~1server-net/max_websocket_payload_size"
        );
        assert_eq!(
            findings
                .iter()
                .next()
                .unwrap()
                .code
                .args_of(&FIELD_SINCE_ENGINE),
            Some(&[since.to_string()][..])
        );
    }
    for known in [since, FormatVersion::new(1, 26, 50)] {
        assert!(config.engine_findings(known).is_empty());
    }
}

#[test]
fn a_server_net_entry_without_the_payload_size_is_known_to_every_engine() {
    let old = FormatVersion::new(1, 26, 20);
    assert!(config("net_every_member").engine_findings(old).is_empty());
}
