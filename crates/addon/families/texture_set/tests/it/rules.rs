//! The post-validation the client runs after the schema pass: the layers a set must have and
//! the ones it may not have together.

use crate::common::{PAYLOAD, STONE, error, load_fixture, post_failed};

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
