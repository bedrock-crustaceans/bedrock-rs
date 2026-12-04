//! What a pack claims for preloading: the entries of its list, or what the client's scan of its
//! `textures/` finds.

use bedrock_addon_family_texture_list::{TextureListMode, scan_claims};

use super::common::{A, claim, claims, fixture_files, load_fixture, mode};

#[test]
fn a_pack_with_only_the_misnamed_list_claims_what_its_scan_finds() {
    // Every image, bytewise by path: not the misnamed list's order.
    let scanned: Vec<_> = fixture_files("misnamed_sample_list")
        .iter()
        .filter_map(|(path, _)| path.strip_suffix(".png"))
        .map(|stem| claim(stem, 0))
        .collect();
    assert_eq!(scanned.len(), 20);
    assert_eq!(claims(&load_fixture("misnamed_sample_list")), scanned);
}

#[test]
fn a_list_claims_each_of_its_entries() {
    let stack = load_fixture("sample_list");
    let TextureListMode::List { entries } = mode(&stack) else {
        panic!("not list mode");
    };
    // In the list's order, which is not the scan's.
    let listed: Vec<_> = entries.iter().map(|entry| claim(entry, 0)).collect();
    assert_eq!(listed.len(), 20);
    assert_eq!(claims(&stack), listed);
}

#[test]
fn a_pack_without_a_list_is_scanned() {
    let stack = load_fixture("no_list");
    assert_eq!(mode(&stack), TextureListMode::Scan);
    assert_eq!(claims(&stack), [claim(A, 0)]);
}

#[test]
fn a_list_claims_only_its_entries() {
    // The list is what is claimed, not the images it omits.
    let stack = load_fixture("list_omitting_an_image");
    assert_eq!(claims(&stack), [claim(A, 0)]);
}

#[test]
fn a_repeated_entry_is_one_claim() {
    let stack = load_fixture("repeated_entry");
    assert_eq!(claims(&stack), [claim(A, 0)]);
}

#[test]
fn the_scan_claims_no_image_with_an_upper_case_extension() {
    let stack = load_fixture("upper_case_extension");
    assert_eq!(claims(&stack), []);
}

#[test]
fn a_texture_set_and_its_image_are_one_claim() {
    let stack = load_fixture("texture_set_beside_its_image");
    assert_eq!(claims(&stack), [claim("textures/blocks/c", 0)]);
}

#[test]
fn the_layer_images_of_a_texture_set_are_not_claimed() {
    let stack = load_fixture("texture_set_layers");
    assert_eq!(
        claims(&stack),
        [claim("textures/blocks/c", 0), claim("textures/blocks/d", 0)]
    );
}

#[test]
fn a_layer_named_with_an_extension_leaves_its_image_claimed() {
    let stack = load_fixture("layer_with_extension");
    assert_eq!(
        claims(&stack),
        [
            claim("textures/blocks/c", 0),
            claim("textures/blocks/c_color", 0)
        ]
    );
}

#[test]
fn a_texture_set_file_needs_no_dot_before_its_suffix() {
    let stack = load_fixture("set_suffix_without_dot");
    assert_eq!(claims(&stack), [claim("textures/blocks/mytexture_set", 0)]);
}

/// The scan claims the files in the order it is given them: the order the stack walks a pack
/// in, its active subpack's directory first, is the stack's.
#[test]
fn the_scan_claims_the_files_in_the_order_given() {
    let files = ["textures/b.png", "textures/a.png"];
    assert_eq!(scan_claims(files, &[]), ["textures/b", "textures/a"]);
}
