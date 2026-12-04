//! The findings the content log prints for an atlas that loads: the weights' clamp, the empty
//! texture name, the grades of the reader's findings, and the image paths no pack has.

use bedrock_addon_core::diagnostic::Severity::{Error, Info, Warning};

use crate::common::{
    finding, findings, inline, item, item_findings, item_fixture, object_layers, terrain,
    terrain_fixture, x,
};

#[test]
fn terrain_weights_outside_the_range_are_clamped_with_a_warning() {
    let atlases = terrain_fixture("weight_clamp");
    let weights: Vec<f32> = object_layers(x(&atlases))
        .iter()
        .map(|l| l.weight())
        .collect();
    assert_eq!(weights, [0.05, 0.05, 0.05, 1_000_000.0, 70.0]);
    let low = "Variations texture weight cannot be lower than 0.05";
    let high = "Variations texture weight cannot be higher than 1000000";
    let at = |index: usize| format!("texture_data/x/textures/{index}/weight");
    assert_eq!(
        findings(&atlases),
        [
            finding("texture_atlas/weight_low", Warning, &at(0), low),
            finding("texture_atlas/weight_low", Warning, &at(1), low),
            finding("texture_atlas/weight_low", Warning, &at(2), low),
            finding("texture_atlas/weight_high", Warning, &at(3), high),
        ]
    );
}

#[test]
fn item_weights_outside_the_range_are_clamped_with_a_warning() {
    let atlases = item_fixture("weight_clamp");
    let a = item(&atlases).get("a").unwrap();
    assert_eq!(a.layers(0)[0].weight.to_bits(), 0.05f32.to_bits());
    assert_eq!(a.layers(1)[0].weight.to_bits(), 1_000_000f32.to_bits());
    assert_eq!(
        item_findings(&atlases),
        [
            finding(
                "texture_atlas/weight_low",
                Warning,
                "texture_data/a/textures/0/weight",
                "Variations texture weight cannot be lower than 0.05"
            ),
            finding(
                "texture_atlas/weight_high",
                Warning,
                "texture_data/a/textures/1/weight",
                "Variations texture weight cannot be higher than 1000000"
            ),
        ]
    );
}

#[test]
fn the_ends_of_the_weight_range_are_inside_it() {
    let atlases = inline(
        r#"{ "texture_name": "atlas.terrain", "texture_data": { "x": { "textures": [
            { "weight": 0.05 }, { "weight": 1000000 }, { "weight": 1 }, {} ] } } }"#,
    );
    let weights: Vec<Option<f32>> = object_layers(x(&atlases))
        .iter()
        .map(|l| l.weight)
        .collect();
    assert_eq!(weights, [Some(0.05), Some(1_000_000.0), Some(1.0), None]);
    assert_eq!(
        object_layers(x(&atlases))[3].weight().to_bits(),
        1.0f32.to_bits()
    );
    assert_eq!(findings(&atlases), []);
}

#[test]
fn an_empty_texture_name_builds_the_atlas_with_the_game_s_assertion() {
    let atlases = inline(r#"{ "texture_name": "" }"#);
    assert_eq!(terrain(&atlases).texture_name, "");
    assert_eq!(
        findings(&atlases),
        [finding(
            "texture_atlas/no_texture_page",
            Info,
            "texture_name",
            "Atlas textures must contain at least one defined texture page"
        )]
    );
}

/// The colour texts are the game's content-log errors (the game's colour value parser,
/// `_contentLog(true, 3, 17)`) after which the atlas loads — kept
/// errors; the crate's own lints of the reader are informations.
#[test]
fn the_atlas_reader_grades_as_the_game_logs() {
    let atlases = inline(
        r#"{ "texture_name": "atlas.terrain", "extra": 1, "texture_data": {
            "a": { "textures": [] },
            "b": { "textures": [5] },
            "c": { "textures": { "variations": [5] } },
            "d": { "textures": "t", "isotropic": { "bogus": true } },
            "e": { "textures": [ { "path": "t", "tint_color": [1.5, 2, 3] } ] },
            "f": { "textures": [ { "path": "t", "tint_color": 7 } ] } } }"#,
    );
    let mut told: Vec<(
        String,
        &'static str,
        bedrock_addon_core::diagnostic::Severity,
        bool,
    )> = atlases
        .terrain_atlas
        .diagnostics()
        .filter(|finding| finding.code.id() != "core/texture_not_found")
        .map(|finding| {
            (
                finding.location.json_path.to_string(),
                finding.code.id(),
                finding.severity,
                finding.kept,
            )
        })
        .collect();
    told.sort();
    assert_eq!(
        told,
        [
            ("extra".to_owned(), "core/unrecognized_field", Info, false),
            (
                "texture_data/a/textures".to_owned(),
                "core/invalid_value",
                Info,
                false
            ),
            (
                "texture_data/b/textures/0".to_owned(),
                "core/invalid_value",
                Info,
                false
            ),
            (
                "texture_data/c/textures/variations/0".to_owned(),
                "core/invalid_value",
                Info,
                false
            ),
            (
                "texture_data/d/isotropic".to_owned(),
                "core/unrecognized_field",
                Info,
                false
            ),
            (
                "texture_data/e/textures/0/tint_color/0".to_owned(),
                "texture_atlas/not_integral",
                Error,
                true
            ),
            (
                "texture_data/f/textures/0/tint_color".to_owned(),
                "texture_atlas/bad_color",
                Error,
                true
            ),
        ]
    );
    // The atlas and every tile load.
    assert_eq!(terrain(&atlases).len(), 6);
}

/// Each image path of the atlas is looked up in the stack: with no image in it, every path is
/// missing, one finding each.
#[test]
fn every_image_path_no_pack_has_is_a_finding() {
    let atlases = terrain_fixture("vanilla");
    let found: Vec<_> = atlases.terrain_atlas.diagnostics().collect();
    let missing = found
        .iter()
        .filter(|finding| finding.code.id() == "core/texture_not_found")
        .count();
    assert_eq!(missing, found.len(), "nothing but the missing images");
    assert!(missing > 1367, "one finding per image path: {missing}");
}
