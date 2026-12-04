//! The `version` of a `font/font_metadata.json`: only the integer 1 is read.

use bedrock_addon_core::diagnostic::Severity;

use crate::common::{TTF, codes, metadata, refused};

#[test]
fn a_version_that_is_not_the_integer_one_is_refused() {
    for version in ["2", "\"1\"", "1.0", "0", "null", "true", "[1]"] {
        let found = refused(&format!(r#"{{ "version": {version}, "fonts": [{TTF}] }}"#));
        assert_eq!(
            found,
            [(
                "font/version",
                Severity::Info,
                "Unsupported version number.".to_owned()
            )],
            "{version}"
        );
    }
}

/// The one finding a font list is refused with for its version.
fn unsupported_version() -> [(&'static str, Severity, String); 1] {
    [(
        "font/version",
        Severity::Info,
        "Unsupported version number.".to_owned(),
    )]
}

#[test]
fn a_font_list_without_a_version_is_refused() {
    assert_eq!(refused(r#"{ "fonts": [] }"#), unsupported_version());
}

#[test]
fn a_font_list_whose_root_is_no_object_is_refused_for_its_version() {
    assert_eq!(refused("[1]"), unsupported_version());
}

#[test]
fn a_font_list_of_version_one_loads_clean() {
    assert_eq!(codes(metadata(r#"{ "version": 1 }"#).diagnostics()), []);
}
