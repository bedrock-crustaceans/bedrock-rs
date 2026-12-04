//! The findings about `secrets.json`: none carries the file's text.

use bedrock_addon_family_server_config::{ConfigFolder, ScriptConfig, ScriptConfigFiles};
use bedrock_addon_json::Span;
use bytes::Bytes;

use crate::script_config::common::{MODULE, secrets};

#[test]
fn no_finding_about_a_secrets_file_quotes_its_content() {
    // A syntax error, a root that is no object, a value that is no string: none of the
    // findings carries the text of the file, in its message or through a span of the root.
    for text in [
        r#"{"token": "hunter2" "#,
        r#"["hunter2"]"#,
        r#"{"token": ["hunter2"]}"#,
        r#"{"token": hunter2}"#,
    ] {
        let config = secrets(text.as_bytes());
        assert!(!config.diagnostics().is_empty(), "{text}");
        let printed = format!("{config:?}");
        assert!(!printed.contains("hunter2"), "{text}: {printed}");
        for finding in config.diagnostics() {
            assert!(!finding.to_string().contains("hunter2"), "{finding}");
        }
    }
}

#[test]
fn no_finding_about_a_secrets_file_has_a_span() {
    // A span addresses bytes of the file, and whoever prints a finding with its source would
    // print them: no finding about `secrets.json` has one, whatever it is about.
    let texts = [
        r#"{"token": "hunter2" "#,
        r#"{"k": "HUNTER2"#,
        r#"["hunter2"]"#,
        r#""hunter2""#,
        "482913",
        "null",
        r#"{"pin": 482913}"#,
        r#"{"token": ["hunter2"]}"#,
        r#"{"token": {"a": "hunter2"}}"#,
        r#"{"token": null, "b": true, "c": 1.5}"#,
        r#"{"token": hunter2}"#,
        r#"{"token": "hunter2"} hunter2"#,
        r#"{"token": "hunter2"} "hunter2""#,
        r#"{"token": "hunter2"}]"#,
        r#"{"token": 1e999}"#,
        r#"{"token": "a", "token": 5}"#,
        "\u{feff}{\"pin\": 482913} x",
        "",
        "   ",
        "{\"a\": \"hunter2\",",
    ];
    let deep = format!("{}1{}", "[".repeat(200), "]".repeat(200));
    let mut texts: Vec<&[u8]> = texts.iter().map(|text| text.as_bytes()).collect();
    texts.push(deep.as_bytes());
    texts.push(b"{\"token\": \"hunter\xff2\"}");
    let mut seen = 0;
    for text in texts {
        for folder in ["default", MODULE, "not-a-uuid"] {
            let mut entry = ConfigFolder::new(folder);
            entry.secrets = Some(Bytes::copy_from_slice(text));
            // A finding of another file of the folder keeps its span.
            entry.permissions = Some(Bytes::from_static(br#"{"allowed_modules": 5}"#));
            let config = ScriptConfig::parse(&ScriptConfigFiles {
                folders: vec![entry],
                ..ScriptConfigFiles::default()
            });
            let mut about_secrets = 0;
            for finding in config.diagnostics() {
                let file = finding.location.path.as_ref().unwrap().as_str();
                if file.ends_with("secrets.json") {
                    about_secrets += 1;
                    assert_eq!(finding.location.span, None, "{finding:?}");
                } else {
                    assert_eq!(finding.location.span, Some(Span { offset: 20, len: 1 }));
                }
            }
            assert!(about_secrets > 0, "{:?}", String::from_utf8_lossy(text));
            seen += about_secrets;
        }
    }
    assert!(seen >= 66, "{seen}");
}
