//! Writing `texts/languages.json` back.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_family_lang::languages::Languages;

use super::common::*;

const VANILLA_WRITTEN: &str = "[\n  \"en_US\",\n  \"en_GB\",\n  \"de_DE\"\n]\n";

#[test]
fn the_codes_are_written_as_an_array() {
    assert_eq!(
        languages("vanilla_shape").to_json().unwrap(),
        VANILLA_WRITTEN
    );
}

#[test]
fn the_written_codes_read_back_to_the_same_list() {
    let document = languages("vanilla_shape");
    let written = document.to_json().unwrap();
    let again = languages_bytes(written.as_bytes()).unwrap();
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn a_list_is_placed_at_texts_languages_json() {
    assert_eq!(
        languages("vanilla_shape").default_path().as_str(),
        "texts/languages.json"
    );
}

#[test]
fn an_empty_list_is_written_as_an_empty_array() {
    assert_eq!(Languages::default().to_json().unwrap(), "[]\n");
}
