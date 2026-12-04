//! The findings of a meta file's members: what is refused, what is only told, and the single
//! finding a member that failed its type has.

use bedrock_addon_core::diagnostic::DiagnosticDetail;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::{PackIdVersion, PackPath};
use bedrock_addon_family_persona::{
    HexColor, PersonaPiece, PieceMetadata, PieceSource, TintColorOrString,
};
use bytes::Bytes;

use crate::common::{
    Files, META, first, found, hat, hat_with, lines, load_hat, message, meta, piece_pack, refused,
    value,
};
use bedrock_addon_core::document::Content as _;

/// The pack-wide name of the piece every test here builds.
const NAMES: &str = "persona.hat.title=Hat\n";

const NOT_PARSED: &str = "Could not parse metafile json file pieces/hat/hat.meta.json";

#[test]
fn a_sub_type_the_enum_lacks_invalidates_the_piece() {
    // 1.26.40+ binds the sub-type to the piece-type enum: the empty text, an unknown name and
    // a one-sided type are each refused.
    for sub_type in [r#""""#, r#""persona_hat""#, r#""persona_left_arm""#] {
        let pieces = hat_with(&format!(r#""piece_sub_type": {sub_type}"#));
        assert_eq!(
            refused(&pieces),
            ["error core/invalid_enum_line piece_sub_type"],
            "{sub_type}"
        );
    }
}

#[test]
fn an_unknown_member_is_told_at_the_top_level_and_in_an_entry() {
    // 1.26.20 ignored it; under 0xfffc it is an error.
    let pieces = hat_with(r#""foo": 1, "texture_sources": [{ "texture": "", "bar": [2] }]"#);
    assert_eq!(
        refused(&pieces),
        [
            "error core/unrecognized_field foo",
            "error core/unrecognized_field texture_sources/0/bar",
        ]
    );
}

#[test]
fn a_member_named_extra_is_an_unknown_member() {
    let pieces = hat_with(r#""extra": { "piece_name": "x" }"#);
    assert_eq!(refused(&pieces), ["error core/unrecognized_field extra"]);
}

#[test]
fn a_tint_of_another_json_type_than_text_or_channels_invalidates_the_piece() {
    // `variant<TintColor, string>`: any other JSON type is `0x8`, the piece is refused.
    for wrong in ["5", "true", "[]", r##"["#ff0000"]"##, "null"] {
        for member in ["tint_color", "tint_base_color"] {
            let pieces = hat_with(&format!(r#""{member}": {wrong}"#));
            assert_eq!(
                refused(&pieces),
                [format!("error core/invalid_type {member}")],
                "{wrong}"
            );
        }
    }
}

#[test]
fn a_tint_channel_that_is_no_text_invalidates_the_piece() {
    let pieces = hat_with(r##""tint_color": { "r_color": 5, "g_color": "#00ff00", "x": 1 }"##);
    assert_eq!(
        refused(&pieces),
        [
            "error core/invalid_type tint_color/r_color",
            "error core/unrecognized_field tint_color/x"
        ]
    );
}

#[test]
fn a_colour_that_is_no_hex_colour_is_told_and_kept_as_written() {
    let pieces = hat_with(r#""tint_color": { "r_color": "red" }"#);
    assert_eq!(
        found(&pieces),
        ["info core/invalid_value tint_color/r_color"]
    );
    let Some(TintColorOrString::Channels(tint)) = &value(&pieces).tint_color else {
        panic!();
    };
    assert_eq!(tint.r_color, Some(HexColor("red".to_owned())));
}

#[test]
fn every_malformed_hex_text_is_told_wherever_a_colour_is_written() {
    for bad in [
        "#",
        "#12345",
        "#1234567",
        "#123456789",
        "#12345g",
        "123456",
        "1234567",
        "#12 456",
        " #123456",
    ] {
        for (members, at) in [
            (format!(r#""tint_color": "{bad}""#), "tint_color"),
            (
                format!(r#""tint_base_color": {{ "a_color": "{bad}" }}"#),
                "tint_base_color/a_color",
            ),
            (
                format!(r#""tint_color": {{ "g_color": "{bad}" }}"#),
                "tint_color/g_color",
            ),
            (
                format!(r#""tint_color": {{ "b_color": "{bad}" }}"#),
                "tint_color/b_color",
            ),
        ] {
            assert_eq!(
                found(&hat_with(&members)),
                [format!("info core/invalid_value {at}")],
                "{bad:?}"
            );
        }
    }
}

#[test]
fn a_zone_of_another_json_type_than_text_or_list_invalidates_the_piece() {
    // `variant<vector<string>, string>`: any other JSON type is `0x8`, the piece is refused.
    for wrong in ["3", "true", "{}", "null"] {
        let pieces = hat_with(&format!(r#""zone": {wrong}"#));
        assert_eq!(
            refused(&pieces),
            ["error core/invalid_type zone"],
            "{wrong}"
        );
    }
}

#[test]
fn a_zone_list_with_an_entry_that_is_no_text_invalidates_the_piece() {
    let mixed = hat_with(r#""zone": ["a", 3, "c"]"#);
    assert_eq!(refused(&mixed), ["error core/invalid_type zone/1"]);
}

#[test]
fn the_zone_of_a_geometry_source_of_the_wrong_type_invalidates_the_piece() {
    let source = hat_with(r#""geometry_sources": [{ "geometry": "g", "zone": 3 }]"#);
    assert_eq!(
        refused(&source),
        ["error core/invalid_type geometry_sources/0/zone"]
    );
}

#[test]
fn a_member_of_the_wrong_json_type_invalidates_the_piece() {
    // 1.26.20 converted (the JSON library's string, bool and int conversions) in silence; the 1.26.40+
    // reader refuses the member.
    for (member, wrong) in [
        ("piece_id", "5"),
        ("piece_name", "5"),
        ("piece_name", "[]"),
        ("piece_type", "14"),
        ("piece_sub_type", "true"),
        ("body_variant", "2"),
        ("clothing_map", "{}"),
        ("face_clothing_map", "1.5"),
        ("allow_tint_override", r#""true""#),
        ("allow_tint_override", "1"),
        ("texture_sources", "{}"),
        ("texture_sources", r#""hat""#),
        ("geometry_sources", "7"),
        ("animation_sources", r#"{ "name": "a" }"#),
    ] {
        let pieces = load_hat(&format!(
            r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_hair", "{member}": {wrong} }}"#
        ));
        assert_eq!(
            refused(&pieces),
            [format!("error core/invalid_type {member}")],
            "{member}: {wrong}"
        );
    }
}

#[test]
fn a_member_that_failed_its_type_is_not_also_reported_missing() {
    // A member the reader did not take is not also a missing one: no missing-member
    // finding for a `piece_type` or a `texture` that is a number, no model-not-found finding
    // for a `geometry` that is one.
    let pieces = load_hat(
        r#"{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": 14 }"#,
    );
    assert_eq!(refused(&pieces), ["error core/invalid_type piece_type"]);

    let pieces = hat_with(r#""texture_sources": [{ "texture": 5 }]"#);
    assert_eq!(
        refused(&pieces),
        ["error core/invalid_type texture_sources/0/texture"]
    );
    let pieces =
        hat_with(r#""geometry_sources": [{ "geometry": "g", "texture": 5, "frames": 2 }]"#);
    assert_eq!(
        refused(&pieces),
        ["error core/invalid_type geometry_sources/0/texture"]
    );
    for wrong in ["5", "null"] {
        let pieces = hat_with(&format!(
            r#""geometry_sources": [{{ "geometry": {wrong} }}]"#
        ));
        assert_eq!(
            refused(&pieces),
            ["error core/invalid_type geometry_sources/0/geometry"],
            "{wrong}"
        );
    }
}

#[test]
fn a_null_member_is_a_member_of_the_wrong_type() {
    // 1.26.20 read `null` as absent; the 1.26.40+ reader finds the
    // member and its type refuses `null`.
    let pieces = hat_with(
        r#""piece_sub_type": null, "body_variant": null, "zone": null, "texture_sources": null, "tint_color": null, "color_swatches": null, "allow_tint_override": null"#,
    );
    assert_eq!(
        refused(&pieces),
        [
            "error core/invalid_type piece_sub_type",
            "error core/invalid_type body_variant",
            "error core/invalid_type zone",
            "error core/invalid_type texture_sources",
            "error core/invalid_type tint_color",
            "error core/unrecognized_field color_swatches",
            "error core/invalid_type allow_tint_override",
        ]
    );
}

#[test]
fn the_members_of_an_entry_are_typed_too() {
    let pieces = hat(
        &meta(
            r#""texture_sources": [{ "texture": "hat", "tint_map": 1, "animated": "yes", "frames": "2", "use_face_uv": 1 }], "geometry_sources": [{ "geometry": 1, "arm_size": 1, "body_size": 2, "side": 3, "is_face": 1, "texture": 4, "tint_map": 5, "animated": 6, "frames": true }], "animation_sources": [{ "name": 1, "animationFile": 2 }]"#,
        ),
        &[("hat.png", "png")],
    );
    let expected: Vec<String> = [
        "texture_sources/0/tint_map",
        "texture_sources/0/animated",
        "texture_sources/0/frames",
        "texture_sources/0/use_face_uv",
        "geometry_sources/0/geometry",
        "geometry_sources/0/arm_size",
        "geometry_sources/0/body_size",
        "geometry_sources/0/side",
        "geometry_sources/0/is_face",
        "geometry_sources/0/texture",
        "geometry_sources/0/tint_map",
        "geometry_sources/0/animated",
        "geometry_sources/0/frames",
        "animation_sources/0/name",
        "animation_sources/0/animationFile",
    ]
    .iter()
    .map(|member| format!("error core/invalid_type {member}"))
    .collect();
    assert_eq!(refused(&pieces), expected);
}

#[test]
fn an_entry_that_is_no_object_invalidates_the_piece() {
    for member in ["texture_sources", "geometry_sources", "animation_sources"] {
        let pieces = hat(&meta(&format!(r#""{member}": [{{}}, 3]"#)), &[]);
        // The list's one finding is its bad entry, the earlier entry's dropped.
        assert_eq!(
            refused(&pieces),
            [format!("error core/invalid_type {member}/1")],
            "{member}"
        );
    }
}

#[test]
fn a_list_with_a_bad_entry_has_the_one_finding_of_that_entry() {
    // Nothing is said about the entries before the bad one or after it.
    for (list, bad) in [
        (
            r#""texture_sources": [{ "foo": 1, "texture": "" }, 3, { "bar": 1 }]"#,
            "texture_sources/1",
        ),
        (
            r#""texture_sources": [3, { "foo": 1, "texture": "" }]"#,
            "texture_sources/0",
        ),
        (
            r#""geometry_sources": [{ "geometry": "g", "side": "up", "arm_size": "thin", "texture": "" }, []]"#,
            "geometry_sources/1",
        ),
        (
            r#""animation_sources": [{ "name": 1, "more": 2 }, "wave"]"#,
            "animation_sources/1",
        ),
        (r#""zone": ["head", 3]"#, "zone/1"),
    ] {
        let pieces = hat_with(list);
        assert_eq!(
            refused(&pieces),
            [format!("error core/invalid_type {bad}")],
            "{list}"
        );
        assert_eq!(pieces.rejected[0].diagnostics.len(), 2, "{list}");
    }
}

#[test]
fn a_number_past_a_double_in_a_list_with_a_bad_entry_keeps_its_finding() {
    // Before the bad entry and after it: the file holds another number than the author wrote
    // there, which is said of the file, not of an entry the model lacks.
    let pieces =
        hat_with(r#""texture_sources": [{ "texture": "", "foo": 1e999 }, 3, { "bar": -1e999 }]"#);
    assert_eq!(
        refused(&pieces),
        ["error core/invalid_type texture_sources/1"]
    );
    let told: Vec<String> = lines(&pieces)
        .into_iter()
        .filter(|line| line.starts_with("info core/invalid_value"))
        .map(|line| line.replace(&format!(" {META}"), ""))
        .collect();
    assert_eq!(
        told,
        [
            "info core/invalid_value texture_sources/0/foo",
            "info core/invalid_value texture_sources/2/bar",
        ]
    );
}

#[test]
fn a_list_every_entry_of_which_is_read_keeps_the_findings_of_each() {
    let pieces = hat_with(r#""texture_sources": [{ "foo": 1, "texture": "" }, { "bar": 1 }]"#);
    assert_eq!(
        refused(&pieces),
        [
            "error core/unrecognized_field texture_sources/0/foo",
            "error core/unrecognized_field texture_sources/1/bar",
            "error core/missing_required_field texture_sources/1/texture",
        ]
    );
}

#[test]
fn frames_that_are_no_whole_number_of_32_bits_invalidate_the_piece() {
    // `optional<int>`: any other spelling is `0x8` and the piece is refused (1.26.20 read it
    // with the JSON library's int conversion).
    for frames in [
        "2147483648",
        "-2147483649",
        "2.5",
        "2.0",
        "1e39",
        "1e999",
        "-1e999",
        "18446744073709551616",
        "null",
        "true",
        r#""2""#,
    ] {
        let pieces = hat(
            &meta(&format!(
                r#""texture_sources": [{{ "texture": "hat", "frames": {frames} }}]"#
            )),
            &[("hat.png", "png")],
        );
        assert_eq!(
            refused(&pieces),
            ["error core/invalid_type texture_sources/0/frames"],
            "{frames}"
        );
    }
}

#[test]
fn is_face_as_a_boolean_invalidates_the_piece() {
    for flag in ["true", "false"] {
        let pieces = hat_with(&format!(
            r#""geometry_sources": [{{ "geometry": "g", "is_face": {flag} }}]"#
        ));
        assert_eq!(
            refused(&pieces),
            ["error core/invalid_type geometry_sources/0/is_face"]
        );
    }
}

#[test]
fn use_face_uv_is_no_member_of_a_geometry_source() {
    let pieces = hat(
        &meta(r#""geometry_sources": [{ "geometry": "geometry.hat", "use_face_uv": true }]"#),
        &[("hat.geometry.json", r#"{ "geometry.hat": {} }"#)],
    );
    assert_eq!(
        refused(&pieces),
        ["error core/unrecognized_field geometry_sources/0/use_face_uv"]
    );
}

#[test]
fn an_entry_with_an_empty_texture_is_told_as_missing() {
    // `texture` is required from 1.26.40 (`strict`); an empty one is a texture the builder skips.
    let pieces = hat(
        &meta(
            r#""texture_sources": [{ "texture": "", "tint_map": "x_tintmap" }, { "texture": "hat" }]"#,
        ),
        &[("hat.png", "png")],
    );
    assert_eq!(
        found(&pieces),
        ["info core/missing_required_field texture_sources/0"]
    );
}

#[test]
fn a_geometry_source_that_sets_a_texture_member_but_no_texture_is_told_as_missing() {
    let pieces = hat(
        &meta(
            r#""geometry_sources": [{ "geometry": "geometry.hat" }, { "geometry": "geometry.hat", "tint_map": "t" }, { "geometry": "geometry.hat", "texture": "" }, { "geometry": "geometry.hat", "frames": 2 }, { "geometry": "geometry.hat", "animated": true }, { "geometry": "geometry.hat", "texture": "hat", "tint_map": "hat" }]"#,
        ),
        &[
            ("hat.png", "png"),
            ("hat.geometry.json", r#"{ "geometry.hat": {} }"#),
        ],
    );
    assert_eq!(
        found(&pieces),
        [
            "info core/missing_required_field geometry_sources/1",
            "info core/missing_required_field geometry_sources/2",
            "info core/missing_required_field geometry_sources/3",
            "info core/missing_required_field geometry_sources/4",
        ]
    );
}

#[test]
fn a_meta_file_that_is_no_json_object_is_skipped_with_the_games_line() {
    for text in [
        "[]",
        r#"{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat""#,
        "3",
        r#""hat""#,
        "null",
        "",
        "{ a }",
    ] {
        let pieces = load_hat(text);
        assert!(pieces.pieces.is_empty(), "{text}");
        assert_eq!(found(&pieces), ["error persona/meta_not_parsed"], "{text}");
        let finding = first(&pieces, "persona/meta_not_parsed");
        assert_eq!(message(&finding), NOT_PARSED);
        assert_eq!(pieces.rejected.len(), 1);
        assert_eq!(pieces.rejected[0].origin.path.as_str(), META);
        assert!(pieces.rejected[0].diagnostics.has_errors());
    }
}

#[test]
fn a_meta_file_that_is_no_json_object_is_refused_the_same_way_on_its_own() {
    let rejected = PieceMetadata::parse(
        &PackPath::from_static(META),
        b"[]",
        &LoadContext::detached(),
    )
    .unwrap_err();
    assert_eq!(rejected.diagnostics.len(), 1);
    assert_eq!(
        message(rejected.diagnostics.first_error().unwrap()),
        NOT_PARSED
    );
}

#[test]
fn content_after_the_root_object_is_told_and_ignored() {
    let text = format!("\u{feff}{} trailing", meta(""));
    let pieces = load_hat(&text);
    assert_eq!(found(&pieces), ["info core/syntax"]);
    assert_eq!(value(&pieces).piece_name.as_deref(), Some("hat"));
    let finding = first(&pieces, "core/syntax");
    let span = finding.location.span.expect("the content's place");
    let start = span.offset as usize;
    assert_eq!(
        &text.as_bytes()[start..start + span.len as usize],
        b"trailing"
    );
}

/// A pack whose meta file cannot be read.
struct Unreadable<'a>(&'a Files);

impl PieceSource for Unreadable<'_> {
    fn id(&self) -> &PackIdVersion {
        self.0.id()
    }

    fn name(&self) -> &str {
        self.0.name()
    }

    fn paths(&self) -> impl Iterator<Item = &PackPath> + '_ {
        self.0.paths()
    }

    fn read(&self, path: &PackPath) -> Result<Bytes, std::io::ErrorKind> {
        if path.as_str() == META {
            Err(std::io::ErrorKind::PermissionDenied)
        } else {
            self.0.read(path)
        }
    }
}

#[test]
fn a_meta_file_that_cannot_be_read_is_skipped() {
    let pack = piece_pack(&[(META, &meta("")), ("texts/en_US.lang", NAMES)]);
    let pieces = PersonaPiece::load_all(&Unreadable(&pack));
    assert!(pieces.pieces.is_empty());
    assert_eq!(found(&pieces), ["error persona/meta_not_found"]);
    let finding = first(&pieces, "persona/meta_not_found");
    assert!(
        finding.code.id() == "persona/meta_not_found"
            && matches!(
                finding.detail.as_deref(),
                Some(DiagnosticDetail::Io(std::io::ErrorKind::PermissionDenied))
            )
    );
    assert_eq!(
        message(&finding),
        "Could not find expected metafile json file pieces/hat/hat.meta.json"
    );
    assert_eq!(pieces.rejected.len(), 1);
}
