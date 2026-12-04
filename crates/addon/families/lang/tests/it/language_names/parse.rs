//! Reading `texts/language_names.json`: the `[code, name]` pairs, the entries that are no
//! pair, and input that is no JSON at all.

use bedrock_addon_core::diagnostic::{
    Code, Diagnostic, Diagnostics, Severity, codes as core_codes,
};
use bedrock_addon_family_lang::codes::{
    NAME_ENTRY_SHAPE_INVALID_TYPE, NAME_ENTRY_SHAPE_INVALID_VALUE,
};

use super::common::*;

/// The game's assert text for a name entry of the wrong shape.
const NAME_ENTRY: &str =
    "Languange name entries should be an array with 2 elements, a code and a name";

#[test]
fn the_vanilla_shape_reads_as_its_pairs_in_order() {
    let document = names("vanilla_shape");
    assert_eq!(
        pairs(&document),
        [
            ("en_US", "English (United States)"),
            ("en_GB", "English (United Kingdom)"),
            ("de_DE", "Deutsch (Deutschland)"),
        ]
    );
    assert!(document.diagnostics().is_empty());
}

#[test]
fn a_name_is_looked_up_by_its_code() {
    let document = names("vanilla_shape");
    assert_eq!(
        document.get(&lang_of("de_DE")),
        Some("Deutsch (Deutschland)")
    );
    assert_eq!(document.get(&lang_of("fr_FR")), None);
}

/// The one finding about a name entry of `diagnostics`: its code and path.
fn name_entry_warning(diagnostics: &Diagnostics) -> (&Code, String) {
    let finding = only(diagnostics);
    assert_eq!(finding.severity, Severity::Info);
    (&finding.code, at(finding))
}

#[test]
fn a_third_element_of_an_entry_is_ignored_and_reported() {
    // The game asserts and uses the first two elements; we do the same and report the entry.
    let document = names("three_elements");
    assert_eq!(pairs(&document), [("en_US", "English")]);
    let (code, path) = name_entry_warning(document.diagnostics());
    assert_eq!(path, "0");
    assert!(code.is(&NAME_ENTRY_SHAPE_INVALID_VALUE), "{code:?}");
}

#[test]
fn the_finding_for_a_wrong_entry_shape_has_the_games_assert_text() {
    let document = names("three_elements");
    let (code, _) = name_entry_warning(document.diagnostics());
    assert_eq!(code.to_string(), NAME_ENTRY);
}

#[test]
fn an_entry_that_is_no_array_is_skipped_and_reported() {
    let document = names_bytes(br#"["en_US", ["de_DE", "Deutsch"], {"a": 1}]"#).unwrap();
    assert_eq!(pairs(&document), [("de_DE", "Deutsch")]);
    let found: Vec<&Diagnostic> = document.diagnostics().iter().collect();
    assert_eq!(found.len(), 2, "{found:#?}");
    assert_eq!(at(found[0]), "0");
    assert_eq!(at(found[1]), "2");
    for finding in found {
        assert_eq!(finding.severity, Severity::Info);
        assert!(
            finding.code.is(&NAME_ENTRY_SHAPE_INVALID_TYPE),
            "{:?}",
            finding.code
        );
    }
}

#[test]
fn a_short_entry_reads_its_missing_elements_as_empty() {
    let one = names_bytes(br#"[["en_US"]]"#).unwrap();
    assert_eq!(pairs(&one), [("en_US", "")]);
    assert!(
        name_entry_warning(one.diagnostics())
            .0
            .is(&NAME_ENTRY_SHAPE_INVALID_VALUE)
    );
    let none = names_bytes(br"[[]]").unwrap();
    assert_eq!(pairs(&none), [("", "")]);
    assert!(
        name_entry_warning(none.diagnostics())
            .0
            .is(&NAME_ENTRY_SHAPE_INVALID_VALUE)
    );
}

#[test]
fn the_elements_of_a_pair_are_read_as_the_game_reads_any_value_as_a_string() {
    // `asString("")`: a boolean is `true` / `false`, every other non-string is empty
    let document =
        names_bytes(br#"[[true, false], ["de_DE", 5], [null, "x"], [["a"], {"b": 1}]]"#).unwrap();
    assert_eq!(
        pairs(&document),
        [("true", "false"), ("de_DE", ""), ("", "x"), ("", "")]
    );
}

#[test]
fn each_element_of_a_pair_that_is_no_string_is_reported_at_the_element() {
    let document =
        names_bytes(br#"[[true, false], ["de_DE", 5], [null, "x"], [["a"], {"b": 1}]]"#).unwrap();
    let told: Vec<String> = document
        .diagnostics()
        .iter()
        .filter(|f| f.is(&core_codes::INVALID_TYPE) && f.severity == Severity::Info)
        .map(at)
        .collect();
    assert_eq!(told, ["0/0", "0/1", "1/1", "2/0", "3/0", "3/1"]);
    assert_eq!(document.diagnostics().len(), told.len());
}

#[test]
fn a_pair_of_two_strings_is_not_reported() {
    let document =
        names_bytes(br#"[["en_US", 7], [true, "Deutsch"], ["fr_FR", "Francais"]]"#).unwrap();
    let told: Vec<(&str, Severity, String)> = document
        .diagnostics()
        .iter()
        .map(|f| (f.code.id(), f.severity, at(f)))
        .collect();
    assert_eq!(
        told,
        [
            ("core/invalid_type", Severity::Info, "0/1".to_owned()),
            ("core/invalid_type", Severity::Info, "1/0".to_owned())
        ]
    );
    assert_eq!(
        pairs(&document),
        [("en_US", ""), ("true", "Deutsch"), ("fr_FR", "Francais")]
    );
}

#[test]
fn an_object_root_is_read_as_the_game_iterates_it() {
    let object = names_bytes(br#"{"b": ["xx_YY", "Second"], "a": ["en_US", "First"]}"#).unwrap();
    assert_eq!(pairs(&object), [("en_US", "First"), ("xx_YY", "Second")]);
    let finding = only(object.diagnostics());
    assert!(finding.is(&core_codes::INVALID_TYPE));
    assert_eq!(finding.severity, Severity::Info);
}

#[test]
fn a_scalar_root_gives_no_names_and_one_finding() {
    let scalar = names_bytes(b"5").unwrap();
    assert!(scalar.entries.is_empty());
    assert_eq!(scalar.diagnostics().len(), 1);
}

#[test]
fn a_file_that_does_not_parse_is_rejected() {
    for bytes in [&b"[[\"en_US\""[..], b"", b"not json", b"\xFF\xFE"] {
        assert!(names_bytes(bytes).is_err(), "{:?}", bytes.escape_ascii());
    }
}
