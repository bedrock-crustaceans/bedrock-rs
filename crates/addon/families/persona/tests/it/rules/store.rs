//! The findings of a piece's store-info file and of the texts that name it.

use bedrock_addon_core::diagnostic::{DiagnosticDetail, Severity, codes};
use bedrock_addon_family_persona::PersonaPiece;

use crate::common::{
    HAT_NAME, META, STORE, Watched, builtin_pack, hat, lines, load, meta, only, piece_pack,
    with_store,
};

/// The client ignores it in silence: an information of ours.
#[test]
fn a_store_info_that_is_no_json_object_is_ignored_and_told() {
    for store in ["{", "[]", "3", "", "null"] {
        let pieces = with_store(store);
        assert_eq!(
            lines(&pieces),
            [format!("info core/syntax {STORE}")],
            "{store}"
        );
        let piece = only(&pieces);
        assert!(piece.store_info.is_none());
        assert_eq!(piece.name_key(), "persona.a.title");
        assert_eq!(piece.thumbnail(), None);
    }
}

#[test]
fn a_store_info_that_cannot_be_read_is_ignored_and_told() {
    let pack = piece_pack(&[
        (META, &meta("")),
        (STORE, r#"{ "piece_store_name": "b" }"#),
        ("texts/en_US.lang", "persona.hat.title=Hat\n"),
    ]);
    let watched = Watched::new(&pack, &[STORE]);
    let pieces = PersonaPiece::load_all(&watched);
    // The game ignores it in silence: an information of ours.
    assert_eq!(lines(&pieces), [format!("info core/read_error {STORE}")]);
    assert_eq!(only(&pieces).name_key(), "persona.hat.title");
}

#[test]
fn a_thumbnail_that_names_no_texture_is_told() {
    for thumbnail in ["textures/y", "x", "textures/x.tga", "pieces/hat/x", ""] {
        let pieces = with_store(&format!(
            r#"{{ "piece_store_name": "b", "piece_thumbnail": "{thumbnail}" }}"#
        ));
        assert_eq!(
            lines(&pieces),
            [format!(
                "info core/unresolved_reference {STORE} piece_thumbnail"
            )],
            "{thumbnail}"
        );
    }
}

#[test]
fn a_store_info_without_a_store_name_blanks_the_name_and_leaves_it_untranslated() {
    let pieces = with_store(r#"{ "piece_thumbnail": "textures/x" }"#);
    assert_eq!(
        lines(&pieces),
        [
            format!("info core/missing_required_field {STORE} piece_store_name"),
            // The blank name has no translation.
            format!("info core/unresolved_lang_key {META}"),
        ]
    );
    assert_eq!(only(&pieces).name_key(), "persona..title");
}

#[test]
fn a_store_info_without_a_thumbnail_blanks_the_thumbnail() {
    let pieces = with_store(r#"{ "piece_store_name": "b" }"#);
    assert_eq!(
        lines(&pieces),
        [format!(
            "info core/missing_required_field {STORE} piece_thumbnail"
        )]
    );
    assert_eq!(only(&pieces).thumbnail(), Some(""));
}

#[test]
fn an_empty_store_info_blanks_both_members() {
    let pieces = with_store("{}");
    assert_eq!(
        lines(&pieces),
        [
            format!("info core/missing_required_field {STORE} piece_store_name"),
            format!("info core/missing_required_field {STORE} piece_thumbnail"),
            format!("info core/unresolved_lang_key {META}"),
        ]
    );
}

#[test]
fn a_store_name_of_another_json_type_is_not_a_missing_one() {
    // It has its own finding; the name is blank all the same.
    let pieces = with_store(r#"{ "piece_store_name": 1, "piece_thumbnail": "textures/x" }"#);
    assert_eq!(
        lines(&pieces),
        [
            format!("info core/invalid_type {STORE} piece_store_name"),
            format!("info core/unresolved_lang_key {META}"),
        ]
    );
    assert_eq!(only(&pieces).name_key(), "persona..title");
}

#[test]
fn a_null_thumbnail_is_absent_to_the_game() {
    let pieces = with_store(r#"{ "piece_store_name": "b", "piece_thumbnail": null }"#);
    assert_eq!(
        lines(&pieces),
        [format!(
            "info core/missing_required_field {STORE} piece_thumbnail"
        )]
    );
}

#[test]
fn an_unknown_member_of_a_store_info_is_kept_and_named() {
    let pieces =
        with_store(r#"{ "piece_store_name": "b", "piece_thumbnail": "textures/x", "price": 3 }"#);
    assert_eq!(
        lines(&pieces),
        [format!("info core/unrecognized_field {STORE} price")]
    );
    let store = only(&pieces).store_info.as_ref().unwrap().value();
    assert!(store.extra.get("price").is_some());
}

#[test]
fn a_piece_whose_texts_lack_en_us_has_them_ignored_and_told() {
    let other = hat(
        &meta(""),
        &[("texts/de_DE.lang", "persona.offer.title=Hut\n")],
    );
    assert_eq!(lines(&other), ["info core/ignored_file pieces/hat/texts"]);
    assert!(
        other
            .report()
            .any(|found| found.is(&codes::IGNORED_FILE) && found.severity == Severity::Info)
    );
    assert_eq!(only(&other).texts, None);
    assert_eq!(only(&other).offer_title, None);
}

/// The meta file of a hair piece named `wig`, which no text of the pack names.
const WIG: (&str, &str) = (
    META,
    r#"{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "wig", "piece_type": "persona_hair" }"#,
);

#[test]
fn a_name_no_text_translates_is_told_as_an_unresolved_lang_key() {
    let unnamed = piece_pack(&[WIG, ("texts/en_US.lang", HAT_NAME)]);
    let pieces = load(&unnamed);
    assert_eq!(
        lines(&pieces),
        [format!("info core/unresolved_lang_key {META}")]
    );
    let finding = pieces.report().next().unwrap();
    assert!(finding.is(&codes::UNRESOLVED_LANG_KEY));
    assert!(matches!(
        finding.detail.as_deref(),
        Some(DiagnosticDetail::Reference { id, .. }) if id == "persona.wig.title"
    ));
}

#[test]
fn a_pieces_own_texts_without_the_name_key_do_not_translate_it() {
    let other = piece_pack(&[WIG, ("pieces/hat/texts/en_US.lang", "persona.other=x\n")]);
    assert_eq!(
        lines(&load(&other)),
        [format!("info core/unresolved_lang_key {META}")]
    );
}

#[test]
fn a_piece_at_the_pack_root_is_shown_by_the_root_offer_title_and_another_piece_is_not() {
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
    assert_eq!(
        lines(&load(&pack)),
        ["info core/unresolved_lang_key pieces/cap/cap.meta.json"]
    );
}

#[test]
fn a_piece_at_the_pack_root_without_en_us_texts_is_told_as_unnamed() {
    let pack = builtin_pack(&[
        (
            "root.meta.json",
            r#"{ "piece_id": "4c8ae710-df2e-47cd-814d-cc7bf21a3d67", "piece_name": "hat", "piece_type": "persona_hair" }"#,
        ),
        ("texts/de_DE.lang", "persona.offer.title=Der Hut\n"),
    ]);
    assert_eq!(
        lines(&load(&pack)),
        ["info core/unresolved_lang_key root.meta.json"]
    );
}

#[test]
fn a_texts_file_with_another_case_is_told_as_an_ignored_folder() {
    let lower = load(&piece_pack(&[
        ("pieces/hat/hat.meta.json", &meta("")),
        ("pieces/hat/texts/en_us.lang", "persona.offer.title=A\n"),
        ("texts/en_US.lang", HAT_NAME),
    ]));
    assert_eq!(lines(&lower), ["info core/ignored_file pieces/hat/texts"]);
}
