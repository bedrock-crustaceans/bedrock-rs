//! The localisation keys the crafting catalogue names
//! (`src/pack/link/content/crafting_catalog_text.rs`).

// With the text families off the rule is not compiled: the module holds the one test of that,
// and the helpers of the others are unused.
#![cfg_attr(
    not(all(feature = "lang", feature = "languages")),
    allow(dead_code, unused_imports)
)]

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::pack::LinkOptions;

use super::common::catalog::*;
use super::common::{NO_LINTS, said_of};

const LANGUAGES: (&str, &str) = ("texts/languages.json", r#"["en_US"]"#);

#[cfg(all(feature = "lang", feature = "languages"))]
#[test]
fn a_group_name_a_lang_file_defines_resolves_in_any_case() {
    let files = [(FILE, &*catalog(r#"{"name": "Demo:Gems"}"#, ""))];
    // Keys compare without case.
    let lang = ("texts/en_US.lang", "demo:gems=Gems\n");
    let found = link(&files, &[LANGUAGES, lang], LinkOptions::default());
    assert_eq!(told(&found), []);
}

/// A group of the `minecraft` namespace is the game's: not looked up.
#[cfg(all(feature = "lang", feature = "languages"))]
#[test]
fn a_group_name_of_the_minecraft_namespace_is_not_looked_up() {
    let files = [(
        FILE,
        &*catalog(r#"{"name": "minecraft:itemGroup.name.no_such"}"#, ""),
    )];
    let found = link(&files, &[], LinkOptions::default());
    assert_eq!(told(&found), []);
}

#[cfg(all(feature = "lang", feature = "languages"))]
#[test]
fn a_group_name_no_lang_file_defines_is_an_information_at_the_name() {
    let files = [(FILE, &*catalog(r#"{"name": "demo:gems"}"#, ""))];
    let found = link(&files, &[], LinkOptions::default());
    assert_eq!(
        told(&found),
        [(
            "core/unresolved_lang_key",
            Severity::Info,
            format!("{GROUP}/group_identifier/name"),
            "demo:gems".to_owned()
        )]
    );
    let finding = found.iter().next().unwrap();
    assert_eq!(said_of(finding).4, "lang key");
    assert_eq!(
        finding
            .location
            .pack
            .as_ref()
            .map(bedrock_addon::pack::PackRef::name),
        Some("bp 1")
    );
}

#[cfg(all(feature = "lang", feature = "languages"))]
#[test]
fn a_group_name_no_lang_file_defines_is_a_lint_left_out_without_the_lints() {
    let files = [(FILE, &*catalog(r#"{"name": "demo:gems"}"#, ""))];
    assert_eq!(told(&link(&files, &[], NO_LINTS)), []);
}

#[cfg(not(all(feature = "lang", feature = "languages")))]
#[test]
fn without_the_text_families_no_group_name_is_told() {
    let files = [(FILE, &*catalog(r#"{"name": "demo:gems"}"#, ""))];
    assert_eq!(told(&link(&files, &[], LinkOptions::default())), []);
}
