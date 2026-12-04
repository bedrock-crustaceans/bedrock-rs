//! The findings a stack reports about `texts/`: lang files of codes no pack lists, a `Texts`
//! folder, locale overlays that are never active or shadow a file, and pack keywords the
//! manifest does not use or no file defines.

use bedrock_addon::diagnostic::{Kind, Severity};
use bedrock_addon::pack::{Pack, PackStack, Resource};

use super::common::*;
use super::keywords::keyword_pack;

// ---- lang files and folders no pack lists ----------------------------------------------------

#[test]
fn a_lang_file_of_an_unlisted_code_is_reported() {
    // The game says nothing; we report the file that is never loaded.
    let stack = case("new_language");
    assert_eq!(
        language_findings(&stack, "core/ignored_file", Severity::Info),
        [(Some(0), "texts/yy_YY.lang".to_owned(), String::new())]
    );
    assert_eq!(stack.languages().diagnostics().count(), 1);
}

#[test]
fn the_stack_report_lists_what_the_loaded_collections_found() {
    let stack = case("new_language");
    // the report holds what the collections loaded so far found
    stack.languages();
    let report = stack.report();
    assert!(
        report
            .iter()
            .any(|d| d.is(&bedrock_addon::diagnostic::codes::IGNORED_FILE)),
        "the report lacks the finding"
    );
}

#[test]
fn a_stack_without_languages_json_reports_its_lang_files_as_never_loaded() {
    let stack = resource_stack(vec![pack_with(
        1,
        "resources",
        &[("texts/en_US.lang", "a=1\n")],
    )]);
    assert_eq!(
        language_findings(&stack, "core/ignored_file", Severity::Info),
        [(Some(0), "texts/en_US.lang".to_owned(), String::new())]
    );
}

#[test]
fn a_texts_folder_with_a_capital_t_is_reported_once_per_pack() {
    // The game reads `Texts/` only on the single-pack path; the stack loader never does.
    let stack = case("texts_capital");
    assert_eq!(
        language_findings(&stack, "core/ignored_file", Severity::Info),
        [(Some(0), "Texts".to_owned(), String::new())]
    );
}

#[test]
fn a_texts_folder_with_two_files_is_reported_once() {
    let two_files = resource_stack(vec![pack_with(
        1,
        "resources",
        &[
            ("Texts/en_US.lang", "a=1\n"),
            ("Texts/languages.json", "[\"en_US\"]"),
        ],
    )]);
    assert_eq!(
        language_findings(&two_files, "core/ignored_file", Severity::Info).len(),
        1
    );
}

#[test]
fn a_languages_json_in_a_texts_folder_with_a_capital_t_is_not_read() {
    let two_files = resource_stack(vec![pack_with(
        1,
        "resources",
        &[
            ("Texts/en_US.lang", "a=1\n"),
            ("Texts/languages.json", "[\"en_US\"]"),
        ],
    )]);
    assert!(codes(&two_files).is_empty());
}

#[test]
fn the_findings_of_a_languages_file_come_with_its_pack_and_path() {
    let stack = resource_stack(vec![base_pack(r#"["en_US", 5, "english"]"#, &[])]);
    assert_eq!(
        language_findings(&stack, "core/invalid_type", Severity::Info),
        [(Some(0), "texts/languages.json".to_owned(), "1".to_owned())]
    );
    assert_eq!(
        language_findings(&stack, "core/invalid_value", Severity::Info),
        [(Some(0), "texts/languages.json".to_owned(), "2".to_owned())]
    );
}

#[test]
fn a_lang_files_findings_come_with_its_pack_and_path() {
    let stack = resource_stack(vec![
        pack_with(2, "resources", &[("texts/en_US.lang", "broken\na=1\n")]),
        base_pack(r#"["en_US"]"#, &[("texts/en_US.lang", "a = 0\n")]),
    ]);
    let english = stack.translations(&lang_of("en_US")).unwrap();
    let found: Vec<_> = english.diagnostics().map(place).collect();
    // in walk order: the lowest pack first
    assert_eq!(
        found,
        [
            (Some(1), "texts/en_US.lang".to_owned(), "a ".to_owned()),
            (Some(0), "texts/en_US.lang".to_owned(), "broken".to_owned()),
        ]
    );
    assert_eq!(english.get("a"), Some("1"));
    assert_eq!(english.get("a "), Some(" 0"));
}

// ---- locale overlays -------------------------------------------------------------------------

/// The findings of `languages()` with `code`'s name at info, as `(path, pack index)`.
fn infos(stack: &PackStack<Resource>, code: &str) -> Vec<(String, Option<usize>)> {
    stack
        .languages()
        .diagnostics()
        .filter(|d| d.code.id() == code && d.severity == Severity::Info)
        .map(|d| {
            (
                d.location.path.as_ref().map_or_default(ToString::to_string),
                d.location
                    .pack
                    .as_ref()
                    .and_then(bedrock_addon::pack::PackRef::index),
            )
        })
        .collect()
}

/// A stack of one pack listing `en_US` and `ja_JP`, with these other files.
fn overlay_stack(files: &[&str]) -> PackStack<Resource> {
    let mut all = vec![("texts/languages.json", r#"["en_US", "ja_JP"]"#)];
    all.extend(files.iter().map(|path| (*path, "x")));
    resource_stack(vec![pack_with(1, "resources", &all)])
}

#[test]
fn an_overlay_file_that_is_no_font_sheet_is_reported_as_shadowing() {
    // The game overlays any file silently; we report the ones that are no font sheet.
    let stack = resource_stack(fixture_packs("overlay/any_path", "resources"));
    assert_eq!(
        infos(&stack, "core/shadowed_definition"),
        [("texts/ja_JP/textures/blocks/stone.png".to_owned(), Some(0))]
    );
    assert!(
        stack
            .languages()
            .diagnostics()
            .all(|d| { d.is(&bedrock_addon::diagnostic::codes::SHADOWED_DEFINITION) })
    );
    assert_eq!(stack.languages().diagnostics().count(), 1);
}

#[test]
fn the_font_sheets_of_an_overlay_are_what_it_is_for() {
    let stack = overlay_stack(&[
        "texts/ja_JP/font/glyph_30.png",
        "texts/ja_JP/font/sub/glyph_31.png",
        "font/glyph_30.png",
    ]);
    assert_eq!(stack.languages().diagnostics().count(), 0);
}

#[test]
fn only_the_folder_named_font_is_exempt() {
    let stack = overlay_stack(&[
        "texts/ja_JP/fonts/glyph_30.png",
        "texts/ja_JP/font.png",
        "texts/ja_JP/texts/en_US.lang",
    ]);
    let found: Vec<String> = infos(&stack, "core/shadowed_definition")
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    assert_eq!(
        found,
        [
            "texts/ja_JP/font.png",
            "texts/ja_JP/fonts/glyph_30.png",
            "texts/ja_JP/texts/en_US.lang",
        ]
    );
}

#[test]
fn an_overlay_folder_of_an_unlisted_code_is_reported_once() {
    // The game says nothing; the overlay can never be active, so we report the folder.
    let stack = overlay_stack(&[
        "texts/xx_XX/font/glyph_30.png",
        "texts/xx_XX/textures/a.png",
        "texts/zz_ZZ/a.json",
    ]);
    assert_eq!(
        infos(&stack, "core/ignored_file"),
        [
            ("texts/xx_XX".to_owned(), Some(0)),
            ("texts/zz_ZZ".to_owned(), Some(0)),
        ]
    );
    assert_eq!(stack.languages().diagnostics().count(), 2);
}

#[test]
fn an_overlay_folder_that_can_never_be_active_shadows_nothing() {
    let stack = overlay_stack(&[
        "texts/xx_XX/font/glyph_30.png",
        "texts/xx_XX/textures/a.png",
        "texts/zz_ZZ/a.json",
    ]);
    assert!(
        !stack
            .languages()
            .diagnostics()
            .any(|d| d.code.kind() == Kind::Shadowed && d.severity == Severity::Info)
    );
}

#[test]
fn each_pack_with_an_overlay_folder_of_an_unlisted_code_is_reported() {
    let stack = resource_stack(vec![
        pack_with(2, "resources", &[("texts/xx_XX/a.json", "x")]),
        pack_with(
            1,
            "resources",
            &[
                ("texts/languages.json", r#"["en_US"]"#),
                ("texts/xx_XX/a.json", "x"),
            ],
        ),
    ]);
    assert_eq!(
        infos(&stack, "core/ignored_file"),
        [
            ("texts/xx_XX".to_owned(), Some(1)),
            ("texts/xx_XX".to_owned(), Some(0)),
        ]
    );
}

#[test]
fn a_file_directly_in_texts_is_no_overlay() {
    let stack = overlay_stack(&["texts/readme.txt", "texts/en_US.txt"]);
    assert_eq!(stack.languages().diagnostics().count(), 0);
}

// ---- pack keywords the loader can judge -------------------------------------------------------

#[test]
fn a_name_keyword_no_listed_lang_file_defines_is_reported() {
    // The game shows the literal keyword; we report the name that cannot resolve.
    let missing_key = resource_stack(vec![keyword_pack(
        1,
        &[
            ("texts/languages.json", r#"["en_US"]"#),
            ("texts/en_US.lang", "other=x\n"),
        ],
    )]);
    assert_eq!(
        language_findings(&missing_key, "core/unresolved_lang_key", Severity::Info),
        [(
            Some(0),
            "manifest.json".to_owned(),
            "header/name".to_owned()
        )]
    );
}

#[test]
fn a_name_keyword_in_a_pack_without_languages_is_reported() {
    let no_languages = resource_stack(vec![keyword_pack(1, &[])]);
    assert_eq!(
        language_findings(&no_languages, "core/unresolved_lang_key", Severity::Info).len(),
        1
    );
}

#[test]
fn a_name_keyword_a_listed_lang_file_defines_is_not_reported() {
    let stack = resource_stack(vec![keyword_pack(
        1,
        &[
            ("texts/languages.json", r#"["en_US", "de_DE"]"#),
            ("texts/de_DE.lang", "pack.name=Mein Paket\n"),
        ],
    )]);
    assert!(language_findings(&stack, "core/unresolved_lang_key", Severity::Info).is_empty());
}

#[test]
fn a_plain_pack_name_is_no_keyword_and_is_not_reported() {
    let plain = resource_stack(vec![base_pack(r#"["en_US"]"#, &[])]);
    assert_eq!(plain.languages().diagnostics().count(), 0);
}

#[test]
fn a_keyword_in_a_lang_file_the_pack_does_not_list_is_reported() {
    // The game says nothing: the pack's keywords are read only for the codes it lists itself.
    let stack = resource_stack(vec![
        keyword_pack(
            2,
            &[
                ("texts/languages.json", r#"["en_US"]"#),
                ("texts/en_US.lang", "pack.name=My Pack\n"),
                (
                    "texts/de_DE.lang",
                    "pack.name=Mein Paket\npack.description=Meins\n",
                ),
            ],
        ),
        base_pack(r#"["en_US", "de_DE"]"#, &[]),
    ]);
    assert_eq!(
        language_findings(&stack, "core/ignored_member", Severity::Info),
        [
            (
                Some(0),
                "texts/de_DE.lang".to_owned(),
                "pack.name".to_owned()
            ),
            (
                Some(0),
                "texts/de_DE.lang".to_owned(),
                "pack.description".to_owned()
            ),
        ]
    );
}

/// A resource pack with this header `name` and `description` member (`None`: no member), with
/// these text files.
fn described_pack(n: u128, name: &str, description: Option<&str>, files: &[(&str, &str)]) -> Pack {
    let uuid = uuid::Uuid::from_u128(n);
    let module = uuid::Uuid::from_u128(n ^ (0xabcd_u128 << 64));
    let description = description.map_or_default(|text| format!(r#""description": "{text}", "#));
    let manifest = format!(
        r#"{{"format_version": 2, "header": {{"name": "{name}", {description}"uuid": "{uuid}", "version": [1, 0, 0], "min_engine_version": [1, 21, 0]}}, "modules": [{{"type": "resources", "uuid": "{module}", "version": [1, 0, 0]}}]}}"#
    );
    let mut all = vec![("manifest.json".to_owned(), manifest.into_bytes())];
    all.extend(
        files
            .iter()
            .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec())),
    );
    pack_of(n, "resources", all)
}

const LISTS_ENGLISH: (&str, &str) = ("texts/languages.json", r#"["en_US"]"#);

#[test]
fn a_keyword_neither_header_field_uses_is_reported() {
    // The game says nothing; the loader sees the header description.
    let both = "pack.name=Unused\npack.description=Unused too\n";
    for description in [Some("About this pack"), Some(""), None] {
        let stack = resource_stack(vec![described_pack(
            1,
            "My Pack",
            description,
            &[LISTS_ENGLISH, ("texts/en_US.lang", both)],
        )]);
        assert_eq!(
            language_findings(&stack, "core/ignored_member", Severity::Info),
            [
                (
                    Some(0),
                    "texts/en_US.lang".to_owned(),
                    "pack.name".to_owned()
                ),
                (
                    Some(0),
                    "texts/en_US.lang".to_owned(),
                    "pack.description".to_owned()
                ),
            ],
            "{description:?}"
        );
        assert_eq!(stack.languages().diagnostics().count(), 2);
    }
}

#[test]
fn only_the_keyword_no_header_field_names_is_reported_as_unused() {
    let stack = resource_stack(vec![described_pack(
        1,
        "My Pack",
        Some("pack.description"),
        &[
            LISTS_ENGLISH,
            (
                "texts/en_US.lang",
                "pack.name=Unused\npack.description=Mine\n",
            ),
        ],
    )]);
    assert_eq!(
        language_findings(&stack, "core/ignored_member", Severity::Info),
        [(
            Some(0),
            "texts/en_US.lang".to_owned(),
            "pack.name".to_owned()
        )]
    );
    assert_eq!(stack.languages().diagnostics().count(), 1);
}

#[test]
fn keywords_both_header_fields_use_are_not_reported() {
    let both = resource_stack(vec![described_pack(
        1,
        "pack.name",
        Some("pack.description"),
        &[
            LISTS_ENGLISH,
            (
                "texts/en_US.lang",
                "pack.name=My Pack\npack.description=Mine\n",
            ),
        ],
    )]);
    assert_eq!(both.languages().diagnostics().count(), 0);
}

#[test]
fn a_description_keyword_no_listed_lang_file_defines_is_reported() {
    // The game shows the literal keyword; we report the description that cannot resolve.
    let stack = resource_stack(vec![described_pack(
        1,
        "pack.name",
        Some("pack.description"),
        &[LISTS_ENGLISH, ("texts/en_US.lang", "pack.name=My Pack\n")],
    )]);
    assert_eq!(
        language_findings(&stack, "core/unresolved_lang_key", Severity::Info),
        [(
            Some(0),
            "manifest.json".to_owned(),
            "header/description".to_owned()
        )]
    );
    assert_eq!(stack.languages().diagnostics().count(), 1);
}

#[test]
fn a_description_that_is_no_keyword_or_is_missing_needs_no_definition() {
    for description in [Some("About this pack"), None] {
        let plain = resource_stack(vec![described_pack(
            1,
            "pack.name",
            description,
            &[LISTS_ENGLISH, ("texts/en_US.lang", "pack.name=My Pack\n")],
        )]);
        assert_eq!(
            plain.languages().diagnostics().count(),
            0,
            "{description:?}"
        );
    }
}

#[test]
fn a_keyword_another_pack_defines_does_not_resolve_this_packs_name() {
    let stack = resource_stack(vec![
        keyword_pack(2, &[("texts/languages.json", r#"["en_US"]"#)]),
        keyword_pack(
            1,
            &[
                ("texts/languages.json", r#"["en_US"]"#),
                ("texts/en_US.lang", "pack.name=The Other Pack\n"),
            ],
        ),
    ]);
    // reported for the top pack only: the lower pack's own file resolves the lower pack's name
    assert_eq!(
        language_findings(&stack, "core/unresolved_lang_key", Severity::Info),
        [(
            Some(0),
            "manifest.json".to_owned(),
            "header/name".to_owned()
        )]
    );
}
