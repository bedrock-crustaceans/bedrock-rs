//! The rules of the stack over the texture sets: the channel counts of a layer's image, on
//! bytes the caller supplies, and the capability lints of the packs that ship sets.

use bedrock_addon::diagnostic::Severity::{Error, Info};
use bedrock_addon::families::texture_set::LayerKind;
use bedrock_addon::pack::{OpenOptions, Pack, PackOrigin, PackStack, Resource};
use bedrock_addon::storage::PackPath;

use crate::texture_set::common::{finding, fixture_file, rendered, stack_of};
use crate::texture_set::{STONE_SET, findings, stack};

const PNG: &str = "textures/blocks/stone.png";

// ---- the channel counts of a layer's image ---------------------------------------------------

// The game checks the image while it loads the set; our load reads no image, so the channel
// rule is the caller's to run on the bytes it reads.
#[test]
fn a_three_channel_image_on_mers_has_the_wrong_format() {
    let stack = stack("three_channel_mers_image");
    let images = stack.layer_images();
    assert_eq!(images.len(), 1);
    let image = &images[0];
    assert_eq!(image.layer, LayerKind::Mers);
    let bytes = fixture_file(
        "stack/three_channel_mers_image",
        &format!("pack_a/{}", image.image.path),
    );
    let found = image.check(&bytes).expect("a finding");
    assert_eq!(
        rendered([&found]),
        [finding(
            "core/layer_image_format",
            Error,
            "minecraft:texture_set/metalness_emissive_roughness_subsurface",
            "layer image has an unsupported channel count"
        )]
    );
    assert_eq!(found.location.path.as_ref().unwrap().as_str(), STONE_SET);
    assert_eq!(found.location.pack.as_ref().unwrap().index(), Some(0));
    // The same bytes pass on a layer that takes three channels.
    let four = fixture_file("stack/set_and_image", &format!("pack_a/{PNG}"));
    assert!(image.check(&four).is_none(), "four channels pass");
}

/// A PNG header of colour type `kind` (0 grey, 2 RGB, 4 grey-alpha, 6 RGBA).
fn png(kind: u8) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    bytes.extend([0, 0, 0, 1, 0, 0, 0, 1, 8, kind, 0, 0, 0]);
    bytes
}

/// The finding of `bytes` as the image of the one layer of `layers` (a 1.21.30 payload beside
/// `color`) that names `textures/blocks/x.png`.
fn checked(layers: &str, bytes: &[u8]) -> Option<&'static str> {
    let text =
        format!(r#"{{ "format_version": "1.21.30", "minecraft:texture_set": {{ {layers} }} }}"#);
    let files: &[(&str, &[u8])] = &[(STONE_SET, text.as_bytes()), ("textures/blocks/x.png", b"")];
    let stack = crate::texture_set::common::stack_of_files(&[files]);
    let images = stack.layer_images();
    assert_eq!(images.len(), 1, "{:?}", findings(&stack));
    images[0].check(bytes).map(|found| {
        assert_eq!(found.severity, Error);
        found.code.id()
    })
}

#[test]
fn each_layer_takes_its_own_channel_counts() {
    const C: &str = r#""color": [1, 2, 3, 4]"#;
    let (grey, rgb, grey_alpha, rgba) = (png(0), png(2), png(4), png(6));
    let bad = Some("core/layer_image_format");
    // color, normal and metalness_emissive_roughness: 3 or 4.
    for layer in [
        r#""color": "x""#.to_owned(),
        format!(r#"{C}, "normal": "x""#),
        format!(r#"{C}, "metalness_emissive_roughness": "x""#),
    ] {
        assert_eq!(checked(&layer, &grey), bad, "{layer}");
        assert_eq!(checked(&layer, &grey_alpha), bad, "{layer}");
        assert_eq!(checked(&layer, &rgb), None, "{layer}");
        assert_eq!(checked(&layer, &rgba), None, "{layer}");
    }
    // metalness_emissive_roughness_subsurface: 4 only.
    let mers = format!(r#"{C}, "metalness_emissive_roughness_subsurface": "x""#);
    assert_eq!(checked(&mers, &rgb), bad);
    assert_eq!(checked(&mers, &rgba), None);
    // heightmap: 1 to 4.
    let heightmap = format!(r#"{C}, "heightmap": "x""#);
    for bytes in [&grey, &grey_alpha, &rgb, &rgba] {
        assert_eq!(checked(&heightmap, bytes), None);
    }
}

// The game decodes the image at load; ours reads only the header, and the caller does.
#[test]
fn an_image_whose_header_does_not_decode_is_undecodable() {
    assert_eq!(
        checked(r#""color": "x""#, b"not a png"),
        Some("core/layer_image_undecodable")
    );
    assert_eq!(
        checked(r#""color": "x""#, b""),
        Some("core/layer_image_undecodable")
    );
}

// ---- the capability lints ---------------------------------------------------------------------

const SET: &[u8] =
    br#"{ "format_version": "1.21.30", "minecraft:texture_set": { "color": [1, 2, 3, 4] } }"#;

/// A resource pack with UUID `n`, the given `min_engine_version` and capabilities, and `files`.
fn pack(
    n: u128,
    min_engine: [u16; 3],
    capabilities: &[&str],
    files: &[(&str, &[u8])],
    origin: PackOrigin,
) -> Pack {
    let capabilities: Vec<String> = capabilities.iter().map(|c| format!("\"{c}\"")).collect();
    let manifest = format!(
        r#"{{ "format_version": 2,
  "header": {{ "name": "pack {n}", "description": "", "uuid": "{}", "version": [1, 0, 0],
              "min_engine_version": [{}, {}, {}] }},
  "modules": [{{ "type": "resources", "uuid": "{}", "version": [1, 0, 0] }}],
  "capabilities": [{}] }}"#,
        uuid::Uuid::from_u128(n),
        min_engine[0],
        min_engine[1],
        min_engine[2],
        uuid::Uuid::from_u128(n | 0xffff_0000_0000_0000_0000),
        capabilities.join(", "),
    );
    let mut all = vec![(
        PackPath::new("manifest.json").unwrap(),
        manifest.into_bytes(),
    )];
    for (path, bytes) in files {
        all.push((PackPath::new(path).unwrap(), bytes.to_vec()));
    }
    let options = OpenOptions {
        origin,
        ..OpenOptions::default()
    };
    Pack::from_files(all, &options).unwrap_or_else(|error| panic!("pack {n}: {error}"))
}

/// The lints of the group: code, severity and the pack's place in the stack.
fn lints(stack: &PackStack<Resource>) -> Vec<(&'static str, usize)> {
    crate::texture_set::group(stack)
        .map(|found| {
            assert_eq!(found.severity, Info, "{found}");
            assert_eq!(
                found.location.path.as_ref().unwrap().as_str(),
                "manifest.json"
            );
            (
                found.code.id(),
                crate::texture_set::common::pack_index(found).unwrap(),
            )
        })
        .collect()
}

const WITH_SET: &[(&str, &[u8])] = &[(STONE_SET, SET)];
const OLD: [u16; 3] = [1, 21, 0];

#[test]
fn a_pack_with_texture_sets_and_no_capability_gets_a_hint() {
    let stack = stack_of(vec![pack(1, OLD, &[], WITH_SET, PackOrigin::User)]);
    assert_eq!(lints(&stack), [("core/capability_hint", 0)]);
}

#[test]
fn a_pack_without_texture_sets_gets_no_hint() {
    let none = stack_of(vec![pack(1, OLD, &[], &[], PackOrigin::User)]);
    assert_eq!(lints(&none), []);
}

#[test]
fn a_pack_with_pbr_gets_no_lint() {
    let stack = stack_of(vec![pack(
        1,
        [1, 21, 120],
        &["pbr"],
        WITH_SET,
        PackOrigin::User,
    )]);
    assert_eq!(lints(&stack), []);
}

#[test]
fn raytraced_alone_silences_the_hint() {
    let stack = stack_of(vec![pack(
        1,
        OLD,
        &["raytraced"],
        WITH_SET,
        PackOrigin::User,
    )]);
    assert_eq!(lints(&stack), []);
}

#[test]
fn a_capability_of_any_pack_of_the_stack_silences_the_hint() {
    let stack = stack_of(vec![
        pack(1, OLD, &[], WITH_SET, PackOrigin::User),
        pack(2, OLD, &["pbr"], &[], PackOrigin::User),
    ]);
    assert_eq!(lints(&stack), []);
}

/// Without a capability, each pack that ships sets gets its own hint, and the other none.
#[test]
fn only_the_pack_that_ships_sets_gets_the_hint() {
    let stack = stack_of(vec![
        pack(1, OLD, &[], &[], PackOrigin::User),
        pack(2, OLD, &["other"], WITH_SET, PackOrigin::User),
    ]);
    assert_eq!(lints(&stack), [("core/capability_hint", 1)]);
}

#[test]
fn a_pack_from_1_21_110_without_pbr_turns_vibrant_visuals_off() {
    let stack = stack_of(vec![pack(1, [1, 21, 110], &[], &[], PackOrigin::User)]);
    assert_eq!(
        lints(&stack),
        [("core/vibrant_visuals_disabled_by_pack", 0)]
    );
}

#[test]
fn raytraced_alone_does_not_keep_vibrant_visuals_on() {
    let stack = stack_of(vec![pack(
        1,
        [1, 21, 110],
        &["raytraced"],
        &[],
        PackOrigin::User,
    )]);
    assert_eq!(
        lints(&stack),
        [("core/vibrant_visuals_disabled_by_pack", 0)]
    );
}

#[test]
fn pbr_keeps_vibrant_visuals_on_from_1_21_110() {
    let stack = stack_of(vec![pack(1, [1, 21, 110], &["pbr"], &[], PackOrigin::User)]);
    assert_eq!(lints(&stack), []);
}

#[test]
fn a_pack_below_1_21_110_never_turns_vibrant_visuals_off() {
    let stack = stack_of(vec![pack(1, [1, 21, 100], &[], &[], PackOrigin::User)]);
    assert_eq!(lints(&stack), []);
    // The last version below the gate.
    let stack = stack_of(vec![pack(1, [1, 21, 109], &[], &[], PackOrigin::User)]);
    assert_eq!(lints(&stack), []);
}

#[test]
fn a_base_game_pack_never_turns_vibrant_visuals_off() {
    let stack = stack_of(vec![pack(1, [1, 26, 0], &[], &[], PackOrigin::Package)]);
    assert_eq!(lints(&stack), []);
}
