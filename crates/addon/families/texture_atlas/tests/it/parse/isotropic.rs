//! `isotropic`: the faces a layer is rotated on, as a bool or per face.

use bedrock_addon_core::diagnostic::Severity::Info;
use bedrock_addon_family_texture_atlas::{Face, Isotropic};

use crate::common::{finding, findings, inline, object_layers, terrain_fixture, x};

#[test]
fn isotropic_reads_as_a_bool_or_per_face() {
    let atlases = terrain_fixture("isotropic");
    let layers = object_layers(x(&atlases));
    assert_eq!(layers[0].isotropic, Some(Isotropic::All(true)));
    assert_eq!(layers[0].isotropic_mask(), 0xFF);
    let faces = |pairs: &[(Face, bool)]| Some(Isotropic::Faces(pairs.iter().copied().collect()));
    assert_eq!(
        layers[1].isotropic,
        faces(&[(Face::Up, true), (Face::Side, false)])
    );
    assert_eq!(layers[1].isotropic_mask(), 2);
    assert_eq!(layers[2].isotropic, faces(&[(Face::North, true)]));
    assert_eq!(layers[2].isotropic_mask(), 4);
    assert_eq!(
        findings(&atlases),
        [finding(
            "core/unrecognized_field",
            Info,
            "texture_data/x/textures/2/isotropic/bogus",
            "unrecognized field"
        )]
    );
}

#[test]
fn side_selects_the_faces_that_are_read() {
    let atlases = terrain_fixture("isotropic_side_precedence");
    let masks: Vec<u8> = object_layers(x(&atlases))
        .iter()
        .map(|l| l.isotropic_mask())
        .collect();
    // `side` is not null, so `north` is not read, and `side` itself is no bool: `up` only.
    // Then `east` only (`north` is no bool), then nothing for a number.
    assert_eq!(masks, [2, 32, 0]);
    let at = |rest: &str| format!("texture_data/x/textures/{rest}");
    let invalid = |rest: &str| finding("core/invalid_value", Info, &at(rest), "invalid value");
    assert_eq!(
        findings(&atlases),
        [
            invalid("0/isotropic/side"),
            invalid("0/isotropic/north"),
            invalid("1/isotropic/north"),
            invalid("2/isotropic"),
        ]
    );
}

// `side` is the four horizontal faces: north, south, west and east.
#[test]
fn each_isotropic_face_has_its_bits_and_side_is_sixty() {
    let cases = [
        ("down", 1),
        ("up", 2),
        ("north", 4),
        ("south", 8),
        ("west", 16),
        ("east", 32),
        ("side", 60),
    ];
    let layers: Vec<String> = cases
        .iter()
        .map(|(face, _)| format!(r#"{{ "path": "a", "isotropic": {{ "{face}": true }} }}"#))
        .collect();
    let text = format!(
        r#"{{ "texture_name": "atlas.terrain", "texture_data": {{ "x": {{ "textures": [{}] }} }} }}"#,
        layers.join(", ")
    );
    let atlases = inline(&text);
    let layers = object_layers(x(&atlases));
    for ((face, bits), layer) in cases.iter().zip(layers) {
        assert_eq!(layer.isotropic_mask(), *bits, "{face}");
        assert_eq!(Face::from_name(face).unwrap().bits(), *bits, "{face}");
    }
    assert_eq!(findings(&atlases), []);
}
