//! The geometry file of a piece and the findings of its models, and the side a geometry source
//! says.

use bedrock_addon_core::diagnostic::{DiagnosticDetail, Severity};
use bedrock_addon_family_persona::{PieceType, codes as persona_codes};

use crate::common::{
    META, Watched, first, found, hat, lines, message, meta, only, piece_pack, text_of,
    with_geometry,
};
use bedrock_addon_family_persona::PersonaPiece;

/// The geometry file every piece of the side tests brings: one empty model `g`.
const MODEL: (&str, &str) = ("hat.geometry.json", r#"{ "g": {} }"#);

const NOT_ON: &str = "Couldn't find geometry name geometry.hat on pieces/hat/hat.geometry.json.";

/// A missing geometry file, one that is no JSON and a model the file lacks are the game's
/// level-3 lines after which the piece stays: kept errors.
#[test]
fn geometry_findings_leave_the_piece_loaded_as_kept_errors() {
    for files in [
        &[][..],
        &[("hat.geometry.json", "[")][..],
        &[("hat.geometry.json", r#"{ "format_version": "1.12.0" }"#)][..],
    ] {
        let pieces = with_geometry(files);
        assert_eq!(pieces.pieces.len(), 1);
        let errors: Vec<_> = pieces
            .report()
            .filter(|found| found.severity == Severity::Error)
            .collect();
        assert!(
            !errors.is_empty() || files.is_empty(),
            "{:#?}",
            lines(&pieces)
        );
        assert!(errors.iter().all(|found| found.kept), "{errors:#?}");
    }
}

#[test]
fn a_model_of_the_array_layout_is_not_found_by_name() {
    let pieces = with_geometry(&[(
        "hat.geometry.json",
        r#"{ "format_version": "1.16.0", "minecraft:geometry": [{ "description": { "identifier": "geometry.hat" } }] }"#,
    )]);
    assert_eq!(
        lines(&pieces),
        [format!(
            "error persona/geometry_name_not_found {META} geometry_sources/0/geometry"
        )]
    );
    assert_eq!(text_of(&pieces, "persona/geometry_name_not_found"), NOT_ON);
    let finding = pieces.report().next().unwrap();
    assert!(finding.is(&persona_codes::GEOMETRY_NAME_NOT_FOUND));
    assert!(matches!(
        finding.detail.as_deref(),
        Some(DiagnosticDetail::Reference { kind: "geometry", id, .. }) if id == "geometry.hat"
    ));
    // The piece is kept: the client skips the entry when a character wears the piece.
    assert_eq!(pieces.pieces.len(), 1);
}

#[test]
fn geometry_sources_without_a_geometry_file_are_each_not_found() {
    let pieces = with_geometry(&[]);
    assert_eq!(
        lines(&pieces),
        [format!(
            "error persona/geometry_name_not_found {META} geometry_sources/0/geometry"
        )]
    );
    assert!(only(&pieces).geometry.is_none());
    assert_eq!(
        text_of(&pieces, "persona/geometry_name_not_found"),
        "Couldn't find geometry name geometry.hat on pieces/hat."
    );
}

#[test]
fn each_geometry_source_is_looked_up_by_its_name_exactly() {
    let pieces = hat(
        &meta(
            r#""geometry_sources": [{ "geometry": "geometry.a" }, { "geometry": "geometry.b" }, { "geometry": "geometry.A" }, { "geometry": "geometry.null" }, { "geometry": "" }, { "geometry": "geometry.a" }]"#,
        ),
        &[(
            "hat.geometry.json",
            r#"{ "geometry.a": {}, "geometry.null": null }"#,
        )],
    );
    assert_eq!(
        lines(&pieces),
        [
            format!("error persona/geometry_name_not_found {META} geometry_sources/1/geometry"),
            format!("error persona/geometry_name_not_found {META} geometry_sources/2/geometry"),
            format!("error persona/geometry_name_not_found {META} geometry_sources/3/geometry"),
            // The empty name is looked up like any other (a source without one is refused).
            format!("error persona/geometry_name_not_found {META} geometry_sources/4/geometry"),
        ]
    );
}

#[test]
fn a_geometry_file_whose_root_is_no_object_has_no_models() {
    let pieces = with_geometry(&[("hat.geometry.json", "[]")]);
    assert_eq!(
        lines(&pieces),
        [format!(
            "error persona/geometry_name_not_found {META} geometry_sources/0/geometry"
        )]
    );
}

#[test]
fn a_geometry_file_that_is_no_json_is_the_one_finding() {
    let pieces = with_geometry(&[("hat.geometry.json", r#"{ "geometry.hat": "#)]);
    // The broken file is what is reported: nobody could look a name up in it.
    assert_eq!(
        lines(&pieces),
        ["error persona/geometry_not_parsed pieces/hat/hat.geometry.json"]
    );
    assert_eq!(
        text_of(&pieces, "persona/geometry_not_parsed"),
        "Could not parse geometry file pieces/hat/hat.geometry.json"
    );
    let piece = only(&pieces);
    assert!(piece.geometry.is_none());
    assert!(pieces.rejected.is_empty());
}

#[test]
fn a_geometry_file_that_cannot_be_read_is_missing() {
    let pack = piece_pack(&[
        (
            META,
            &meta(r#""geometry_sources": [{ "geometry": "geometry.hat" }]"#),
        ),
        ("pieces/hat/hat.geometry.json", r#"{ "geometry.hat": {} }"#),
        ("texts/en_US.lang", "persona.hat.title=Hat\n"),
    ]);
    let watched = Watched::new(&pack, &["pieces/hat/hat.geometry.json"]);
    let pieces = PersonaPiece::load_all(&watched);
    assert_eq!(
        lines(&pieces),
        ["error persona/geometry_not_found pieces/hat/hat.geometry.json"]
    );
    assert_eq!(
        text_of(&pieces, "persona/geometry_not_found"),
        "Missing expected geometry file pieces/hat/hat.geometry.json"
    );
    assert!(
        pieces
            .report()
            .any(|found| found.code.id() == "persona/geometry_not_found"
                && matches!(
                    found.detail.as_deref(),
                    Some(DiagnosticDetail::Io(std::io::ErrorKind::PermissionDenied))
                ))
    );
    assert!(only(&pieces).geometry.is_none());
}

/// A piece of `piece_type` whose one geometry source has `side`.
fn sided(piece_type: &str, side: &str) -> bedrock_addon_family_persona::PersonaPieces {
    hat(
        &format!(
            r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "{piece_type}", "geometry_sources": [{{ "geometry": "g", "side": "{side}" }}] }}"#
        ),
        &[MODEL],
    )
}

/// The findings of a piece of `piece_type` whose geometry source has `side`, cut to the side.
fn side_findings(piece_type: &str, side: &str) -> Vec<String> {
    found(&sided(piece_type, side))
        .into_iter()
        .filter(|line| line.ends_with("/side"))
        .collect()
}

const G5: &str = "info persona/side_not_arm_or_leg geometry_sources/0/side";
const G5A: &str = "info core/invalid_value geometry_sources/0/side";

#[test]
fn a_side_on_a_piece_that_is_no_arm_or_leg_is_told_with_the_games_text() {
    assert_eq!(side_findings("persona_top", "left"), [G5]);
    let top = sided("persona_top", "left");
    assert_eq!(
        message(&first(&top, "/side")),
        "Trying to assign the side attribute to a piece that is not an arm or leg (pieceType: persona_top, side: 'left')"
    );
}

#[test]
fn a_left_or_right_side_on_an_arm_or_leg_piece_is_accepted() {
    for piece_type in ["persona_arms", "persona_legs"] {
        for side in ["left", "right"] {
            assert_eq!(
                side_findings(piece_type, side),
                Vec::<String>::new(),
                "{piece_type} {side}"
            );
        }
    }
}

#[test]
fn the_side_both_on_an_arm_or_leg_piece_is_skipped_with_an_information_of_ours() {
    // `both` is bound from 1.26.40 and still skipped by the geometry reader.
    for piece_type in ["persona_arms", "persona_legs"] {
        assert_eq!(side_findings(piece_type, "both"), [G5A], "{piece_type}");
        let pieces = sided(piece_type, "both");
        assert!(!message(&first(&pieces, "/side")).contains("Trying to assign"));
    }
}

#[test]
fn any_other_piece_type_takes_no_side_whatever_it_says() {
    for piece_type in ["persona_hair", "persona_body"] {
        for side in ["left", "right", "both"] {
            let pieces = sided(piece_type, side);
            assert!(
                message(&first(&pieces, "/side")).starts_with("Trying to assign"),
                "{piece_type} {side}"
            );
        }
    }
}

#[test]
fn a_side_outside_the_enum_invalidates_the_piece() {
    for side in ["", "Left", "up"] {
        assert_eq!(
            crate::common::refused(&sided("persona_arms", side)),
            ["error core/invalid_enum_line geometry_sources/0/side"],
            "{side}"
        );
    }
}

#[test]
fn a_one_sided_piece_type_with_a_side_invalidates_the_piece() {
    assert_eq!(
        crate::common::refused(&sided("persona_left_arm", "left")),
        ["error core/invalid_enum_line piece_type"]
    );
}

#[test]
fn the_one_sided_types_of_a_model_built_by_hand_keep_the_rule_of_1_26_20() {
    assert!(PieceType::LeftArm.accepts_side("left"));
    assert!(!PieceType::RightArm.accepts_side("left"));
}

#[test]
fn a_geometry_source_without_a_side_has_nothing_to_check() {
    let none = hat(
        &meta(r#""geometry_sources": [{ "geometry": "g" }]"#),
        &[MODEL],
    );
    assert_eq!(found(&none), Vec::<String>::new());
}
