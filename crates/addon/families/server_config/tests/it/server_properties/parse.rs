//! Reading `server.properties`: the line format (what is a key, a value, a comment, a skipped
//! line), and the script keys with their defaults, forms and limits.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_server_config::{
    AutoAttach, ContentLogLevel, PROPERTIES_LINE_MAX, ScriptProperties, ServerProperties,
};
use bedrock_addon_json::Span;

use crate::server_properties::common::{entries, error, info, parse, read, script, seen};

// ---- the line format ----

#[test]
fn the_key_s_trailing_space_is_trimmed_and_the_value_keeps_its_lead() {
    let (properties, script, _) = read("key_trailing_space");
    assert_eq!(entries(&properties), [("content-log-level", " bogus1")]);
    assert_eq!(properties.entries[0].line, 1);
    assert_eq!(script.content_log.level, ContentLogLevel::Info);
}

#[test]
fn the_value_s_trailing_space_is_trimmed() {
    let (properties, script, _) = read("value_trailing_space");
    assert_eq!(
        entries(&properties),
        [("script-debugger-auto-attach", "bogus2")]
    );
    assert_eq!(script.debugger.auto_attach, AutoAttach::Disabled);
}

#[test]
fn a_key_in_upper_case_matches_nothing() {
    let (properties, script, _) = read("key_in_upper_case");
    assert_eq!(entries(&properties), [("CHAT-RESTRICTION", "bogus3")]);
    assert_eq!(script, ScriptProperties::default());
}

#[test]
fn a_line_led_by_a_space_is_skipped() {
    let (properties, _, _) = read("line_led_by_a_space");
    assert!(properties.entries.is_empty());
    // A commented or free-text line led by a space is nothing to warn about.
    for quiet in [" # transport=raknet\n", "  \n", " just words\n"] {
        let properties = parse(quiet);
        assert!(properties.entries.is_empty());
        assert!(properties.diagnostics().is_empty(), "{quiet:?}");
    }
}

#[test]
fn a_hash_inside_a_value_is_value_text() {
    let (properties, script, _) = read("hash_in_a_value");
    assert_eq!(
        entries(&properties),
        [
            ("chat-restriction", "bogusA # c"),
            ("script-debugger-auto-attach", "bogusB#c"),
            ("content-log-level", "info#c")
        ]
    );
    assert_eq!(script.content_log.level, ContentLogLevel::Info);
    assert_eq!(script.debugger.auto_attach, AutoAttach::Disabled);
}

#[test]
fn a_hash_is_a_comment_only_as_the_first_byte() {
    let properties = parse("#content-log-level=error\n# words\n#\n");
    assert!(properties.entries.is_empty());
    assert!(properties.diagnostics().is_empty());
}

#[test]
fn a_second_equals_sign_ends_the_value() {
    let (properties, _, _) = read("second_equals_sign");
    assert_eq!(entries(&properties), [("content-log-level", "bog")]);
}

#[test]
fn a_crlf_line_ending_is_trimmed() {
    let (properties, _, _) = read("crlf_line_endings");
    assert_eq!(entries(&properties), [("chat-restriction", "bogus7")]);
}

#[test]
fn a_tab_led_key_matches_nothing() {
    let (properties, script, _) = read("line_led_by_a_tab");
    assert_eq!(
        entries(&properties),
        [("\tscript-debugger-auto-attach", "bogus8")]
    );
    assert_eq!(script.debugger.auto_attach, AutoAttach::Disabled);
}

#[test]
fn empty_values_leave_the_keys_absent() {
    let (properties, script, _) = read("empty_values");
    assert!(properties.entries.is_empty());
    assert_eq!(script, ScriptProperties::default());
    assert_eq!(properties.get("content-log-level"), None);
}

#[test]
fn a_line_of_white_space_only_is_a_blank_line() {
    // An indented blank line, also one of a CRLF file, says nothing: no entry, no finding.
    for line in ["\t\t", "\t\r", "\x0b\x0c", "\t \t", "\r\r", "\t\t\t\r"] {
        let properties = parse(&format!("server-name=a\n{line}\ngamemode=b\n"));
        assert!(properties.diagnostics().is_empty(), "{line:?}");
        assert_eq!(
            entries(&properties),
            [("server-name", "a"), ("gamemode", "b")],
            "{line:?}"
        );
    }
    // Anything else on a line without `=` is still pointed out.
    let properties = parse("\tx\t\n");
    let found = seen(properties.diagnostics());
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].code.as_str(), found[0].severity.as_str()),
        ("core/no_effect", "info")
    );
}

#[test]
fn a_space_led_line_with_an_empty_value_is_silent_like_a_tab_led_one() {
    // A space-led and a tab-led line are skipped alike, and an empty value is nothing.
    for line in [
        "  = ",
        "  =\n",
        " =",
        " level-seed=",
        "  level-seed= \r",
        "\t\t=",
        "\tlevel-seed=",
    ] {
        let properties = parse(&format!("server-name=a\n{line}\n"));
        assert!(properties.diagnostics().is_empty(), "{line:?}");
        assert_eq!(entries(&properties), [("server-name", "a")], "{line:?}");
    }
    // With a value, a line led by a space or a tab before a key applies nothing, with an
    // information. A tab alone before the `=` is the trailing white space of an empty key,
    // which the server does not know.
    for (line, code) in [
        (" level-seed=5", "core/no_effect"),
        ("\tlevel-seed=5", "core/no_effect"),
        ("  =5", "core/no_effect"),
        ("\t=5", "core/unrecognized_field"),
    ] {
        let properties = parse(&format!("{line}\n"));
        let found = seen(properties.diagnostics());
        assert_eq!(found.len(), 1, "{line:?}");
        assert_eq!(
            (found[0].code.as_str(), found[0].severity.as_str()),
            (code, "info"),
            "{line:?}"
        );
    }
}

#[test]
fn bytes_that_are_not_utf8_are_replaced_with_an_information() {
    let properties = ServerProperties::parse(b"server-name=caf\xe9\n");
    assert_eq!(entries(&properties), [("server-name", "caf\u{fffd}")]);
    let finding = properties.diagnostics().iter().next().unwrap();
    assert_eq!(finding.code.id(), "core/syntax");
    assert_eq!(finding.severity, Severity::Info);
}

#[test]
fn the_last_line_needs_no_newline() {
    let properties = parse("# head\n\nserver-name=a\ngamemode=creative");
    assert_eq!(
        entries(&properties),
        [("server-name", "a"), ("gamemode", "creative")]
    );
    assert!(ServerProperties::parse(b"").entries.is_empty());
    assert!(ServerProperties::parse(b"\n").entries.is_empty());
}

#[test]
fn lines_are_numbered_from_one() {
    let properties = parse("# head\n\nserver-name=a\ngamemode=creative");
    assert_eq!(
        properties
            .entries
            .iter()
            .map(|e| e.line)
            .collect::<Vec<_>>(),
        [3, 4]
    );
}

#[test]
fn a_line_too_long_is_an_error_and_the_rest_is_read() {
    // The game stops reading at such a line (as far as its code shows); we read the rest.
    let (properties, _, _) = read("line_too_long");
    assert_eq!(entries(&properties), [("content-log-level", "bogus")]);
    assert_eq!(properties.entries[0].line, 2);
    let finding = properties.diagnostics().first_error().unwrap();
    assert_eq!(
        finding.location.span,
        Some(Span {
            offset: 0,
            len: 5000
        })
    );
}

#[test]
fn the_longest_line_is_4095_bytes() {
    assert_eq!(PROPERTIES_LINE_MAX, 4095);
    let line = |len: usize| format!("server-name={}\n", "x".repeat(len - "server-name=".len()));
    let fits = parse(&line(4095));
    assert!(fits.diagnostics().is_empty());
    assert_eq!(fits.entries[0].value.len(), 4095 - 12);
    let long = parse(&line(4096));
    assert!(long.entries.is_empty());
    let found = seen(long.diagnostics());
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].code.as_str(), found[0].severity.as_str()),
        ("core/syntax", "error")
    );
}

#[test]
fn a_key_set_twice_is_checked_on_each_line_and_the_last_stands() {
    let (properties, script, _) = read("key_set_twice");
    assert_eq!(properties.entries.len(), 3);
    assert_eq!(script.debugger.auto_attach, AutoAttach::Connect);
    assert_eq!(
        properties.get("script-debugger-auto-attach"),
        Some("connect")
    );
}

#[test]
fn an_empty_or_refused_later_line_leaves_the_earlier_value() {
    let (script, findings) =
        script("content-log-level=error\ncontent-log-level=\ncontent-log-level=loud\n");
    assert_eq!(script.content_log.level, ContentLogLevel::Error);
    assert_eq!(
        findings,
        [error("server_config/bad_log_level", "content-log-level")]
    );
}

// ---- the script keys ----

#[test]
fn a_file_without_script_keys_has_the_defaults_of_the_schema() {
    let (script, findings) = script("server-name=Dedicated Server\n");
    assert!(findings.is_empty());
    assert!(script.enable_script);
    assert!(!script.debugger.allow_outbound);
    assert!(!script.debugger.allow_inbound);
    assert_eq!(script.debugger.force_inbound_port, None);
    assert_eq!(script.debugger.auto_attach, AutoAttach::Disabled);
    assert_eq!(script.debugger.connect_address, None);
    assert_eq!(script.debugger.timeout_sec, 0);
    assert_eq!(script.debugger.passcode, None);
    assert!(script.watchdog.enable);
    assert!(script.watchdog.exception_handling);
    assert!(script.watchdog.shutdown);
    assert!(script.watchdog.hang_exception);
    assert_eq!(script.watchdog.hang_ms, 10_000);
    assert_eq!(script.watchdog.spike_ms, None);
    assert_eq!(script.watchdog.slow_ms, None);
    assert_eq!(script.watchdog.memory_warning_mb, 100);
    assert_eq!(script.watchdog.memory_limit_mb, 250);
    assert!(!script.diagnostics.auto_start);
    assert_eq!(script.diagnostics.max_files, 5);
    assert_eq!(script.diagnostics.max_file_size, 2_097_152);
    assert_eq!(script.sentry.window_s, None);
    assert_eq!(script.sentry.max_events, None);
    assert!(!script.content_log.file);
    assert!(!script.content_log.console);
    assert_eq!(script.content_log.level, ContentLogLevel::Info);
    assert!(!script.emit_server_telemetry);
    assert_eq!(script.enable_profiler, None);
    assert_eq!(script.enable_editor_network_metrics, None);
    assert!(!script.convert_world_to_editor_project);
}

#[test]
fn every_script_key_sets_its_member() {
    let text = "\
enable-script=false
allow-outbound-script-debugging=true
allow-inbound-script-debugging=true
force-inbound-debug-port=19150
script-debugger-auto-attach=listen
script-debugger-auto-attach-connect-address=localhost:19144
script-debugger-auto-attach-timeout=7
script-debugger-passcode=open sesame
script-watchdog-enable=false
script-watchdog-enable-exception-handling=false
script-watchdog-enable-shutdown=false
script-watchdog-hang-exception=false
script-watchdog-hang-threshold=30
script-watchdog-spike-threshold=100
script-watchdog-slow-threshold=10
script-watchdog-memory-warning=1
script-watchdog-memory-limit=2000
diagnostics-capture-auto-start=true
diagnostics-capture-max-files=9
diagnostics-capture-max-file-size=1024
sentry-rate-limit-window=0
sentry-max-events-per-window=3
content-log-file-enabled=true
content-log-console-output-enabled=true
content-log-level=verbose
emit-server-telemetry=true
enable-profiler=true
enable-editor-network-metrics=false
convert-world-to-editor-project=true
";
    let (script, findings) = script(text);
    assert!(findings.is_empty(), "{findings:?}");
    assert!(!script.enable_script);
    assert!(script.debugger.allow_outbound);
    assert!(script.debugger.allow_inbound);
    assert_eq!(script.debugger.force_inbound_port, Some(19150));
    assert_eq!(script.debugger.auto_attach, AutoAttach::Listen);
    assert_eq!(
        script.debugger.connect_address,
        Some(("localhost".to_owned(), 19144))
    );
    assert_eq!(script.debugger.timeout_sec, 7);
    assert_eq!(script.debugger.passcode.as_deref(), Some("open sesame"));
    assert!(!script.watchdog.enable);
    assert!(!script.watchdog.exception_handling);
    assert!(!script.watchdog.shutdown);
    assert!(!script.watchdog.hang_exception);
    assert_eq!(script.watchdog.hang_ms, 30);
    assert_eq!(script.watchdog.spike_ms, Some(100));
    assert_eq!(script.watchdog.slow_ms, Some(10));
    assert_eq!(script.watchdog.memory_warning_mb, 1);
    assert_eq!(script.watchdog.memory_limit_mb, 2000);
    assert!(script.diagnostics.auto_start);
    assert_eq!(script.diagnostics.max_files, 9);
    assert_eq!(script.diagnostics.max_file_size, 1024);
    assert_eq!(script.sentry.window_s, Some(0));
    assert_eq!(script.sentry.max_events, Some(3));
    assert!(script.content_log.file);
    assert!(script.content_log.console);
    assert_eq!(script.content_log.level, ContentLogLevel::Verbose);
    assert!(script.emit_server_telemetry);
    assert_eq!(script.enable_profiler, Some(true));
    assert_eq!(script.enable_editor_network_metrics, Some(false));
    assert!(script.convert_world_to_editor_project);
}

#[test]
fn a_boolean_is_true_only_for_true() {
    let (_, script, _) = read("boolean_forms");
    assert!(!script.content_log.console);
    let key = "content-log-console-output-enabled";
    for (value, expected, warned) in [
        ("true", true, false),
        ("false", false, false),
        ("TRUE", false, true),
        ("FALSE", false, true),
        ("1", false, true),
        ("yes", false, true),
        ("true # on", false, true),
        (" true", false, true),
    ] {
        let (script, findings) = self::script(&format!("{key}={value}\n"));
        assert_eq!(script.content_log.console, expected, "{value}");
        let expected = if warned {
            vec![info("core/invalid_value", key)]
        } else {
            vec![]
        };
        assert_eq!(findings, expected, "{value}");
    }
}

/// The finding of a value that is not all digits, or of a negative threshold.
const TEXT: &str = "core/invalid_value";
/// The finding of a value beyond `i32`, held to it.
const HELD: &str = "core/clamped_value";

#[test]
fn an_integer_is_read_as_atoi_reads_it() {
    let (properties, script, _) = read("integer_forms");
    assert_eq!(properties.entries.len(), 5);
    assert_eq!(script.watchdog.spike_ms, Some(-5));
    let key = "script-watchdog-spike-threshold";
    // What is not digits after the number, and a value beyond `i32`, held to it, are
    // pointed out; so is a negative threshold.
    for (value, expected, codes) in [
        ("20", 20, &[][..]),
        (" 20", 20, &[]),
        ("+20", 20, &[]),
        ("20ms", 20, &[TEXT]),
        ("20 # ms", 20, &[TEXT]),
        ("abc", 0, &[TEXT]),
        ("-", 0, &[TEXT]),
        ("0", 0, &[]),
        ("-5", -5, &[TEXT]),
        ("-5x", -5, &[TEXT, TEXT]),
        ("2147483647", i32::MAX, &[]),
        ("2147483648", i32::MAX, &[HELD]),
        ("-2147483648", i32::MIN, &[TEXT]),
        ("-2147483649", i32::MIN, &[HELD, TEXT]),
        ("99999999999999999999999999", i32::MAX, &[HELD]),
    ] {
        let (script, findings) = self::script(&format!("{key}={value}\n"));
        assert_eq!(script.watchdog.spike_ms, Some(expected), "{value}");
        let codes: Vec<_> = codes.iter().map(|code| info(code, key)).collect();
        assert_eq!(findings, codes, "{value}");
    }
}

#[test]
fn a_negative_threshold_is_kept_with_an_information() {
    for (key, read) in [
        (
            "script-watchdog-hang-threshold",
            (|s| s.watchdog.hang_ms) as fn(&ScriptProperties) -> i32,
        ),
        ("script-watchdog-spike-threshold", |s| {
            s.watchdog.spike_ms.unwrap()
        }),
        ("script-watchdog-slow-threshold", |s| {
            s.watchdog.slow_ms.unwrap()
        }),
        ("script-watchdog-memory-warning", |s| {
            s.watchdog.memory_warning_mb
        }),
        ("script-watchdog-memory-limit", |s| {
            s.watchdog.memory_limit_mb
        }),
    ] {
        let (script, findings) = self::script(&format!("{key}=-1\n"));
        assert_eq!(read(&script), -1, "{key}");
        assert_eq!(findings, [info("core/invalid_value", key)], "{key}");
        let (script, findings) = self::script(&format!("{key}=0\n"));
        assert_eq!(read(&script), 0, "{key}");
        assert!(findings.is_empty(), "{key}");
    }
}

#[test]
fn the_memory_keys_are_held_to_2000() {
    for (key, read) in [
        (
            "script-watchdog-memory-warning",
            (|s| s.watchdog.memory_warning_mb) as fn(&ScriptProperties) -> i32,
        ),
        ("script-watchdog-memory-limit", |s| {
            s.watchdog.memory_limit_mb
        }),
    ] {
        let (script, findings) = self::script(&format!("{key}=2000\n"));
        assert_eq!(read(&script), 2000);
        assert!(findings.is_empty());
        let (script, findings) = self::script(&format!("{key}=2001\n"));
        assert_eq!(read(&script), 2000);
        assert_eq!(findings, [info("core/clamped_value", key)]);
    }
    // The thresholds have no such limit.
    let (script, findings) = self::script("script-watchdog-hang-threshold=600000\n");
    assert_eq!(script.watchdog.hang_ms, 600_000);
    assert!(findings.is_empty());
}

#[test]
fn a_negative_count_leaves_the_key_as_it_was() {
    for key in [
        "script-debugger-auto-attach-timeout",
        "diagnostics-capture-max-files",
        "diagnostics-capture-max-file-size",
        "sentry-rate-limit-window",
        "sentry-max-events-per-window",
    ] {
        let (script, findings) = self::script(&format!("{key}=-1\n"));
        assert_eq!(script, ScriptProperties::default(), "{key}");
        assert_eq!(findings, [info("core/invalid_value", key)], "{key}");
    }
}

#[test]
fn enable_script_false_disables_scripting() {
    let (_, script, _) = read("scripting_disabled");
    assert!(!script.enable_script);
}

#[test]
fn an_enum_word_matches_in_its_own_case_only() {
    let (_, script, _) = read("enum_word_case");
    assert_eq!(script.debugger.auto_attach, AutoAttach::Disabled);
    assert_eq!(script.content_log.level, ContentLogLevel::Info);
}

#[test]
fn the_enum_words_are_those_of_the_schema_both_ways() {
    for (name, mode) in [
        ("disabled", AutoAttach::Disabled),
        ("connect", AutoAttach::Connect),
        ("listen", AutoAttach::Listen),
    ] {
        assert_eq!(AutoAttach::from_name(name), Some(mode));
        assert_eq!(mode.name(), name);
    }
    for (name, level) in [
        ("verbose", ContentLogLevel::Verbose),
        ("info", ContentLogLevel::Info),
        ("warning", ContentLogLevel::Warning),
        ("error", ContentLogLevel::Error),
    ] {
        assert_eq!(ContentLogLevel::from_name(name), Some(level));
        assert_eq!(level.name(), name);
    }
    for other in ["Disabled", "LISTEN", "warn", "", "none"] {
        assert_eq!(AutoAttach::from_name(other), None);
        assert_eq!(ContentLogLevel::from_name(other), None);
    }
}
