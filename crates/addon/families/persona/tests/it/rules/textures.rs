//! The image members of a meta file looked up in the piece's folder.

use bedrock_addon_core::diagnostic::{DiagnosticDetail, Severity};

use crate::common::{HAT_NAME, META, hat, lines, load, meta, piece_pack};

// ---- textures -----------------------------------------------------------------------------

#[test]
fn a_texture_that_is_no_file_of_the_folder_is_told() {
    let pieces = hat(
        &meta(r#""texture_sources": [{ "texture": "nope.png" }]"#),
        &[("hat.png", "png")],
    );
    assert_eq!(
        lines(&pieces),
        [format!(
            "info core/unresolved_reference {META} texture_sources/0/texture"
        )]
    );
    let finding = pieces.report().next().unwrap();
    assert!(matches!(
        finding.detail.as_deref(),
        Some(DiagnosticDetail::Reference { kind: "texture", id, .. }) if id == "nope.png"
    ));
    // The game only asserts in a developer build: an information of ours.
    assert_eq!(finding.severity, Severity::Info);
}

#[test]
fn a_texture_resolves_with_or_without_an_image_extension() {
    for file in ["hat", "hat.tga", "hat.png", "hat.jpg", "hat.jpeg"] {
        let pieces = hat(
            &meta(r#""texture_sources": [{ "texture": "hat" }]"#),
            &[(file, "image")],
        );
        assert_eq!(lines(&pieces), Vec::<String>::new(), "{file}");
    }
}

#[test]
fn a_texture_does_not_resolve_to_another_extension_case_or_place() {
    for file in [
        "hat.gif",
        "hat.PNG",
        "Hat.png",
        "sub/hat.png",
        "hat.png.png",
    ] {
        let pieces = hat(
            &meta(r#""texture_sources": [{ "texture": "hat" }]"#),
            &[(file, "image")],
        );
        assert_eq!(
            lines(&pieces),
            [format!(
                "info core/unresolved_reference {META} texture_sources/0/texture"
            )],
            "{file}"
        );
    }
}

#[test]
fn a_texture_name_is_relative_to_the_pieces_folder() {
    // A file of that name elsewhere is another.
    let pack = piece_pack(&[
        (META, &meta(r#""texture_sources": [{ "texture": "hat" }]"#)),
        ("pieces/other/hat.png", "png"),
        ("hat.png", "png"),
        ("texts/en_US.lang", HAT_NAME),
    ]);
    assert_eq!(
        lines(&load(&pack)),
        [format!(
            "info core/unresolved_reference {META} texture_sources/0/texture"
        )]
    );
}

#[test]
fn a_texture_in_a_folder_below_the_piece_resolves() {
    let pieces = hat(
        &meta(r#""texture_sources": [{ "texture": "sub/hat" }]"#),
        &[("sub/hat.png", "png")],
    );
    assert_eq!(lines(&pieces), Vec::<String>::new());
}

#[test]
fn every_image_member_that_names_no_file_is_told() {
    let none = hat(&meta(MEMBERS), &[GEOMETRY]);
    let at = |member: &str| format!("info core/unresolved_reference {META} {member}");
    assert_eq!(
        lines(&none),
        [
            at("clothing_map"),
            at("face_clothing_map"),
            at("texture_sources/0/texture"),
            at("texture_sources/0/tint_map"),
            at("texture_sources/1/texture"),
            at("texture_sources/1/tint_map"),
            at("geometry_sources/0/texture"),
            at("geometry_sources/0/tint_map"),
        ]
    );
}

#[test]
fn every_image_member_that_names_a_file_is_found() {
    let all = hat(
        &meta(MEMBERS),
        &[
            GEOMETRY,
            ("c.png", ""),
            ("f.tga", ""),
            ("t0.png", ""),
            ("m0.tga", ""),
            ("t1.jpg", ""),
            ("m1.jpeg", ""),
            ("t2", ""),
            ("m2.png", ""),
        ],
    );
    assert_eq!(lines(&all), Vec::<String>::new());
}

#[test]
fn an_entry_the_game_skips_has_nothing_to_look_up() {
    // The entry is already told as skipped: its tint map is never read.
    let pieces = hat(
        &meta(r#""texture_sources": [{ "texture": "", "tint_map": "nope" }]"#),
        &[],
    );
    assert_eq!(
        lines(&pieces),
        [format!(
            "info core/missing_required_field {META} texture_sources/0"
        )]
    );
}

/// A piece whose every image member names a file.
const MEMBERS: &str = r#""clothing_map": "c", "face_clothing_map": "f", "texture_sources": [{ "texture": "t0", "tint_map": "m0" }, { "texture": "t1", "tint_map": "m1" }], "geometry_sources": [{ "geometry": "g", "texture": "t2", "tint_map": "m2" }]"#;

/// The geometry file of that piece.
const GEOMETRY: (&str, &str) = ("hat.geometry.json", r#"{ "g": {} }"#);
