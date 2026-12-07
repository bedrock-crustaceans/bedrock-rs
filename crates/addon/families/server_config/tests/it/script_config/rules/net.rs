//! The findings about the `@minecraft/server-net` entry: the one error that rejects it, the
//! allow-list entries that can admit nothing, and where a finding points.

use bedrock_addon_core::diagnostic::codes::NET_CONFIG_REJECTED;
use bedrock_addon_family_server_config::ScriptConfig;
use bedrock_addon_json::Span;

use crate::script_config::common::{MODULE, configured, net, net_findings, one, permissions};

/// The member lines of the error that rejects the entry of `config`.
fn rejected_members(config: &ScriptConfig) -> String {
    config
        .diagnostics()
        .iter()
        .find_map(|d| {
            d.code
                .args_of(&NET_CONFIG_REJECTED)
                .map(|args| args[2].clone())
        })
        .unwrap()
}

#[test]
fn a_rejected_net_entry_names_the_pack_of_its_folder() {
    // 1.26.70: "Failed to load config for {} (pack '{}') due to error(s):", the pack being
    // the module the folder is named after.
    let config = permissions(
        MODULE,
        r#"{"module_permissions": {"@minecraft/server-net": {"bogus_key": 1}}}"#,
    );
    let args: Vec<String> = config
        .diagnostics()
        .iter()
        .find_map(|d| d.code.args_of(&NET_CONFIG_REJECTED).map(<[String]>::to_vec))
        .unwrap();
    assert_eq!(args[..2], ["@minecraft/server-net", MODULE]);
}

#[test]
fn every_failing_member_is_a_line_of_the_one_error() {
    let config = net(r#"{"bogus_key": 1, "force_tls": "yes", "other": 2}"#);
    assert_eq!(
        rejected_members(&config),
        " -> bogus_key:  this member was found in the input, but is not present in the Schema\n -> force_tls:  invalid numeric value\n -> other:  this member was found in the input, but is not present in the Schema"
    );
    assert_eq!(config.diagnostics().len(), 2);
}

#[test]
fn a_wrong_type_under_force_https_is_reported_as_force_tls() {
    let config = net(r#"{"force_https": "yes"}"#);
    assert_eq!(
        rejected_members(&config),
        " -> force_tls:  invalid numeric value"
    );
}

#[test]
fn an_allowed_uri_that_is_no_absolute_uri_is_an_information() {
    for (uri, count) in [
        ("example.com/api", 1),
        ("ftp://example.com/", 1),
        ("https://", 1),
        ("*", 0),
        ("https://example.com/", 0),
        ("ws://example.com/", 0),
        ("wss://example.com/", 0),
        ("http://example.com", 0),
    ] {
        let config = net(&format!("{{\"allowed_uris\": [\"{uri}\"]}}"));
        let found = net_findings(&config);
        assert_eq!(found.len(), count, "{uri}: {found:?}");
        for finding in found {
            assert_eq!(finding, one("core/invalid_value", "info", "allowed_uris/0"));
        }
        // An information only: the entry loads.
        assert_eq!(
            configured(&config).allowed_uris.as_deref(),
            Some(&[uri.to_owned()][..])
        );
    }
}

#[test]
fn an_allowed_uri_with_an_upper_case_scheme_admits_nothing_and_is_an_information() {
    // The request's scheme compares in lower case and the entry is a plain prefix, so an
    // entry whose scheme has a capital can match nothing, however the request is written.
    for uri in ["HTTPS://x/", "Https://x/", "WSS://x/", "hTTp://x/"] {
        let config = net(&format!("{{\"allowed_uris\": [\"{uri}\"]}}"));
        assert_eq!(
            net_findings(&config),
            [one("core/invalid_value", "info", "allowed_uris/0")],
            "{uri}"
        );
        let net = configured(&config);
        let lower = format!("{}y", uri.to_ascii_lowercase());
        for request in [format!("{uri}y"), lower, uri.to_ascii_uppercase()] {
            assert!(!net.allows_uri(&request), "{uri} admits {request}");
        }
    }
}

#[test]
fn a_span_after_a_member_written_twice_is_where_the_value_is() {
    let text = r#"{"module_permissions": {"@minecraft/server-net": {"force_tls": true, "force_tls": false, "max_body_bytes": -1}}}"#;
    let config = permissions("default", text);
    let finding = config.diagnostics().iter().next().unwrap();
    assert_eq!(finding.code.id(), "core/invalid_value");
    let offset = u32::try_from(text.find("-1").unwrap()).unwrap();
    assert_eq!(finding.location.span, Some(Span { offset, len: 2 }));
}
