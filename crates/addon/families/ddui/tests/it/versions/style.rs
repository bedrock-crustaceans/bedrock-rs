//! The `format_version` of a form style: the beta slice alone, permitted for every pack
//! without the toggle.

use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_ddui::UiStyle;
use bedrock_addon_family_ddui::history::StyleHistory;

use crate::common::*;

const LABEL: &str = r#""minecraft:form_label": {}"#;

/// Any version but `beta` has no parser.
#[test]
fn a_style_at_any_version_but_beta_has_no_parser() {
    for version in ["1.21.130", "1.26.59", "1.26.60", "1.26.61"] {
        let text = style_json_at(&format!(r#""{version}""#), "demo:style", LABEL);
        let mut expected = no_parser(version);
        expected.pop();
        assert_eq!(style_refused(&text), expected, "{version}");
    }
}

/// The beta slice is permitted without the Beta APIs toggle.
#[test]
fn a_beta_style_loads_without_the_beta_toggle() {
    let mut no_toggle = cx(E60, false);
    no_toggle.beta_apis = false;
    let document = loads(style_in(&style_json(LABEL), &no_toggle));
    assert_eq!(
        document.version().parsed_as,
        bedrock_addon_core::versioning::BETA_VERSION
    );
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_shipped_pack_loads_a_beta_style() {
    let shipped = style_json(LABEL).replace("demo:style", "minecraft:style");
    assert!(style_in(&shipped, &cx(E60, true)).is_ok());
}

/// No `format_version` is "no valid version", a refused file.
#[test]
fn a_style_without_a_format_version_has_no_valid_version() {
    let text = style_json(LABEL).replace(r#""format_version": "beta", "#, r#""other": "beta", "#);
    let mut expected = no_valid_version();
    expected.pop();
    assert_eq!(style_refused(&text), expected);
}

/// `parse_as_written` gives the beta struct.
#[test]
fn parse_as_written_gives_the_beta_struct() {
    let text = style_json(LABEL);
    let path = PackPath::from_static("ddui/styling/test.json");
    let written = UiStyle::parse_as_written(&path, text.as_bytes(), &cx(E60, false)).unwrap();
    let StyleHistory::Beta(value) = written.value();
    assert_eq!(value, loads(style(&text)).value());
}
