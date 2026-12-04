//! How a pack's files become pieces: which files make a piece, how a piece is identified by the
//! pack it is in, and what a load returns whatever the order of the files.

use bedrock_addon_core::pack_identity::{PackIdVersion, PackPath};
use bedrock_addon_family_persona::{PackKind, PersonaPiece, PieceSource, PieceType, TESTING_PACK};
use bytes::Bytes;
use uuid::Uuid;

use crate::common::{
    FIRST, Files, NAMES, PIECE_PACK, SECOND, builtin_pack, lines, load, meta, only, piece_pack,
};
use bedrock_addon_core::pack_identity::PackType;

/// A pack whose files are listed last first.
struct Reversed<'a>(&'a Files);

impl PieceSource for Reversed<'_> {
    fn id(&self) -> &PackIdVersion {
        self.0.id()
    }

    fn name(&self) -> &str {
        self.0.name()
    }

    fn paths(&self) -> impl Iterator<Item = &PackPath> + '_ {
        let mut paths: Vec<&PackPath> = self.0.paths().collect();
        paths.reverse();
        paths.into_iter()
    }

    fn read(&self, path: &PackPath) -> Result<Bytes, std::io::ErrorKind> {
        self.0.read(path)
    }
}

#[test]
fn a_single_piece_is_identified_by_its_pack() {
    let pack = piece_pack(&[
        (
            "pieces/hat/hat.meta.json",
            &meta(r#""texture_sources": [{ "texture": "hat.png" }]"#),
        ),
        (
            "pieces/hat/hat.store_info.json",
            r#"{ "piece_store_name": "cool_hat", "piece_thumbnail": "textures/persona_thumbnails/hat" }"#,
        ),
        ("pieces/hat/hat.png", "png"),
        ("textures/persona_thumbnails/hat.png", "png"),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(pieces.kind, PackKind::PersonaPiece);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    let piece = only(&pieces);
    assert_eq!(piece.id, PIECE_PACK);
    assert_eq!(piece.directory.as_str(), "pieces/hat");
    assert_eq!(piece.piece_type(), PieceType::Hair);
    assert_eq!(piece.piece_type().value(), 14);
    assert_eq!(piece.name_key(), "persona.cool_hat.title");
    assert_eq!(
        piece.meta.origin().path.as_str(),
        "pieces/hat/hat.meta.json"
    );
    assert!(pieces.rejected.is_empty());
}

#[test]
fn a_piece_id_in_a_piece_pack_is_ignored_and_the_packs_uuid_identifies_the_piece() {
    let other = "11111111-2222-4333-8444-555555555555";
    let pack = piece_pack(&[
        (
            "pieces/hat/hat.meta.json",
            &meta(&format!(r#""piece_id": "{other}""#)),
        ),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    // The member is required from 1.26.40, so its being ignored is no finding.
    assert_eq!(lines(&pieces), Vec::<String>::new());
    assert_eq!(only(&pieces).id, PIECE_PACK);
}

#[test]
fn the_built_in_pack_identifies_pieces_by_their_piece_id() {
    let pack = builtin_pack(&[
        (
            "pieces/a/a.meta.json",
            &meta(&format!(r#""piece_id": "{FIRST}""#)),
        ),
        (
            "pieces/b/b.meta.json",
            &meta(&format!(r#""piece_id": "{SECOND}""#)),
        ),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(pieces.kind, PackKind::BuiltIn);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    let ids: Vec<Uuid> = pieces.pieces.iter().map(|piece| piece.id).collect();
    assert_eq!(
        ids,
        [
            Uuid::parse_str(FIRST).unwrap(),
            Uuid::parse_str(SECOND).unwrap()
        ]
    );
    assert_eq!(pieces.kept().count(), 2);
    assert_eq!(
        pieces
            .get(&Uuid::parse_str(SECOND).unwrap())
            .map(|piece| piece.directory.as_str()),
        Some("pieces/b")
    );
}

#[test]
fn the_testing_pack_identifies_pieces_by_their_piece_id_too() {
    let pack = Files::new(
        TESTING_PACK,
        PackType::Resource,
        &[
            (
                "pieces/a/a.meta.json",
                &meta(&format!(r#""piece_id": "{FIRST}""#)),
            ),
            ("texts/en_US.lang", NAMES),
        ],
    );
    let pieces = load(&pack);
    assert_eq!(pieces.kind, PackKind::BuiltIn);
    assert_eq!(only(&pieces).id, Uuid::parse_str(FIRST).unwrap());
}

#[test]
fn a_piece_folder_may_be_anywhere_and_at_any_depth() {
    let pack = builtin_pack(&[
        (
            "pieces/body/medium/medium.meta.json",
            &meta(&format!(r#""piece_id": "{FIRST}""#)),
        ),
        (
            "elsewhere/x.meta.json",
            &meta(&format!(r#""piece_id": "{SECOND}""#)),
        ),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    let directories: Vec<&str> = pieces
        .pieces
        .iter()
        .map(|piece| piece.directory.as_str())
        .collect();
    assert_eq!(directories, ["elsewhere", "pieces/body/medium"]);
}

#[test]
fn a_file_is_a_meta_file_by_its_suffix_alone() {
    let pack = piece_pack(&[
        ("pieces/steve_mouth/steve_mouth.meta.meta.json", &meta("")),
        ("pieces/steve_mouth/other.META.JSON", "[]"),
        ("pieces/steve_mouth/meta.json", "[]"),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    assert_eq!(
        only(&pieces).meta.origin().path.as_str(),
        "pieces/steve_mouth/steve_mouth.meta.meta.json"
    );
}

#[test]
fn a_geometry_file_is_found_by_its_suffix_letter_for_letter() {
    let pack = piece_pack(&[
        (
            "pieces/hat/hat.meta.json",
            &meta(r#""geometry_sources": [{ "geometry": "g" }]"#),
        ),
        ("pieces/hat/hat.GEOMETRY.json", r#"{ "g": {} }"#),
        ("pieces/hat/hat.geometry.JSON", r#"{ "g": {} }"#),
        ("pieces/hat/hat.Geometry.json", r#"{ "g": {} }"#),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert!(only(&pieces).geometry.is_none());
    // No geometry file to look the model up in.
    assert_eq!(
        lines(&pieces),
        [
            "error persona/geometry_name_not_found pieces/hat/hat.meta.json geometry_sources/0/geometry"
        ]
    );
    let exact = load(&piece_pack(&[
        ("pieces/hat/hat.meta.json", &meta("")),
        ("pieces/hat/hat.geometry.json", "{}"),
        ("texts/en_US.lang", NAMES),
    ]));
    assert!(only(&exact).geometry.is_some());
}

#[test]
fn a_store_info_file_is_found_by_its_suffix_letter_for_letter() {
    let pack = piece_pack(&[
        ("pieces/hat/hat.meta.json", &meta("")),
        ("pieces/hat/hat.STORE_INFO.json", "[]"),
        ("pieces/hat/hat.store_info.JSON", "[]"),
        ("pieces/hat/hat.Store_Info.json", "[]"),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert!(only(&pieces).store_info.is_none());
    assert_eq!(lines(&pieces), Vec::<String>::new());
}

#[test]
fn a_pieces_own_texts_are_found_by_folder_and_file_name_letter_for_letter() {
    let pack = piece_pack(&[
        ("pieces/hat/hat.meta.json", &meta("")),
        ("pieces/hat/Texts/en_US.lang", "persona.offer.title=A\n"),
        ("pieces/hat/TEXTS/en_US.lang", "persona.offer.title=B\n"),
        ("pieces/hat/texts/EN_US.LANG", "persona.offer.title=C\n"),
        ("texts/en_US.lang", NAMES),
    ]);
    let piece = only(&load(&pack)).texts.clone();
    assert_eq!(piece, None);
    let exact = load(&piece_pack(&[
        ("pieces/hat/hat.meta.json", &meta("")),
        ("pieces/hat/texts/en_US.lang", "persona.offer.title=A\n"),
    ]));
    assert_eq!(only(&exact).offer_title.as_deref(), Some("A"));
}

#[test]
fn a_texts_file_with_another_case_is_no_pieces_own_text_file() {
    // `en_us.lang` in a folder `texts` is a text file of the folder, and not the one the client
    // keys on.
    let lower = load(&piece_pack(&[
        ("pieces/hat/hat.meta.json", &meta("")),
        ("pieces/hat/texts/en_us.lang", "persona.offer.title=A\n"),
        ("texts/en_US.lang", NAMES),
    ]));
    assert_eq!(only(&lower).offer_title, None);
}

#[test]
fn the_packs_names_are_read_from_the_root_texts_folder_letter_for_letter() {
    // The pack's own names: a root folder `Texts` holds none of them.
    let names = load(&piece_pack(&[
        ("pieces/hat/hat.meta.json", &meta("")),
        ("Texts/en_US.lang", NAMES),
        ("texts/en_US.LANG", NAMES),
    ]));
    assert_eq!(
        lines(&names),
        ["info core/unresolved_lang_key pieces/hat/hat.meta.json"]
    );
}

#[test]
fn the_load_is_the_same_whatever_order_the_files_come_in() {
    let files = [
        (
            "pieces/a/a.meta.json",
            meta(&format!(r#""piece_id": "{FIRST}""#)),
        ),
        (
            "pieces/b/b.meta.json",
            meta(&format!(r#""piece_id": "{FIRST}""#)),
        ),
        ("pieces/b/c.meta.json", meta("")),
        ("pieces/c/c.geometry.json", "{}".to_owned()),
    ];
    let forward: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    let pack = builtin_pack(&forward);
    let one = load(&pack);
    let other = PersonaPiece::load_all(&Reversed(&pack));
    assert_eq!(format!("{one:?}"), format!("{other:?}"));
    assert!(!lines(&one).is_empty());
}
