//! Writing `texts/language_names.json` back.

use bedrock_addon_core::document::Placed;

use super::common::*;

#[test]
fn the_pairs_are_written_as_an_array_of_arrays() {
    let written = names("vanilla_shape").to_json().unwrap();
    assert!(
        written.starts_with("[\n  [\n    \"en_US\",\n    \"English (United States)\"\n  ],"),
        "{written}"
    );
}

#[test]
fn the_written_pairs_read_back_to_the_same_names() {
    let document = names("vanilla_shape");
    let written = document.to_json().unwrap();
    let again = names_bytes(written.as_bytes()).unwrap();
    assert_eq!(again.value(), document.value());
    assert_eq!(again.to_json().unwrap(), written);
}

#[test]
fn names_are_placed_at_texts_language_names_json() {
    assert_eq!(
        names("vanilla_shape").default_path().as_str(),
        "texts/language_names.json"
    );
}
