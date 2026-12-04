//! The findings the game's content log prints for a skin pack: what refuses the pack, what
//! leaves a skin out and what is only noted.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_skin::{SkinPack, check_cape, check_texture};

use crate::common::{codes, load, located, names, pack, parse, shown, skin};

fn mismatch(members: &str) -> Vec<(&'static str, Severity)> {
    codes(parse(&format!(r#"{{ {members}, "skins": [] }}"#)).diagnostics())
}

#[test]
fn names_that_differ_are_noted() {
    let want = [("core/skin_pack_name_mismatch", Severity::Info)];
    for members in [
        r#""serialize_name": "x", "localization_name": "y""#,
        r#""localization_name": "y""#,
        r#""serialize_name": "y""#,
        r#""serialize_name": 3, "localization_name": "3""#,
    ] {
        assert_eq!(mismatch(members), want, "{members}");
    }
}

#[test]
fn a_pack_with_neither_name_is_noted_for_the_missing_serialize_name() {
    assert_eq!(
        mismatch(r#""localization_name": null"#),
        [("core/skin_pack_name_mismatch", Severity::Info)]
    );
}

#[test]
fn equal_names_are_not_noted() {
    assert_eq!(
        mismatch(r#""serialize_name": "y", "localization_name": "y""#),
        []
    );
}

#[test]
fn an_entry_that_is_no_object_is_refused_at_its_place() {
    let doc = parse(&pack(&format!(r#""x", {}, 3, null, []"#, skin(""))));
    let found: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| (d.location.json_path.to_string(), shown(d)))
        .collect();
    let text = "Invalid entry in skins.json - Every entry under 'skins' must be a json object - it has to start with an \"{\" and end with a \"}\"";
    assert_eq!(
        found,
        ["skins/0", "skins/2", "skins/3", "skins/4"].map(|at| (
            at.to_owned(),
            ("skin/entry_not_object", Severity::Error, text.to_owned())
        ))
    );
}

#[test]
fn an_entry_that_is_no_object_is_a_kept_error() {
    // The game logs the line at level 3 and goes on to the next entry.
    let doc = parse(&pack(&format!(r#""x", {}"#, skin(""))));
    assert!(!doc.diagnostics().is_empty());
    assert!(doc.diagnostics().iter().all(|d| d.kept));
}

/// The pack of two skins: `a` with a cape, and `b`.
fn two_skins() -> String {
    pack(&format!(
        "{}, {}",
        skin(r#", "cape": "cape.png""#),
        skin("").replace("\"a\"", "\"b\"").replace("a.png", "b.png")
    ))
}

fn invalid(tail: &str) -> Vec<(&'static str, Severity, String)> {
    vec![(
        "skin/invalid_skin",
        Severity::Error,
        format!("Trying to add an invalid classic skin.{tail}"),
    )]
}

#[test]
fn a_skin_whose_texture_the_pack_lacks_is_left_out() {
    let doc = load(&two_skins(), None, &["cape.png", "b.png"]);
    assert_eq!(
        doc.diagnostics().iter().map(shown).collect::<Vec<_>>(),
        invalid(" Skin asset is missing from a.")
    );
    assert_eq!(names(&doc), ["b"]);
    assert_eq!(located(doc.diagnostics())[0].2, "skins/0");
}

#[test]
fn a_skin_left_out_for_a_missing_file_is_a_kept_error() {
    // The game logs the line at level 3 and loads the next skin.
    let doc = load(&two_skins(), None, &["cape.png", "b.png"]);
    assert!(doc.diagnostics().iter().all(|d| d.kept));
}

#[test]
fn a_skin_whose_cape_the_pack_lacks_is_left_out() {
    let doc = load(&two_skins(), None, &["a.png", "b.png"]);
    assert_eq!(
        doc.diagnostics().iter().map(shown).collect::<Vec<_>>(),
        invalid(" Cape is missing from a.")
    );
    assert_eq!(names(&doc), ["b"]);
}

#[test]
fn a_skin_missing_its_texture_and_its_cape_is_one_finding() {
    let doc = load(&two_skins(), None, &["b.png"]);
    assert_eq!(
        doc.diagnostics().iter().map(shown).collect::<Vec<_>>(),
        invalid(" Skin asset is missing from a. Cape is missing from a.")
    );
}

#[test]
fn a_pack_holding_every_file_keeps_every_skin_without_findings() {
    let doc = load(&two_skins(), None, &["a.png", "b.png", "cape.png"]);
    assert_eq!(
        (names(&doc), codes(doc.diagnostics())),
        (vec!["a".to_owned(), "b".to_owned()], vec![])
    );
}

#[test]
fn a_file_is_matched_by_its_exact_path() {
    let doc = load(&two_skins(), None, &["A.png", "b.png", "sub/cape.png"]);
    assert_eq!(names(&doc), ["b"]);
}

#[test]
fn an_absent_texture_and_a_non_string_name_are_reported_as_the_game_reads_them() {
    let text = pack(
        r#"{ "localization_name": "n", "geometry": "geometry.humanoid.custom", "cape": "" }, { "localization_name": true, "geometry": "geometry.humanoid.custom", "texture": 5 }"#,
    );
    let doc = load(&text, None, &["x.png"]);
    assert_eq!(
        doc.diagnostics()
            .iter()
            .map(|d| d.code.to_string())
            .collect::<Vec<_>>(),
        [
            "Trying to add an invalid classic skin. Skin asset is missing from n.",
            "Trying to add an invalid classic skin. Skin asset is missing from true.",
        ],
        "an absent texture is the empty path; an empty cape is no cape; a name is read as a string"
    );
}

fn custom(name: &str) -> String {
    skin("").replace("geometry.humanoid.custom", name)
}

#[test]
fn a_custom_geometry_the_geometry_file_lacks_is_noted() {
    let text = pack(&format!(
        "{}, {}",
        custom("geometry.custom.x"),
        custom("geometry.humanoid.customSlim")
    ));
    for missing in [None, Some(r#"{ "geometry.custom.y": {} }"#), Some("[]")] {
        let doc = load(&text, missing, &["a.png"]);
        assert_eq!(
            located(doc.diagnostics()),
            [(
                "core/invalid_value",
                Severity::Info,
                "skins/0/geometry".to_owned()
            )],
            "{missing:?}"
        );
    }
}

#[test]
fn a_custom_geometry_the_geometry_file_lacks_leaves_the_skin_in() {
    let text = pack(&format!(
        "{}, {}",
        custom("geometry.custom.x"),
        custom("geometry.humanoid.customSlim")
    ));
    let doc = load(&text, None, &["a.png"]);
    assert_eq!(doc.skins.as_ref().unwrap().len(), 2);
}

#[test]
fn a_custom_geometry_the_geometry_file_names_is_clean() {
    let text = pack(&custom("geometry.custom.x"));
    let geometry = r#"{ "format_version": "1.8.0", "geometry.custom.x": { "bones": [] } }"#;
    assert_eq!(
        codes(load(&text, Some(geometry), &["a.png"]).diagnostics()),
        []
    );
}

#[test]
fn the_built_in_geometry_names_are_matched_byte_for_byte() {
    let doc = load(
        &pack(&custom("geometry.humanoid.customslim")),
        None,
        &["a.png"],
    );
    assert_eq!(
        codes(doc.diagnostics()),
        [("core/invalid_value", Severity::Info)]
    );
}

fn three_geometries() -> String {
    pack(&format!(
        "{}, {}, {}",
        custom("geometry.custom.x"),
        custom("geometry.custom.y"),
        custom("geometry.humanoid.customSlim")
    ))
}

/// A `geometry.json` that is not JSON is named once, at the file: no skin is blamed for a name
/// nobody could look up.
#[test]
fn a_geometry_file_that_is_not_json_is_named_once_at_the_file() {
    let doc = load(&three_geometries(), Some("{ nope"), &["a.png"]);
    let found: Vec<_> = doc.diagnostics().iter().collect();
    assert_eq!(
        codes(found.iter().copied()),
        [("core/syntax", Severity::Info)]
    );
    assert_eq!(
        found[0].location.path.as_ref().unwrap().as_str(),
        "geometry.json"
    );
    assert_eq!(found[0].location.json_path.to_string(), "");
}

#[test]
fn a_geometry_file_that_is_not_json_leaves_every_skin_in() {
    let doc = load(&three_geometries(), Some("{ nope"), &["a.png"]);
    assert_eq!(doc.skins.as_ref().unwrap().len(), 3);
}

#[test]
fn a_geometry_file_that_lacks_names_blames_only_the_skins_using_them() {
    let doc = load(
        &three_geometries(),
        Some(r#"{ "geometry.custom.y": {} }"#),
        &["a.png"],
    );
    assert_eq!(
        located(doc.diagnostics()),
        [(
            "core/invalid_value",
            Severity::Info,
            "skins/0/geometry".to_owned()
        )]
    );
}

/// The findings of an array of entries are reported at the entry's place in the file, whatever
/// the game skipped before it.
#[test]
fn findings_are_reported_at_the_file_s_index_of_an_array_entry() {
    let custom = custom("geometry.custom.x");
    let text = pack(&format!(
        r#""x", {{ "localization_name": "n" }}, 4, {}, {custom}"#,
        skin(r#", "cape": "c.png""#)
    ));
    let doc = load(&text, None, &["a.png"]);
    assert_eq!(
        located(doc.diagnostics()),
        [
            (
                "skin/entry_not_object",
                Severity::Error,
                "skins/0".to_owned()
            ),
            (
                "skin/entry_not_object",
                Severity::Error,
                "skins/2".to_owned()
            ),
            ("skin/invalid_skin", Severity::Error, "skins/1".to_owned()),
            ("skin/invalid_skin", Severity::Error, "skins/3".to_owned()),
            (
                "core/invalid_value",
                Severity::Info,
                "skins/4/geometry".to_owned()
            ),
        ]
    );
}

/// Of an object `skins`, the place is the member.
#[test]
fn findings_are_reported_at_the_member_of_an_object_entry() {
    let custom = custom("geometry.custom.x");
    let text = format!(
        r#"{{ "serialize_name": "p", "localization_name": "p", "skins": {{ "b": {{ "texture": "no.png" }}, "a": 3, "c": {custom} }} }}"#
    );
    let doc = load(&text, None, &["a.png"]);
    assert_eq!(
        located(doc.diagnostics()),
        [
            ("core/invalid_value", Severity::Info, "skins".to_owned()),
            (
                "skin/entry_not_object",
                Severity::Error,
                "skins/a".to_owned()
            ),
            ("skin/invalid_skin", Severity::Error, "skins/b".to_owned()),
            (
                "core/invalid_value",
                Severity::Info,
                "skins/c/geometry".to_owned()
            ),
        ]
    );
}

#[test]
fn a_type_that_is_neither_free_nor_paid_is_noted() {
    for (written, reported) in [
        ("\"free\"", false),
        ("\"paid\"", false),
        ("\"Free\"", true),
        ("\"\"", true),
        ("true", true),
        ("3", true),
        ("null", true),
    ] {
        let doc = parse(&pack(&skin(&format!(r#", "type": {written}"#))));
        let want: &[_] = if reported {
            &[(
                "core/invalid_value",
                Severity::Info,
                "skins/0/type".to_owned(),
            )]
        } else {
            &[]
        };
        assert_eq!(located(doc.diagnostics()), want, "{written}");
    }
}

fn refused(skins: Option<&[u8]>) -> Vec<(&'static str, Severity, String)> {
    SkinPack::load(skins, None, ["a.png"], &LoadContext::detached())
        .expect_err("rejected")
        .diagnostics
        .iter()
        .map(shown)
        .collect()
}

#[test]
fn a_pack_without_skins_json_is_refused() {
    assert_eq!(
        refused(None),
        [(
            "skin/not_found",
            Severity::Error,
            "Failed to load skinpack, skins.json not found".to_owned()
        )]
    );
}

#[test]
fn a_skins_json_that_is_no_json_is_refused() {
    assert_eq!(
        refused(Some(b"{ nope")),
        [(
            "skin/not_json",
            Severity::Error,
            "Failed to load skinpack, failed to parse manifest".to_owned()
        )]
    );
}

#[test]
fn a_skins_json_whose_root_is_no_object_is_refused() {
    for root in ["[]", "3", "null", "\"s\""] {
        assert_eq!(
            refused(Some(root.as_bytes())),
            [(
                "skin/not_object",
                Severity::Error,
                "Skin manifest failed to load.  Pack Name:  /nAuthor: , /nUUID: ".to_owned()
            )],
            "{root}"
        );
    }
}

#[test]
fn an_unknown_skin_member_is_noted() {
    let doc = parse(&pack(&skin(r#", "tag": 7"#)));
    assert_eq!(
        located(doc.diagnostics()),
        [(
            "core/unrecognized_field",
            Severity::Info,
            "skins/0/tag".to_owned()
        )]
    );
}

#[test]
fn a_skins_object_is_noted_and_its_non_object_member_refused() {
    let text = format!(
        r#"{{ "serialize_name": "p", "localization_name": "p", "skins": {{ "y": {}, "w": 4 }} }}"#,
        skin("")
    );
    assert_eq!(
        located(parse(&text).diagnostics()),
        [
            ("core/invalid_value", Severity::Info, "skins".to_owned()),
            (
                "skin/entry_not_object",
                Severity::Error,
                "skins/w".to_owned()
            ),
        ]
    );
}

#[test]
fn a_skins_scalar_is_noted() {
    for scalar in ["5", "\"s\"", "null", "true"] {
        let doc = parse(&format!(
            r#"{{ "serialize_name": "p", "localization_name": "p", "skins": {scalar} }}"#
        ));
        assert_eq!(
            located(doc.diagnostics()),
            [("core/invalid_value", Severity::Info, "skins".to_owned())],
            "{scalar}"
        );
    }
}

#[test]
fn a_path_of_1024_bytes_is_noted_for_the_texture_and_the_cape() {
    let long = "p".repeat(1024);
    let doc = parse(&pack(
        &skin(&format!(r#", "cape": "{long}""#)).replace("a.png", &long),
    ));
    assert_eq!(
        located(doc.diagnostics()),
        [
            (
                "core/invalid_value",
                Severity::Info,
                "skins/0/texture".to_owned(),
            ),
            (
                "core/invalid_value",
                Severity::Info,
                "skins/0/cape".to_owned(),
            ),
        ]
    );
}

#[test]
fn a_path_of_1023_bytes_is_not_noted() {
    let long = "p".repeat(1023);
    let doc = parse(&pack(
        &skin(&format!(r#", "cape": "{long}""#)).replace("a.png", &long),
    ));
    assert_eq!(located(doc.diagnostics()), []);
}

fn many_skins(count: usize) -> String {
    pack(&vec![skin(""); count].join(", "))
}

#[test]
fn eighty_skins_are_within_the_creator_rule() {
    assert_eq!(codes(parse(&many_skins(80)).diagnostics()), []);
}

#[test]
fn more_than_eighty_skins_break_the_creator_rule() {
    assert_eq!(
        located(parse(&many_skins(81)).diagnostics()),
        [(
            "core/skin_pack_creator_rule",
            Severity::Info,
            "skins".to_owned()
        )]
    );
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    bytes
}

fn breaks_the_rule(found: &Diagnostics) -> bool {
    codes(found) == [("core/skin_pack_creator_rule", Severity::Info)]
}

#[test]
fn only_a_64_by_64_or_128_by_128_texture_keeps_the_creator_rule() {
    for (width, height, fits) in [
        (64, 64, true),
        (128, 128, true),
        (64, 32, false),
        (32, 64, false),
        (128, 64, false),
        (256, 256, false),
    ] {
        assert_eq!(
            !breaks_the_rule(&check_texture(&png(width, height))),
            fits,
            "{width}x{height}"
        );
    }
}

#[test]
fn only_a_64_by_32_cape_keeps_the_creator_rule() {
    for (width, height, fits) in [
        (64, 64, false),
        (128, 128, false),
        (64, 32, true),
        (32, 64, false),
        (128, 64, false),
        (256, 256, false),
    ] {
        assert_eq!(
            !breaks_the_rule(&check_cape(&png(width, height))),
            fits,
            "{width}x{height}"
        );
    }
}

#[test]
fn bytes_that_are_no_png_are_not_judged() {
    assert_eq!(codes(&check_texture(b"not a png")), []);
}
