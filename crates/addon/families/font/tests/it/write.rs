//! Writing back: what `to_json` writes for a list that loads is the file, as JSON values,
//! whatever the game makes of its members (wrong-typed members, containers of another kind,
//! skipped and empty entries, roots of another kind); a binary file is written as its fields.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_font::{EmoticonList, FontMetadata, GlyphPage, GlyphRemapping};
use bedrock_addon_json::last_wins;

use crate::common::{
    BEYOND_A_FLOAT, SKIPPED_EMOTICONS, TTF, as_authored, codes, emoticons, fontdata, json, list,
    located, metadata, remapping_records, scale_of, scales_of_every_kind, vanilla_font_list,
    vanilla_page_41,
};

#[test]
fn font_lists_are_written_as_authored() {
    as_authored::<FontMetadata>(&[
        r#"{"version":1}"#,
        r#"{"version":1,"fonts":[{"font_format":"ttf","font_name":"A","font_file":"font/a"}]}"#,
        r#"{"version":1,"fonts":[{"font_format":"ttf","font_name":"A","font_file":5,"version":"2","target_font_render_size":1.5,"lowPerformanceCompatible":"false","generate_pages_on_start":{"first_page":0,"last_page":1}}, {"font_format":5,"font_name":"B"}, 3],"font_aliases":[{"alias":"X","fonts":[{"font_reference":"A","font_scale":1,"font_language_code":3,"font_ranges":5}],"font_scale_factor_override":2},{"alias":"Y","fonts":[]},{"alias":5}]}"#,
        r#"{"version":1,"fonts":{"k":{"font_format":"ttf","font_name":"A","font_file":"f"}},"font_aliases":7}"#,
        r#"{"version":1,"font_aliases":7}"#,
        r#"{"version":1,"fonts":"x","font_aliases":{"b":{"alias":"B","fonts":[{"font_reference":"UIFont"}]}}}"#,
    ]);
}

#[test]
fn emoticon_lists_are_written_as_authored() {
    as_authored::<EmoticonList>(&[
        "[]",
        r#"[{"name":"a","code":"0xE000"}]"#,
        r#"[{"name":5,"code":"0xE000"}, 3, {"name":"b","code":7,"k":1}, {"name":"c","code":"zz","k":2}]"#,
        "{}",
        r#"{"name":"a"}"#,
        "7",
    ]);
}

/// The kept root is written only while the fields are still the game's reading of it: a view
/// that was changed writes itself.
#[test]
fn a_changed_view_writes_itself() {
    let path = PackPath::from_static("x.json");
    let text = r#"[{"name":"a","code":"0xE000"}, 3]"#;
    let document = EmoticonList::parse(&path, text.as_bytes(), &LoadContext::detached()).unwrap();
    let mut list = document.into_value();
    assert_eq!(*list.written, Some(json(text)));
    list.emoticons[0].name = "b".to_owned();
    assert_eq!(
        json(&list.to_json().unwrap()),
        json(r#"[{"name":"b","code":"0xE000"}]"#)
    );
}

#[test]
fn a_file_the_fields_say_whole_keeps_no_root_beside_them() {
    let path = PackPath::from_static("x.json");
    let text = r#"[{"name":"a","code":"0xE000"}]"#;
    let document = EmoticonList::parse(&path, text.as_bytes(), &LoadContext::detached()).unwrap();
    assert_eq!(*document.written, None);
}

#[test]
fn font_files_are_placed_below_font() {
    assert_eq!(
        FontMetadata::default().default_path().as_str(),
        "font/font_metadata.json"
    );
    assert_eq!(
        EmoticonList::default().default_path().as_str(),
        "font/emoticons.json"
    );
}

#[test]
fn the_default_lists_are_written_empty() {
    assert_eq!(
        json(&FontMetadata::default().to_json().unwrap()),
        json(r#"{ "version": 1 }"#)
    );
    assert_eq!(EmoticonList::default().to_json().unwrap().trim(), "[]");
}

#[test]
fn a_path_too_long_for_the_game_s_buffer_is_written_as_authored() {
    for (format, member) in [
        ("bitmap", "ascii_font_file"),
        ("bitmap", "unicode_file_prefix"),
        ("msdf", "font_file"),
    ] {
        let entry = format!(
            r#"{{ "font_format": "{format}", "font_name": "n", "{member}": "{}" }}"#,
            "p".repeat(1024)
        );
        let doc = list(&entry, "");
        assert_eq!(
            json(&doc.to_json().unwrap()),
            json(&format!(
                r#"{{ "version": 1, "fonts": [{entry}], "font_aliases": [] }}"#
            )),
            "{member}"
        );
    }
}

/// What the game ignores is written back as it was, and a decimal stays a decimal.
#[test]
fn scales_of_every_kind_read_back_as_they_were() {
    let doc = scales_of_every_kind();
    let again = metadata(&doc.to_json().unwrap());
    assert_eq!(again.value(), doc.value());
    assert_eq!(located(again.diagnostics()), located(doc.diagnostics()));
}

#[test]
fn a_scale_beyond_a_float_is_written_within_a_float() {
    for (huge, _) in BEYOND_A_FLOAT {
        let doc = scale_of(huge);
        let again = metadata(&doc.to_json().expect("writes"));
        assert_eq!(again.value(), doc.value(), "{huge}");
        assert_eq!(
            codes(again.diagnostics()),
            [],
            "{huge}: the written number is within a float"
        );
    }
}

/// The written text reads back to the same list and writes the same text.
#[test]
fn the_vanilla_font_list_is_written_as_authored() {
    let (text, doc) = vanilla_font_list();
    let written = doc.to_json().unwrap();
    assert_eq!(json(&written), json(&text));
    assert_eq!(metadata(&written).to_json().unwrap(), written);
}

/// The entries the game skips are not held, and are written back all the same.
#[test]
fn skipped_emoticon_entries_are_written_back() {
    let doc = emoticons(SKIPPED_EMOTICONS);
    let written = doc.to_json().unwrap();
    assert_eq!(json(&written), json(SKIPPED_EMOTICONS));
    assert_eq!(emoticons(&written).value(), doc.value());
}

#[test]
fn an_emoticon_list_without_its_kept_root_writes_the_entries_it_holds() {
    let doc = emoticons(SKIPPED_EMOTICONS);
    let held = EmoticonList {
        written: None.into(),
        ..doc.value().clone()
    };
    assert_eq!(
        json(&held.to_json().unwrap()),
        json(
            r#"[{ "name": "has space", "code": "0x1" }, { "name": "", "code": "0x2" }, { "name": "ok_9Z", "code": "0x3", "tag": true }]"#
        )
    );
}

#[test]
fn the_vanilla_page_metrics_are_written_back_byte_for_byte() {
    let bytes = vanilla_page_41();
    let (page, _) = GlyphPage::from_bytes(&bytes).expect("header 0");
    assert_eq!(page.to_bytes(), bytes, "written back byte for byte");
}

#[test]
fn bytes_after_the_last_advance_are_not_written() {
    let mut bytes = fontdata(0, &[0.5; 256]);
    bytes.extend([9; 5]);
    let (page, _) = GlyphPage::from_bytes(&bytes).expect("header 0");
    assert_eq!(page.to_bytes(), fontdata(0, &[0.5; 256]));
}

#[test]
fn remapping_records_are_written_without_the_bytes_after_the_last() {
    let whole = remapping_records();
    let mut bytes = whole.clone();
    bytes.extend([1, 2]);
    let (remapping, _) = GlyphRemapping::from_bytes(&bytes);
    assert_eq!(remapping.to_bytes(), whole);
}

/// Values a generated member takes, as JSON text.
const GENERATED_VALUES: [&str; 16] = [
    "1",
    "1.5",
    "2.0",
    "-3",
    "\"s\"",
    "\"\"",
    "true",
    "false",
    "null",
    "[]",
    "{}",
    "[1, {\"first_page\": 1, \"last_page\": 3, \"k\": 0}, \"x\", {\"first_page\": 4, \"last_page\": 2}]",
    "[{\"first\": 1, \"last\": 2}]",
    "[{\"first\": 1}]",
    "1e39",
    "1e999",
];
const GENERATED_FONT_MEMBERS: [&str; 8] = [
    "lowPerformanceCompatible",
    "generate_pages_on_start",
    "ascii_font_file",
    "unicode_file_prefix",
    "font_file",
    "version",
    "target_font_render_size",
    "other",
];
const GENERATED_ALIAS_MEMBERS: [&str; 6] = [
    "font_scale_factor_override",
    "font_language_code",
    "font_ranges",
    "font_scale",
    "font_reference",
    "other",
];

/// A few thousand generated font lists: each that loads writes text that loads back to an
/// equal list with the same findings, and writes the same text again.
#[test]
fn generated_font_lists_round_trip() {
    let (mut count, mut rewritten, mut clamped, mut repeated) = (0, 0, 0, 0);
    let mut check = |text: String| {
        count += 1;
        let Ok(first) = FontMetadata::parse(
            &PackPath::from_static("font/font_metadata.json"),
            text.as_bytes(),
            &LoadContext::detached(),
        ) else {
            return;
        };
        let beyond_a_float = text.contains("1e39") || text.contains("1e999");
        let written = match first.to_json() {
            Ok(written) => written,
            // A list that loads is written: a number beyond a double in a member
            // kept as written is held as the largest finite double, with a warning (below).
            Err(error) => panic!("{text}: {error}"),
        };
        let second = metadata(&written);
        if json(&written) == json(&text) {
            // As authored.
            assert_eq!(first.value(), second.value(), "{text}");
        } else if json(&written) == json(&last_wins(&text)) {
            // Of a member written twice the last is the member; what is
            // written is the file as every JSON reader of the game takes it.
            assert_ne!(last_wins(&text), text, "{text}");
            assert_eq!(first.value(), second.value(), "{text}");
            repeated += 1;
        } else {
            // The one recorded rewrite: a scale beyond a float is written as the
            // largest float, and the load said so at the member.
            assert!(beyond_a_float, "{text} wrote {written}");
            let found = located(first.diagnostics());
            let of = |name: &str| -> Vec<&String> {
                found
                    .iter()
                    // the font clamp is an information, the wide-number line a warning
                    .filter(|(code, _, _)| *code == name)
                    .map(|(_, _, at)| at)
                    .collect()
            };
            // The scale's own finding is `ClampedValue`.
            let warned = of("core/invalid_value");
            if of("core/clamped_value")
                .iter()
                .any(|at| at.ends_with("font_scale") || at.ends_with("font_scale_factor_override"))
            {
                rewritten += 1;
            } else {
                // A number no double holds, in a member kept as written, is written
                // as the largest finite double, and the load said so at a member.
                assert!(text.contains("1e999") && !warned.is_empty(), "{text}");
                assert!(written.contains("1.7976931348623157e308"), "{written}");
                clamped += 1;
            }
            assert_eq!(first.value(), second.value(), "{text}");
        }
        assert_eq!(second.to_json().unwrap(), written, "{text}");
    };
    for format in ["bitmap", "ttf", "ttfmsdf", "msdf", "x"] {
        for member in GENERATED_FONT_MEMBERS {
            for value in GENERATED_VALUES {
                for second in GENERATED_VALUES
                    .iter()
                    .take(5)
                    .chain(&GENERATED_VALUES[14..])
                {
                    check(format!(
                        r#"{{ "version": 1, "fonts": [{{ "font_format": "{format}", "font_name": "n", "{member}": {value}, "font_file": {second} }}] }}"#
                    ));
                }
            }
        }
    }
    for member in GENERATED_ALIAS_MEMBERS {
        for value in GENERATED_VALUES {
            for second in GENERATED_VALUES {
                check(format!(
                    r#"{{ "version": 1, "fonts": [{TTF}], "font_aliases": [{{ "alias": "a", "{member}": {value}, "fonts": [{{ "font_reference": "T", "{member}": {second} }}] }}] }}"#
                ));
            }
        }
    }
    assert!(count >= 3000, "{count} documents");
    // Each class of exception occurs.
    assert!(
        rewritten > 0 && clamped > 0 && repeated > 0,
        "{rewritten} rewritten, {clamped} clamped, {repeated} with a repeated member"
    );
    println!("{count} font lists: {rewritten} rewritten, {clamped} clamped, {repeated} repeated");
}

#[test]
fn generated_emoticon_lists_round_trip() {
    let values = [
        "\"a\"",
        "\"0xE000\"",
        "\"zz\"",
        "\":x:\"",
        "1",
        "null",
        "[]",
        "{}",
        "true",
        "\"\"",
    ];
    let mut count = 0;
    for name in values {
        for code in values {
            for second in values {
                for extra in ["", ", \"k\": 1", ", \"extra\": {}"] {
                    let text = format!(
                        r#"[{{ "name": {name}, "code": {code}{extra} }}, {second}, {{ "name": {second}, "code": {code} }}]"#
                    );
                    let first = emoticons(&text);
                    let written = first.to_json().unwrap();
                    // As authored: no generated document is rewritten.
                    assert_eq!(json(&written), json(&text), "{text}");
                    let again = emoticons(&written);
                    assert_eq!(first.value(), again.value(), "{text}");
                    assert_eq!(first.code_points(), again.code_points(), "{text}");
                    assert_eq!(again.to_json().unwrap(), written, "{text}");
                    count += 1;
                }
            }
        }
    }
    assert!(count >= 3000, "{count} documents");
    println!("{count} generated documents written as authored");
}
