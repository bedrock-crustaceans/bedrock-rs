//! The image of each image layer of each loaded texture set, checked
//! from the bytes the stack holds (the load reads no image).

use bedrock_addon::diagnostic::{Diagnostic, Diagnostics, Phase, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use crate::link::common::{in_file, leak, resource_pack_of, stacks, stacks_of};

const SET: &str = "textures/blocks/stone.texture_set.json";

/// The first bytes of a 1x1 PNG of colour type `kind` (0 grey, 2 RGB, 4 grey-alpha, 6 RGBA).
fn png(kind: u8) -> &'static [u8] {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    bytes.extend([0, 0, 0, 1, 0, 0, 0, 1, 8, kind, 0, 0, 0]);
    Box::leak(bytes.into_boxed_slice())
}

/// A 1.21.30 texture set with `layers`.
fn set(layers: &str) -> &'static [u8] {
    leak(&format!(
        r#"{{ "format_version": "1.21.30", "minecraft:texture_set": {{ {layers} }} }}"#
    ))
}

/// The link findings of a world whose resource packs have these files, the first on top.
fn linked(packs: &[&[(&'static str, &'static [u8])]]) -> Diagnostics {
    let packs = packs
        .iter()
        .enumerate()
        .map(|(index, files)| resource_pack_of(2 + index as u128, files))
        .collect();
    stacks_of(Vec::new(), packs, LoadOptions::default()).link()
}

/// What a finding says: its code, severity and JSON path.
fn said(finding: &Diagnostic) -> (&'static str, Severity, String) {
    (
        finding.code.id(),
        finding.severity,
        finding.location.json_path.to_string(),
    )
}

/// What the findings at the texture set say.
fn at_set(found: &Diagnostics) -> Vec<(&'static str, Severity, String)> {
    in_file(found, SET).into_iter().map(said).collect()
}

#[test]
fn a_layer_image_whose_header_does_not_decode_is_an_error_at_the_layer() {
    let found = linked(&[&[
        (SET, set(r#""color": "stone""#)),
        ("textures/blocks/stone.png", b"not a png"),
    ]]);
    assert_eq!(
        at_set(&found),
        [(
            "core/layer_image_undecodable",
            Severity::Error,
            "minecraft:texture_set/color".to_owned()
        )]
    );
    let finding = in_file(&found, SET)[0];
    assert_eq!(finding.phase, Phase::Link);
    assert_eq!(
        finding.location.pack.as_ref().expect("the pack").name(),
        "rp 2"
    );
}

#[test]
fn a_layer_image_of_a_channel_count_the_layer_does_not_take_is_an_error_at_the_layer() {
    // `metalness_emissive_roughness_subsurface` takes four channels only.
    let world = |kind: u8| {
        at_set(&linked(&[&[
            (
                SET,
                set(
                    r#""color": [1, 2, 3, 4], "metalness_emissive_roughness_subsurface": "stone_mers""#,
                ),
            ),
            ("textures/blocks/stone_mers.png", png(kind)),
        ]]))
    };
    assert_eq!(world(6), []);
    assert_eq!(
        world(2),
        [(
            "core/layer_image_format",
            Severity::Error,
            "minecraft:texture_set/metalness_emissive_roughness_subsurface".to_owned()
        )]
    );
    // `color` takes three or four.
    let color = |kind: u8| {
        at_set(&linked(&[&[
            (SET, set(r#""color": "stone""#)),
            ("textures/blocks/stone.png", png(kind)),
        ]]))
    };
    assert_eq!(color(2), []);
    assert_eq!(color(6), []);
    assert_eq!(
        color(4),
        [(
            "core/layer_image_format",
            Severity::Error,
            "minecraft:texture_set/color".to_owned()
        )]
    );
}

#[test]
fn every_image_layer_of_a_set_is_checked() {
    let found = linked(&[&[
        (
            SET,
            set(
                r#""color": "stone", "normal": "stone_n", "metalness_emissive_roughness": "stone_mer""#,
            ),
        ),
        ("textures/blocks/stone.png", png(6)),
        ("textures/blocks/stone_n.png", png(0)),
        ("textures/blocks/stone_mer.png", b""),
    ]]);
    let mut said = at_set(&found);
    said.sort();
    assert_eq!(
        said,
        [
            (
                "core/layer_image_format",
                Severity::Error,
                "minecraft:texture_set/normal".to_owned()
            ),
            (
                "core/layer_image_undecodable",
                Severity::Error,
                "minecraft:texture_set/metalness_emissive_roughness".to_owned()
            ),
        ]
    );
}

// The findings are errors: no lint, and told with the lints off.
#[test]
fn a_layer_image_finding_is_told_with_the_lints_off() {
    let set = stacks_of(
        Vec::new(),
        vec![resource_pack_of(
            2,
            &[
                (SET, set(r#""color": "stone""#)),
                ("textures/blocks/stone.png", b"not a png"),
            ],
        )],
        LoadOptions::default(),
    );
    let found = set.link_with(&LinkOptions {
        lints: false,
        ..Default::default()
    });
    assert_eq!(
        at_set(&found),
        [(
            "core/layer_image_undecodable",
            Severity::Error,
            "minecraft:texture_set/color".to_owned()
        )]
    );
}

// The load holds a layer to an image in the set's own pack: the image the rules read is
// that pack's, whatever a higher pack has at the path.
#[test]
fn a_layer_is_held_to_the_image_of_the_set_s_own_pack() {
    let found = linked(&[
        &[("textures/blocks/stone_n.png", b"not a png")],
        &[
            (SET, set(r#""color": [1, 2, 3, 4], "normal": "stone_n""#)),
            ("textures/blocks/stone_n.png", png(6)),
        ],
    ]);
    assert_eq!(at_set(&found), []);
}

/// An 18-byte TGA header of this image type, colour-map entry size and pixel depth.
fn tga(kind: u8, map_entry: u8, depth: u8) -> &'static [u8] {
    let mut bytes = vec![0u8; 18];
    bytes[1] = u8::from(map_entry != 0);
    bytes[2] = kind;
    bytes[7] = map_entry;
    bytes[12] = 16;
    bytes[14] = 16;
    bytes[16] = depth;
    Box::leak(bytes.into_boxed_slice())
}

/// The first chunks of a 1x1 colour-mapped PNG: `IHDR`, a palette of one colour and, with
/// `alpha`, the `tRNS` chunk that gives the palette alpha. (No reader here checks a CRC.)
fn palette_png(alpha: bool) -> &'static [u8] {
    let mut bytes = png(3).to_vec();
    // `png` stops after the `IHDR` data: its CRC first.
    bytes.extend([0; 4]);
    bytes.extend(b"\0\0\0\x03PLTE\x10\x20\x30\0\0\0\0");
    if alpha {
        bytes.extend(b"\0\0\0\x01tRNS\x80\0\0\0\0");
    }
    bytes.extend(b"\0\0\0\0IDAT\0\0\0\0");
    Box::leak(bytes.into_boxed_slice())
}

// The channel count the rule compares is the decoded image's, and every format is judged by
// it. A TGA decodes to four channels whatever its header's depth: the game's own packs put
// 24-bit TGAs on `metalness_emissive_roughness_subsurface` (four channels only) and a
// colour-mapped one on `normal`. A colour-mapped PNG decodes to its palette's colours: three
// channels, four with a `tRNS` chunk.
#[test]
fn a_tga_and_a_colour_mapped_png_are_judged_by_their_decoded_channels() {
    const MERS: &str =
        r#""color": [1, 2, 3, 4], "metalness_emissive_roughness_subsurface": "stone_mers""#;
    // A true-colour TGA of 24 bits, and one of 8 bits with a colour map.
    for image in [tga(2, 0, 24), tga(10, 0, 24), tga(1, 24, 8)] {
        let found = linked(&[&[(SET, set(MERS)), ("textures/blocks/stone_mers.tga", image)]]);
        assert_eq!(at_set(&found), []);
    }
    let found = linked(&[&[
        (SET, set(r#""color": [1, 2, 3, 4], "normal": "stone_n""#)),
        ("textures/blocks/stone_n.tga", tga(1, 24, 8)),
    ]]);
    assert_eq!(at_set(&found), []);
    // A PNG of colour type 3 has three channels: enough for `color`, with or without alpha.
    for image in [png(3), palette_png(false), palette_png(true)] {
        let found = linked(&[&[
            (SET, set(r#""color": "stone""#)),
            ("textures/blocks/stone.png", image),
        ]]);
        assert_eq!(at_set(&found), []);
    }
    // On the layer that takes four channels only, the palette needs its alpha: without the
    // `tRNS` chunk the image is refused, as an RGB PNG is.
    let found = linked(&[&[
        (SET, set(MERS)),
        ("textures/blocks/stone_mers.png", palette_png(true)),
    ]]);
    assert_eq!(at_set(&found), []);
    let found = linked(&[&[
        (SET, set(MERS)),
        ("textures/blocks/stone_mers.png", palette_png(false)),
    ]]);
    assert_eq!(
        at_set(&found),
        [(
            "core/layer_image_format",
            Severity::Error,
            "minecraft:texture_set/metalness_emissive_roughness_subsurface".to_owned()
        )]
    );
    // A colour-mapped image is no longer counted as its one index: a grey PNG still is one
    // channel, too few for `color`.
    let found = linked(&[&[
        (SET, set(r#""color": "stone""#)),
        ("textures/blocks/stone.png", png(0)),
    ]]);
    assert_eq!(
        at_set(&found),
        [(
            "core/layer_image_format",
            Severity::Error,
            "minecraft:texture_set/color".to_owned()
        )]
    );
    // A TGA whose header does not read is still no image.
    let found = linked(&[&[
        (SET, set(MERS)),
        ("textures/blocks/stone_mers.tga", tga(0, 0, 24)),
    ]]);
    assert_eq!(
        at_set(&found),
        [(
            "core/layer_image_undecodable",
            Severity::Error,
            "minecraft:texture_set/metalness_emissive_roughness_subsurface".to_owned()
        )]
    );
}

/// What the load says at `file` of the texture lists and the texture sets of `set`: code,
/// severity, JSON path.
fn loaded(
    set: &bedrock_addon::pack::StackSet,
    file: &str,
) -> Vec<(&'static str, Severity, String)> {
    let rp = &set.resource;
    rp.texture_lists()
        .diagnostics()
        .chain(rp.texture_sets().diagnostics())
        .filter(|finding| {
            finding
                .location
                .path
                .as_ref()
                .is_some_and(|path| path.as_str() == file)
        })
        .map(said)
        .collect()
}

/// A list entry that no file of the pack matches is the load's information at the entry; the
/// link pass, which reads the texture files, adds nothing at the list.
#[cfg(feature = "texture_list")]
#[test]
fn a_list_entry_no_file_of_the_pack_matches_is_told_at_load_and_not_by_the_link_pass() {
    const LIST: &str = "textures/textures_list.json";
    let set = stacks(
        &[],
        &[(LIST, r#"[ "textures/blocks/gone" ]"#)],
        LoadOptions::default(),
    );
    assert_eq!(
        loaded(&set, LIST),
        [("core/texture_not_found", Severity::Info, "0".to_owned())]
    );
    assert_eq!(in_file(&set.link(), LIST), Vec::<&Diagnostic>::new());
}

/// A layer image the set's pack lacks is the load's information, and the load refuses the set:
/// the link pass holds no refused set to its images.
#[test]
fn a_layer_image_the_set_s_pack_lacks_is_told_at_load_and_not_by_the_link_pass() {
    let set = stacks(
        &[],
        &[(
            SET,
            r#"{ "format_version": "1.16.100", "minecraft:texture_set": { "color": "stone" } }"#,
        )],
        LoadOptions::default(),
    );
    assert_eq!(
        loaded(&set, SET),
        [(
            "texture_set/set_no_image",
            Severity::Info,
            "minecraft:texture_set/color".to_owned()
        )]
    );
    assert_eq!(set.resource.texture_sets().rejected_sets().count(), 1);
    assert_eq!(at_set(&set.link()), []);
}
