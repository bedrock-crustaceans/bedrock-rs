//! The `@minecraft/server-net` entry of `module_permissions`: its members, their types and
//! ranges, the legacy `force_https`, and which requests the allow list admits.

use bedrock_addon_core::diagnostic::codes::NET_CONFIG_REJECTED;
use bedrock_addon_family_server_config::ServerNet;

use crate::script_config::common::{config, configured, net, net_findings};

/// The finding of a member, then the error that rejects the entry.
fn rejected_for(code: &str, member: &str) -> Vec<(String, String, String)> {
    vec![
        (code.to_owned(), "error".to_owned(), member.to_owned()),
        (
            "core/net_config_rejected".to_owned(),
            "error".to_owned(),
            String::new(),
        ),
    ]
}

#[test]
fn no_entry_leaves_requests_unrestricted() {
    let config = config("wildcard");
    let net = &config.default.permissions.server_net;
    assert_eq!(*net, ServerNet::Unrestricted);
    assert!(net.allows_uri("http://anything.example/"));
    assert!(!net.requires_tls());
}

#[test]
fn an_entry_with_every_member_loads_each() {
    let config = config("net_every_member");
    let net = configured(&config);
    assert_eq!(
        net.allowed_uris.as_deref(),
        Some(&["https://example.com/api".to_owned()][..])
    );
    assert_eq!(net.force_tls, Some(true));
    assert_eq!(net.max_body_bytes, Some(1000));
    assert_eq!(net.max_concurrent_requests, Some(4));
    assert_eq!(net.session_headers.as_ref().unwrap()["x-a"], "b");
    assert_eq!(net.max_websocket_connections, Some(2));
    assert_eq!(net.max_websocket_payload_size, None);
    // The entry is kept as written beside its meaning.
    let raw = &config.default.permissions.module_permissions["@minecraft/server-net"];
    assert_eq!(raw.len(), 6);
}

#[test]
fn an_unknown_member_denies_every_request() {
    // The game ignores the entry and leaves requests unrestricted; we deny them.
    let config = config("net_unknown_member");
    let net = &config.default.permissions.server_net;
    assert_eq!(*net, ServerNet::Denied);
    assert!(!net.allows_uri("https://127.0.0.1:9/allowed"));
    let finding = config.diagnostics().first_error().unwrap();
    assert!(matches!(
        finding.code.args_of(&NET_CONFIG_REJECTED),
        Some([module, errors])
            if module == "@minecraft/server-net" && errors.starts_with(" -> bogus_key:")
    ));
}

#[test]
fn a_member_of_the_wrong_type_denies_every_request() {
    let config = config("net_wrong_type");
    assert_eq!(config.default.permissions.server_net, ServerNet::Denied);
}

#[test]
fn a_member_out_of_its_range_denies_every_request() {
    let config = config("net_out_of_range");
    assert_eq!(
        config.packs["neg"].permissions.server_net,
        ServerNet::Denied
    );
    assert_eq!(
        config.packs["wsbig"].permissions.server_net,
        ServerNet::Denied
    );
}

#[test]
fn each_integer_member_has_its_range() {
    // Both sides of each bound: the largest value loads, the next is refused.
    for (member, max) in [
        ("max_body_bytes", u64::from(u32::MAX)),
        ("max_concurrent_requests", u64::from(u32::MAX)),
        ("max_websocket_connections", u64::from(u16::MAX)),
        ("max_websocket_payload_size", u64::from(u32::MAX)),
    ] {
        for inside in [0, max] {
            let config = net(&format!("{{\"{member}\": {inside}}}"));
            assert!(config.diagnostics().is_empty(), "{member} {inside}");
            assert!(matches!(
                config.default.permissions.server_net,
                ServerNet::Configured(_)
            ));
        }
        for outside in [format!("{}", max + 1), "-1".to_owned()] {
            let config = net(&format!("{{\"{member}\": {outside}}}"));
            assert_eq!(
                net_findings(&config),
                rejected_for("core/invalid_value", member),
                "{member} {outside}"
            );
            assert_eq!(config.default.permissions.server_net, ServerNet::Denied);
        }
    }
    let config = net(r#"{"max_body_bytes": 4294967295, "max_websocket_connections": 65535}"#);
    let net = configured(&config);
    assert_eq!(net.max_body_bytes, Some(u32::MAX));
    assert_eq!(net.max_websocket_connections, Some(u16::MAX));
}

#[test]
fn an_integer_wider_than_64_bits_is_out_of_range_not_a_wrong_type() {
    let config = net(r#"{"max_body_bytes": 123456789012345678901234567890}"#);
    assert_eq!(
        net_findings(&config)[0],
        rejected_for("core/invalid_value", "max_body_bytes")[0]
    );
    // So is a number beyond every double: one finding, the range.
    let config = net(r#"{"max_body_bytes": 1e999}"#);
    assert_eq!(
        net_findings(&config),
        rejected_for("core/invalid_value", "max_body_bytes")
    );
    // A fraction, a string and a boolean are the wrong type.
    for wrong in ["1.5", "5.0", "\"5\"", "true", "null", "[5]"] {
        let config = net(&format!("{{\"max_body_bytes\": {wrong}}}"));
        assert_eq!(
            net_findings(&config)[0],
            rejected_for("core/invalid_type", "max_body_bytes")[0],
            "{wrong}"
        );
        assert_eq!(config.default.permissions.server_net, ServerNet::Denied);
    }
}

#[test]
fn wrong_types_of_the_other_members_refuse_the_entry() {
    for (entry, path) in [
        (r#"{"allowed_uris": "https://a.example/"}"#, "allowed_uris"),
        (
            r#"{"allowed_uris": ["https://a.example/", 5]}"#,
            "allowed_uris/1",
        ),
        (r#"{"force_tls": 1}"#, "force_tls"),
        (r#"{"session_headers": ["a"]}"#, "session_headers"),
        (r#"{"session_headers": []}"#, "session_headers"),
        (
            r#"{"session_headers": {"a": "b", "c": 5}}"#,
            "session_headers/c",
        ),
    ] {
        let config = net(entry);
        assert_eq!(
            net_findings(&config),
            rejected_for("core/invalid_type", path),
            "{entry}"
        );
        assert_eq!(config.default.permissions.server_net, ServerNet::Denied);
    }
}

#[test]
fn force_https_reads_as_force_tls() {
    let config = config("net_force_https");
    let net = configured(&config);
    assert_eq!(net.force_tls, Some(true));
    assert!(net.requires_tls());
}

#[test]
fn force_https_replaces_a_force_tls_beside_it() {
    // `v["force_tls"] = v["force_https"]`: the legacy member's value stands.
    let config = net(r#"{"force_tls": true, "force_https": false}"#);
    assert_eq!(configured(&config).force_tls, Some(false));
    assert_eq!(
        net_findings(&config),
        [
            (
                "core/deprecated_member".to_owned(),
                "info".to_owned(),
                "force_https".to_owned()
            ),
            (
                "core/no_effect".to_owned(),
                "info".to_owned(),
                "force_https".to_owned()
            )
        ]
    );
}

#[test]
fn force_tls_false_still_requires_tls() {
    let config = config("net_force_tls_false");
    let net = configured(&config);
    assert_eq!(net.force_tls, Some(false));
    assert!(net.requires_tls());
    assert!(config.default.permissions.server_net.requires_tls());
}

#[test]
fn without_force_tls_plain_http_is_allowed() {
    let absent = net("{}");
    assert!(!configured(&absent).requires_tls());
}

#[test]
fn force_tls_true_requires_tls_without_a_finding() {
    let forced = net(r#"{"force_tls": true}"#);
    assert!(configured(&forced).requires_tls());
    assert!(forced.diagnostics().is_empty());
}

#[test]
fn a_wildcard_in_an_allowed_uri_is_a_literal_prefix() {
    let config = config("net_wildcard_uri");
    let net = configured(&config);
    assert!(!net.allows_uri("http://127.0.0.1:9/allowed/x"));
    assert!(net.allows_uri("http://127.0.0.1:9/*"));
}

#[test]
fn an_empty_allow_list_refuses_every_request() {
    let config = net(r#"{"allowed_uris": []}"#);
    assert_eq!(
        net_findings(&config),
        [(
            "core/no_effect".to_owned(),
            "info".to_owned(),
            "allowed_uris".to_owned()
        )]
    );
    let net = configured(&config);
    assert_eq!(net.allowed_uris.as_deref(), Some(&[][..]));
    assert!(!net.allows_uri("https://example.com/"));
}

#[test]
fn the_websocket_payload_size_loads() {
    let config = config("net_websocket_payload_size");
    let net = configured(&config);
    assert_eq!(net.max_websocket_payload_size, Some(100));
}

#[test]
fn an_allowed_uri_admits_by_prefix_with_the_request_s_scheme_in_any_case() {
    // The requests the server was sent with this entry.
    let config = config("net_websocket_payload_size");
    let net = configured(&config);
    assert!(net.allows_uri("http://127.0.0.1:9/allowed/x"));
    assert!(net.allows_uri("http://127.0.0.1:9/allowedXYZ"));
    assert!(!net.allows_uri("http://127.0.0.1:9/other"));
    assert!(!net.allows_uri("https://127.0.0.1:9/allowed/x"));
    assert!(net.allows_uri("HTTP://127.0.0.1:9/allowed/x"));
    assert!(!net.requires_tls());
}

#[test]
fn an_entry_that_is_no_object_denies_every_request() {
    // The game reads no settings and leaves requests unrestricted, in silence; we deny them.
    let config = config("net_not_an_object");
    assert_eq!(config.default.permissions.server_net, ServerNet::Denied);
    assert!(config.default.permissions.module_permissions.is_empty());
}

#[test]
fn of_a_member_written_twice_the_last_stands() {
    // As on the server: the entry passes through a jsoncpp map first.
    let config = config("net_member_written_twice");
    let net = configured(&config);
    assert!(net.allows_uri("http://127.0.0.1:9/b"));
    assert!(!net.allows_uri("http://127.0.0.1:9/a"));
}
