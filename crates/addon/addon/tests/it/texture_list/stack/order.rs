//! The lists of several packs: each pack's claims in stack order, and each list linted against
//! its own pack's files.

use crate::texture_list::common::{
    about_the_list, claim, claims, found, not_found, pack_index, shown, stack2,
};

#[test]
fn the_first_claim_of_a_path_wins() {
    // The top pack lists `textures/x` without having it; the lower pack has the image.
    let stack = stack2("list_above_the_image");
    assert_eq!(claims(&stack), [claim("textures/x", 0)]);
}

#[test]
fn an_entry_another_pack_has_is_still_stale_in_its_own_pack() {
    let stack = stack2("list_above_the_image");
    assert_eq!(found(&stack), [not_found(0)]);
}

#[test]
fn a_lower_pack_claims_what_the_top_pack_s_list_omits() {
    // The top pack has `textures/x.png` and a list without it; the lower pack lists it.
    let stack = stack2("image_above_a_list");
    let claims = claims(&stack);
    assert!(claims.contains(&claim("textures/x", 1)), "{claims:?}");
}

#[test]
fn each_pack_s_list_is_linted_against_its_own_files() {
    let stack = stack2("image_above_a_list");
    // The top pack's list omits an image; the lower one lists what it does not have.
    let findings: Vec<_> = stack.texture_lists().diagnostics().collect();
    assert_eq!(
        shown(findings.iter().copied()),
        [about_the_list(), not_found(0)]
    );
    assert_eq!(pack_index(findings[0]), Some(0));
    assert_eq!(pack_index(findings[1]), Some(1));
}
