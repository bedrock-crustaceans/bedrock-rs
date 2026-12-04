//! Reading a `font/font_metadata.json` into the typed value: its entries, their members, what
//! the game skips and the game's own file.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_family_font::{FontEntry, FontFormat, PageSpec};

use crate::common::{
    BEYOND_A_FLOAT, TTF, alias_failures, codes, json, list, located, metadata, refused, scale_of,
    scales_of_every_kind, texts, vanilla_font_list,
};

#[test]
fn a_bitmap_and_a_ttf_font_are_read() {
    let doc = list(
        &format!(
            r#"{{ "font_format": "bitmap", "font_name": "B", "ascii_font_file": "font/b" }}, {TTF}"#
        ),
        "",
    );
    assert_eq!(codes(doc.diagnostics()), []);
    let fonts = doc.fonts.as_ref().unwrap();
    assert_eq!(fonts.len(), 2);
    assert_eq!(
        (fonts[0].format(), fonts[1].format()),
        (Some(FontFormat::Bitmap), Some(FontFormat::Ttf))
    );
    assert!(fonts.iter().all(FontEntry::is_low_performance_compatible));
    assert_eq!(fonts[1].low_performance_compatible, None);
    assert_eq!(doc.font("T").unwrap().font_file.as_deref(), Some("font/t"));
}

#[test]
fn a_font_list_that_is_no_json_is_refused() {
    assert_eq!(
        refused("{ nope"),
        [(
            "font/not_json",
            Severity::Info,
            "Couldn't parse font_metadata.json".to_owned()
        )]
    );
}

/// Each entry lacks a member the game needs, so the first five are skipped and the last five
/// are held without a file.
#[test]
fn fonts_without_their_required_members_are_skipped_or_held_without_a_file() {
    let doc = list(
        r#"{ "font_name": "a" }, { "font_format": "ttf" }, { "font_format": 5, "font_name": "c" },
           { "font_format": "ttf", "font_name": 7 }, 3,
           { "font_format": "bitmap", "font_name": "e" },
           { "font_format": "bitmap", "font_name": "e2", "ascii_font_file": 4, "unicode_file_prefix": null },
           { "font_format": "ttf", "font_name": "f" },
           { "font_format": "ttfmsdf", "font_name": "g", "font_file": 1 },
           { "font_format": "msdf", "font_name": "h" }"#,
        "",
    );
    let warning = Severity::Info;
    let missing =
        |id: &str, at: &str, text: &str| (id.to_owned(), warning, at.to_owned(), text.to_owned());
    assert_eq!(
        texts(&doc),
        [
            missing(
                "font/no_format",
                "fonts/0/font_format",
                "Font is missing font_format."
            ),
            missing(
                "font/no_name",
                "fonts/1/font_name",
                "Font is missing font_name."
            ),
            missing(
                "font/no_format",
                "fonts/2/font_format",
                "Font is missing font_format."
            ),
            missing(
                "font/no_name",
                "fonts/3/font_name",
                "Font is missing font_name."
            ),
            missing(
                "font/no_format",
                "fonts/4/font_format",
                "Font is missing font_format."
            ),
            missing(
                "font/no_bitmap_file",
                "fonts/5",
                "Bitmap font must have either an ascii_font_file or a unicode_file_prefix specified"
            ),
            missing(
                "font/no_bitmap_file",
                "fonts/6",
                "Bitmap font must have either an ascii_font_file or a unicode_file_prefix specified"
            ),
            missing(
                "font/no_ttf_file",
                "fonts/7/font_file",
                "TTF is missing font_file."
            ),
            missing(
                "font/no_ttf_file",
                "fonts/8/font_file",
                "TTF is missing font_file."
            ),
            missing(
                "font/no_msdf_file",
                "fonts/9/font_file",
                "MSDF is missing font_file."
            ),
        ]
    );
    let names: Vec<&str> = doc
        .fonts
        .as_ref()
        .unwrap()
        .iter()
        .map(|f| f.font_name.as_str())
        .collect();
    assert_eq!(
        names,
        ["e", "e2", "f", "g", "h"],
        "the first five are skipped"
    );
}

#[test]
fn a_bitmap_font_needs_only_one_of_its_two_files() {
    for member in ["ascii_font_file", "unicode_file_prefix"] {
        let doc = list(
            &format!(r#"{{ "font_format": "bitmap", "font_name": "b", "{member}": "font/x" }}"#),
            "",
        );
        assert_eq!(codes(doc.diagnostics()), [], "{member}");
    }
}

#[test]
fn a_path_too_long_for_the_game_s_buffer_is_left_empty() {
    for (format, member, also, also_at) in [
        (
            "bitmap",
            "ascii_font_file",
            "font/no_bitmap_file",
            "fonts/0",
        ),
        (
            "bitmap",
            "unicode_file_prefix",
            "font/no_bitmap_file",
            "fonts/0",
        ),
        (
            "msdf",
            "font_file",
            "font/no_msdf_file",
            "fonts/0/font_file",
        ),
    ] {
        let entry = |length: usize| {
            format!(
                r#"{{ "font_format": "{format}", "font_name": "n", "{member}": "{}" }}"#,
                "p".repeat(length)
            )
        };
        assert_eq!(
            codes(list(&entry(1023), "").diagnostics()),
            [],
            "{member}: 1023 bytes fit"
        );
        let doc = list(&entry(1024), "");
        assert_eq!(
            located(doc.diagnostics()),
            [
                (
                    "core/invalid_value",
                    Severity::Info,
                    format!("fonts/0/{member}")
                ),
                (also, Severity::Info, also_at.to_owned()),
            ],
            "{member}: the font then has no file"
        );
        let font = &doc.fonts.as_ref().unwrap()[0];
        assert_eq!(
            (
                &font.font_file,
                &font.ascii_font_file,
                &font.unicode_file_prefix
            ),
            (&None, &None, &None)
        );
    }
}

#[test]
fn an_unknown_font_format_loads_nothing() {
    for format in ["BITMAP", "truetype", "", "msdf "] {
        let doc = list(
            &format!(r#"{{ "font_format": "{format}", "font_name": "n" }}"#),
            "",
        );
        assert_eq!(
            located(doc.diagnostics()),
            [(
                "core/invalid_value",
                Severity::Info,
                "fonts/0/font_format".to_owned()
            )]
        );
        assert_eq!(doc.fonts.as_ref().unwrap()[0].format(), None);
    }
}

/// `generate_pages_on_start` is read from an array alone: its pages and ranges, each element
/// the game skips reported.
#[test]
fn the_pages_drawn_at_start_are_read_from_an_array_alone() {
    let doc = list(
        r#"{ "font_format": "ttf", "font_name": "a", "font_file": "f",
             "generate_pages_on_start": [0, { "first_page": 2, "last_page": 4 },
               { "first_page": 5, "last_page": 3 }, "x", { "first_page": 1.0, "last_page": 2 },
               { "first_page": 7, "last_page": 7 }, 2.5, { "last_page": 2 }] },
           { "font_format": "ttf", "font_name": "b", "font_file": "f",
             "generate_pages_on_start": { "first_page": 0, "last_page": 1 } }"#,
        "",
    );
    let fonts = doc.fonts.as_ref().unwrap();
    assert_eq!(fonts[0].start_pages(), [0..=0, 2..=4, 7..=7]);
    assert_eq!(fonts[1].start_pages(), [], "the member is ignored");
    assert_eq!(fonts[1].generate_pages_on_start, None);
    let invalid = |at: &str, text: &str| {
        (
            if text.starts_with("Invalid format") {
                "font/pages_format"
            } else {
                "core/invalid_value"
            }
            .to_owned(),
            Severity::Info,
            at.to_owned(),
            text.to_owned(),
        )
    };
    let pages = "Invalid format for the generate_pages_on_start json object.";
    assert_eq!(
        texts(&doc),
        [
            invalid("fonts/0/generate_pages_on_start/2", "invalid value"),
            invalid("fonts/0/generate_pages_on_start/3", pages),
            invalid("fonts/0/generate_pages_on_start/4", "invalid value"),
            invalid("fonts/0/generate_pages_on_start/6", pages),
            invalid("fonts/0/generate_pages_on_start/7", "invalid value"),
            invalid("fonts/1/generate_pages_on_start", "invalid value"),
        ]
    );
    assert_eq!(
        fonts[0].generate_pages_on_start.as_ref().unwrap()[0],
        PageSpec::Page(0)
    );
}

/// Of nine aliases the game drops seven, each with its finding.
#[test]
fn an_alias_the_game_cannot_read_is_dropped_with_a_finding() {
    let doc = alias_failures();
    let aliases = doc.font_aliases.as_ref().unwrap();
    let names: Vec<&str> = aliases.iter().map(|a| a.alias.as_str()).collect();
    assert_eq!(names, ["C", "G"]);
    let found: Vec<(String, String, String)> = texts(&doc)
        .into_iter()
        .map(|(code, _, at, text)| (code, at, text))
        .collect();
    let want = [
        (
            "font/no_reference",
            "font_aliases/0/fonts/1/font_reference",
            "Font alias missing font_reference",
        ),
        (
            "font/range_bounds",
            "font_aliases/1/fonts/0/font_ranges/0",
            "Font alias font_ranges first and last values must be integers.",
        ),
        (
            "font/ranges",
            "font_aliases/2/fonts/0/font_ranges",
            "Font alias font_ranges must be an array",
        ),
        (
            "font/language_code",
            "font_aliases/2/fonts/0/font_language_code",
            "Font alias font_language_code must be a string",
        ),
        (
            "core/invalid_value",
            "font_aliases/3/fonts",
            "invalid value",
        ),
        (
            "font/no_alias",
            "font_aliases/4/alias",
            "Font Alias missing alias.",
        ),
        (
            "font/alias_fonts",
            "font_aliases/5/fonts",
            "Font Alias property fonts must be an array.",
        ),
        (
            "font/no_reference",
            "font_aliases/6/fonts/0/font_reference",
            "Font alias missing font_reference",
        ),
        (
            "font/range_bounds",
            "font_aliases/8/fonts/0/font_ranges/0",
            "Font alias font_ranges first and last values must be integers.",
        ),
    ];
    assert_eq!(
        found,
        want.map(|(a, b, c)| (a.to_owned(), b.to_owned(), c.to_owned()))
    );
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.severity == Severity::Info)
    );
}

/// Of the aliases the game keeps, ranges that are no array read as none and a language code
/// that is no string as the empty code; `null` reads as none for both.
#[test]
fn an_alias_font_s_wrongly_typed_ranges_and_language_code_are_read_as_none_and_empty() {
    let doc = alias_failures();
    let aliases = doc.font_aliases.as_ref().unwrap();
    let c = &aliases[0].fonts[0];
    assert_eq!(
        (c.font_ranges.as_ref(), c.font_language_code.as_deref()),
        (None, Some(""))
    );
    let g = &aliases[1].fonts[0];
    assert_eq!(
        (g.font_ranges.as_ref(), g.font_language_code.as_deref()),
        (None, None)
    );
}

/// A `lowPerformanceCompatible` that is no boolean is converted as the game converts it, and
/// reported.
#[test]
fn low_performance_compatible_of_another_type_is_converted_and_reported() {
    for (written, effective, typed) in [
        ("true", true, true),
        ("false", false, true),
        ("\"false\"", true, false),
        ("\"\"", false, false),
        ("0", false, false),
        ("2", true, false),
        ("0.0", false, false),
        ("null", true, false),
        ("[]", false, false),
        ("[0]", true, false),
        ("{}", false, false),
    ] {
        let doc = list(
            &format!(
                r#"{{ "font_format": "ttf", "font_name": "n", "font_file": "f", "lowPerformanceCompatible": {written} }}"#
            ),
            "",
        );
        let font = &doc.fonts.as_ref().unwrap()[0];
        assert_eq!(font.is_low_performance_compatible(), effective, "{written}");
        assert_eq!(
            font.low_performance_compatible.is_some(),
            typed,
            "{written}"
        );
        let want: &[_] = if typed {
            &[]
        } else {
            &[(
                "core/invalid_value",
                Severity::Info,
                "fonts/0/lowPerformanceCompatible".to_owned(),
            )]
        };
        assert_eq!(located(doc.diagnostics()), want, "{written}");
    }
}

/// The game reads a scale written as a decimal number alone: an integer is ignored.
#[test]
fn a_scale_must_be_written_as_a_decimal() {
    let doc = scales_of_every_kind();
    let aliases = doc.font_aliases.as_ref().unwrap();
    assert_eq!(aliases[0].font_scale_factor_override, Some(1.5));
    assert_eq!(aliases[0].fonts[0].font_scale, Some(0.65));
    assert_eq!(
        aliases[1].font_scale_factor_override, None,
        "an integer is ignored"
    );
    assert_eq!(aliases[1].fonts[0].font_scale, None);
    assert_eq!(aliases[3].fonts[0].font_scale, Some(2.0));
    assert_eq!(
        located(doc.diagnostics()),
        [
            (
                "core/invalid_value",
                Severity::Info,
                "font_aliases/1/fonts/0/font_scale".to_owned()
            ),
            (
                "core/invalid_value",
                Severity::Info,
                "font_aliases/1/font_scale_factor_override".to_owned()
            ),
            (
                "core/invalid_value",
                Severity::Info,
                "font_aliases/2/font_scale_factor_override".to_owned()
            ),
        ]
    );
}

/// The game's documentation does not say what the game makes of a scale beyond a float; this
/// crate holds the largest finite float and says so at the member.
#[test]
fn a_scale_beyond_a_float_is_held_as_the_largest_float() {
    for (huge, sign) in BEYOND_A_FLOAT {
        let doc = scale_of(huge);
        let limit = f64::from(f32::MAX) * sign;
        let alias = &doc.font_aliases.as_ref().unwrap()[0];
        assert_eq!(alias.font_scale_factor_override, Some(limit), "{huge}");
        assert_eq!(alias.fonts[0].font_scale, Some(limit), "{huge}");
        assert_eq!(
            located(doc.diagnostics()),
            // `ClampedValue`: a finding of its own, not the `InvalidValue` of an integer scale.
            [
                (
                    "core/clamped_value",
                    Severity::Info,
                    "font_aliases/0/fonts/0/font_scale".to_owned()
                ),
                (
                    "core/clamped_value",
                    Severity::Info,
                    "font_aliases/0/font_scale_factor_override".to_owned()
                ),
            ],
            "{huge}"
        );
    }
}

#[test]
fn the_largest_float_as_a_scale_is_no_finding() {
    let doc = list(
        TTF,
        r#"{ "alias": "a", "font_scale_factor_override": 3.4028234663852886e38, "fonts": [{ "font_reference": "T" }] }"#,
    );
    assert_eq!(codes(doc.diagnostics()), []);
}

/// The game uses version 1 and render size 64 where the member is no integer.
#[test]
fn a_true_type_version_or_render_size_that_is_no_integer_takes_the_default() {
    let doc = list(
        r#"{ "font_format": "ttf", "font_name": "a", "font_file": "f" },
           { "font_format": "ttf", "font_name": "b", "font_file": "f", "version": "2", "target_font_render_size": 32.0 },
           { "font_format": "ttfmsdf", "font_name": "c", "font_file": "f", "version": 3, "target_font_render_size": "x" },
           { "font_format": "msdf", "font_name": "d", "font_file": "f", "version": "9" }"#,
        "",
    );
    let fonts = doc.fonts.as_ref().unwrap();
    assert_eq!((fonts[0].ttf_version(), fonts[0].render_size()), (1, 64));
    assert_eq!((fonts[1].ttf_version(), fonts[1].render_size()), (1, 64));
    assert_eq!(fonts[2].ttf_version(), 3);
    assert_eq!(
        located(doc.diagnostics()),
        [
            (
                "core/invalid_value",
                Severity::Info,
                "fonts/1/version".to_owned()
            ),
            (
                "core/invalid_value",
                Severity::Info,
                "fonts/1/target_font_render_size".to_owned()
            ),
        ],
        "the size is a ttf member only, the version a TrueType one"
    );
}

/// The game keeps the render size in a byte: a size outside 1 to 255 wraps, and is reported.
#[test]
fn the_render_size_is_narrowed_to_a_byte() {
    for (size, effective, reported) in [
        (300, 44, true),
        (256, 0, true),
        (255, 255, false),
        (1, 1, false),
        (0, 0, true),
        (-1, 255, true),
    ] {
        let doc = list(
            &format!(
                r#"{{ "font_format": "ttf", "font_name": "a", "font_file": "f", "target_font_render_size": {size} }}"#
            ),
            "",
        );
        assert_eq!(
            doc.fonts.as_ref().unwrap()[0].render_size(),
            effective,
            "{size}"
        );
        let want: &[_] = if reported {
            &[(
                "core/invalid_value",
                Severity::Info,
                "fonts/0/target_font_render_size".to_owned(),
            )]
        } else {
            &[]
        };
        assert_eq!(located(doc.diagnostics()), want, "{size}");
    }
}

/// The game's own list has two members the game ignores: an integer scale and a reference to
/// a font no entry names.
#[test]
fn the_vanilla_font_list_reads_with_two_findings() {
    let (_, doc) = vanilla_font_list();
    assert_eq!(
        located(doc.diagnostics()),
        [
            (
                "core/invalid_value",
                Severity::Info,
                "font_aliases/3/font_scale_factor_override".to_owned()
            ),
            (
                "core/invalid_value",
                Severity::Info,
                "font_aliases/2/fonts/1/font_reference".to_owned()
            ),
        ]
    );
}

#[test]
fn the_vanilla_font_list_reads_its_fonts_and_aliases() {
    let (_, doc) = vanilla_font_list();
    assert_eq!(doc.fonts.as_ref().unwrap().len(), 2);
    assert_eq!(doc.font_aliases.as_ref().unwrap().len(), 4);
    assert!(
        !doc.font("MinecraftTen")
            .unwrap()
            .is_low_performance_compatible()
    );
    assert_eq!(
        doc.alias("SmoothFontLatin").unwrap().fonts[1]
            .font_ranges
            .as_ref()
            .unwrap()
            .len(),
        7
    );
    assert_eq!(
        doc.alias("SmoothWithEmoticons").unwrap().fonts[1].font_scale,
        Some(0.65)
    );
}

/// `fonts` written as an object: its values, by key; `font_aliases` that is no array: no alias.
const ITERATED: &str = r#"{ "version": 1, "note": 1, "fonts": { "b": { "font_format": "ttf", "font_name": "T", "font_file": "font/t" }, "a": { "font_format": "msdf", "font_name": "M", "font_file": "p_", "extra": [2] } }, "font_aliases": 4 }"#;

#[test]
fn a_fonts_object_is_read_as_its_values_by_key() {
    let doc = metadata(ITERATED);
    let names: Vec<&str> = doc
        .fonts
        .as_ref()
        .unwrap()
        .iter()
        .map(|f| f.font_name.as_str())
        .collect();
    assert_eq!(names, ["M", "T"], "an object's values, by key");
}

#[test]
fn font_aliases_written_as_a_number_holds_no_alias() {
    let doc = metadata(ITERATED);
    assert_eq!(doc.font_aliases.as_ref().unwrap().len(), 0);
}

#[test]
fn unknown_members_are_kept_and_reported() {
    let doc = metadata(ITERATED);
    assert_eq!(
        located(doc.diagnostics()),
        [
            (
                "core/unrecognized_field",
                Severity::Info,
                "fonts/a/extra".to_owned()
            ),
            ("core/unrecognized_field", Severity::Info, "note".to_owned()),
        ]
    );
    assert_eq!(doc.extra.get("note"), Some(&json("1")));
    assert_eq!(
        doc.fonts.as_ref().unwrap()[0].extra.get("extra"),
        Some(&json("[2]"))
    );
}
