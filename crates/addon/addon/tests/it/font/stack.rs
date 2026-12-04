//! The fonts of a resource stack: which pack supplies each font file, the glyph sheets and MSDF
//! pages a stack holds, the highest font list and emoticon list read whole, and a stack of a few
//! hundred of everything.

use std::collections::BTreeMap;

use bedrock_addon::diagnostic::{Diagnostic, DiagnosticDetail, Severity};
use bedrock_addon::families::font::{FontFormat, FontMetadata, SMOOTH_PREFIX};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::{PackStack, Resource};

use super::common::{codes, located, pack_number, stack_of, stack_with};

/// The paths a `FontFileMissing` lists as tried, each as its own element; none when the
/// detail is of another shape.
fn tried_paths(finding: &Diagnostic) -> Vec<String> {
    match finding.detail.as_deref() {
        Some(DiagnosticDetail::TriedPaths {
            kind: "font file",
            paths,
        }) => paths.clone(),
        _ => Vec::new(),
    }
}

/// The findings about font files as `(code, severity, pack, path)`.
fn file_findings(
    stack: &PackStack<Resource>,
    count: usize,
) -> Vec<(&'static str, Severity, usize, String)> {
    stack
        .fonts()
        .diagnostics()
        .map(|d: &Diagnostic| {
            (
                d.code.id(),
                d.severity,
                pack_number(d, count).unwrap(),
                d.location.path.as_ref().unwrap().to_string(),
            )
        })
        .collect()
}

/// A `ttf` font named `T` whose file is `font/t`.
const TTF: &str = r#"{ "font_format": "ttf", "font_name": "T", "font_file": "font/t" }"#;

/// A font list of `fonts`.
fn font_list(fonts: &str) -> String {
    format!(r#"{{ "version": 1, "fonts": [{fonts}] }}"#)
}

/// One pack of files named `glyph_…`: pages of either case, of three digits, without an
/// extension, of an image type the game does not look up, in a sub-folder, for a language.
fn glyph_files() -> PackStack<Resource> {
    stack_of(&[&[
        ("font/glyph_4E.png", ""),
        ("font/glyph_4e.png", ""),
        ("font/glyph_100.png", ""),
        ("font/glyph_0A", ""),
        ("font/glyph_G0.tga", ""),
        ("font/default8.png", ""),
        ("font/sub/glyph_zz.png", ""),
        ("texts/ja_JP/font/glyph_3.png", ""),
        ("texts/ja_JP/other/glyph_3.png", ""),
    ]])
}

#[test]
fn a_glyph_file_that_names_no_page_is_ignored() {
    let stack = glyph_files();
    assert_eq!(
        file_findings(&stack, 1),
        [
            (
                "core/ignored_file",
                Severity::Info,
                0,
                "font/glyph_100.png".to_owned()
            ),
            (
                "core/ignored_file",
                Severity::Info,
                0,
                "font/glyph_4e.png".to_owned()
            ),
            (
                "core/ignored_file",
                Severity::Info,
                0,
                "font/glyph_G0.tga".to_owned()
            ),
            (
                "core/ignored_file",
                Severity::Info,
                0,
                "texts/ja_JP/font/glyph_3.png".to_owned()
            ),
        ]
    );
}

#[test]
fn a_glyph_sheet_is_found_by_its_page_with_or_without_an_extension() {
    let stack = glyph_files();
    let fonts = stack.fonts();
    assert_eq!(
        fonts
            .glyph_sheet("font/glyph_", 0x4E, None)
            .unwrap()
            .path
            .as_str(),
        "font/glyph_4E.png"
    );
    assert_eq!(
        fonts
            .glyph_sheet("font/glyph_", 0x0A, None)
            .unwrap()
            .path
            .as_str(),
        "font/glyph_0A"
    );
    assert!(fonts.glyph_sheet("font/glyph_", 0x4F, None).is_none());
}

#[test]
fn a_language_s_sheet_stands_before_the_pack_s_own() {
    let stack = stack_of(&[&[
        ("font/glyph_30.png", ""),
        ("texts/ja_JP/font/glyph_30.png", ""),
    ]]);
    let fonts = stack.fonts();
    let sheet = |language| {
        fonts
            .glyph_sheet("font/glyph_", 0x30, language)
            .unwrap()
            .path
            .as_str()
    };
    assert_eq!(sheet(Some("ja_JP")), "texts/ja_JP/font/glyph_30.png");
    assert_eq!(sheet(Some("en_US")), "font/glyph_30.png");
    assert_eq!(sheet(None), "font/glyph_30.png");
    assert_eq!(codes(fonts.diagnostics()), []);
}

#[test]
fn a_higher_pack_s_own_sheet_stands_before_a_lower_pack_s_language_sheet() {
    let low: &[(&str, &str)] = &[
        ("texts/ja_JP/font/glyph_30.png", ""),
        ("font/glyph_30.png", ""),
    ];
    let own: &[(&str, &str)] = &[("font/glyph_30.tga", "")];
    let both: &[(&str, &str)] = &[("texts/ja_JP/font/glyph_30.png", "")];
    let stack = stack_of(&[low, own]);
    let sheet = stack
        .fonts()
        .glyph_sheet("font/glyph_", 0x30, Some("ja_JP"))
        .unwrap();
    assert_eq!(
        (sheet.pack.index(), sheet.path.as_str()),
        (Some(0), "font/glyph_30.tga")
    );
    // Three packs: the top one has only the language's sheet.
    let stack = stack_of(&[low, own, both]);
    let fonts = stack.fonts();
    let sheet = fonts
        .glyph_sheet("font/glyph_", 0x30, Some("ja_JP"))
        .unwrap();
    assert_eq!(
        (sheet.pack.index(), sheet.path.as_str()),
        (Some(0), "texts/ja_JP/font/glyph_30.png")
    );
    let sheet = fonts.glyph_sheet("font/glyph_", 0x30, None).unwrap();
    assert_eq!(
        (sheet.pack.index(), sheet.path.as_str()),
        (Some(1), "font/glyph_30.tga")
    );
}

/// An `msdf` font `Mine` whose pages are `font/myfont/page_XX`: pages `00` and `41`, each
/// with its metrics, and the font's remapping table.
fn msdf_font_of_its_own() -> PackStack<Resource> {
    let list = font_list(
        r#"{ "font_format": "msdf", "font_name": "Mine", "font_file": "font/myfont/page_" }"#,
    );
    stack_of(&[&[
        ("font/font_metadata.json", &list),
        ("font/myfont/page_00.png", ""),
        ("font/myfont/page_00.fontdata", ""),
        ("font/myfont/page_41.png", ""),
        ("font/myfont/page_41.fontdata", ""),
        ("font/myfont/remapping.dat", ""),
    ]])
}

/// The client draws only page `00` of an MSDF font with a page prefix of its own.
#[test]
fn only_page_zero_of_an_msdf_font_with_its_own_prefix_is_drawn() {
    let stack = msdf_font_of_its_own();
    assert_eq!(
        file_findings(&stack, 1),
        [(
            "core/ignored_file",
            Severity::Info,
            0,
            "font/myfont/page_41.png".to_owned()
        )],
        "only U+0000 to U+00FF of such a font are drawn"
    );
}

#[test]
fn an_msdf_font_s_pages_are_found_by_its_own_prefix() {
    let stack = msdf_font_of_its_own();
    let fonts = stack.fonts();
    assert_eq!(
        fonts.metadata.font("Mine").unwrap().format(),
        Some(FontFormat::Msdf)
    );
    let pages: Vec<u8> = fonts
        .msdf_pages("font/myfont/page_")
        .iter()
        .map(|page| page.page)
        .collect();
    assert_eq!(pages, [0x00, 0x41]);
}

#[test]
fn an_msdf_font_s_remapping_table_is_a_font_file_of_the_stack() {
    let stack = msdf_font_of_its_own();
    assert!(stack.fonts().file("font/myfont/remapping.dat").is_some());
}

#[test]
fn an_msdf_prefix_outside_font_is_found() {
    let list = font_list(
        r#"{ "font_format": "msdf", "font_name": "Mine", "font_file": "glyphs/sub/p" }, { "font_format": "msdf", "font_name": "Two", "font_file": "glyphs/q" }, { "font_format": "msdf", "font_name": "Root", "font_file": "r_" }"#,
    );
    let stack = stack_of(&[&[
        ("font/font_metadata.json", &list),
        ("glyphs/sub/p01.png", ""),
        ("glyphs/q02.fontdata", ""),
        ("r_03.png", ""),
    ]]);
    let fonts = stack.fonts();
    assert_eq!(fonts.msdf_pages("glyphs/sub/p").len(), 1);
    assert_eq!(fonts.msdf_pages("glyphs/q").len(), 1);
    assert_eq!(
        fonts.msdf_pages("r_").len(),
        0,
        "a prefix without a directory is not searched"
    );
    assert_eq!(
        file_findings(&stack, 1),
        [
            (
                "font/msdf_info_missing",
                Severity::Info,
                0,
                "glyphs/sub/p01.png".to_owned()
            ),
            (
                "core/ignored_file",
                Severity::Info,
                0,
                "glyphs/sub/p01.png".to_owned()
            ),
            (
                "core/ignored_file",
                Severity::Info,
                0,
                "glyphs/q02.fontdata".to_owned()
            ),
        ]
    );
}

/// Two packs: the higher has the atlas of smooth page `41` and no metrics.
fn atlas_without_metrics() -> PackStack<Resource> {
    stack_of(&[&[("other.txt", "")], &[("font/smooth/smooth_41.png", "")]])
}

#[test]
fn an_msdf_page_without_metrics_is_reported_at_its_atlas() {
    let stack = atlas_without_metrics();
    assert_eq!(
        file_findings(&stack, 2),
        [(
            "font/msdf_info_missing",
            Severity::Info,
            1,
            "font/smooth/smooth_41.png".to_owned()
        )]
    );
}

/// The text is the game's.
#[test]
fn the_missing_metrics_finding_has_the_game_s_text() {
    let stack = atlas_without_metrics();
    let texts: Vec<String> = stack
        .fonts()
        .diagnostics()
        .map(|d| d.code.to_string())
        .collect();
    assert_eq!(texts, ["Couldn't load MSDF Font information"]);
}

/// The finding names the path that was tried, as a list of one.
#[test]
fn the_missing_metrics_finding_names_the_path_tried() {
    let stack = atlas_without_metrics();
    let tried: Vec<Option<String>> = stack
        .fonts()
        .diagnostics()
        .map(|d| d.detail.as_ref().map(ToString::to_string))
        .collect();
    assert_eq!(
        tried,
        [Some(
            ": font file 'font/smooth/smooth_41.fontdata'".to_owned()
        )]
    );
    let listed: Vec<Vec<String>> = stack.fonts().diagnostics().map(tried_paths).collect();
    assert_eq!(listed, [vec!["font/smooth/smooth_41.fontdata"]]);
}

/// The metrics in any pack are enough; the page then mixes packs.
#[test]
fn metrics_in_any_pack_are_enough_for_an_atlas() {
    let stack = stack_of(&[
        &[("font/smooth/smooth_41.fontdata", "")],
        &[("other.txt", "")],
        &[("font/smooth/smooth_41.png", "")],
    ]);
    assert_eq!(
        codes(stack.fonts().diagnostics()),
        [("core/mixed_font_page", Severity::Info)]
    );
}

#[test]
fn metrics_without_an_atlas_are_no_finding() {
    let stack = stack_of(&[&[("font/smooth/smooth_41.fontdata", "")]]);
    assert_eq!(codes(stack.fonts().diagnostics()), []);
}

/// Both files of smooth page `41`.
const SMOOTH_41: &[(&str, &str)] = &[
    ("font/smooth/smooth_41.png", ""),
    ("font/smooth/smooth_41.fontdata", ""),
];

#[test]
fn a_page_whose_files_come_from_two_packs_is_reported_at_the_higher_file() {
    let stack = stack_of(&[SMOOTH_41, &[("font/smooth/smooth_41.png", "")]]);
    let found: Vec<&Diagnostic> = stack.fonts().diagnostics().collect();
    assert_eq!(
        codes(found.iter().copied()),
        [("core/mixed_font_page", Severity::Info)]
    );
    assert_eq!(pack_number(found[0], 2), Some(1), "at the higher file");
    assert_eq!(
        found[0].location.path.as_ref().unwrap().as_str(),
        "font/smooth/smooth_41.png"
    );
    // The finding names the lower file.
    assert!(
        matches!(
            found[0].detail.as_deref(),
            Some(DiagnosticDetail::Reference { kind: "font page file", id, .. })
                if id == "pack 0: font/smooth/smooth_41.fontdata"
        ),
        "{:?}",
        found[0].detail
    );
}

#[test]
fn a_page_takes_each_file_from_the_highest_pack_that_has_it() {
    let stack = stack_of(&[SMOOTH_41, &[("font/smooth/smooth_41.png", "")]]);
    let page = &stack.fonts().msdf_pages(SMOOTH_PREFIX)[0];
    assert_eq!(
        (
            page.image.as_ref().unwrap().pack.index(),
            page.metrics.as_ref().unwrap().pack.index()
        ),
        (Some(0), Some(1))
    );
}

#[test]
fn a_page_whose_metrics_come_from_a_higher_pack_is_reported_at_the_metrics() {
    let stack = stack_of(&[SMOOTH_41, &[("font/smooth/smooth_41.fontdata", "")]]);
    let found: Vec<&Diagnostic> = stack.fonts().diagnostics().collect();
    assert_eq!(
        found[0].location.path.as_ref().unwrap().as_str(),
        "font/smooth/smooth_41.fontdata"
    );
}

#[test]
fn a_page_whose_two_files_are_overridden_together_is_no_finding() {
    let stack = stack_of(&[SMOOTH_41, SMOOTH_41, SMOOTH_41]);
    assert_eq!(codes(stack.fonts().diagnostics()), []);
}

/// The client draws the smooth pages of its built-in glyph list alone.
#[test]
fn smooth_pages_the_client_does_not_draw_are_ignored() {
    for (page, drawn) in [
        ("00", true),
        ("04", true),
        ("05", false),
        ("1F", false),
        ("20", true),
        ("21", true),
        ("22", false),
        ("2D", false),
        ("2E", true),
        ("D7", true),
        ("D8", false),
        ("F8", false),
        ("F9", true),
        ("FF", true),
    ] {
        let (image, metrics) = (
            format!("font/smooth/smooth_{page}.png"),
            format!("font/smooth/smooth_{page}.fontdata"),
        );
        let stack = stack_of(&[&[(image.as_str(), ""), (metrics.as_str(), "")]]);
        let want: &[_] = if drawn {
            &[]
        } else {
            &[("core/ignored_file", Severity::Info)]
        };
        assert_eq!(codes(stack.fonts().diagnostics()), want, "{page}");
    }
}

#[test]
fn lower_case_digits_name_no_smooth_page() {
    let stack = stack_of(&[&[("font/smooth/smooth_d8.png", "")]]);
    assert_eq!(codes(stack.fonts().diagnostics()), []);
    assert!(stack.fonts().msdf_pages(SMOOTH_PREFIX).is_empty());
}

/// A stack whose list names six true-type files, four of which no pack has.
fn true_type_files_no_pack_has() -> PackStack<Resource> {
    let list = font_list(
        r#"{ "font_format": "ttf", "font_name": "A", "font_file": "font/x.ttf" },
           { "font_format": "ttf", "font_name": "B", "font_file": "font/absent" },
           { "font_format": "ttf", "font_name": "C", "font_file": "font/c" },
           { "font_format": "ttf", "font_name": "D", "font_file": "font/collection" },
           { "font_format": "ttfmsdf", "font_name": "E", "font_file": "font/collection" },
           { "font_format": "ttfmsdf", "font_name": "F", "font_file": "font/c.otc" }"#,
    );
    stack_of(&[&[
        ("font/font_metadata.json", &list),
        ("font/x.ttf", ""),
        ("font/x.ttf.ttf", ""),
        ("font/c.otf", ""),
        ("font/collection.ttc", ""),
    ]])
}

/// The findings of a missing true-type file.
fn font_load_failures(stack: &PackStack<Resource>) -> Vec<&Diagnostic> {
    stack
        .fonts()
        .diagnostics()
        .filter(|d| d.code.id() == "font/font_load_failed")
        .collect()
}

#[test]
fn a_true_type_file_no_pack_has_is_reported_at_its_font() {
    let stack = true_type_files_no_pack_has();
    let found: Vec<(&str, Severity, String)> = located(stack.fonts().diagnostics());
    assert_eq!(
        found,
        [
            (
                "font/font_load_failed",
                Severity::Info,
                "fonts/0/font_file".to_owned()
            ),
            (
                "font/font_load_failed",
                Severity::Info,
                "fonts/1/font_file".to_owned()
            ),
            (
                "font/font_load_failed",
                Severity::Info,
                "fonts/3/font_file".to_owned()
            ),
            (
                "font/font_load_failed",
                Severity::Info,
                "fonts/5/font_file".to_owned()
            ),
        ],
        "an extension in font_file, a missing file, a collection for ttf, an extension again"
    );
}

/// The text is the game's.
#[test]
fn the_missing_true_type_file_finding_has_the_game_s_text() {
    let stack = true_type_files_no_pack_has();
    let texts: Vec<String> = font_load_failures(&stack)
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert_eq!(texts, ["Failed to load font from resource pack"; 4]);
}

/// Each names the paths the game tries, in its order: `font_file` and one extension more,
/// also where `font_file` carries one already; each tried path is its own element of the
/// detail, not one joined name.
#[test]
fn the_missing_true_type_file_finding_names_the_paths_the_game_tries() {
    let stack = true_type_files_no_pack_has();
    let tried: Vec<String> = font_load_failures(&stack)
        .iter()
        .map(|d| d.detail.as_ref().map_or_default(ToString::to_string))
        .collect();
    assert_eq!(
        tried,
        [
            ": font file 'font/x.ttf.ttf, font/x.ttf.otf'",
            ": font file 'font/absent.ttf, font/absent.otf'",
            ": font file 'font/collection.ttf, font/collection.otf'",
            ": font file 'font/c.otc.ttf, font/c.otc.otf, font/c.otc.ttc, font/c.otc.otc'",
        ]
    );
    let listed: Vec<Vec<String>> = font_load_failures(&stack)
        .into_iter()
        .map(tried_paths)
        .collect();
    assert_eq!(
        listed,
        [
            vec!["font/x.ttf.ttf", "font/x.ttf.otf"],
            vec!["font/absent.ttf", "font/absent.otf"],
            vec!["font/collection.ttf", "font/collection.otf"],
            vec![
                "font/c.otc.ttf",
                "font/c.otc.otf",
                "font/c.otc.ttc",
                "font/c.otc.otc"
            ],
        ]
    );
}

#[test]
fn the_missing_true_type_file_finding_lies_in_the_font_list() {
    let stack = true_type_files_no_pack_has();
    let at: Vec<String> = font_load_failures(&stack)
        .iter()
        .map(|d| d.location.path.as_ref().map_or_default(ToString::to_string))
        .collect();
    assert_eq!(at, ["font/font_metadata.json"; 4]);
}

#[test]
fn a_ttfmsdf_font_may_be_a_collection_and_a_ttf_font_may_not() {
    let stack = true_type_files_no_pack_has();
    let fonts = stack.fonts();
    assert_eq!(
        fonts
            .true_type_file(fonts.metadata.font("E").unwrap())
            .unwrap()
            .path
            .as_str(),
        "font/collection.ttc"
    );
    assert!(
        fonts
            .true_type_file(fonts.metadata.font("D").unwrap())
            .is_none()
    );
}

/// The game's own pack: the font list naming `MinecraftTen`, with its file in both extensions.
fn minecraft_ten(list: &str) -> [(&str, &str); 3] {
    [
        ("font/font_metadata.json", list),
        ("font/minecraft-ten.ttf", ""),
        ("font/minecraft-ten.otf", ""),
    ]
}

/// The font list naming `MinecraftTen`.
fn minecraft_ten_list() -> String {
    font_list(
        r#"{ "font_format": "ttf", "font_name": "MinecraftTen", "font_file": "font/minecraft-ten" }"#,
    )
}

#[test]
fn a_higher_pack_s_otf_stands_before_a_lower_pack_s_ttf() {
    let list = minecraft_ten_list();
    let vanilla = minecraft_ten(&list);
    let stack = stack_of(&[
        &vanilla,
        &[("other.txt", "")],
        &[("font/minecraft-ten.otf", "")],
    ]);
    let fonts = stack.fonts();
    let file = fonts
        .true_type_file(fonts.metadata.font("MinecraftTen").unwrap())
        .unwrap();
    assert_eq!(
        (file.pack.index(), file.path.as_str()),
        (Some(0), "font/minecraft-ten.otf")
    );
    assert_eq!(codes(fonts.diagnostics()), []);
}

#[test]
fn inside_one_pack_the_first_extension_stands() {
    let list = minecraft_ten_list();
    let vanilla = minecraft_ten(&list);
    let stack = stack_of(&[&vanilla]);
    let fonts = stack.fonts();
    assert_eq!(
        fonts
            .true_type_file(fonts.metadata.font("MinecraftTen").unwrap())
            .unwrap()
            .path
            .as_str(),
        "font/minecraft-ten.ttf"
    );
}

/// The emoticon list of the lowest pack.
const LOW_EMOTICONS: &str = r#"[{ "name": "low", "code": "0x1" }]"#;

/// Three packs, each with a font list and an emoticon list: the lowest names the font `T`, the
/// middle one's are no JSON, the highest names the font `U` and the emoticon `high`.
fn three_font_lists() -> PackStack<Resource> {
    let low = font_list(TTF);
    let high = font_list(r#"{ "font_format": "ttf", "font_name": "U", "font_file": "font/u" }"#);
    stack_of(&[
        &[
            ("font/font_metadata.json", &low),
            ("font/t.ttf", ""),
            ("font/emoticons.json", LOW_EMOTICONS),
        ],
        &[
            ("font/font_metadata.json", "{ nope"),
            ("font/emoticons.json", "[ nope"),
        ],
        &[
            ("font/font_metadata.json", &high),
            ("font/u.ttf", ""),
            (
                "font/emoticons.json",
                r#"[{ "name": "high", "code": "0x2" }]"#,
            ),
        ],
    ])
}

#[test]
fn the_highest_font_list_is_read_whole() {
    let stack = three_font_lists();
    let fonts = stack.fonts();
    assert!(fonts.metadata.font("T").is_none() && fonts.metadata.font("U").is_some());
    assert_eq!(
        fonts.metadata.origin(&"U".to_owned()).unwrap().pack.index(),
        Some(0)
    );
    assert_eq!(fonts.metadata.layers().len(), 2);
}

#[test]
fn the_highest_emoticon_list_is_read_whole() {
    let stack = three_font_lists();
    let fonts = stack.fonts();
    assert_eq!(
        fonts
            .emoticons
            .code_points()
            .keys()
            .copied()
            .collect::<Vec<_>>(),
        ["high"]
    );
    assert_eq!(
        fonts
            .emoticons
            .origin(&"high".to_owned())
            .unwrap()
            .pack
            .index(),
        Some(0)
    );
}

#[test]
fn the_lower_copies_of_the_two_lists_report_nothing() {
    let stack = three_font_lists();
    assert_eq!(
        codes(stack.fonts().diagnostics()),
        [],
        "the lower copies report nothing"
    );
}

/// A refused highest copy: two and three packs, a version the game does not read and no JSON.
#[test]
fn a_refused_highest_copy_leaves_the_built_in_fonts_and_no_emoticon() {
    let low = font_list(TTF);
    for refused in [r#"{ "version": 2, "fonts": [] }"#, "{ nope"] {
        for lower in [1, 2] {
            let mut packs: Vec<&[(&str, &str)]> = Vec::new();
            let low_pack: &[(&str, &str)] = &[
                ("font/font_metadata.json", &low),
                ("font/emoticons.json", LOW_EMOTICONS),
            ];
            packs.resize(lower, low_pack);
            let top: &[(&str, &str)] = &[
                ("font/font_metadata.json", refused),
                ("font/emoticons.json", "[ nope"),
            ];
            packs.push(top);
            let stack = stack_of(&packs);
            let fonts = stack.fonts();
            assert_eq!(
                fonts.metadata.value(),
                &FontMetadata::default(),
                "{refused}"
            );
            assert!(fonts.emoticons.emoticons.is_empty());
            let refusal = if refused.starts_with("{ nope") {
                "font/not_json"
            } else {
                "font/version"
            };
            assert_eq!(
                codes(fonts.diagnostics()),
                [
                    (refusal, Severity::Info),
                    ("font/malformed", Severity::Info)
                ],
                "{refused}"
            );
            assert!(
                fonts
                    .diagnostics()
                    .all(|d| pack_number(d, lower + 1) == Some(lower))
            );
        }
    }
}

#[test]
fn a_stack_without_font_files_has_nothing_to_say() {
    let stack = stack_with(&[&[]], LoadOptions::default());
    let fonts = stack.fonts();
    assert_eq!(fonts.metadata.value(), &FontMetadata::default());
    assert_eq!(codes(fonts.diagnostics()), []);
    assert!(fonts.file("font/default8.png").is_none());
}

/// A whole stack with a few hundred of everything, for its content alone: the cost of each
/// reader is held in the crate, on pre-built inputs.
#[test]
fn a_stack_of_three_hundred_fonts_aliases_emoticons_and_font_files_loads_whole() {
    let entries: usize = 300;
    {
        let fonts: Vec<String> = (0..entries)
            .map(|i| match i % 3 {
                0 => format!(r#"{{ "font_format": "ttf", "font_name": "t{i}", "font_file": "font/t{i}" }}"#),
                1 => format!(r#"{{ "font_format": "msdf", "font_name": "m{i}", "font_file": "pages/d{i}/p_" }}"#),
                _ => format!(r#"{{ "font_format": "bitmap", "font_name": "b{i}", "unicode_file_prefix": "font/g{i}_" }}"#),
            })
            .collect();
        let aliases: Vec<String> = (0..entries)
            .map(|i| format!(r#"{{ "alias": "a{i}", "fonts": [{{ "font_reference": "t{}" }}, {{ "font_reference": "a{}" }}] }}"#, i - i % 3, i.saturating_sub(1)))
            .collect();
        let list = format!(
            r#"{{ "version": 1, "fonts": [{}], "font_aliases": [{}] }}"#,
            fonts.join(","),
            aliases.join(",")
        );
        let emoticons: Vec<String> = (0..entries)
            .map(|i| format!(r#"{{ "name": "e{i}", "code": "0x{i:X}" }}"#))
            .collect();
        let emoticons = format!("[{}]", emoticons.join(","));
        let names: Vec<String> = (0..entries)
            .map(|i| match i % 3 {
                0 => format!("font/t{i}.otf"),
                1 => format!("pages/d{i}/p_{:02X}.png", i % 256),
                _ => format!("font/glyph_x{i}.png"),
            })
            .collect();
        let mut files: Vec<(&str, &[u8])> =
            names.iter().map(|name| (name.as_str(), &b""[..])).collect();
        files.push(("font/font_metadata.json", list.as_bytes()));
        files.push(("font/emoticons.json", emoticons.as_bytes()));
        let stack = stack_with(&[&files], LoadOptions::default());
        let fonts = stack.fonts();
        assert_eq!(fonts.metadata.fonts.as_ref().unwrap().len(), entries);
        assert_eq!(fonts.metadata.font_aliases.as_ref().unwrap().len(), entries);
        assert_eq!(fonts.emoticons.code_points().len(), entries);
        assert_eq!(
            fonts
                .true_type_file(fonts.metadata.font("t0").unwrap())
                .unwrap()
                .path
                .as_str(),
            "font/t0.otf"
        );
        assert_eq!(fonts.msdf_pages("pages/d1/p_").len(), 1);
        // Each atlas without metrics, each atlas of a page other than `00` of its font's own
        // prefix (the one of page `00` is `pages/d256/p_00.png`), each glyph file that names no
        // page, and the first alias, which names itself.
        let mut tally: BTreeMap<(&str, Severity), usize> = BTreeMap::new();
        for found in codes(fonts.diagnostics()) {
            *tally.entry(found).or_default() += 1;
        }
        assert_eq!(
            tally,
            BTreeMap::from([
                (("core/ignored_file", Severity::Info), 99 + 100),
                (("core/invalid_value", Severity::Info), 1),
                (("font/msdf_info_missing", Severity::Info), 100),
            ])
        );
    }
}
