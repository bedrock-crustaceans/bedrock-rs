//! The caustics texture of the deferred water settings; and that the default identifiers of
//! the settings are no link finding.

// With the texture families off the rule is not compiled: the module holds the test of that and
// the test of the default identifiers, and the helpers of the others are unused.
#![cfg_attr(
    not(all(feature = "texture_file", feature = "texture_set")),
    allow(dead_code, unused_imports)
)]

use bedrock_addon::diagnostic::{Diagnostics, Phase, Severity};
use bedrock_addon::load::LoadOptions;
use bedrock_addon::pack::LinkOptions;

use super::common::{Told, told};
use crate::link::common::{leak, link, resource_pack, resource_pack_of, stacks_of, unloaded_pack};

const WATER: &str = "water/water.json";

/// The findings at the file `path`.
fn at(found: &Diagnostics, path: &str) -> Vec<Told> {
    crate::link::common::in_file(found, path)
        .into_iter()
        .map(told)
        .collect()
}

const MEMBER: &str = "minecraft:water_settings/caustics/texture";
const IMAGE: &str = "textures/environment/caustics.png";

/// Water settings `demo:water` whose caustics are the texture `texture`.
fn water(texture: &str) -> &'static [u8] {
    leak(&format!(
        r#"{{"format_version": "1.26.20", "minecraft:water_settings": {{
            "description": {{"identifier": "demo:water"}}, "caustics": {{"texture": "{texture}"}}}}}}"#
    ))
}

/// The header of a PNG of `width` by `height`: all the pass reads of an image.
fn png(width: u32, height: u32) -> &'static [u8] {
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];
    png.extend_from_slice(b"IHDR");
    png.extend_from_slice(&width.to_be_bytes());
    png.extend_from_slice(&height.to_be_bytes());
    png.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    Box::leak(png.into_boxed_slice())
}

/// The link findings of a world of one resource pack with the settings (naming
/// `textures/environment/caustics`) and `files`.
fn link_water(files: &[(&'static str, &'static [u8])]) -> Diagnostics {
    let mut all = vec![(WATER, water("textures/environment/caustics"))];
    all.extend_from_slice(files);
    let set = stacks_of(
        Vec::new(),
        vec![resource_pack_of(2, &all)],
        LoadOptions::default(),
    );
    set.link()
}

/// The findings of [`link_water`] at the water file.
fn linked(files: &[(&'static str, &'static [u8])]) -> Vec<Told> {
    at(&link_water(files), WATER)
}

/// Whether each finding at the water file is kept, and its text.
fn kept_texts(found: &Diagnostics) -> Vec<(bool, String)> {
    crate::link::common::in_file(found, WATER)
        .iter()
        .map(|finding| (finding.kept, finding.code.to_string()))
        .collect()
}

fn error(code: &'static str) -> Told {
    (
        code,
        Severity::Error,
        Phase::Link,
        "rp 2".to_owned(),
        WATER.to_owned(),
        MEMBER.to_owned(),
        "texture",
        "textures/environment/caustics".to_owned(),
    )
}

#[cfg(all(feature = "texture_file", feature = "texture_set"))]
#[test]
fn a_caustics_image_of_whole_frames_is_no_finding() {
    // One frame, and four frames stacked.
    assert_eq!(linked(&[(IMAGE, png(16, 16))]), []);
    assert_eq!(linked(&[(IMAGE, png(16, 64))]), []);
}

#[cfg(all(feature = "texture_file", feature = "texture_set"))]
#[test]
fn a_caustics_texture_no_pack_has_is_a_kept_error_with_the_clients_text() {
    let set = stacks_of(
        Vec::new(),
        vec![resource_pack_of(
            2,
            &[(WATER, water("textures/environment/caustics"))],
        )],
        LoadOptions::default(),
    );
    let found = set.link();
    assert_eq!(
        at(&found, WATER),
        [error("deferred_settings/caustics_not_found")]
    );
    assert_eq!(
        kept_texts(&found),
        [(
            true,
            "Resource pack caustics texture could not be loaded. No texture could be found at \"textures/environment/caustics\".".to_owned()
        )]
    );
}

/// Both sides of "the height is a multiple of the width".
#[cfg(all(feature = "texture_file", feature = "texture_set"))]
#[test]
fn an_image_that_is_no_whole_number_of_frames_is_a_kept_error_with_the_clients_text() {
    let found = link_water(&[(IMAGE, png(16, 40))]);
    assert_eq!(
        at(&found, WATER),
        [error("deferred_settings/caustics_frames")]
    );
    assert_eq!(
        kept_texts(&found),
        [(
            true,
            "Caustics texture \"textures/environment/caustics\" provided in resource pack does not evenly divide into frames. Ensure the texture height is evenly divisible by the width.".to_owned()
        )]
    );
    assert_eq!(linked(&[(IMAGE, png(16, 48))]), []);
}

/// A file that is no PNG under a PNG's name.
#[cfg(all(feature = "texture_file", feature = "texture_set"))]
#[test]
fn an_image_that_does_not_decode_is_a_kept_error() {
    let found = link_water(&[(IMAGE, b"not an image")]);
    assert_eq!(
        at(&found, WATER),
        [error("deferred_settings/caustics_undecodable")]
    );
    assert_eq!(
        kept_texts(&found)
            .into_iter()
            .map(|(kept, _)| kept)
            .collect::<Vec<_>>(),
        [true]
    );
}

#[cfg(all(feature = "texture_file", feature = "texture_set"))]
#[test]
fn the_highest_packs_image_is_the_one_judged() {
    let water = (WATER, water("textures/environment/caustics"));
    let judged = |top: &'static [u8], bottom: &'static [u8]| {
        let set = stacks_of(
            Vec::new(),
            vec![
                resource_pack_of(2, &[water, (IMAGE, top)]),
                resource_pack_of(3, &[(IMAGE, bottom)]),
            ],
            LoadOptions::default(),
        );
        at(&set.link(), WATER)
    };
    assert_eq!(judged(png(16, 16), png(16, 40)), []);
    assert_eq!(
        judged(png(16, 40), png(16, 16)),
        [error("deferred_settings/caustics_frames")]
    );
}

#[cfg(all(feature = "texture_file", feature = "texture_set"))]
#[test]
fn an_image_whose_bytes_the_pack_does_not_hold_is_skipped_with_the_frames_note() {
    // The settings are resident in the higher pack; the image is in a pack a host opened
    // from a folder and did not load.
    let set = stacks_of(
        Vec::new(),
        vec![
            resource_pack_of(2, &[(WATER, water("textures/environment/caustics"))]),
            unloaded_pack(3, "resources", &[(IMAGE, png(16, 40))]),
        ],
        LoadOptions::default(),
    );
    let found = set.link();
    assert_eq!(at(&found, WATER), []);
    assert_eq!(
        at(&found, IMAGE)
            .iter()
            .map(|told| (told.0, told.1))
            .collect::<Vec<_>>(),
        [("core/file_not_loaded", Severity::Info)]
    );
    // Without the lints the file is skipped in silence.
    let quiet = set.link_with(&LinkOptions {
        lints: false,
        ..Default::default()
    });
    assert_eq!(at(&quiet, IMAGE), []);
    assert_eq!(at(&quiet, WATER), []);
}

#[cfg(all(feature = "texture_file", feature = "texture_set"))]
#[test]
fn water_settings_without_a_caustics_texture_are_no_finding() {
    let plain = r#"{"format_version": "1.26.20", "minecraft:water_settings": {"description": {"identifier": "demo:water"}}}"#;
    assert_eq!(at(&link(&[], &[(WATER, plain)]), WATER), []);
}

#[cfg(not(all(feature = "texture_file", feature = "texture_set")))]
#[test]
fn without_the_texture_families_no_caustics_texture_is_checked() {
    let water = r#"{"format_version": "1.26.20", "minecraft:water_settings": {
        "description": {"identifier": "demo:water"}, "caustics": {"texture": "textures/none"}}}"#;
    assert_eq!(at(&link(&[], &[(WATER, water)]), WATER), []);
}

// ---- the default identifiers ------------------------------------------------------------------

// The audit of the default identifier is the load's and cannot fire there either (the
// default identifier is that of a file just put into the map); its text is pinned by
// the family's unit test `a_default_identifier_the_map_lacks_is_the_game_s_could_not_find`
// and the choice of the default by
// `deferred_settings::stack::the_default_identifier_is_the_top_loadable_default_file_s`.
// The link pass adds nothing.
#[test]
fn the_default_identifiers_are_no_link_finding() {
    let lighting = r#"{"format_version": "1.26.0", "minecraft:lighting_settings": {"description": {"identifier": "demo:dusk"}}}"#;
    let set = stacks_of(
        Vec::new(),
        vec![resource_pack(2, &[("lighting/global.json", lighting)])],
        LoadOptions::default(),
    );
    let settings = set.resource.deferred_settings();
    assert_eq!(
        settings
            .defaults
            .lighting
            .as_ref()
            .map(bedrock_addon::id::Id::as_str),
        Some("demo:dusk")
    );
    assert_eq!(settings.defaults.water, None);
    assert_eq!(settings.diagnostics().count(), 0);
    assert_eq!(at(&set.link(), "lighting/global.json"), []);
}
