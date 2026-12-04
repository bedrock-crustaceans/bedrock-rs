//! Names of the same code from several packs or entries: a name replaces a name, an empty name
//! never clears one, and `get` answers with the rule for a file that names a code twice.

use bedrock_addon_family_lang::languages::{LanguageNames, Languages};

use super::common::*;

#[test]
fn an_empty_name_never_clears_a_name() {
    // the higher pack's empty name keeps the lower pack's `English`
    let bottom = names("empty_name_bottom");
    let top = names("empty_name_top");
    let mut merged = LanguageNames::default();
    merged.append(&bottom);
    merged.append(&top);
    assert_eq!(merged.get(&lang_of("en_US")), Some("English"));
    assert_eq!(pairs(&merged), [("en_US", "English")]);
}

#[test]
fn a_name_replaces_a_name_and_an_empty_name_only_makes_the_code_known() {
    let mut names = LanguageNames::default();
    names.set(lang_of("en_US"), "");
    assert_eq!(names.get(&lang_of("en_US")), Some(""));
    names.set(lang_of("en_US"), "English (US)");
    names.set(lang_of("de_DE"), "Deutsch");
    names.set(lang_of("en_US"), "English (United States)");
    names.set(lang_of("de_DE"), "");
    assert_eq!(
        pairs(&names),
        [("en_US", "English (United States)"), ("de_DE", "Deutsch")]
    );
    assert_eq!(names.get(&lang_of("fr_FR")), None);
}

#[test]
fn get_answers_the_last_name_of_a_code_a_file_names_twice() {
    let document =
        names_bytes(br#"[["en_US", "First"], ["en_US", ""], ["en_US", "Last"], ["en_US", ""]]"#)
            .unwrap();
    assert_eq!(document.entries.len(), 4);
    assert_eq!(document.get(&lang_of("en_US")), Some("Last"));
}

#[test]
fn of_several_names_the_last_one_wins_wherever_the_empty_ones_stand() {
    let several =
        names_bytes(br#"[["en_US", "First"], ["en_US", "Second"], ["en_US", "Third"]]"#).unwrap();
    assert_eq!(several.get(&lang_of("en_US")), Some("Third"));
    let trailing_empty = names_bytes(br#"[["en_US", "Only"], ["en_US", ""]]"#).unwrap();
    assert_eq!(trailing_empty.get(&lang_of("en_US")), Some("Only"));
}

#[test]
fn a_language_list_shows_the_name_of_a_code() {
    let mut languages = Languages {
        codes: vec![lang_of("en_US"), lang_of("de_DE")],
        names: LanguageNames::default(),
    };
    languages.names.set(lang_of("en_US"), "English");
    assert_eq!(languages.name(&lang_of("en_US")), Some("English"));
    assert_eq!(languages.name(&lang_of("de_DE")), None);
}
