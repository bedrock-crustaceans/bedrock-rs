//! Reading `texts/languages.json`: the codes it lists, the elements that are no code, and
//! input that is no JSON at all.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity, codes as core_codes};

use super::common::*;

#[test]
fn the_vanilla_shape_reads_as_its_codes_in_order() {
    let document = languages("vanilla_shape");
    assert_eq!(codes(&document), ["en_US", "en_GB", "de_DE"]);
    assert!(document.diagnostics().is_empty());
    assert!(document.names.entries.is_empty());
}

#[test]
fn a_parsed_list_knows_its_path_and_was_never_written() {
    let document = languages("vanilla_shape");
    assert_eq!(document.origin().path.as_str(), "texts/languages.json");
    assert!(document.version().written.is_none());
}

#[test]
fn an_object_root_gives_its_member_values_in_key_order() {
    // The game iterates the object's values in key order and says nothing; we also say that
    // the root is no array.
    let document = languages("object_root");
    assert_eq!(codes(&document), ["en_US", "xx_YY"]);
    let finding = only(document.diagnostics());
    assert!(finding.is(&core_codes::INVALID_TYPE));
    assert_eq!(finding.severity, Severity::Info);
    assert_eq!(at(finding), "");
}

#[test]
fn a_scalar_root_gives_no_codes() {
    let document = languages("scalar_root");
    assert!(document.codes.is_empty());
    let finding = only(document.diagnostics());
    assert!(finding.is(&core_codes::INVALID_TYPE));
    assert_eq!(finding.severity, Severity::Info);
}

#[test]
fn a_number_element_is_skipped_with_a_finding() {
    // The game reads it with `asString("")` and appends the code `""`; we skip it.
    let document = languages("number_element");
    assert!(document.codes.is_empty());
    let finding = only(document.diagnostics());
    assert!(finding.is(&core_codes::INVALID_TYPE));
    assert_eq!(finding.severity, Severity::Info);
    assert_eq!(at(finding), "0");
}

#[test]
fn a_bool_element_is_skipped_with_a_finding() {
    // The game reads it with `asString("")` and appends the code `"true"`; we skip it.
    let document = languages("bool_element");
    assert!(document.codes.is_empty());
    let finding = only(document.diagnostics());
    assert!(finding.is(&core_codes::INVALID_TYPE));
    assert_eq!(finding.severity, Severity::Info);
}

#[test]
fn every_element_that_is_no_string_is_skipped_and_the_strings_are_kept() {
    let document =
        languages_bytes(br#"["en_US", null, 1.5, false, ["de_DE"], {"a": "fr_FR"}, "ja_JP"]"#)
            .unwrap();
    assert_eq!(codes(&document), ["en_US", "ja_JP"]);
    let found: Vec<String> = document.diagnostics().iter().map(at).collect();
    assert_eq!(found, ["1", "2", "3", "4", "5"]);
    assert!(
        document
            .diagnostics()
            .iter()
            .all(|d| d.is(&core_codes::INVALID_TYPE) && d.severity == Severity::Info)
    );
}

#[test]
fn a_code_listed_twice_counts_once() {
    let document = languages_bytes(br#"["en_US", "de_DE", "en_US"]"#).unwrap();
    assert_eq!(codes(&document), ["en_US", "de_DE"]);
    assert!(document.diagnostics().is_empty());
}

#[test]
fn codes_are_compared_byte_for_byte() {
    let cased = languages_bytes(br#"["en_US", "en_us"]"#).unwrap();
    assert_eq!(codes(&cased), ["en_US", "en_us"]);
}

#[test]
fn a_code_of_another_form_is_accepted_with_a_finding() {
    // The game accepts every string as a code without a check; we accept it too and say that
    // it does not look like a login code.
    let document = languages_bytes(br#"["en_US", "english", "zz_ZZ", ""]"#).unwrap();
    assert_eq!(codes(&document), ["en_US", "english", "zz_ZZ", ""]);
    let found: Vec<&Diagnostic> = document.diagnostics().iter().collect();
    assert_eq!(found.len(), 2, "{found:#?}");
    for finding in &found {
        assert!(finding.is(&core_codes::INVALID_VALUE));
        assert_eq!(finding.severity, Severity::Info);
    }
    assert_eq!(at(found[0]), "1");
    assert_eq!(at(found[1]), "3");
}

#[test]
fn a_login_code_is_two_lower_case_letters_an_underscore_and_two_upper_case_letters() {
    for code in ["en_US", "aa_AA", "zz_ZZ"] {
        assert!(lang_of(code).is_valid_code(), "{code}");
    }
    for code in [
        "",
        "en",
        "en_U",
        "en_USA",
        "en-US",
        "enUS_",
        "En_US",
        "eN_US",
        "en_uS",
        "en_Us",
        "e1_US",
        "en_U1",
        "`n_US",
        "{n_US",
        "en_@S",
        "en_[S",
        "en US",
        "\u{e9}_US",
    ] {
        assert!(!lang_of(code).is_valid_code(), "{code:?}");
    }
}

#[test]
fn a_file_that_does_not_parse_is_rejected_with_a_syntax_finding() {
    for bytes in [&b"[\"en_US\""[..], b"", b"not json", b"\xFF\xFE"] {
        let rejected = languages_bytes(bytes).expect_err("no JSON");
        let finding = only(&rejected.diagnostics);
        assert!(finding.is(&core_codes::SYNTAX));
        assert_eq!(finding.severity, Severity::Info);
    }
}

#[test]
fn comments_a_bom_and_trailing_commas_are_read() {
    let document =
        languages_bytes(b"\xEF\xBB\xBF// the languages\n[\"en_US\", /* and */ \"de_DE\",]")
            .unwrap();
    assert_eq!(codes(&document), ["en_US", "de_DE"]);
}
