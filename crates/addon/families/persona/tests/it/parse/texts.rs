//! The texts of a piece: its own `texts/en_US.lang`, the pack's names that title it, and what a
//! piece at the pack root takes from the root texts.

use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_persona::PersonaPiece;

use crate::common::{HAT_NAME, META, builtin_pack, hat, lines, load, meta, only, piece_pack};

/// The meta file of a hair piece named `wig`, which no text of the pack names.
const PIECE: (&str, &str) = (
    META,
    r#"{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "wig", "piece_type": "persona_hair" }"#,
);

#[test]
fn a_piece_with_its_own_en_us_texts_takes_its_offer_title_from_them() {
    let own = hat(
        &meta(""),
        &[
            ("texts/de_DE.lang", "persona.offer.title=Hut\n"),
            ("texts/en_US.lang", "persona.offer.title=Hat of hats\n"),
        ],
    );
    assert_eq!(lines(&own), Vec::<String>::new());
    assert_eq!(
        only(&own).texts.as_ref().map(PackPath::as_str),
        Some("pieces/hat/texts")
    );
    assert_eq!(only(&own).offer_title.as_deref(), Some("Hat of hats"));
}

#[test]
fn any_lang_file_of_the_pack_names_a_piece() {
    let named = piece_pack(&[
        PIECE,
        ("texts/en_US.lang", HAT_NAME),
        (
            "texts/de_DE.lang",
            "## a comment\n\npersona.wig.title=Per\u{fc}cke\t# note\n",
        ),
    ]);
    assert_eq!(lines(&load(&named)), Vec::<String>::new());
}

#[test]
fn a_text_the_caller_supplies_names_a_piece() {
    let unnamed = piece_pack(&[PIECE, ("texts/en_US.lang", HAT_NAME)]);
    let supplied =
        PersonaPiece::load_all_with_texts(&unnamed, &[b"a=b\n", b"persona.wig.title=Wig\n"]);
    assert_eq!(lines(&supplied), Vec::<String>::new());
}

#[test]
fn the_offer_title_of_a_pieces_own_texts_names_it() {
    let own = piece_pack(&[
        PIECE,
        ("pieces/hat/texts/en_US.lang", "persona.offer.title=Wig\n"),
    ]);
    let pieces = load(&own);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    assert_eq!(only(&pieces).offer_title.as_deref(), Some("Wig"));
}

#[test]
fn a_piece_at_the_pack_root_looks_its_files_up_there() {
    let pack = builtin_pack(&[
        (
            "root.meta.json",
            r#"{ "piece_id": "4c8ae710-df2e-47cd-814d-cc7bf21a3d67", "piece_name": "hat", "piece_type": "persona_emote", "texture_sources": [{ "texture": "hat" }], "animation_sources": [{ "name": "animation.wave", "animationFile": "wave.animation.json" }] }"#,
        ),
        ("hat.png", "png"),
        (
            "wave.animation.json",
            r#"{ "animations": { "animation.wave": {} } }"#,
        ),
        ("texts/en_US.lang", "persona.hat.title=Hat\n"),
    ]);
    let pieces = load(&pack);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    let piece = only(&pieces);
    assert_eq!(piece.directory.as_str(), "");
    assert_eq!(piece.animations[0].file.as_str(), "wave.animation.json");
    // The pack's `texts/en_US.lang` is the root piece's own.
    assert_eq!(piece.texts.as_ref().map(PackPath::as_str), Some("texts"));
    assert_eq!(piece.offer_title, None);
}

#[test]
fn the_root_texts_are_the_own_texts_of_a_piece_at_the_pack_root() {
    // `texts/en_US.lang` fills the `loc` slot of its grandparent, which for the pack's own
    // `texts/` is the pack root.
    let pack = builtin_pack(&[
        (
            "root.meta.json",
            r#"{ "piece_id": "4c8ae710-df2e-47cd-814d-cc7bf21a3d67", "piece_name": "hat", "piece_type": "persona_hair" }"#,
        ),
        (
            "pieces/cap/cap.meta.json",
            r#"{ "piece_id": "5c8ae710-df2e-47cd-814d-cc7bf21a3d67", "piece_name": "cap", "piece_type": "persona_hair" }"#,
        ),
        ("texts/en_US.lang", "persona.offer.title=The Hat\n"),
    ]);
    let pieces = load(&pack);
    let root = &pieces.pieces[0];
    assert_eq!(root.directory.as_str(), "");
    assert_eq!(root.texts.as_ref().map(PackPath::as_str), Some("texts"));
    assert_eq!(root.offer_title.as_deref(), Some("The Hat"));
    // A piece of another folder has no texts of its own.
    let cap = &pieces.pieces[1];
    assert_eq!(cap.texts, None);
    assert_eq!(cap.offer_title, None);
}

#[test]
fn without_an_en_us_file_the_root_texts_are_no_pieces_own() {
    let pack = builtin_pack(&[
        (
            "root.meta.json",
            r#"{ "piece_id": "4c8ae710-df2e-47cd-814d-cc7bf21a3d67", "piece_name": "hat", "piece_type": "persona_hair" }"#,
        ),
        ("texts/de_DE.lang", "persona.offer.title=Der Hut\n"),
    ]);
    let pieces = load(&pack);
    assert_eq!(only(&pieces).texts, None);
    assert_eq!(only(&pieces).offer_title, None);
}
