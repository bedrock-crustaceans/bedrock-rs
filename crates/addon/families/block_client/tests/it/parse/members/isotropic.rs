//! `isotropic`: a boolean, up/down/side, or the six faces, and the mask each makes.

use bedrock_addon_family_block_client::{FaceBools3, FaceBools6, Isotropic};

use super::obsidian;
use crate::common::{I, ours};

#[test]
fn each_isotropic_form_gives_its_mask() {
    let unmatched = || ours("core/invalid_value", I, "obsidian/isotropic");
    let cases: [(&str, Option<u8>, bool); 16] = [
        ("true", Some(0xff), false),
        ("false", Some(0), false),
        (r#"{"up": true, "down": true}"#, Some(0x03), false),
        (r#"{"side": true}"#, Some(0x3c), false),
        (r#"{"north": true, "east": true}"#, Some(0x24), false),
        // `side` next to a face of the six-face map: the three-face map is read, `north` is not.
        (r#"{"side": true, "north": true}"#, Some(0x3c), true),
        (
            r#"{"up": true, "down": false, "side": true}"#,
            Some(0x3e),
            false,
        ),
        (r#"{"side": false, "up": true}"#, Some(0x02), false),
        (
            r#"{"down": true, "up": true, "north": true, "south": true, "west": true, "east": true}"#,
            Some(0x3f),
            false,
        ),
        (r#"{"south": true, "west": true}"#, Some(0x18), false),
        // An unknown face, a face that is not a boolean: the mask is still set from the rest.
        (r#"{"up": true, "top": true}"#, Some(0x02), true),
        (r#"{"up": true, "down": "yes"}"#, Some(0x02), true),
        (r#"{"up": 1}"#, Some(0), true),
        // `"side": null` selects the six-face map, and is a member it does not match.
        (r#"{"side": null, "north": true}"#, Some(0x04), true),
        ("{}", Some(0), false),
        ("null", None, false),
    ];
    for (isotropic, mask, warned) in cases {
        let (loaded, found) = obsidian(&format!(r#""isotropic": {isotropic}"#));
        let block = loaded.block("obsidian");
        assert_eq!(block.isotropic.map(Isotropic::mask), mask, "{isotropic}");
        assert_eq!(block.isotropic_mask(), mask.unwrap_or(0), "{isotropic}");
        assert_eq!(
            found,
            if warned { vec![unmatched()] } else { vec![] },
            "{isotropic}"
        );
    }
}

#[test]
fn an_isotropic_of_another_type_changes_nothing() {
    // The game says nothing; we tell an information.
    for isotropic in [r#""yes""#, "1", "0", "[true]", "1.5"] {
        let (loaded, found) = obsidian(&format!(r#""isotropic": {isotropic}"#));
        assert_eq!(loaded.block("obsidian").isotropic, None, "{isotropic}");
        assert_eq!(
            found,
            [ours("core/invalid_type", I, "obsidian/isotropic")],
            "{isotropic}"
        );
    }
}

#[test]
fn the_merged_block_holds_the_isotropic_map_as_six_faces() {
    let (loaded, _) = obsidian(r#""isotropic": {"side": true, "up": true}"#);
    assert_eq!(
        loaded.block("obsidian").isotropic,
        Some(Isotropic::SixFaces(FaceBools6 {
            up: true,
            down: false,
            north: true,
            south: true,
            west: true,
            east: true,
        }))
    );
}

#[test]
fn a_whole_block_isotropic_stays_whole_as_six_faces() {
    assert_eq!(
        Isotropic::All(true).to_six_faces(),
        Isotropic::All(true),
        "0xff is more than six faces"
    );
    assert_eq!(Isotropic::All(false).mask(), 0);
}

#[test]
fn each_face_of_the_six_face_map_is_one_bit_of_the_mask() {
    let bit = |faces: FaceBools6| Isotropic::SixFaces(faces).mask();
    let none = FaceBools6::default();
    assert_eq!(bit(FaceBools6 { down: true, ..none }), 0x01);
    assert_eq!(bit(FaceBools6 { up: true, ..none }), 0x02);
    assert_eq!(
        bit(FaceBools6 {
            north: true,
            ..none
        }),
        0x04
    );
    assert_eq!(
        bit(FaceBools6 {
            south: true,
            ..none
        }),
        0x08
    );
    assert_eq!(bit(FaceBools6 { west: true, ..none }), 0x10);
    assert_eq!(bit(FaceBools6 { east: true, ..none }), 0x20);
}

#[test]
fn side_of_the_three_face_map_is_the_four_side_bits_of_the_mask() {
    let bit3 = |faces: FaceBools3| Isotropic::UpDownSide(faces).mask();
    let none = FaceBools3::default();
    assert_eq!(bit3(FaceBools3 { down: true, ..none }), 0x01);
    assert_eq!(bit3(FaceBools3 { up: true, ..none }), 0x02);
    assert_eq!(bit3(FaceBools3 { side: true, ..none }), 0x3c);
    assert_eq!(
        Isotropic::UpDownSide(FaceBools3 {
            up: true,
            down: false,
            side: true
        })
        .mask(),
        0x3e
    );
}
