//! The pack keywords `pack.name` and `pack.description` on a stack: a pack's header text is
//! looked up in the pack's own `.lang` files, in the language asked for and then the base.

use bedrock_addon::pack::{Behavior, Pack, PackStack, Resource, Side};

use super::common::*;

/// What the one pack of `stack` shows for its header name and description in `en_US`.
fn shown<S: Side>(stack: &PackStack<S>, pack: &Pack) -> (String, String) {
    let english = lang_of("en_US");
    let tables: Vec<_> = stack
        .translations(&english)
        .map(|table| (&english, table.value()))
        .into_iter()
        .collect();
    let id = stack.packs().next().unwrap().id().clone();
    let header = &pack.manifest().header;
    (
        stack
            .pack_keyword_value(&header.name, &id, &tables)
            .to_owned(),
        stack
            .pack_keyword_value(
                header.description.as_deref().unwrap_or_default(),
                &id,
                &tables,
            )
            .to_owned(),
    )
}

#[test]
fn a_pack_name_is_localised_by_the_packs_own_lang_file() {
    let pack = fixture_packs("stack/pack_name", "resources").remove(1);
    assert_eq!(pack.manifest().header.name, "pack.name");
    let stack = resource_stack(vec![pack.clone()]);
    assert_eq!(
        shown(&stack, &pack),
        ("My Pack".to_owned(), "Mine".to_owned())
    );
}

#[test]
fn the_keywords_never_reach_the_languages_own_keys() {
    let pack = fixture_packs("stack/pack_name", "resources").remove(1);
    let stack = resource_stack(vec![pack]);
    let english = stack.translations(&lang_of("en_US")).unwrap();
    assert_eq!(english.get("pack.name"), None);
    assert_eq!(english.get("pack.description"), None);
    assert_eq!(
        english.get("0f1e2d3c-4b5a-4978-8695-a4b3c2d1e0011.2.3pack.name"),
        Some("My Pack")
    );
    assert_eq!(english.strings.len(), 2);
}

#[test]
fn a_pack_that_defines_its_keywords_has_no_findings() {
    let pack = fixture_packs("stack/pack_name", "resources").remove(1);
    let stack = resource_stack(vec![pack]);
    assert_eq!(stack.languages().diagnostics().count(), 0);
}

#[test]
fn a_pack_name_without_languages_json_shows_the_literal_keyword() {
    let pack = fixture_packs("stack/pack_name", "resources").remove(0);
    let stack = resource_stack(vec![pack.clone()]);
    assert_eq!(
        shown(&stack, &pack),
        ("pack.name".to_owned(), "pack.description".to_owned())
    );
    assert!(stack.translations(&lang_of("en_US")).is_none());
}

#[test]
fn a_pack_name_is_localised_in_a_behavior_pack_too() {
    let pack = fixture_packs("stack/pack_name_bp", "data").remove(0);
    let stack: PackStack<Behavior> = behavior_stack(vec![pack.clone()]);
    assert_eq!(
        shown(&stack, &pack),
        ("My Pack".to_owned(), "Mine".to_owned())
    );
}

/// A resource pack whose header name is `pack.name`, with these text files.
pub fn keyword_pack(n: u128, files: &[(&str, &str)]) -> Pack {
    let mut all = vec![(
        "manifest.json".to_owned(),
        manifest(n, "resources", "pack.name").into_bytes(),
    )];
    all.extend(
        files
            .iter()
            .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec())),
    );
    pack_of(n, "resources", all)
}

/// What the top pack of `stack` shows for `text` when the language is `current`.
fn keyword(stack: &PackStack<Resource>, text: &str, current: &str) -> String {
    let languages = stack.languages();
    let current = lang_of(current);
    let base = languages
        .base()
        .cloned()
        .unwrap_or_else(|| lang_of("en_US"));
    let tables: Vec<_> = [&current, &base]
        .into_iter()
        .filter_map(|code| Some((code, stack.translations(code)?.value())))
        .collect();
    let id = stack.packs().next().unwrap().id().clone();
    stack.pack_keyword_value(text, &id, &tables).to_owned()
}

/// A pack that lists three languages, defines the name in two of them and not in `fr_FR`.
fn pack_defining_the_name_in_two_languages() -> PackStack<Resource> {
    resource_stack(vec![keyword_pack(
        2,
        &[
            ("texts/languages.json", r#"["en_US", "de_DE", "fr_FR"]"#),
            ("texts/en_US.lang", "pack.name=My Pack\n"),
            ("texts/de_DE.lang", "pack.name=Mein Paket\n"),
            ("texts/fr_FR.lang", "other=x\n"),
        ],
    )])
}

#[test]
fn a_keyword_is_shown_in_the_current_language() {
    let stack = pack_defining_the_name_in_two_languages();
    assert_eq!(keyword(&stack, "pack.name", "de_DE"), "Mein Paket");
}

#[test]
fn a_keyword_falls_back_from_the_current_language_to_the_base() {
    let stack = pack_defining_the_name_in_two_languages();
    assert_eq!(keyword(&stack, "pack.name", "fr_FR"), "My Pack");
}

#[test]
fn a_keyword_no_table_has_is_shown_as_the_keyword_itself() {
    let stack = pack_defining_the_name_in_two_languages();
    assert_eq!(
        keyword(&stack, "pack.description", "de_DE"),
        "pack.description"
    );
}

#[test]
fn a_text_that_is_no_keyword_is_shown_as_it_is() {
    let stack = pack_defining_the_name_in_two_languages();
    assert_eq!(keyword(&stack, "Plain Name", "de_DE"), "Plain Name");
    assert_eq!(keyword(&stack, "Pack.Name", "de_DE"), "Pack.Name");
}

#[test]
fn a_keyword_is_read_only_in_the_languages_the_pack_lists_itself() {
    // the pack ships `de_DE.lang` but lists only `en_US`; `de_DE` is listed by the pack below
    let stack = resource_stack(vec![
        keyword_pack(
            2,
            &[
                ("texts/languages.json", r#"["en_US"]"#),
                ("texts/en_US.lang", "pack.name=My Pack\n"),
                ("texts/de_DE.lang", "pack.name=Mein Paket\n"),
            ],
        ),
        base_pack(r#"["en_US", "de_DE"]"#, &[]),
    ]);
    assert_eq!(keyword(&stack, "pack.name", "de_DE"), "My Pack");
}

/// Two packs listing `en_US`; only the lower one defines `pack.name`.
fn only_the_lower_pack_defines_the_name() -> PackStack<Resource> {
    resource_stack(vec![
        keyword_pack(2, &[("texts/languages.json", r#"["en_US"]"#)]),
        keyword_pack(
            1,
            &[
                ("texts/languages.json", r#"["en_US"]"#),
                ("texts/en_US.lang", "pack.name=The Other Pack\n"),
            ],
        ),
    ])
}

#[test]
fn a_keyword_is_the_packs_own_never_another_packs() {
    let stack = only_the_lower_pack_defines_the_name();
    assert_eq!(keyword(&stack, "pack.name", "en_US"), "pack.name");
}

#[test]
fn the_keywords_of_every_pack_are_in_the_table_each_under_its_own_prefix() {
    let stack = only_the_lower_pack_defines_the_name();
    let english = stack.translations(&lang_of("en_US")).unwrap();
    assert_eq!(english.strings.len(), 1);
    let lower = stack.packs().nth(1).unwrap();
    assert_eq!(
        english.pack_keyword(lower.id(), "pack.name"),
        Some("The Other Pack")
    );
}

#[test]
fn a_text_that_is_no_keyword_is_never_looked_up() {
    use bedrock_addon::families::lang::{Translations, pack_key_prefix};

    let stack = resource_stack(vec![keyword_pack(
        2,
        &[("texts/languages.json", r#"["en_US"]"#)],
    )]);
    let id = stack.packs().next().unwrap().id().clone();
    // a table built by hand that holds the pack's prefix in front of an ordinary text
    let mut table = Translations::new();
    let prefix = pack_key_prefix(&id);
    table
        .strings
        .insert(format!("{prefix}Plain Name"), "looked up".to_owned());
    table
        .strings
        .insert(format!("{prefix}pack.name"), "My Pack".to_owned());
    let english = lang_of("en_US");
    let tables = [(&english, &table)];
    assert_eq!(
        stack.pack_keyword_value("Plain Name", &id, &tables),
        "Plain Name"
    );
    assert_eq!(
        stack.pack_keyword_value("pack.name", &id, &tables),
        "My Pack"
    );
}

/// The same pack identity twice on one stack: the keys share their prefix, and the copy that
/// is merged first (the lower one) keeps the key.
fn the_same_pack_twice() -> PackStack<Resource> {
    let same_pack = |name: &str| {
        keyword_pack(
            7,
            &[
                ("texts/languages.json", r#"["en_US"]"#),
                ("texts/en_US.lang", name),
            ],
        )
    };
    resource_stack(vec![
        same_pack("pack.name=Second\na=top\n"),
        same_pack("pack.name=First\na=bottom\n"),
    ])
}

#[test]
fn the_first_definition_of_a_pack_keyword_is_kept() {
    let stack = the_same_pack_twice();
    let english = stack.translations(&lang_of("en_US")).unwrap();
    let id = stack.packs().next().unwrap().id().clone();
    assert_eq!(english.pack_keyword(&id, "pack.name"), Some("First"));
    let keyword = english
        .strings
        .keys()
        .find(|key| key.ends_with("pack.name"))
        .unwrap();
    assert_eq!(english.origin(keyword).unwrap().pack.index(), Some(1));
}

#[test]
fn an_ordinary_key_of_the_same_pack_twice_is_the_top_packs() {
    let stack = the_same_pack_twice();
    let english = stack.translations(&lang_of("en_US")).unwrap();
    assert_eq!(english.get("a"), Some("top"));
}
