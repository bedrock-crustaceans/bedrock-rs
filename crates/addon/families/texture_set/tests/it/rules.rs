//! The post-validation the client runs after the schema pass: the layers a set must have and
//! the ones it may not have together; and, at format 1.26.60, the rules of the document the
//! client reads that version by.

use bedrock_addon_family_texture_set::codes::CEREAL_FAILED;

use crate::common::{
    PAYLOAD, STONE, STONE_SET, doc, error, layer, load_fixture, load_stone, parse, post_failed,
};

/// The codes and places of the findings of the set at `STONE` that did not load, in order.
fn refusal(version: &str, layers: &str) -> Vec<(&'static str, String)> {
    let loaded = load_stone(&doc(version, layers));
    loaded
        .rejected(STONE)
        .into_iter()
        .map(|(code, _, at, _)| (code, at))
        .collect()
}

#[test]
fn mer_and_mers_together_fail_the_post_validation() {
    let loaded = load_fixture("mer_and_mers");
    assert_eq!(
        loaded.rejected(STONE),
        [
            error(
                "texture_set/set_mer_and_mers",
                PAYLOAD,
                "TextureSet contains both `metalness_emissive_roughness` AND `metalness_emissive_roughness_subsurface` layers - this is not supported, and one should be removed"
            ),
            post_failed()
        ]
    );
}

#[test]
fn a_set_without_color_fails_before_the_other_rules() {
    let loaded = load_fixture("no_color");
    // The file also has `normal` and `heightmap` together: the missing colour is checked first.
    assert_eq!(
        loaded.rejected(STONE),
        [
            error(
                "texture_set/set_no_color",
                PAYLOAD,
                "There must at least be a color layer in any TextureSet"
            ),
            post_failed()
        ]
    );
}

#[test]
fn heightmap_and_normal_together_fail_the_post_validation() {
    let loaded = load_fixture("heightmap_and_normal");
    assert_eq!(
        loaded.rejected(STONE),
        [
            error(
                "texture_set/set_heightmap_and_normal",
                PAYLOAD,
                "TextureSet contains both `heightmap` AND `normal` layers - this is not currently supported, and one should be removed"
            ),
            post_failed()
        ]
    );
}

#[test]
fn a_1_26_60_set_without_colour_misses_a_required_field() {
    // Mojang's fixture, `TextureSetFormatVersion_1_26_60_No_Color_Fails`: the document reads
    // by a schema in which `color` is required, so it is no post-validation rule and the
    // JsonUtil lines do not follow.
    let layers = r#""metalness_emissive_roughness_subsurface": [5, 6, 7, 8]"#;
    assert_eq!(
        refusal("1.26.60", layers),
        [
            ("core/required_field_missing", layer("color")),
            ("texture_set/cereal_failed", String::new()),
        ]
    );
    // The same body at 1.21.30 is the post-validation rule, with the JsonUtil closing line.
    assert_eq!(
        refusal("1.21.30", layers),
        [
            ("texture_set/set_no_color", PAYLOAD.to_owned()),
            ("texture_set/set_post_failed", String::new()),
        ]
    );
}

#[test]
fn a_1_26_60_set_with_heightmap_and_normal_is_refused_by_its_own_rule() {
    assert_eq!(
        refusal(
            "1.26.60",
            r#""color": "c", "heightmap": "h", "normal": "n""#
        ),
        [
            (
                "texture_set/set_heightmap_and_normal_cereal",
                PAYLOAD.to_owned()
            ),
            ("texture_set/cereal_failed", String::new()),
        ]
    );
}

#[test]
fn a_1_26_60_set_with_mer_and_mers_is_refused_by_its_own_rule() {
    let layers = r#""color": "c", "metalness_emissive_roughness": "m", "metalness_emissive_roughness_subsurface": "s""#;
    assert_eq!(
        refusal("1.26.60", layers),
        [
            ("texture_set/set_mer_and_mers_cereal", PAYLOAD.to_owned()),
            ("texture_set/cereal_failed", String::new()),
        ]
    );
}

#[test]
fn a_1_26_60_set_with_mer_and_the_single_layers_is_not_refused_for_them() {
    // The client's rule for them is a JsonUtil one: the 1.26.60 schema has no such rule.
    let text = doc(
        "1.26.60",
        r#""color": "c", "metalness_emissive_roughness": "m", "metalness": "x", "emissive": "y", "roughness": "z""#,
    );
    let loaded = load_stone(&text);
    assert!(
        loaded
            .findings()
            .iter()
            .all(|(code, ..)| *code != "texture_set/set_mer_and_single"),
        "{:?}",
        loaded.findings()
    );
    // The set itself reads; the layers' images are the stack's to find.
    parse(&text);
}

#[test]
fn a_1_26_60_set_with_a_colour_of_the_wrong_length_is_refused_with_the_colour_type_s_text() {
    assert_eq!(
        refusal("1.26.60", r#""color": [1, 2, 3]"#),
        [
            ("texture_set/color_255_rgba", layer("color")),
            ("texture_set/cereal_failed", String::new()),
        ]
    );
    assert_eq!(
        refusal(
            "1.26.60",
            r#""color": "c", "metalness_emissive_roughness": [1, 2, 3, 4]"#
        ),
        [
            (
                "texture_set/color_255_rgb",
                layer("metalness_emissive_roughness")
            ),
            ("texture_set/cereal_failed", String::new()),
        ]
    );
}

/// The closing line of a rejected 1.26.60 document names the file's path, and a 1.21.30 one
/// has no such line.
#[test]
fn a_rejected_1_26_60_set_closes_with_the_path_of_its_file() {
    let args_of_closing = |version: &str| {
        let loaded = load_stone(&doc(version, r#""color": [1, 2, 3]"#));
        let rejected = loaded
            .sets
            .rejected_sets()
            .find_map(|(beside, rejected)| (beside == STONE).then_some(rejected))
            .expect("the set is rejected");
        rejected
            .diagnostics
            .iter()
            .find_map(|d| d.code.args_of(&CEREAL_FAILED).map(<[String]>::to_vec))
    };
    assert_eq!(args_of_closing("1.26.60"), Some(vec![STONE_SET.to_owned()]));
    assert_eq!(args_of_closing("1.21.30"), None);
}
