//! The findings of reading `server.properties`: every fixture row against its `expected.toml`,
//! the keys the server does not know, the lines that apply nothing, and the errors the server
//! prints for the debugger keys.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_json::Span;

use crate::server_properties::common::{
    error, fixture, info, parse, read, rows, script, script_findings, seen,
};

#[test]
fn each_properties_fixture_gives_the_findings_its_expected_toml_lists() {
    for name in rows() {
        let (_, _, findings) = read(&name);
        assert_eq!(
            seen(&findings),
            crate::expected::expected(&fixture(&name), &["parse", "validate"]),
            "{name}: the findings differ from expected.toml"
        );
    }
}

#[test]
fn an_unknown_key_is_an_information() {
    let properties = parse("my-own-key=1\nserver-name=x\n");
    let found = seen(properties.diagnostics());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].code, "core/unrecognized_field");
    assert_eq!(found[0].severity, "info");
    assert_eq!(
        properties
            .diagnostics()
            .iter()
            .next()
            .unwrap()
            .location
            .span,
        Some(Span { offset: 0, len: 12 })
    );
    assert_eq!(properties.entries.len(), 2);
}

#[test]
fn the_keys_the_shipped_file_only_names_in_comments_are_known() {
    for key in ["allow-player-joining", "server-ip", "server-udp-ports"] {
        let properties = parse(&format!("{key}=x\n"));
        assert!(properties.diagnostics().is_empty(), "{key}");
        // And in another case each is the near miss of a known key.
        let upper = parse(&format!("{}=x\n", key.to_ascii_uppercase()));
        let finding = upper.diagnostics().iter().next().unwrap();
        assert_eq!(finding.code.id(), "core/unrecognized_field");
        assert_eq!(finding.severity, Severity::Info, "{key}");
    }
}

#[test]
fn a_line_without_an_equals_sign_is_an_information_unless_shorter_than_two_bytes() {
    // Shorter than two bytes: skipped. Longer without `=`: nothing is applied, with an
    // information.
    let properties = parse("\nx\n\nwords\n");
    assert!(properties.entries.is_empty());
    let found = seen(properties.diagnostics());
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].code.as_str(), found[0].severity.as_str()),
        ("core/no_effect", "info")
    );
    assert_eq!(
        properties
            .diagnostics()
            .iter()
            .next()
            .unwrap()
            .location
            .span,
        Some(Span { offset: 4, len: 5 })
    );
}

#[test]
fn a_finding_of_a_script_key_is_on_its_line() {
    let text = "server-name=x\ncontent-log-level=loud\n";
    let properties = parse(text);
    let mut findings = bedrock_addon_core::diagnostic::Diagnostics::default();
    properties.script(&mut findings);
    let finding = findings.first_error().unwrap();
    assert_eq!(finding.code.id(), "server_config/bad_log_level");
    assert_eq!(finding.location.json_path.to_string(), "content-log-level");
    assert_eq!(
        finding.location.span,
        Some(Span {
            offset: 14,
            len: 22
        })
    );
    assert_eq!(
        finding.location.path.as_ref().unwrap().to_string(),
        "server.properties"
    );
}

#[test]
fn a_hash_after_a_valid_word_is_an_information_beside_the_error() {
    let key = "script-debugger-auto-attach";
    let (_, findings) = script(&format!(
        "allow-outbound-script-debugging=true\n{key}=connect # dev\n"
    ));
    assert_eq!(
        findings,
        [
            error("server_config/bad_auto_attach", key),
            info("core/invalid_value", key)
        ]
    );
    // Not when the word before it is no better.
    let (_, findings) = script(&format!("{key}=sometimes # dev\n"));
    assert_eq!(findings, [error("server_config/bad_auto_attach", key)]);
}

#[test]
fn the_debug_port_is_1_to_65535() {
    let key = "force-inbound-debug-port";
    for inside in [1, 19144, 65535] {
        let (script, findings) = script(&format!("{key}={inside}\n"));
        assert_eq!(script.debugger.force_inbound_port, Some(inside));
        assert!(findings.is_empty());
    }
    for outside in ["0", "65536", "-1", "abc"] {
        let (script, findings) = script_findings(&format!("{key}={outside}\n"));
        assert_eq!(script.debugger.force_inbound_port, None, "{outside}");
        let finding = findings.first_error().unwrap();
        assert_eq!(finding.code.id(), "server_config/bad_port");
        assert_eq!(
            finding.code.to_string(),
            "Invalid script debugger port, must be in the range [ 1, 65535 ]"
        );
        assert_eq!(findings.len(), 1);
    }
}

#[test]
fn the_connect_address_is_host_and_port() {
    let key = "script-debugger-auto-attach-connect-address";
    for (value, host, port) in [
        ("localhost:19144", "localhost", 19144),
        ("10.0.0.1:1", "10.0.0.1", 1),
        ("[::1]:65535", "[::1]", 65535),
    ] {
        let (script, findings) = script(&format!("{key}={value}\n"));
        assert_eq!(
            script.debugger.connect_address,
            Some((host.to_owned(), port))
        );
        assert!(findings.is_empty());
    }
    for bad in [
        "localhost",
        ":19144",
        "localhost:",
        "localhost:0",
        "localhost:65536",
        "localhost:port",
        "localhost:80x",
    ] {
        let (script, findings) = script_findings(&format!("{key}={bad}\n"));
        assert_eq!(script.debugger.connect_address, None, "{bad}");
        let finding = findings.first_error().unwrap();
        assert_eq!(finding.code.id(), "server_config/bad_address");
        assert_eq!(
            finding.code.to_string(),
            "Invalid script debugger connect address, format must be host:port with port in the range [ 1, 65535 ]"
        );
    }
}

#[test]
fn the_port_of_the_connect_address_is_digits_only() {
    // A sign or a space before the digits is `atoi`'s reading of a number, not a port.
    let key = "script-debugger-auto-attach-connect-address";
    for bad in [
        "localhost:+80",
        "localhost: 80",
        "localhost:-80",
        "localhost:\t80",
        "localhost:8 0",
    ] {
        let (script, findings) = script_findings(&format!("{key}={bad}\n"));
        assert_eq!(script.debugger.connect_address, None, "{bad}");
        let finding = findings.first_error().unwrap_or_else(|| panic!("{bad}"));
        assert_eq!(finding.code.id(), "server_config/bad_address", "{bad}");
        assert_eq!(finding.location.json_path.to_string(), key, "{bad}");
        assert_eq!(findings.len(), 1, "{bad}");
    }
    // Leading zeros are digits.
    let (script, findings) = script(&format!("{key}=localhost:0080\n"));
    assert_eq!(
        script.debugger.connect_address,
        Some(("localhost".to_owned(), 80))
    );
    assert!(findings.is_empty());
}

#[test]
fn the_host_of_the_connect_address_is_a_name_or_a_bracketed_address() {
    // The address is split at its last `:`. A host is a name or an address: it holds no
    // white space, and a `:` of its own only inside the brackets of an IPv6 literal, or
    // nothing tells the address's last group from the port.
    let key = "script-debugger-auto-attach-connect-address";
    for bad in [
        // A bare IPv6 address is no host and port.
        "::1",
        "::80",
        "fe80::1:9229",
        "a:b:80",
        // Brackets that do not close around the whole host.
        "[::1:80",
        "::1]:80",
        "[]:80",
        // Brackets around what is no IPv6 address: a name, a dotted address, a group too
        // many, a scope without a name.
        "[x]:80",
        "[localhost]:80",
        "[1.2.3.4]:80",
        "[1:2:3:4:5:6:7:8:9]:80",
        "[::g]:80",
        "[fe80::1%]:80",
        // White space in the host; the value keeps the spaces after `=`.
        "h :80",
        " h:80",
        "h\t:80",
        "my host:80",
    ] {
        let (script, findings) = script_findings(&format!("{key}={bad}\n"));
        assert_eq!(script.debugger.connect_address, None, "{bad:?}");
        let finding = findings.first_error().unwrap_or_else(|| panic!("{bad:?}"));
        assert_eq!(finding.code.id(), "server_config/bad_address", "{bad:?}");
        assert_eq!(finding.location.json_path.to_string(), key, "{bad:?}");
        assert_eq!(
            finding.code.to_string(),
            "Invalid script debugger connect address, format must be host:port with port in the range [ 1, 65535 ]",
            "{bad:?}"
        );
    }
    for (value, host, port) in [
        ("[fe80::1]:9229", "[fe80::1]", 9229),
        ("[::]:1", "[::]", 1),
        // The address in each form of RFC 4291, and with a scope (RFC 4007).
        ("[2001:db8:0:0:0:0:0:1]:80", "[2001:db8:0:0:0:0:0:1]", 80),
        ("[::ffff:10.0.0.1]:80", "[::ffff:10.0.0.1]", 80),
        ("[FE80::A]:80", "[FE80::A]", 80),
        ("[fe80::1%eth0]:80", "[fe80::1%eth0]", 80),
        ("debug.example.org:19144", "debug.example.org", 19144),
        ("h-1_x:80", "h-1_x", 80),
    ] {
        let (script, findings) = script(&format!("{key}={value}\n"));
        assert_eq!(
            script.debugger.connect_address,
            Some((host.to_owned(), port)),
            "{value}"
        );
        assert!(findings.is_empty(), "{value}");
    }
}

#[test]
fn an_auto_attach_mode_without_what_it_needs_is_an_information() {
    let key = "script-debugger-auto-attach";
    let unmet = [info("core/no_effect", key)];
    let cases: [(&str, bool); 8] = [
        ("script-debugger-auto-attach=connect\n", true),
        (
            "script-debugger-auto-attach=connect\nallow-outbound-script-debugging=true\n",
            false,
        ),
        (
            "script-debugger-auto-attach=connect\nallow-inbound-script-debugging=true\n",
            true,
        ),
        ("script-debugger-auto-attach=listen\n", true),
        (
            "script-debugger-auto-attach=listen\nallow-inbound-script-debugging=true\n",
            true,
        ),
        (
            "script-debugger-auto-attach=listen\nforce-inbound-debug-port=19144\n",
            true,
        ),
        (
            "script-debugger-auto-attach=listen\nallow-inbound-script-debugging=true\nforce-inbound-debug-port=19144\n",
            false,
        ),
        ("script-debugger-auto-attach=disabled\n", false),
    ];
    for (text, warned) in cases {
        let (_, findings) = script(text);
        assert_eq!(
            findings,
            if warned { unmet.to_vec() } else { vec![] },
            "{text}"
        );
    }
}
