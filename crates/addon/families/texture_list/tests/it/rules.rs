//! The findings about a pack's list against the pack's own files: every one is the crate's own
//! information, the client logs nothing about its list.

use bedrock_addon_core::diagnostic::Severity::Info;

use super::common::{
    FILE, about_entry, about_the_list, at, fixture_files, found, load, load_fixture, not_found,
    read, shown, syntax,
};

#[test]
fn the_misnamed_list_is_reported_as_an_ignored_file() {
    let stack = load_fixture("misnamed_sample_list");
    assert_eq!(
        found(&stack),
        [at("core/ignored_file", Info, "textures/texture_list.json:")]
    );
}

#[test]
fn a_user_pack_without_a_list_has_no_finding() {
    assert_eq!(found(&load_fixture("no_list")), []);
}

#[test]
fn an_empty_root_has_no_finding() {
    for name in ["empty_array", "empty_object", "null_root"] {
        assert_eq!(found(&load_fixture(name)), [], "{name}");
    }
}

#[test]
fn a_scalar_root_is_reported_about_the_whole_list() {
    assert_eq!(found(&load_fixture("scalar_root")), [about_the_list()]);
}

#[test]
fn an_object_root_with_entries_is_reported_about_the_whole_list() {
    for name in ["object_root", "object_repeated_keys"] {
        assert_eq!(found(&load_fixture(name)), [about_the_list()], "{name}");
    }
}

#[test]
fn an_object_that_breaks_off_is_no_strict_json_and_an_object_root() {
    assert_eq!(
        found(&load_fixture("object_broken_off")),
        [syntax(), about_the_list()]
    );
}

#[test]
fn each_element_that_is_no_string_is_reported() {
    assert_eq!(
        found(&load_fixture("non_string_elements")),
        [about_entry(1), about_entry(2), about_entry(3)]
    );
}

#[test]
fn an_unnormalised_entry_is_reported_and_matches_no_file() {
    assert_eq!(
        found(&load_fixture("unnormalised_entries")),
        [
            about_entry(0),
            about_entry(1),
            about_entry(2),
            about_entry(3),
            not_found(0),
            not_found(1),
            not_found(2),
            not_found(3)
        ]
    );
}

#[test]
fn a_list_that_is_no_strict_json_is_a_syntax_information() {
    for name in [
        "array_broken_off",
        "open_bracket_only",
        "unreadable_root",
        "trailing_comma",
        "trailing_content",
    ] {
        assert_eq!(found(&load_fixture(name)), [syntax()], "{name}");
    }
}

#[test]
fn a_trailing_comma_inside_an_element_is_a_syntax_information() {
    let (_, findings) = read(br#"["textures/a", {"p": 1,}, "textures/b"]"#);
    assert_eq!(shown(findings.iter()), [at("core/syntax", Info, ":")]);
}

#[test]
fn a_bom_and_comments_have_no_finding() {
    assert_eq!(found(&load_fixture("bom_and_comments")), []);
}

// `resource_packs/vanilla_base/textures/textures_list.json` of the 1.26.45 retail build,
// copied unchanged.
#[test]
fn the_shipped_vanilla_base_list_omits_an_image() {
    // `textures/ui/render_dragon` is not listed.
    assert_eq!(
        found(&load_fixture("vanilla_base_list")),
        [about_the_list()]
    );
}

#[test]
fn a_list_that_omits_an_image_is_reported_about_the_whole_list() {
    let stack = load_fixture("list_omitting_an_image");
    assert_eq!(found(&stack), [about_the_list()]);
}

/// The sample list under the right name, and a list whose images have two formats.
#[test]
fn a_complete_list_has_no_finding() {
    assert_eq!(found(&load_fixture("sample_list")), [], "the sample list");
    let stack = load(&[
        (FILE, br#"["textures/a", "textures/c"]"#),
        ("textures/a.png", b""),
        ("textures/c.tga", b""),
    ]);
    assert_eq!(found(&stack), [], "a PNG and a TGA");
}

#[test]
fn a_repeated_entry_is_reported_at_its_first_place() {
    let stack = load_fixture("repeated_entry");
    assert_eq!(found(&stack), [at("core/duplicate_identifier", Info, "0")]);
}

#[test]
fn an_image_with_an_upper_case_extension_is_reported_as_ignored() {
    let stack = load_fixture("upper_case_extension");
    assert_eq!(
        found(&stack),
        [at("core/ignored_file", Info, "textures/blocks/a.PNG:")]
    );
}

#[test]
fn the_misnamed_file_beside_the_list_has_no_finding() {
    let stack = load(&[
        (FILE, br#"["textures/a"]"#),
        ("textures/texture_list.json", br#"["textures/a"]"#),
        ("textures/a.png", b""),
    ]);
    assert_eq!(found(&stack), []);
}

#[test]
fn the_layer_images_of_a_texture_set_are_not_omitted_by_a_list() {
    let mut files = fixture_files("texture_set_layers");
    files.push((
        FILE.to_owned(),
        br#"["textures/blocks/c", "textures/blocks/d"]"#.to_vec(),
    ));
    let files: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(p, b)| (p.as_str(), b.as_slice()))
        .collect();
    assert_eq!(found(&load(&files)), []);
}

#[test]
fn an_entry_with_an_extension_is_reported_but_found() {
    let stack = load_fixture("entry_with_extension");
    // The extension at the entry, and the list omits `textures/blocks/a`; the entry is found:
    // the client probes the path as written first.
    assert_eq!(found(&stack), [about_entry(0), about_the_list()]);
}

#[test]
fn an_entry_outside_textures_is_reported() {
    let stack = load_fixture("entry_outside_textures");
    assert_eq!(found(&stack), [at("core/invalid_value", Info, "0")]);
}

#[test]
fn an_entry_no_file_of_the_pack_matches_is_reported_as_not_found() {
    let stack = load_fixture("stale_entry");
    assert_eq!(found(&stack), [not_found(0)]);
}

#[test]
fn the_shipped_entries_with_an_extension_are_reported() {
    let stack = load_fixture("vanilla_entries_with_extension");
    // Both extensions, the second entry not found (no such file), and the list omits
    // `textures/ui/RTX_Label`.
    assert_eq!(
        found(&stack),
        [
            about_entry(0),
            about_entry(1),
            not_found(1),
            about_the_list()
        ]
    );
}

#[test]
fn an_entry_with_a_texture_set_and_an_image_has_no_finding() {
    assert_eq!(found(&load_fixture("texture_set_entry")), []);
}
