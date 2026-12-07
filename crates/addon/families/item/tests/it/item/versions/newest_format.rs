//! The newest format, 1.26.70: which struct each version parses as, and which
//! versions are upgraded to it.

use bedrock_addon_core::version::FormatVersion;

use super::super::common::*;

/// An item of `version` with an icon.
fn with_icon(
    version: &str,
) -> bedrock_addon_core::document::Document<bedrock_addon_family_item::Item> {
    loads(
        &item(version, "demo:x", r#""minecraft:icon": "stick""#),
        &third_party(),
    )
}

#[test]
fn the_newest_format_is_1_26_70_and_1_26_50_is_upgraded_to_it() {
    for (written, parsed_as, upgraded) in [
        ("1.26.30", FormatVersion::new(1, 26, 30), true),
        ("1.26.40", FormatVersion::new(1, 26, 30), true),
        ("1.26.50", FormatVersion::new(1, 26, 50), true),
        ("1.26.60", FormatVersion::new(1, 26, 50), true),
        ("1.26.70", FormatVersion::new(1, 26, 70), false),
    ] {
        let document = with_icon(written);
        assert_eq!(document.version().parsed_as, parsed_as, "{written}");
        assert_eq!(document.version().upgraded, upgraded, "{written}");
    }
}

#[test]
fn an_item_of_1_26_30_and_later_is_written_at_1_26_70() {
    for written in ["1.26.30", "1.26.40", "1.26.50", "1.26.60", "1.26.70"] {
        assert_eq!(
            written_version(with_icon(written).value()),
            "1.26.70",
            "{written}"
        );
    }
}
