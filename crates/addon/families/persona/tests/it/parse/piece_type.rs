//! The piece types, sub types and name sets of the 1.26.60 enums, and what the game derives
//! from a piece type.

use bedrock_addon_family_persona::{
    ArmSize, BodySize, Named, PieceMetadata, PieceSide, PieceType, Written,
};

use crate::common::{found, hat_with, load_hat, value};

/// The 25 names the 1.26.60 enum binds:
/// `persona_coco` (28) and
/// `unsupported` (29).
const PIECE_TYPES: [(&str, u8); 25] = [
    ("persona_skeleton", 1),
    ("persona_body", 2),
    ("persona_skin", 3),
    ("persona_bottom", 4),
    ("persona_feet", 5),
    ("persona_dress", 6),
    ("persona_top", 7),
    ("persona_high_pants", 8),
    ("persona_hand", 9),
    ("persona_outerwear", 10),
    ("persona_facial_hair", 11),
    ("persona_mouth", 12),
    ("persona_eyes", 13),
    ("persona_hair", 14),
    ("persona_hood", 15),
    ("persona_back", 16),
    ("persona_face_accessory", 17),
    ("persona_head", 18),
    ("persona_legs", 19),
    ("persona_arms", 22),
    ("persona_capes", 25),
    ("persona_classic_skin", 26),
    ("persona_emote", 27),
    ("persona_coco", 28),
    ("unsupported", 29),
];

/// The four values 1.26.20 read by name and the 1.26.40+ enum keeps internal-only.
const ONE_SIDED: [(&str, u8); 4] = [
    ("persona_left_leg", 20),
    ("persona_right_leg", 21),
    ("persona_left_arm", 23),
    ("persona_right_arm", 24),
];

/// A meta file of a piece of the type `name`, with nothing else.
fn piece_of_type(name: &str) -> String {
    format!(
        r#"{{ "piece_id": "aa8d3c95-f189-cf08-0ae3-5cc1e090343b", "piece_name": "hat", "piece_type": "{name}" }}"#
    )
}

#[test]
fn every_piece_type_name_reads_as_its_number() {
    for (name, number) in PIECE_TYPES {
        let pieces = load_hat(&piece_of_type(name));
        let meta = value(&pieces);
        assert_eq!(meta.piece_type().value(), number, "{name}");
        assert_eq!(meta.piece_type().name(), name);
        assert_eq!(PieceType::from_name(name), Some(meta.piece_type()));
        assert!(!meta.piece_type().is_one_sided(), "{name}");
    }
}

#[test]
fn every_piece_type_name_loads_clean_but_an_emote_without_animations() {
    for (name, _) in PIECE_TYPES {
        let pieces = load_hat(&piece_of_type(name));
        // An emote without animations has a finding of its own.
        let expected: Vec<&str> = if name == "persona_emote" {
            vec!["error persona/emote_invalid animation_sources"]
        } else {
            vec![]
        };
        assert_eq!(found(&pieces), expected, "{name}");
    }
}

#[test]
fn the_one_sided_names_and_persona_unknown_are_no_piece_type_name() {
    // The one-sided types have no name from 1.26.40, nor has the name the game prints for an
    // unknown type; a file with one is refused (`rules::strict`).
    for (name, _) in ONE_SIDED {
        assert_eq!(PieceType::from_name(name), None, "{name}");
    }
    assert_eq!(PieceType::from_name("persona_unknown"), None);
}

#[test]
fn a_piece_type_the_enum_lacks_reads_as_unknown_on_a_model_built_by_hand() {
    let mut meta = PieceMetadata::default();
    meta.piece_type = Some(Written::Other("persona_hat".to_owned()));
    assert_eq!(meta.piece_type(), PieceType::Unknown);
    assert_eq!(meta.piece_type().value(), 0);
    assert_eq!(PieceMetadata::default().piece_type(), PieceType::Unknown);
}

#[test]
fn the_piece_types_are_the_games_thirty_values() {
    let all: Vec<(&str, u8)> = PieceType::ALL
        .iter()
        .map(|piece_type| (piece_type.name(), piece_type.value()))
        .collect();
    let mut expected = vec![("persona_unknown", 0)];
    expected.extend(PIECE_TYPES);
    expected.extend(ONE_SIDED);
    expected.sort_by_key(|(_, number)| *number);
    assert_eq!(all, expected);
    assert_eq!(PieceType::from_name("persona_unknown"), None);
    assert_eq!(PieceType::from_name("Persona_Hair"), None);
    assert_eq!(PieceType::from_name("persona_unkown"), None);
}

#[test]
fn the_traits_of_a_piece_type_are_the_games_masks() {
    // Each trait is a bit mask over the type's number.
    const CAN_BE_NONE: u32 = 0x0a4f_fe20;
    const RECOLOURABLE: u32 = 0x7808;
    const SIDED: u32 = 0x0090_0000 | 0x0120_0000 | 0x0048_0000;
    const ONE_SIDED: u32 = 0x0090_0000 | 0x0120_0000;
    assert_eq!(PieceType::ALL.len(), 30);
    for piece_type in PieceType::ALL {
        let bit = 1u32 << piece_type.value();
        let name = piece_type.name();
        assert_eq!(piece_type.can_be_none(), CAN_BE_NONE & bit != 0, "{name}");
        assert_eq!(
            piece_type.is_recolorable(),
            piece_type.value() <= 14 && RECOLOURABLE & bit != 0,
            "{name}"
        );
        assert_eq!(piece_type.is_arm_or_leg(), SIDED & bit != 0, "{name}");
        assert_eq!(piece_type.is_one_sided(), ONE_SIDED & bit != 0, "{name}");
    }
}

#[test]
fn the_types_that_can_be_none_are_the_fifteen_the_game_names() {
    let none: Vec<&str> = PieceType::ALL
        .iter()
        .filter(|piece_type| piece_type.can_be_none())
        .map(|piece_type| piece_type.name())
        .collect();
    let mut named = [
        "persona_feet",
        "persona_hand",
        "persona_outerwear",
        "persona_facial_hair",
        "persona_mouth",
        "persona_eyes",
        "persona_hair",
        "persona_hood",
        "persona_back",
        "persona_face_accessory",
        "persona_head",
        "persona_legs",
        "persona_arms",
        "persona_capes",
        "persona_emote",
    ];
    let mut none_sorted = none.clone();
    none_sorted.sort_unstable();
    named.sort_unstable();
    assert_eq!(none_sorted, named);
}

#[test]
fn the_body_sizes_are_the_games() {
    let body: Vec<(&str, u8)> = BodySize::ALL
        .iter()
        .map(|v| (v.name(), v.value()))
        .collect();
    // `""` is the bound constant 5 of `BodySizeType`.
    let bound = [
        ("smaller", 0),
        ("small", 1),
        ("medium", 2),
        ("tall", 3),
        ("", 5),
    ];
    assert_eq!(body, bound);
    for (name, number) in bound {
        assert_eq!(BodySize::from_name(name).map(BodySize::value), Some(number));
    }
    assert_eq!(BodySize::from_name("Medium"), None);
}

#[test]
fn the_arm_sizes_are_the_games() {
    let arm: Vec<(&str, u8)> = ArmSize::ALL.iter().map(|v| (v.name(), v.value())).collect();
    // `""` is the bound constant 3 of `ArmSizeType`.
    let bound = [("slim", 0), ("wide", 1), ("", 3)];
    assert_eq!(arm, bound);
    for (name, number) in bound {
        assert_eq!(ArmSize::from_name(name).map(ArmSize::value), Some(number));
    }
    assert_eq!(ArmSize::from_name("Slim"), None);
}

#[test]
fn the_piece_sides_are_the_games() {
    let side: Vec<(&str, u8)> = PieceSide::ALL
        .iter()
        .map(|v| (v.name(), v.value()))
        .collect();
    assert_eq!(side, [("left", 0), ("both", 1), ("right", 2)]);
    for (name, number) in [("left", 0), ("both", 1), ("right", 2)] {
        assert_eq!(
            PieceSide::from_name(name).map(PieceSide::value),
            Some(number)
        );
    }
}

#[test]
fn a_sub_type_names_a_piece_type() {
    let top = hat_with(r#""piece_sub_type": "persona_top""#);
    assert_eq!(found(&top), Vec::<String>::new());
    assert_eq!(value(&top).piece_sub_type(), Some(PieceType::Top));
}

#[test]
fn a_piece_without_a_sub_type_has_none() {
    let absent = hat_with("");
    assert_eq!(value(&absent).piece_sub_type(), None);
    assert_eq!(value(&absent).piece_sub_type, None);
}

#[test]
fn a_sub_type_the_enum_lacks_reads_on_a_model_built_by_hand_as_none_or_unknown() {
    // The empty text is no sub-type, another text is `Unknown`.
    let mut meta = PieceMetadata::default();
    meta.piece_sub_type = Some(Written::Other(String::new()));
    assert_eq!(meta.piece_sub_type(), None);
    meta.piece_sub_type = Some(Written::Other("persona_hat".to_owned()));
    assert_eq!(meta.piece_sub_type(), Some(PieceType::Unknown));
}

#[test]
fn the_two_sided_piece_types_have_a_name_in_both_builds() {
    for name in ["persona_arms", "persona_legs"] {
        let pieces = load_hat(&piece_of_type(name));
        assert_eq!(found(&pieces), Vec::<String>::new(), "{name}");
    }
}
