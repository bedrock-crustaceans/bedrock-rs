//! How the pieces of one pack share an identity: several folders in a piece pack, repeated ids in
//! the built-in pack, the pieces the client skips, and the pack every finding names.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_persona::{BUILTIN_PACK, PersonaPiece, PersonaPieces};
use uuid::Uuid;

use crate::common::{
    FIRST, NAMES, ORDINARY_PACK, PIECE_PACK, SECOND, builtin_pack, line, lines, load, meta, only,
    ordinary_pack, piece_pack,
};

#[test]
fn a_piece_id_of_the_wrong_type_invalidates_the_piece() {
    // The 1.26.40+ reader types the member as a string before the pack's kind is looked at.
    let pack = piece_pack(&[
        ("pieces/hat/hat.meta.json", &meta(r#""piece_id": 7"#)),
        ("texts/en_US.lang", NAMES),
    ]);
    assert_eq!(
        lines(&load(&pack)),
        [
            "error core/invalid_type pieces/hat/hat.meta.json piece_id",
            "error persona/meta_not_parsed pieces/hat/hat.meta.json"
        ]
    );
}

#[test]
fn a_piece_pack_with_two_piece_folders_keeps_the_first_and_says_so() {
    let pack = piece_pack(&[
        ("pieces/b/b.meta.json", &meta("")),
        ("pieces/a/a.meta.json", &meta("")),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(lines(&pieces), ["info core/identifier_collision pieces/b"]);
    assert!(pieces.report().any(
        |found| matches!(found.code.id(), "core/identifier_collision")
            && found.severity == Severity::Info
    ));
    let directories: Vec<&str> = pieces
        .pieces
        .iter()
        .map(|piece| piece.directory.as_str())
        .collect();
    assert_eq!(directories, ["pieces/a", "pieces/b"]);
    let kept: Vec<&str> = pieces
        .kept()
        .map(|piece| piece.directory.as_str())
        .collect();
    assert_eq!(kept, ["pieces/a"]);
    assert_eq!(
        pieces
            .get(&PIECE_PACK)
            .map(|piece| piece.directory.as_str()),
        Some("pieces/a")
    );
}

#[test]
fn three_piece_folders_are_one_finding_and_one_is_kept() {
    let three = piece_pack(&[
        ("pieces/c/c.meta.json", &meta("")),
        ("pieces/b/b.meta.json", &meta("")),
        ("pieces/a/a.meta.json", &meta("")),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&three);
    assert_eq!(lines(&pieces), ["info core/identifier_collision pieces/b"]);
    assert_eq!(pieces.pieces.len(), 3);
    assert_eq!(pieces.kept().count(), 1);
}

#[test]
fn one_piece_folder_shares_its_identity_with_nobody() {
    let one = piece_pack(&[
        ("pieces/a/a.meta.json", &meta("")),
        ("texts/en_US.lang", NAMES),
    ]);
    assert_eq!(lines(&load(&one)), Vec::<String>::new());
}

#[test]
fn a_folder_whose_meta_file_is_refused_shares_no_identity_before_or_after_a_piece() {
    // The folder-sharing finding is about pieces that share the pack's UUID. A folder whose
    // meta file is refused made no piece: with one piece left nothing is shared, whichever
    // folder comes first.
    for (first, second) in [(meta(""), "[]".to_owned()), ("[]".to_owned(), meta(""))] {
        let pack = piece_pack(&[
            ("pieces/a/a.meta.json", &first),
            ("pieces/b/b.meta.json", &second),
            ("texts/en_US.lang", NAMES),
        ]);
        let pieces = load(&pack);
        let refused = if first == "[]" { "a" } else { "b" };
        assert_eq!(
            lines(&pieces),
            [format!(
                "error persona/meta_not_parsed pieces/{refused}/{refused}.meta.json"
            )]
        );
        assert_eq!(pieces.pieces.len(), 1);
    }
}

#[test]
fn with_two_pieces_behind_a_refused_folder_the_finding_is_at_the_second_piece_folder() {
    // Never at the folder of the piece the client keeps.
    let pack = piece_pack(&[
        ("pieces/a/a.meta.json", "[]"),
        ("pieces/b/b.meta.json", &meta("")),
        ("pieces/c/c.meta.json", &meta("")),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(
        lines(&pieces),
        [
            "info core/identifier_collision pieces/c",
            "error persona/meta_not_parsed pieces/a/a.meta.json"
        ]
    );
    let kept: Vec<&str> = pieces
        .kept()
        .map(|piece| piece.directory.as_str())
        .collect();
    assert_eq!(kept, ["pieces/b"]);
}

#[test]
fn a_refused_folder_between_two_pieces_changes_nothing() {
    let pack = piece_pack(&[
        ("pieces/a/a.meta.json", &meta("")),
        ("pieces/b/b.meta.json", "[]"),
        ("pieces/c/c.meta.json", &meta("")),
        ("texts/en_US.lang", NAMES),
    ]);
    assert_eq!(
        lines(&load(&pack)),
        [
            "info core/identifier_collision pieces/c",
            "error persona/meta_not_parsed pieces/b/b.meta.json"
        ]
    );
}

#[test]
fn a_built_in_piece_without_a_uuid_is_skipped() {
    let pack = builtin_pack(&[
        (
            "pieces/a/a.meta.json",
            &meta(&format!(r#""piece_id": "{FIRST}""#)),
        ),
        ("pieces/b/b.meta.json", &meta(r#""piece_id": "not-a-uuid""#)),
        // No `piece_id`: refused by the 1.26.40+ reader before the piece id is looked at.
        (
            "pieces/c/c.meta.json",
            r#"{ "piece_name": "hat", "piece_type": "persona_hair" }"#,
        ),
        (
            "pieces/d/d.meta.json",
            &meta(r#""piece_id": "00000000-0000-0000-0000-000000000000""#),
        ),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(
        lines(&pieces),
        [
            "error core/invalid_value pieces/b/b.meta.json piece_id",
            "error core/missing_required_field pieces/c/c.meta.json piece_id",
            "error persona/meta_not_parsed pieces/c/c.meta.json",
            "error core/invalid_value pieces/d/d.meta.json piece_id",
        ]
    );
    assert_eq!(only(&pieces).directory.as_str(), "pieces/a");
    let rejected: Vec<&str> = pieces
        .rejected
        .iter()
        .map(|rejected| rejected.origin.path.as_str())
        .collect();
    assert_eq!(
        rejected,
        [
            "pieces/b/b.meta.json",
            "pieces/c/c.meta.json",
            "pieces/d/d.meta.json"
        ]
    );
    assert!(pieces.rejected.iter().all(|rejected| {
        rejected.diagnostics.iter().any(|found| {
            matches!(
                found.code.id(),
                "core/invalid_value" | "core/missing_required_field"
            ) && found.severity == Severity::Error
        })
    }));
}

#[test]
fn a_skipped_built_in_piece_keeps_the_findings_of_its_file() {
    let pack = builtin_pack(&[
        (
            "pieces/a/a.meta.json",
            &meta(r#""piece_id": "not-a-uuid", "tint_color": "red""#),
        ),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(
        lines(&pieces),
        [
            "info core/invalid_value pieces/a/a.meta.json tint_color",
            "error core/invalid_value pieces/a/a.meta.json piece_id",
        ]
    );
    assert_eq!(pieces.rejected.len(), 1);
    assert_eq!(pieces.rejected[0].diagnostics.len(), 2);
}

#[test]
fn every_finding_of_a_piece_names_the_pack() {
    // A piece's findings, a skipped file's, and those of the files beside a meta file.
    let pack = piece_pack(&[
        (
            "pieces/a/a.meta.json",
            &meta(
                r#""tint_color": "red", "texture_sources": [{ "texture": "nope" }], "geometry_sources": [{ "geometry": "g" }]"#,
            ),
        ),
        ("pieces/a/a.geometry.json", "{"),
        (
            "pieces/a/a.store_info.json",
            r#"{ "piece_store_name": "hat", "piece_thumbnail": "t", "bar": 1 }"#,
        ),
        ("pieces/b/b.meta.json", "[]"),
    ]);
    let pieces = load(&pack);
    let of_pieces: Vec<_> = pieces
        .pieces
        .iter()
        .flat_map(PersonaPiece::report)
        .chain(pieces.rejected.iter().flat_map(|r| r.diagnostics.iter()))
        .collect();
    assert_eq!(of_pieces.len(), 7, "{:#?}", lines(&pieces));
    for found in of_pieces {
        let named = found.location.pack.as_ref().unwrap_or_else(|| {
            panic!("no pack on {}", line(found));
        });
        assert_eq!(named.id().uuid, PIECE_PACK);
        assert_eq!(named.name(), "the pack");
    }
}

#[test]
fn a_file_read_on_its_own_has_findings_of_no_pack() {
    use bedrock_addon_core::document::Content as _;
    let alone = bedrock_addon_family_persona::PieceMetadata::parse(
        &PackPath::from_static("pieces/a/a.meta.json"),
        meta(r#""tint_color": "red""#).as_bytes(),
        &bedrock_addon_core::load::LoadContext::detached(),
    )
    .unwrap();
    assert_eq!(alone.diagnostics().len(), 1);
    assert!(
        alone
            .diagnostics()
            .iter()
            .all(|f| f.location.pack.is_none())
    );
}

/// Every finding of `pieces.diagnostics` names the pack `uuid`; their lines.
fn of_pack(pieces: &PersonaPieces, uuid: Uuid) -> Vec<String> {
    for found in &pieces.diagnostics {
        let named = found.location.pack.as_ref().unwrap_or_else(|| {
            panic!("no pack on {}", line(found));
        });
        assert_eq!(named.id().uuid, uuid);
        assert_eq!(named.name(), "the pack");
    }
    pieces.diagnostics.iter().map(line).collect()
}

#[test]
fn the_finding_of_an_ordinary_pack_names_the_pack() {
    let ordinary = load(&ordinary_pack(&[("pieces/x/x.meta.json", "{}")]));
    assert_eq!(
        of_pack(&ordinary, ORDINARY_PACK),
        ["info core/ignored_file pieces/x/x.meta.json"]
    );
}

#[test]
fn the_findings_of_a_piece_pack_name_the_pack() {
    let piece = load(&piece_pack(&[
        ("pieces/a/a.meta.json", &meta("")),
        ("pieces/b/a.meta.json", &meta("")),
        ("pieces/b/b.meta.json", &meta("")),
        ("pieces/b/texts/de_DE.lang", "a=b\n"),
        ("pieces/c/c.meta.json", &meta("")),
        ("pieces/d/d.geometry.json", "{}"),
        ("texts/en_US.lang", NAMES),
    ]));
    assert_eq!(
        of_pack(&piece, PIECE_PACK),
        [
            "info core/shadowed_definition pieces/b",
            "info core/missing_required_field pieces/d",
            "info core/identifier_collision pieces/b",
            "info core/ignored_file pieces/b/texts",
        ]
    );
}

#[test]
fn the_findings_of_the_built_in_pack_name_the_pack() {
    let same = meta(&format!(r#""piece_id": "{FIRST}""#));
    let builtin = load(&builtin_pack(&[
        ("pieces/a/a.meta.json", &same),
        ("pieces/b/b.meta.json", &same),
        ("texts/en_US.lang", NAMES),
    ]));
    assert_eq!(
        of_pack(&builtin, BUILTIN_PACK),
        ["info core/identifier_collision pieces/b/b.meta.json piece_id"]
    );
}

#[test]
fn two_built_in_pieces_with_one_id_keep_the_first() {
    let same = meta(&format!(r#""piece_id": "{FIRST}""#));
    let pack = builtin_pack(&[
        ("pieces/a/a.meta.json", &same),
        ("pieces/b/b.meta.json", &same),
        ("pieces/c/c.meta.json", &same),
        (
            "pieces/d/d.meta.json",
            &meta(&format!(r#""piece_id": "{SECOND}""#)),
        ),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(
        lines(&pieces),
        [
            "info core/identifier_collision pieces/b/b.meta.json piece_id",
            "info core/identifier_collision pieces/c/c.meta.json piece_id",
        ]
    );
    assert_eq!(pieces.pieces.len(), 4);
    let kept: Vec<&str> = pieces
        .kept()
        .map(|piece| piece.directory.as_str())
        .collect();
    assert_eq!(kept, ["pieces/a", "pieces/d"]);
    assert_eq!(
        pieces
            .get(&Uuid::parse_str(FIRST).unwrap())
            .map(|piece| piece.directory.as_str()),
        Some("pieces/a")
    );
}

#[test]
fn a_piece_the_client_skips_holds_no_identity_with_two_folders() {
    // The client stores a piece under its id only once it is made: a folder it skips does not
    // keep the next folder with that id out.
    let good = meta("");
    let pack = piece_pack(&[
        ("pieces/a/a.meta.json", "[]"),
        ("pieces/b/b.meta.json", good.as_str()),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(
        lines(&pieces),
        ["error persona/meta_not_parsed pieces/a/a.meta.json"]
    );
    let kept: Vec<&str> = pieces
        .kept()
        .map(|piece| piece.directory.as_str())
        .collect();
    assert_eq!(kept, ["pieces/b"]);
    assert_eq!(
        pieces
            .get(&PIECE_PACK)
            .map(|piece| piece.directory.as_str()),
        Some("pieces/b")
    );
    assert_eq!(pieces.pieces.len(), 1);
    assert_eq!(pieces.rejected.len(), 1);
}

#[test]
fn a_piece_the_client_skips_holds_no_identity_with_three_folders() {
    // The folder-sharing finding is said only of folders that made a piece, at the second of
    // them: never at the folder of the piece that is kept.
    let good = meta("");
    let pack = piece_pack(&[
        ("pieces/a/a.meta.json", "[]"),
        ("pieces/b/b.meta.json", good.as_str()),
        ("pieces/c/c.meta.json", good.as_str()),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(
        lines(&pieces),
        [
            "info core/identifier_collision pieces/c",
            "error persona/meta_not_parsed pieces/a/a.meta.json"
        ]
    );
    let kept: Vec<&str> = pieces
        .kept()
        .map(|piece| piece.directory.as_str())
        .collect();
    assert_eq!(kept, ["pieces/b"]);
    assert_eq!(
        pieces
            .get(&PIECE_PACK)
            .map(|piece| piece.directory.as_str()),
        Some("pieces/b")
    );
    assert_eq!(pieces.pieces.len(), 2);
    assert_eq!(pieces.rejected.len(), 1);
}

#[test]
fn a_built_in_piece_the_client_skips_holds_no_identity() {
    // The skipped piece (an id that is no UUID) is between two of one id.
    let same = meta(&format!(r#""piece_id": "{FIRST}""#));
    let pack = builtin_pack(&[
        ("pieces/a/a.meta.json", &meta(r#""piece_id": "not-a-uuid""#)),
        ("pieces/b/b.meta.json", &same),
        ("pieces/c/c.meta.json", &same),
        ("texts/en_US.lang", NAMES),
    ]);
    let pieces = load(&pack);
    assert_eq!(
        lines(&pieces),
        [
            "info core/identifier_collision pieces/c/c.meta.json piece_id",
            "error core/invalid_value pieces/a/a.meta.json piece_id",
        ]
    );
    let kept: Vec<&str> = pieces
        .kept()
        .map(|piece| piece.directory.as_str())
        .collect();
    assert_eq!(kept, ["pieces/b"]);
}

#[test]
fn a_piece_id_is_compared_as_a_uuid_whatever_its_letter_case() {
    // The same UUID in another letter case is the same piece.
    let pack = builtin_pack(&[
        (
            "pieces/a/a.meta.json",
            &meta(&format!(r#""piece_id": "{FIRST}""#)),
        ),
        (
            "pieces/b/b.meta.json",
            &meta(&format!(r#""piece_id": "{}""#, FIRST.to_uppercase())),
        ),
        ("texts/en_US.lang", NAMES),
    ]);
    assert_eq!(
        lines(&load(&pack)),
        ["info core/identifier_collision pieces/b/b.meta.json piece_id"]
    );
}
