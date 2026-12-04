//! `variables.json` and `secrets.json`: the values as written, a name written twice, numbers
//! beyond a double, the secrets that are strings, and a secret that is never printed.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_json::{Span, Value};

use crate::script_config::common::{VARS, config, files, variables};

#[test]
fn variables_of_every_type_are_kept_as_written() {
    let config = config("variable_types");
    let variables = &config.packs[VARS].variables;
    assert_eq!(
        variables.keys().collect::<Vec<_>>(),
        [
            "str", "num", "float", "neg", "big", "bool", "null", "arr", "nested", ""
        ]
    );
    assert_eq!(variables["str"], Value::from("a".to_owned()));
    assert_eq!(variables["num"].as_number().unwrap().as_i64(), Some(5));
    assert!(!variables["num"].as_number().unwrap().is_float());
    assert_eq!(variables["float"].as_number().unwrap().as_f64(), 1.5);
    assert_eq!(variables["neg"].as_number().unwrap().as_i64(), Some(-3));
    assert_eq!(
        variables["big"].as_number().unwrap().as_i64(),
        Some(12_345_678_901_234)
    );
    assert_eq!(variables["bool"].as_bool(), Some(true));
    assert!(variables["null"].is_null());
    assert_eq!(variables["arr"].as_array().unwrap().len(), 3);
    let nested = variables["nested"].as_object().unwrap();
    assert_eq!(nested.get("c"), Some(&Value::from("d".to_owned())));
    assert_eq!(variables[""], Value::from("empty key".to_owned()));
}

#[test]
fn of_a_variable_or_secret_written_twice_the_last_stands() {
    let config = config("variable_and_secret_written_twice");
    let pack = &config.packs[VARS];
    assert_eq!(pack.variables["a"].as_number().unwrap().as_i64(), Some(2));
    assert_eq!(pack.variables.len(), 1);
    assert_eq!(pack.secrets["s"].expose(), "two");
    assert_eq!(pack.secrets.len(), 1);
}

#[test]
fn of_two_objects_of_one_name_the_last_stands_whole() {
    let config = variables(r#"{"a": {"x": 1, "y": 2}, "a": {"z": 3}}"#);
    let a = config.default.variables["a"].as_object().unwrap();
    assert_eq!(a.keys().map(String::as_str).collect::<Vec<_>>(), ["z"]);
}

#[test]
fn a_number_too_large_for_a_double_is_held_to_the_largest_with_an_information() {
    // No finite double spells `1e999`; the value is kept as the largest one, with an
    // information at the number.
    let text = r#"{"a": 1, "huge": [1e999, -1e999]}"#;
    let config = variables(text);
    let huge = config.default.variables["huge"].as_array().unwrap();
    assert_eq!(huge[0].as_number().unwrap().as_f64(), f64::MAX);
    assert_eq!(huge[1].as_number().unwrap().as_f64(), f64::MIN);
    let findings: Vec<_> = config.diagnostics().iter().collect();
    assert_eq!(findings.len(), 2);
    for (finding, path) in findings.iter().zip(["huge/0", "huge/1"]) {
        assert_eq!(finding.code.id(), "core/invalid_value");
        assert_eq!(finding.severity, Severity::Info);
        assert_eq!(finding.location.json_path.to_string(), path);
    }
    let offset = u32::try_from(text.find("1e999").unwrap()).unwrap();
    assert_eq!(findings[0].location.span, Some(Span { offset, len: 5 }));
}

#[test]
fn an_integer_wider_than_64_bits_is_a_number() {
    let config = variables(r#"{"wide": 123456789012345678901234567890}"#);
    assert!(config.diagnostics().is_empty());
    let wide = config.default.variables["wide"].as_number().unwrap();
    assert_eq!(wide.as_f64(), 1.234_567_890_123_456_8e29);
}

#[test]
fn only_the_secrets_that_are_strings_are_kept() {
    let config = config("secret_types");
    let secrets = &config.packs[VARS].secrets;
    assert_eq!(secrets.keys().collect::<Vec<_>>(), ["s_str"]);
    assert_eq!(secrets["s_str"].expose(), "v");
}

#[test]
fn a_secret_is_never_printed() {
    let name = "secret_token";
    let files = files(name);
    let config = config(name);
    let secret = &config.packs[VARS].secrets["token"];
    assert_eq!(secret.expose(), "hunter2");
    assert_eq!(format!("{secret:?}"), "<secret>");
    assert_eq!(format!("{secret}"), "<secret>");
    let printed = format!("{config:?} {config:#?} {files:?}");
    assert!(printed.contains("<secret>"));
    assert!(!printed.contains("hunter2"), "{printed}");
}
