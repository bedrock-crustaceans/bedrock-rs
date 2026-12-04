//! Writing `server.properties` back: one line per entry, what the format cannot hold refused,
//! and generated files that read back to the same entries, every difference from the input of
//! a known class.

use std::collections::BTreeMap;

use bedrock_addon_family_server_config::{PROPERTIES_LINE_MAX, PropertyLine, ServerProperties};
use bedrock_addon_json::EncodeError;

use crate::server_properties::common::{entries, parse};

#[test]
fn a_file_without_a_final_line_break_is_written_with_one() {
    for (input, written) in [
        ("server-name=b", "server-name=b\n"),
        ("server-name=b\ngamemode=d", "server-name=b\ngamemode=d\n"),
        ("server-name=b\r", "server-name=b\n"),
        ("server-name=b\n# c", "server-name=b\n"),
        ("# c", ""),
        ("", ""),
    ] {
        let properties = parse(input);
        assert!(properties.diagnostics().is_empty(), "{input:?}");
        assert_eq!(properties.to_text().unwrap(), written, "{input:?}");
        // With the line break the file reads the same.
        assert_eq!(entries(&parse(written)), entries(&properties), "{input:?}");
    }
}

#[test]
fn to_text_writes_one_line_per_entry() {
    let mut properties = ServerProperties::default();
    for (key, value) in [("server-name", "My Server"), ("enable-script", "false")] {
        properties.entries.push(PropertyLine {
            key: key.to_owned(),
            value: value.to_owned(),
            line: 0,
        });
    }
    let text = properties.to_text().unwrap();
    assert_eq!(text, "server-name=My Server\nenable-script=false\n");
    assert_eq!(entries(&parse(&text)), entries(&properties));
}

#[test]
fn a_property_line_built_with_new_is_written_and_read_back() {
    let line = PropertyLine::new("enable-script", "false", 1);
    assert_eq!(
        line,
        PropertyLine {
            key: "enable-script".to_owned(),
            value: "false".to_owned(),
            line: 1,
        }
    );
    let mut properties = ServerProperties::default();
    properties.entries.push(line.clone());
    let text = properties.to_text().unwrap();
    assert_eq!(text, "enable-script=false\n");
    assert_eq!(parse(&text).entries, [line]);
}

#[test]
fn to_text_refuses_what_the_format_cannot_hold() {
    let refused = |key: &str, value: &str| {
        let mut properties = parse("server-name=x\n");
        properties.entries.push(PropertyLine {
            key: key.to_owned(),
            value: value.to_owned(),
            line: 2,
        });
        match properties.to_text() {
            Err(EncodeError::NotRepresentable { at, .. }) => Some(at.to_string()),
            Ok(_) => None,
            Err(other) => panic!("{other:?}"),
        }
    };
    for (key, value, at) in [
        ("a=b", "v", "1/key"),
        ("a\nb", "v", "1/key"),
        ("key ", "v", "1/key"),
        (" key", "v", "1/key"),
        ("#key", "v", "1/key"),
        ("key", "", "1/value"),
        ("key", "a=b", "1/value"),
        ("key", "a\nb", "1/value"),
        ("key", "v ", "1/value"),
        ("key", "v\r", "1/value"),
    ] {
        assert_eq!(
            refused(key, value).as_deref(),
            Some(at),
            "{key:?}={value:?}"
        );
    }
    // What reads back as written is written: a tab-led key, an empty key, a led value.
    for (key, value) in [("\tkey", "v"), ("", "v"), ("key", " v"), ("key", "a # b")] {
        assert_eq!(refused(key, value), None, "{key:?}={value:?}");
    }
    // Both sides of the line limit.
    let fits = "x".repeat(PROPERTIES_LINE_MAX - 4);
    assert_eq!(refused("key", &fits), None);
    assert_eq!(
        refused("key", &format!("{fits}x")).as_deref(),
        Some("1/value")
    );
}

/// xorshift64*: a fixed sequence per seed.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap()
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

/// One generated line: the bytes written to the input, the class of the form, and the line
/// the writer gives for it (`None` when the server applies nothing).
fn line(rng: &mut Rng) -> (String, &'static str, Option<String>) {
    let key = rng.pick(&[
        "server-name",
        "content-log-level",
        "script-watchdog-spike-threshold",
        "my-key",
        "UPPER",
        "k",
        "",
    ]);
    let value = rng.pick(&[
        "x",
        "Dedicated Server",
        " led",
        "20ms",
        "a # b",
        "true",
        "é",
    ]);
    let plain = format!("{key}={value}");
    match rng.below(12) {
        0 => ("# a comment=here".to_owned(), "comment", None),
        1 => (String::new(), "blank line", None),
        2 => (format!("{plain}\r"), "CRLF", Some(plain)),
        3 => (
            format!("{plain} \t"),
            "trailing white space of the value",
            Some(plain),
        ),
        // Without a key the line starts with the spaces, so the server skips it.
        4 if key.is_empty() => (format!("  ={value}"), "line led by a space", None),
        4 => (
            format!("{key}  ={value}"),
            "trailing white space of the key",
            Some(plain),
        ),
        5 => (
            format!("{plain}=tail=more"),
            "text after a second =",
            Some(plain),
        ),
        6 => (format!(" {plain}"), "line led by a space", None),
        7 => (format!("{key}=  "), "empty value", None),
        8 => ("just words".to_owned(), "line without =", None),
        // A tab alone before the `=` is the key's trailing white space.
        9 if key.is_empty() => (
            format!("\t{plain}"),
            "trailing white space of the key",
            Some(plain),
        ),
        9 => (
            format!("\t{plain}"),
            "identical",
            Some(format!("\t{plain}")),
        ),
        _ => (plain.clone(), "identical", Some(plain)),
    }
}

#[test]
fn generated_files_round_trip_and_every_difference_from_the_input_is_of_a_known_class() {
    let mut rng = Rng(0x5eed_c0f1_6000_0001);
    let mut classes: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut identical_files = 0;
    for _ in 0..3000 {
        let mut input = String::new();
        let mut expected = String::new();
        let mut plain = true;
        for _ in 0..rng.below(12) {
            let (bytes, class, written) = line(&mut rng);
            *classes.entry(class).or_default() += 1;
            plain &= class == "identical";
            input.push_str(&bytes);
            input.push('\n');
            if let Some(written) = written {
                expected.push_str(&written);
                expected.push('\n');
            }
        }
        // One file in four ends without a line break: the server reads its last line all the
        // same, and the writer ends every line it writes.
        if rng.below(4) == 0 && input.ends_with('\n') {
            input.pop();
            if !input.is_empty() && !input.ends_with('\n') {
                *classes.entry("no final line break").or_default() += 1;
                plain = false;
            }
        }
        let properties = parse(&input);
        let written = properties.to_text().unwrap();
        // What is written is the input but for the differences of each line's class.
        assert_eq!(written, expected, "input: {input:?}");
        if plain {
            assert_eq!(written, input);
            identical_files += 1;
        }
        // And it reads back to the same entries, and writes the same text again.
        let again = parse(&written);
        assert_eq!(entries(&again), entries(&properties), "input: {input:?}");
        assert_eq!(again.to_text().unwrap(), written);
    }
    let names: Vec<&str> = classes.keys().copied().collect();
    assert_eq!(
        names,
        [
            "CRLF",
            "blank line",
            "comment",
            "empty value",
            "identical",
            "line led by a space",
            "line without =",
            "no final line break",
            "text after a second =",
            "trailing white space of the key",
            "trailing white space of the value",
        ]
    );
    assert!(classes.values().all(|count| *count > 500), "{classes:?}");
    assert!(identical_files > 100, "{identical_files}");
}
