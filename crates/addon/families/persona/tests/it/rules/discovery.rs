//! Which folders and files of a pack make pieces: the pack kinds that read piece files at all,
//! a folder without a meta file, and two meta files in one folder.

use bedrock_addon_family_persona::{PackKind, PieceType};

use crate::common::{
    NAMES, behavior_pack, builtin_pack, lines, load, meta, only, ordinary_pack, piece_pack,
};

#[test]
fn piece_files_in_an_ordinary_resource_pack_are_not_read() {
    let pack = ordinary_pack(&[
        ("pieces/x/x.meta.json", "this is never parsed"),
        ("pieces/x/x.store_info.json", "{}"),
        ("pieces/x/x.geometry.json", "{}"),
        ("pieces/x/x.png", "png"),
        ("pieces/x/texts/en_US.lang", "a=b\n"),
        ("models/entity/x.geometry.json", "{}"),
        ("models/x.meta.json", "{}"),
    ]);
    let pieces = load(&pack);
    assert_eq!(pieces.kind, PackKind::Ordinary);
    assert!(pieces.pieces.is_empty());
    assert!(pieces.rejected.is_empty());
    assert_eq!(
        lines(&pieces),
        [
            "info core/ignored_file pieces/x/x.geometry.json",
            "info core/ignored_file pieces/x/x.meta.json",
            "info core/ignored_file pieces/x/x.store_info.json",
        ]
    );
}

#[test]
fn piece_files_in_a_behavior_pack_are_not_read_either() {
    let pack = behavior_pack(&[("pieces/x/x.meta.json", "{}")]);
    let pieces = load(&pack);
    assert_eq!(pieces.kind, PackKind::Ordinary);
    assert_eq!(
        lines(&pieces),
        ["info core/ignored_file pieces/x/x.meta.json"]
    );
}

#[test]
fn a_folder_without_a_meta_file_is_no_piece_and_is_told() {
    let pack = piece_pack(&[
        ("pieces/x/x.geometry.json", "{}"),
        ("pieces/x/x.store_info.json", "{}"),
        ("pieces/y/y.store_info.json", "{}"),
        ("pieces/z/texts/en_US.lang", "a=b\n"),
        ("pieces/w/w.geometry.json", "{}"),
        // Neither a picture nor a translation of another language makes a folder a piece's.
        ("pieces/v/v.png", "png"),
        ("pieces/u/texts/de_DE.lang", "a=b\n"),
        // The pack's own names are no piece's.
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert!(pieces.pieces.is_empty());
    assert_eq!(
        lines(&pieces),
        [
            "info core/missing_required_field pieces/w",
            "info core/missing_required_field pieces/x",
            "info core/missing_required_field pieces/y",
            "info core/missing_required_field pieces/z",
        ]
    );
}

#[test]
fn a_folder_with_only_wrongly_cased_companion_files_is_no_piece_and_is_not_told() {
    // None of these makes a folder a piece's: the suffixes are matched letter for letter.
    let pieces = load(&piece_pack(&[
        ("pieces/x/x.GEOMETRY.json", "{}"),
        ("pieces/y/y.STORE_INFO.json", "{}"),
        ("pieces/z/Texts/en_US.lang", "a=b\n"),
        ("texts/en_US.lang", NAMES),
    ]));
    assert!(pieces.pieces.is_empty());
    assert_eq!(lines(&pieces), Vec::<String>::new());
}

#[test]
fn a_folder_without_a_meta_file_is_told_once_and_has_no_texts_to_report() {
    // The texts of a folder are a piece's: a folder the client makes no piece of is reported
    // once, as a folder without a meta file.
    let pack = piece_pack(&[
        ("pieces/x/x.geometry.json", "{}"),
        ("pieces/x/texts/de_DE.lang", "a=b\n"),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(
        lines(&pieces),
        ["info core/missing_required_field pieces/x"]
    );
}

#[test]
fn of_two_meta_files_in_a_folder_the_later_by_name_is_read() {
    let pack = piece_pack(&[
        (
            "pieces/x/a.meta.json",
            r#"{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "persona_top" }"#,
        ),
        ("pieces/x/b.meta.json", &meta("")),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(lines(&pieces), ["info core/shadowed_definition pieces/x"]);
    let piece = only(&pieces);
    // The later one by name stands, as a later file replaces the slot in the client's walk.
    assert_eq!(piece.meta.origin().path.as_str(), "pieces/x/b.meta.json");
    assert_eq!(piece.piece_type(), PieceType::Hair);
}

#[test]
fn three_meta_files_in_a_folder_are_one_finding() {
    let pack = piece_pack(&[
        ("pieces/x/a.meta.json", "[]"),
        ("pieces/x/b.meta.json", "[]"),
        ("pieces/x/c.meta.json", &meta("")),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    // The shadowed files are never read: their broken JSON is not reported.
    assert_eq!(lines(&pieces), ["info core/shadowed_definition pieces/x"]);
    assert_eq!(
        only(&pieces).meta.origin().path.as_str(),
        "pieces/x/c.meta.json"
    );
}

#[test]
fn a_built_in_piece_with_an_id_of_its_own_loads_without_a_finding() {
    // the allow list is a list of vanilla's own UUIDs, signatures are the
    // Marketplace's. A built-in piece with an id of its own loads without a finding.
    let pack = builtin_pack(&[
        (
            "pieces/a/a.meta.json",
            &meta(r#""piece_id": "11111111-2222-4333-8444-555555555555""#),
        ),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(lines(&pieces), Vec::<String>::new());
    assert_eq!(pieces.pieces.len(), 1);
}
