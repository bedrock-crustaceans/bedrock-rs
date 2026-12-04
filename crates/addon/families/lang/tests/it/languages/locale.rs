//! The locale fallback over the codes a list names: the exact code, then the code with the
//! same prefix, then the base language.

use bedrock_addon_family_lang::Language;
use bedrock_addon_family_lang::languages::{LanguageNames, Languages};

use super::common::*;

fn listed(codes: &[&str]) -> Languages {
    Languages {
        codes: codes.iter().map(|code| lang_of(code)).collect(),
        names: LanguageNames::default(),
    }
}

#[test]
fn an_unlisted_locale_takes_the_first_code_with_its_prefix() {
    let languages = listed(&["en_US", "fr_FR", "fr_CA"]);
    assert_eq!(
        languages.locale_for("fr_BE").map(Language::as_str),
        Some("fr_FR")
    );
}

#[test]
fn a_locale_with_no_listed_prefix_takes_the_base_language() {
    let languages = listed(&["en_US", "fr_FR", "fr_CA"]);
    assert_eq!(
        languages.locale_for("xx_ZZ").map(Language::as_str),
        Some("en_US")
    );
}

#[test]
fn the_exact_code_wins_over_an_earlier_code_with_the_same_prefix() {
    let languages = listed(&["en_US", "fr_FR", "fr_CA"]);
    assert_eq!(
        languages.locale_for("fr_CA").map(Language::as_str),
        Some("fr_CA")
    );
}

#[test]
fn without_an_underscore_the_whole_request_is_the_prefix() {
    let languages = listed(&["en_US", "fr_FR", "fr_CA"]);
    assert_eq!(
        languages.locale_for("fr").map(Language::as_str),
        Some("fr_FR")
    );
}

#[test]
fn the_base_language_is_the_first_code() {
    let languages = listed(&["en_US", "fr_FR", "fr_CA"]);
    assert_eq!(languages.base(), Some(&lang_of("en_US")));
}

#[test]
fn a_language_list_contains_the_codes_it_lists_only() {
    let languages = listed(&["en_US", "fr_FR", "fr_CA"]);
    assert!(languages.contains(&lang_of("fr_CA")));
    assert!(!languages.contains(&lang_of("fr_BE")));
}

#[test]
fn the_prefix_is_searched_anywhere_in_a_code() {
    let languages = listed(&["en_US", "de_DE"]);
    let pick = |requested: &str| languages.locale_for(requested).map(Language::as_str);
    // `find`, not a prefix match: `DE` is found in `de_DE`
    assert_eq!(pick("DE_xx"), Some("de_DE"));
    assert_eq!(pick("US"), Some("en_US"));
    // an empty prefix is found in the first code
    assert_eq!(pick("_DE"), Some("en_US"));
    assert_eq!(pick(""), Some("en_US"));
}

#[test]
fn an_empty_list_has_no_base_and_no_locale() {
    let languages = Languages::default();
    assert_eq!(languages.base(), None);
    assert_eq!(languages.locale_for("en_US"), None);
    assert!(!languages.contains(&lang_of("en_US")));
}
