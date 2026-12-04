//! `languages()` and `translations(&language)` on a stack: which codes it lists, which pack's
//! copy wins, how the files of the packs merge, and which files a load asks for.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::pack::{PackStack, StackSet};

use super::common::*;

#[test]
fn the_top_pack_wins_each_key() {
    let stack = case("top_wins");
    let english = stack.translations(&lang_of("en_US")).expect("listed");
    assert_eq!(english.get("a"), Some("2"));
    assert_eq!(english.get("b"), Some("1"));
}

#[test]
fn the_pack_that_won_a_key_is_its_origin() {
    let stack = case("top_wins");
    let english = stack.translations(&lang_of("en_US")).expect("listed");
    // the top pack is index 0
    assert_eq!(
        english.origin(&"a".to_owned()).unwrap().pack.index(),
        Some(0)
    );
    assert_eq!(
        english.origin(&"b".to_owned()).unwrap().pack.index(),
        Some(1)
    );
    assert_eq!(english.origin(&"c".to_owned()), None);
}

#[test]
fn a_table_has_one_layer_per_pack_top_first_with_what_its_own_file_gave() {
    let stack = case("top_wins");
    let english = stack.translations(&lang_of("en_US")).expect("listed");
    let layers = english.layers();
    assert_eq!(layers.len(), 2);
    assert_eq!(layers[0].origin().pack.index(), Some(0));
    assert_eq!(layers[0].origin().path.as_str(), "texts/en_US.lang");
    assert_eq!(layers[0].get("a"), Some("2"));
    assert_eq!(layers[0].get("b"), None);
    assert_eq!(layers[1].get("a"), Some("1"));
}

#[test]
fn a_clean_stack_has_no_findings_on_its_translations() {
    let stack = case("top_wins");
    let english = stack.translations(&lang_of("en_US")).expect("listed");
    assert_eq!(english.diagnostics().count(), 0);
}

#[test]
fn a_language_starts_from_the_base_table_only_when_asked() {
    let stack = case("base_fallback");
    assert_eq!(stack.languages().base(), Some(&lang_of("en_US")));
    let english = stack.translations(&lang_of("en_US")).unwrap();
    let german = stack.translations(&lang_of("de_DE")).unwrap();
    // the stack's table of a language holds its own files only
    assert_eq!(german.get("a"), None);
    let shown = german.with_base(english);
    assert_eq!(shown.get("a"), Some("1"));
    assert_eq!(shown.get("b"), Some("zwei"));
}

#[test]
fn a_new_language_is_appended_after_the_lower_codes() {
    let stack = case("new_language");
    assert_eq!(codes(&stack), ["en_US", "xx_XX"]);
}

#[test]
fn the_pack_that_listed_a_code_first_is_its_origin() {
    let stack = case("new_language");
    let languages = stack.languages();
    assert_eq!(
        languages.origin(&lang_of("en_US")).unwrap().pack.index(),
        Some(1)
    );
    assert_eq!(
        languages.origin(&lang_of("xx_XX")).unwrap().pack.index(),
        Some(0)
    );
}

#[test]
fn a_new_language_falls_back_to_the_lower_packs_keys() {
    let stack = case("new_language");
    let english = stack.translations(&lang_of("en_US")).unwrap();
    let custom = stack.translations(&lang_of("xx_XX")).unwrap();
    assert_eq!(custom.get("a"), Some("x"));
    assert_eq!(custom.with_base(english).get("b"), Some("1"));
}

#[test]
fn a_lang_file_of_an_unlisted_code_is_never_loaded() {
    // `yy_YY.lang` is in no `languages.json`
    let stack = case("new_language");
    assert!(stack.translations(&lang_of("yy_YY")).is_none());
}

#[test]
fn a_texts_folder_with_a_capital_t_is_not_read_by_the_stack_loader() {
    let stack = case("texts_capital");
    let english = stack.translations(&lang_of("en_US")).unwrap();
    assert_eq!(english.get("a"), Some("1"));
    assert_eq!(english.layers().len(), 1);
}

#[test]
fn the_locale_fallback_goes_through_the_stack() {
    let stack = case("locale_fallback");
    let languages = stack.languages();
    assert_eq!(languages.locale_for("fr_BE"), Some(&lang_of("fr_FR")));
    assert_eq!(languages.locale_for("xx_ZZ"), Some(&lang_of("en_US")));
}

#[test]
fn the_codes_are_the_union_in_first_seen_order_lowest_pack_first() {
    let stack = three_packs_listing_codes();
    assert_eq!(codes(&stack), ["en_US", "de_DE", "fr_FR", "zz_ZZ"]);
}

#[test]
fn a_pack_cannot_move_the_base_language() {
    let stack = three_packs_listing_codes();
    assert_eq!(stack.languages().base(), Some(&lang_of("en_US")));
}

#[test]
fn the_languages_have_one_layer_per_file_top_first() {
    let stack = three_packs_listing_codes();
    let layers = stack.languages().layers();
    assert_eq!(layers.len(), 3);
    assert_eq!(layers[0].origin().pack.index(), Some(0));
    assert_eq!(layers[0].codes.len(), 3);
    assert_eq!(layers[2].origin().pack.index(), Some(2));
}

/// Three resource packs, the lowest the base pack, each listing some codes.
fn three_packs_listing_codes() -> PackStack<bedrock_addon::pack::Resource> {
    resource_stack(vec![
        pack_with(
            3,
            "resources",
            &[("texts/languages.json", r#"["zz_ZZ", "en_US", "de_DE"]"#)],
        ),
        pack_with(
            2,
            "resources",
            &[("texts/languages.json", r#"["de_DE", "fr_FR"]"#)],
        ),
        base_pack(r#"["en_US", "de_DE"]"#, &[]),
    ])
}

#[test]
fn an_empty_name_in_a_higher_pack_keeps_the_lower_packs_name() {
    let top = String::from_utf8(fixture("language_names/empty_name_top.json")).unwrap();
    let bottom = String::from_utf8(fixture("language_names/empty_name_bottom.json")).unwrap();
    let stack = resource_stack(vec![
        pack_with(2, "resources", &[("texts/language_names.json", &top)]),
        pack_with(
            1,
            "resources",
            &[
                ("texts/languages.json", r#"["en_US"]"#),
                ("texts/language_names.json", &bottom),
            ],
        ),
    ]);
    assert_eq!(stack.languages().name(&lang_of("en_US")), Some("English"));
    assert_eq!(stack.languages().layers().len(), 3);
}

#[test]
fn the_highest_packs_name_wins() {
    let stack = resource_stack(vec![
        pack_with(
            2,
            "resources",
            &[(
                "texts/language_names.json",
                r#"[["en_US", "English (United States)"]]"#,
            )],
        ),
        pack_with(
            1,
            "resources",
            &[
                ("texts/languages.json", r#"["en_US"]"#),
                (
                    "texts/language_names.json",
                    r#"[["en_US", "English (US)"], ["de_DE", "Deutsch"]]"#,
                ),
            ],
        ),
    ]);
    let languages = stack.languages();
    assert_eq!(
        languages.name(&lang_of("en_US")),
        Some("English (United States)")
    );
    assert_eq!(languages.name(&lang_of("de_DE")), Some("Deutsch"));
    assert_eq!(languages.names.entries.len(), 2);
}

#[test]
fn the_layers_of_one_pack_are_its_later_file_first() {
    let stack = resource_stack(vec![
        pack_with(
            2,
            "resources",
            &[
                ("texts/languages.json", r#"["de_DE"]"#),
                ("texts/language_names.json", r#"[["de_DE", "Deutsch"]]"#),
            ],
        ),
        pack_with(
            1,
            "resources",
            &[
                ("texts/languages.json", r#"["en_US"]"#),
                ("texts/language_names.json", r#"[["en_US", "English"]]"#),
            ],
        ),
    ]);
    let places: Vec<(Option<usize>, &str)> = stack
        .languages()
        .layers()
        .iter()
        .map(|layer| (layer.origin().pack.index(), layer.origin().path.as_str()))
        .collect();
    // top pack first; within a pack the file the walk reaches later comes first
    assert_eq!(
        places,
        [
            (Some(0), "texts/languages.json"),
            (Some(0), "texts/language_names.json"),
            (Some(1), "texts/languages.json"),
            (Some(1), "texts/language_names.json"),
        ]
    );
}

#[test]
fn a_copy_that_does_not_parse_is_skipped_and_the_other_packs_copies_count() {
    // The game skips it silently; here the copy's syntax error is reported.
    let stack = resource_stack(vec![
        pack_with(
            2,
            "resources",
            &[
                ("texts/languages.json", r#"["xx_XX""#),
                ("texts/language_names.json", "nope"),
            ],
        ),
        base_pack(r#"["en_US"]"#, &[]),
    ]);
    assert_eq!(codes(&stack), ["en_US"]);
    assert_eq!(stack.languages().layers().len(), 1);
    let errors = language_findings(&stack, "core/syntax", Severity::Info);
    assert_eq!(
        errors,
        [
            (
                Some(0),
                "texts/language_names.json".to_owned(),
                String::new()
            ),
            (Some(0), "texts/languages.json".to_owned(), String::new()),
        ]
    );
}

#[test]
fn a_stack_without_languages_json_lists_nothing_and_has_no_translations() {
    let stack = resource_stack(vec![pack_with(
        1,
        "resources",
        &[("texts/en_US.lang", "a=1\n")],
    )]);
    assert!(codes(&stack).is_empty());
    assert!(stack.translations(&lang_of("en_US")).is_none());
}

#[test]
fn only_lang_files_directly_in_texts_are_a_languages_files() {
    let stack = resource_stack(vec![base_pack(
        r#"["en_US"]"#,
        &[
            ("texts/en_US.lang", "a=1\n"),
            ("texts/en_US.txt", "a=2\n"),
            ("texts/en_US.LANG", "a=3\n"),
            ("texts/en_US/en_US.lang", "a=4\n"),
            ("texts/en_US.lang.bak", "a=5\n"),
        ],
    )]);
    let english = stack.translations(&lang_of("en_US")).unwrap();
    assert_eq!(english.get("a"), Some("1"));
    assert_eq!(english.layers().len(), 1);
}

#[test]
fn a_tilde_in_any_packs_file_sets_the_merged_flag() {
    let stack = resource_stack(vec![
        pack_with(2, "resources", &[("texts/en_US.lang", "b=plain\n")]),
        base_pack(r#"["en_US"]"#, &[("texts/en_US.lang", "a=x~LINEBREAK~y\n")]),
    ]);
    let english = stack.translations(&lang_of("en_US")).unwrap();
    assert!(english.may_contain_identifier);
}

#[test]
fn without_a_tilde_in_any_file_the_merged_flag_is_not_set() {
    let plain = resource_stack(vec![base_pack(
        r#"["en_US"]"#,
        &[("texts/en_US.lang", "a=x\n")],
    )]);
    assert!(
        !plain
            .translations(&lang_of("en_US"))
            .unwrap()
            .may_contain_identifier
    );
}

#[test]
fn a_listed_language_without_a_file_is_an_empty_table() {
    let stack = resource_stack(vec![base_pack(
        r#"["en_US", "de_DE"]"#,
        &[("texts/en_US.lang", "a=1\n")],
    )]);
    let german = stack.translations(&lang_of("de_DE")).expect("listed");
    assert!(german.strings.is_empty());
    assert!(german.layers().is_empty());
}

/// The behaviour and the resource stack of the `new_language` case.
fn new_language_set() -> StackSet {
    let packs = |kind: &str| fixture_packs("stack/new_language", kind);
    StackSet {
        behavior: behavior_stack(packs("data")),
        resource: resource_stack(packs("resources")),
    }
}

#[test]
fn a_full_load_reports_the_unlisted_lang_file_on_both_stacks() {
    let set = new_language_set();
    let report = set.load_all();
    let ignored = report
        .iter()
        .filter(|d| d.is(&bedrock_addon::diagnostic::codes::IGNORED_FILE))
        .count();
    assert_eq!(ignored, 2);
    assert!(!report.has_errors());
}

#[test]
fn a_full_load_answers_what_the_lazy_accessors_answer() {
    let set = new_language_set();
    set.load_all();
    let lazy = case("new_language");
    for code in ["en_US", "xx_XX"] {
        let loaded = set.resource.translations(&lang_of(code)).expect("listed");
        let on_demand = lazy.translations(&lang_of(code)).expect("listed");
        assert_eq!(loaded.value(), on_demand.value(), "{code}");
        assert_eq!(loaded.layers().len(), on_demand.layers().len(), "{code}");
        let behavior = set.behavior.translations(&lang_of(code)).expect("listed");
        assert_eq!(behavior.value(), on_demand.value(), "{code}");
    }
    assert_eq!(set.resource.languages().value(), lazy.languages().value());
}

#[test]
fn a_full_load_still_answers_listed_codes_only() {
    // a full load parses `yy_YY.lang` too, and the accessor still answers listed codes only
    let set = new_language_set();
    set.load_all();
    assert!(set.resource.translations(&lang_of("yy_YY")).is_none());
}

/// The files of a pack whose `texts/` holds the two lists, a `.lang` file and files a stack
/// load must not read.
const FILES_BELOW_TEXTS: &[(&str, &[u8])] = &[
    ("texts/languages.json", br#"["en_US"]"#),
    ("texts/en_US.lang", b"a=b\n"),
    ("texts/en_US/font/glyph_E0.png", b"\x89PNG"),
    ("texts/en_US/other.json", b"{}"),
    ("texts/zz_ZZ/x.png", b"\x89PNG"),
    ("texts/notes.txt", b"a note"),
    ("Texts/readme.txt", b"a note"),
];

// `languages()` reads the two lists and the `.lang` files; every other file below `texts/` and
// `Texts/` is looked at by its path alone, from the pack's file list, so a stack load never
// asks for a glyph sheet or a stray file.
#[test]
fn a_stack_load_of_the_languages_asks_for_the_lists_and_the_lang_files_only() {
    use bedrock_addon::load::Collection;

    use crate::lang_languages::responder::Order;

    for order in Order::ALL {
        let (_, mut asked) = crate::lang_languages::requests::stack_load(
            "resources",
            &[FILES_BELOW_TEXTS],
            &[Collection::Languages],
            order,
        );
        asked.sort();
        assert_eq!(
            asked,
            ["p0/texts/en_US.lang", "p0/texts/languages.json"],
            "{order:?}"
        );
    }
}

#[test]
fn the_files_a_stack_load_does_not_ask_for_are_still_reported_from_their_paths() {
    use bedrock_addon::load::Collection;

    use crate::lang_languages::responder::Order;

    for order in Order::ALL {
        let (set, _) = crate::lang_languages::requests::stack_load(
            "resources",
            &[FILES_BELOW_TEXTS],
            &[Collection::Languages],
            order,
        );
        let found: Vec<(&str, &str)> = set
            .resource
            .languages()
            .diagnostics()
            .map(|f| {
                let path = f.location.path.as_ref().map_or("", |path| path.as_str());
                (f.code.id(), path)
            })
            .collect();
        assert!(
            found.contains(&("core/shadowed_definition", "texts/en_US/other.json")),
            "{order:?}: {found:?}"
        );
        assert!(
            found.contains(&("core/ignored_file", "texts/zz_ZZ")),
            "{order:?}: {found:?}"
        );
        assert!(
            found.iter().any(|(_, path)| path.starts_with("Texts")),
            "{order:?}: {found:?}"
        );
        assert!(
            !found.iter().any(|(_, path)| path.contains("glyph_E0")),
            "{order:?}: {found:?}"
        );
    }
}
