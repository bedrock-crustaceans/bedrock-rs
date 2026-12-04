//! `format_version`: the checks vanilla's loader runs before it parses the payload, in its order
//! (a valid version, the floor, the payload key, the engine), the struct each version selects,
//! and the two slices of 1.26.60: `v1_21_60` `[1.21.60, 1.26.50)` registered with 0xfbf8 (an
//! unknown member is a warning, the file loads) and `v1_26_50` `[1.26.50, engine]` with 0xfffc
//! (an unknown member is an error and the file is skipped).

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Severity, codes};
use bedrock_addon_core::version::{ENGINE_VERSION, FormatVersion, FormatVersionInput};
use bedrock_addon_core::versioning::{RangeModel, Selection, select_versions};
use bedrock_addon_family_crafting_catalog::codes as crafting_catalog;

use super::common::*;

const V1_21_60: FormatVersion = FormatVersion::new(1, 21, 60);

const V1_26_50: FormatVersion = FormatVersion::new(1, 26, 50);

const PAYLOAD_TEXT: &str =
    "The crafting item catalog needs to have an object minecraft:crafting_items_catalog";

/// A document with the root members `members` (JSON text).
fn root(members: &str) -> String {
    format!("{{{members}}}")
}

const PAYLOAD: &str = r#""minecraft:crafting_items_catalog": {"categories": []}"#;

const OTHER_PAYLOAD: &str = r#""minecraft:crafting_item_catalog": {"categories": []}"#;

/// The findings below error level: the notes of a rejection.
fn notes(d: &Diagnostics) -> Vec<&Diagnostic> {
    d.iter().filter(|f| f.severity < Severity::Error).collect()
}

#[track_caller]
fn missing_version(json: &str) -> Diagnostics {
    let found = rejects(json);
    let error = one_error(&found);
    assert!(
        matches!(error.code.id(), "core/version_not_processable"),
        "{json}: {found:#?}"
    );
    assert_eq!(error.code.to_string(), FORMAT_VERSION_TEXT, "{json}");
    found
}

/// A file given as bytes (not UTF-8).
struct CraftingCatalogBytes(&'static [u8]);

impl CraftingCatalogBytes {
    fn rejected(&self) -> Diagnostics {
        use bedrock_addon_core::document::Content;
        bedrock_addon_family_crafting_catalog::CraftingCatalog::parse(
            &bedrock_addon_core::pack_identity::PackPath::from_static(PATH),
            self.0,
            &bedrock_addon_core::load::LoadContext::detached(),
        )
        .expect_err("rejected")
        .diagnostics
    }
}

#[test]
fn the_two_structs_cover_1_21_60_to_1_26_50_and_1_26_50_to_the_engine() {
    let select = |version, prerelease| {
        select_versions(
            &[V1_21_60, V1_26_50],
            V1_21_60,
            RangeModel::ClosedToEngine,
            None,
            &FormatVersionInput {
                version: Some(version),
                beta_literal: false,
                prerelease,
            },
        )
    };
    assert_eq!(select(V1_21_60, false), Selection::Struct(0));
    assert_eq!(
        select(FormatVersion::new(1, 26, 49), false),
        Selection::Struct(0)
    );
    // A pre-release of 1.26.50 sorts below it.
    assert_eq!(select(V1_26_50, true), Selection::Struct(0));
    assert_eq!(select(V1_26_50, false), Selection::Struct(1));
    assert_eq!(select(ENGINE_VERSION, false), Selection::Struct(1));
    assert_eq!(
        select(FormatVersion::new(1, 21, 59), false),
        Selection::BelowFloor
    );
    assert_eq!(select(V1_21_60, true), Selection::BelowFloor);
    let above = FormatVersion::new(
        ENGINE_VERSION.major,
        ENGINE_VERSION.minor,
        ENGINE_VERSION.patch + 1,
    );
    assert_eq!(select(above, false), Selection::Unsupported);
}

#[test]
fn a_missing_format_version_is_refused_with_vanilla_s_text() {
    let found = rejects(&fixture("missing_format_version.json"));
    assert_eq!(
        listed(&found),
        expected_list("missing_format_version.expected.json")
    );
    assert_eq!(one_error(&found).code.id(), "core/version_not_processable");
}

#[test]
fn a_format_version_that_is_no_version_is_the_missing_version_error() {
    let found = rejects(&fixture("envelope/string_not_a_version.json"));
    let error = one_error(&found);
    assert!(
        matches!(error.code.id(), "core/version_not_processable"),
        "{found:#?}"
    );
    assert_eq!(error.code.to_string(), FORMAT_VERSION_TEXT);
}

#[test]
fn every_unreadable_format_version_is_the_missing_version_error_with_a_note() {
    for version in [
        "true",
        "null",
        "{}",
        "[1, 21]",
        "[1, 21, 60, 0]",
        "[1, -21, 60]",
        r#"["1", "21", "60"]"#,
        r#""""#,
        r#""*""#,
    ] {
        let found = missing_version(&root(&format!(r#""format_version": {version}, {PAYLOAD}"#)));
        // Vanilla's "Malformed format version" goes to the document's own logger only: a note.
        let notes = notes(&found);
        assert_eq!(notes.len(), 1, "{version}: {found:#?}");
        assert!(matches!(
            notes[0].code.id(),
            "core/malformed_format_version"
        ));
        assert_eq!(notes[0].severity, Severity::Info);
    }
}

#[test]
fn a_third_root_member_is_the_missing_version_error_with_the_envelope_text_as_a_note() {
    let found = missing_version(&fixture("envelope/third_root_member.json"));
    let notes = notes(&found);
    assert_eq!(notes.len(), 1, "{found:#?}");
    assert!(matches!(notes[0].code.id(), "core/document_member_count"));
    assert_eq!(notes[0].severity, Severity::Info);
    assert_eq!(
        notes[0].code.to_string(),
        "A Minecraft Document must have exactly two members: \"format_version\" and a payload member"
    );
}

#[test]
fn a_json_syntax_error_is_the_missing_version_error_with_the_reader_s_text_as_a_note() {
    let found = missing_version(r#"{"format_version": "1.21.60", "#);
    let notes = notes(&found);
    assert_eq!(notes.len(), 1, "{found:#?}");
    assert!(notes[0].code.is(&codes::DOCUMENT_JSON));
    assert_eq!(notes[0].severity, Severity::Info);
    assert!(
        notes[0]
            .code
            .to_string()
            .starts_with("Failed to parse the Minecraft Document JSON: ")
    );
}

#[test]
fn a_root_that_is_no_object_or_no_text_is_the_missing_version_error() {
    for json in ["[]", "\"1.21.60\"", "", "null", "  // nothing\n"] {
        missing_version(json);
    }
    let found = CraftingCatalogBytes(b"{\"format_version\": \"1.21.60\", \xff}").rejected();
    let error = one_error(&found);
    assert!(matches!(error.code.id(), "core/version_not_processable"));
    assert_eq!(error.code.to_string(), FORMAT_VERSION_TEXT);
}

#[test]
fn the_version_is_checked_before_the_payload_key() {
    // No version and no payload: vanilla stops at the version.
    missing_version(&root(OTHER_PAYLOAD));
    missing_version(&root(""));
    // No version, and more than one other member.
    missing_version(&root(&format!(r#"{PAYLOAD}, "extra": 1"#)));
}

/// `initAsJson` reads a number as its text: `1` is 1.0.0, a version
/// below 1.21.60 (the floor's text), and `1.26` is 1.26.0, which loads.
#[test]
fn a_number_format_version_is_read_as_its_text() {
    let found = rejects(&root(&format!(r#""format_version": 1, {PAYLOAD}"#)));
    let error = one_error(&found);
    assert!(
        matches!(error.code.id(), "crafting_catalog/below_floor"),
        "{found:#?}"
    );
    assert_eq!(
        error.code.to_string(),
        "The file cannot be processed without a valid format_version"
    );
    let document = loads(&root(&format!(r#""format_version": 1.26, {PAYLOAD}"#)));
    assert_eq!(
        document.version().written,
        Some(bedrock_addon_core::version::FormatVersion::new(1, 26, 0))
    );
}

/// A number is read as its text on the document input: `1.21` is 1.21.0, below 1.21.60, and
/// vanilla's one text says so as the floor error.
#[test]
fn a_number_format_version_below_the_floor_is_the_floor_error() {
    let found = rejects(&fixture("envelope/number_version.json"));
    let error = one_error(&found);
    assert!(
        matches!(error.code.id(), "crafting_catalog/below_floor"),
        "{found:#?}"
    );
    assert_eq!(error.code.to_string(), FORMAT_VERSION_TEXT);
}

#[test]
fn a_format_version_of_three_integers_loads_like_the_string() {
    let document = loads(&fixture("envelope/array_version.json"));
    assert_eq!(document.value(), &all_categories());
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 21, 60))
    );
    assert!(!document.diagnostics().has_errors());
}

#[test]
fn a_version_below_1_21_60_is_refused_with_vanilla_s_text() {
    let found = rejects(&fixture("below_floor.json"));
    assert_eq!(listed(&found), expected_list("below_floor.expected.json"));
    assert!(one_error(&found).is(&crafting_catalog::BELOW_FLOOR));
}

#[test]
fn the_floor_is_exactly_1_21_60() {
    let text = fixture("all_categories.json");
    let below = rejects(&text.replace("1.21.60", "1.21.59"));
    assert!(one_error(&below).is(&crafting_catalog::BELOW_FLOOR));
    assert_eq!(one_error(&below).code.to_string(), FORMAT_VERSION_TEXT);
    loads(&text);
}

#[test]
fn the_floor_is_checked_before_the_shape_and_the_payload_key() {
    for members in [
        format!(r#""format_version": "1.21.50", {OTHER_PAYLOAD}"#),
        // Below its minimum version vanilla does not count the root members.
        format!(r#""format_version": "1.21.50", {PAYLOAD}, "extra": 1"#),
        r#""format_version": "1.21.50""#.to_owned(),
        format!(r#""format_version": [1, 21, 59], {PAYLOAD}"#),
        format!(r#""format_version": "0.0.0", {PAYLOAD}"#),
    ] {
        let found = rejects(&root(&members));
        let error = one_error(&found);
        assert!(
            matches!(error.code.id(), "crafting_catalog/below_floor"),
            "{members}: {found:#?}"
        );
        assert_eq!(error.code.to_string(), FORMAT_VERSION_TEXT, "{members}");
    }
}

#[test]
fn a_payload_under_another_key_is_vanilla_s_missing_object_error() {
    let found = rejects(&fixture("wrong_payload_key.json"));
    assert_eq!(
        listed(&found),
        expected_list("wrong_payload_key.expected.json")
    );
    assert!(one_error(&found).is(&crafting_catalog::NO_CATALOG_PAYLOAD));
}

#[test]
fn the_payload_key_is_checked_before_the_engine_version() {
    for members in [
        format!(r#""format_version": "1.21.60", {OTHER_PAYLOAD}"#),
        format!(r#""format_version": "1.27.0", {OTHER_PAYLOAD}"#),
        r#""format_version": "1.21.60", "Minecraft:Crafting_Items_Catalog": {"categories": []}"#
            .to_owned(),
    ] {
        let found = rejects(&root(&members));
        let error = one_error(&found);
        assert!(
            matches!(error.code.id(), "crafting_catalog/no_catalog_payload"),
            "{members}: {found:#?}"
        );
        assert_eq!(error.code.to_string(), PAYLOAD_TEXT, "{members}");
    }
    // A lone `format_version` at or above the floor has one member, not two: the shape.
    missing_version(&root(r#""format_version": "1.21.60""#));
}

#[test]
fn the_ceiling_is_exactly_the_engine_version() {
    let text = fixture("all_categories.json");
    let engine = bedrock_addon_core::version::ENGINE_VERSION;
    let at = format!("{}.{}.{}", engine.major, engine.minor, engine.patch);
    let above = format!("{}.{}.{}", engine.major, engine.minor, engine.patch + 1);
    loads(&text.replace("1.21.60", &at));
    let found = rejects(&text.replace("1.21.60", &above));
    assert!(one_error(&found).is(&codes::FORMAT_VERSION_ABOVE_ENGINE));
}

#[test]
fn a_version_above_the_engine_is_an_error_naming_it() {
    for text in [
        root(&format!(r#""format_version": "1.27.0", {PAYLOAD}"#)),
        fixture("above_engine.json"),
    ] {
        let found = rejects(&text);
        let error = one_error(&found);
        assert!(
            error
                .code
                .args_of(&codes::FORMAT_VERSION_ABOVE_ENGINE)
                .is_some_and(|args| args[0] == "1.27.0"),
            "{found:#?}"
        );
        assert_eq!(found.iter().count(), 1, "{found:#?}");
    }
}

#[test]
fn a_prerelease_version_is_an_ordinary_version() {
    // 1.21.60-beta.1 sorts below 1.21.60: under the floor.
    let below = rejects(&root(&format!(
        r#""format_version": "1.21.60-beta.1", {PAYLOAD}"#
    )));
    assert!(one_error(&below).is(&crafting_catalog::BELOW_FLOOR));
    let document = loads(&root(&format!(
        r#""format_version": "1.21.70-beta.1", {PAYLOAD}"#
    )));
    assert!(!document.diagnostics().has_errors());
}

/// Where beta documents are allowed, `"beta"` still selects nothing: the catalogue has no beta
/// struct. It is the parser's "no parser available", not a version above the engine.
#[test]
fn the_beta_literal_is_unsupported_where_beta_documents_are_allowed() {
    use bedrock_addon_core::document::Content;
    let mut cx = bedrock_addon_core::load::LoadContext::detached();
    cx.beta_apis = true;
    let text = root(&format!(r#""format_version": "beta", {PAYLOAD}"#));
    let found = bedrock_addon_family_crafting_catalog::CraftingCatalog::parse(
        &bedrock_addon_core::pack_identity::PackPath::from_static(PATH),
        text.as_bytes(),
        &cx,
    )
    .expect_err("rejected")
    .diagnostics;
    let error = one_error(&found);
    assert!(
        matches!(error.code.id(), "core/no_parser_for_version"),
        "{found:#?}"
    );
    assert_eq!(
        error.code.to_string(),
        "unsupported version: no parser available for version beta"
    );
}

#[test]
fn the_beta_literal_has_no_parser_without_the_beta_apis() {
    let found = rejects(&root(&format!(r#""format_version": "beta", {PAYLOAD}"#)));
    let error = one_error(&found);
    assert!(
        error
            .code
            .args_of(&codes::NO_PARSER_FOR_VERSION)
            .is_some_and(|args| args[0] == "beta"),
        "{found:#?}"
    );
    assert_eq!(error.location.json_path.to_string(), "format_version");
}

#[test]
fn a_1_26_50_document_loads_under_the_1_26_50_struct() {
    let text = fixture("all_categories.json").replace("1.21.60", "1.26.50");
    let document = loads(&text);
    assert_eq!(document.value(), &all_categories());
    assert_eq!(
        document.version().written,
        Some(FormatVersion::new(1, 26, 50))
    );
    // The strict 1.26.50 slice: the same members, no finding.
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 26, 50));
    assert!(document.diagnostics().is_empty());
}

#[test]
fn every_vanilla_stamp_below_1_26_50_loads_under_the_1_21_60_struct() {
    for stamp in ["1.21.70", "1.21.110", "1.26.10", "1.26.30", "1.26.40"] {
        let text = fixture("all_categories.json").replace("1.21.60", stamp);
        let document = loads(&text);
        assert_eq!(document.value(), &all_categories(), "{stamp}");
        assert!(document.diagnostics().is_empty(), "{stamp}");
        assert_eq!(document.version().parsed_as, FormatVersion::new(1, 21, 60));
    }
}

#[test]
fn below_1_26_50_an_unknown_member_is_a_warning_and_the_file_loads() {
    for version in ["1.21.60", "1.26.40", "1.26.49", "1.26.50-beta.1"] {
        let document = loads(&with_unknown_members(version));
        let expected: Vec<(Severity, String)> = unknown_paths()
            .into_iter()
            .map(|path| (Severity::Warning, path))
            .collect();
        assert_eq!(unrecognized(document.diagnostics()), expected, "{version}");
        let told = document
            .diagnostics()
            .iter()
            .filter(|f| f.severity > Severity::Info)
            .count();
        assert_eq!(told, expected.len(), "{version}: only the unknown members");
    }
}

#[test]
fn at_1_26_50_and_above_an_unknown_member_is_an_error_and_the_file_is_skipped() {
    let engine = ENGINE_VERSION.to_string();
    for version in ["1.26.50", "1.26.51", engine.as_str()] {
        let d = rejects(&with_unknown_members(version));
        let expected: Vec<(Severity, String)> = unknown_paths()
            .into_iter()
            .map(|path| (Severity::Error, path))
            .collect();
        assert_eq!(unrecognized(&d), expected, "{version}");
        assert_eq!(
            errors(&d).len(),
            expected.len(),
            "{version}: only the unknown members: {d:#?}"
        );
    }
}
