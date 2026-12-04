//! Reading a pack's list: which file is read, its root and entries, and what the client keeps
//! of a text that is no strict JSON.

use bedrock_addon_family_texture_list::{TextureListMode, TextureListRoot};

use super::common::{A, FILE, claims, document, list, load, load_fixture, mode, read};

// `textures/texture_list.json` of the vanilla resource pack, copied unchanged, with a 1x1
// image for each of its 20 entries.
#[test]
fn the_misnamed_file_is_not_read_as_the_list() {
    let stack = load_fixture("misnamed_sample_list");
    assert_eq!(mode(&stack), TextureListMode::Scan);
    assert!(stack.lists.is_empty());
}

#[test]
fn the_sample_list_under_the_right_name_is_read_as_a_list() {
    let stack = load_fixture("sample_list");
    let TextureListMode::List { entries } = mode(&stack) else {
        panic!("not list mode");
    };
    assert_eq!(entries.len(), 20);
    assert_eq!(document(&stack).root, TextureListRoot::Array);
}

#[test]
fn an_empty_array_object_or_null_root_is_scanned() {
    for (name, root) in [
        ("empty_array", TextureListRoot::Array),
        ("empty_object", TextureListRoot::Object),
        ("null_root", TextureListRoot::Null),
    ] {
        let stack = load_fixture(name);
        assert_eq!(mode(&stack), TextureListMode::Scan, "{name}");
        assert_eq!(document(&stack).root, root, "{name}");
    }
}

#[test]
fn a_scalar_root_is_a_list_without_entries() {
    let stack = load_fixture("scalar_root");
    assert_eq!(mode(&stack), list(&[]));
    assert_eq!(document(&stack).root, TextureListRoot::Scalar);
    // No preload and no scan either.
    assert_eq!(claims(&stack), []);
}

#[test]
fn an_object_root_lists_its_values() {
    let stack = load_fixture("object_root");
    assert_eq!(mode(&stack), list(&[A]));
}

#[test]
fn an_object_root_lists_its_values_in_key_order_the_last_of_a_repeated_key_winning() {
    let stack = load_fixture("object_repeated_keys");
    assert_eq!(mode(&stack), list(&[A, "textures/blocks/c"]));
}

#[test]
fn an_object_that_breaks_off_keeps_the_members_before_the_break() {
    let stack = load_fixture("object_broken_off");
    assert_eq!(mode(&stack), list(&[A]));
    // The member it broke off in is no element of the list.
    assert_eq!(document(&stack).skipped_non_strings, 0);
}

#[test]
fn elements_that_are_no_strings_are_skipped() {
    let stack = load_fixture("non_string_elements");
    assert_eq!(mode(&stack), list(&[A]));
    assert_eq!(document(&stack).skipped_non_strings, 3);
}

#[test]
fn a_list_of_non_strings_only_is_not_empty() {
    // `[3]` is no empty value: list mode, nothing claimed, nothing scanned.
    let stack = load(&[(FILE, b"[3]"), ("textures/a.png", b"")]);
    assert_eq!(mode(&stack), list(&[]));
    assert_eq!(claims(&stack), []);
}

#[test]
fn unnormalised_entries_are_kept_verbatim() {
    let stack = load_fixture("unnormalised_entries");
    assert_eq!(
        mode(&stack),
        list(&[
            "textures\\blocks\\a",
            "./textures/blocks/a",
            "/textures/blocks/a",
            " textures/blocks/a"
        ])
    );
}

#[test]
fn an_array_that_breaks_off_keeps_the_entries_before_the_break() {
    let stack = load_fixture("array_broken_off");
    assert_eq!(mode(&stack), list(&[A]));
    assert_eq!(document(&stack).skipped_non_strings, 0);
    assert!(document(&stack).partial);
}

#[test]
fn an_open_bracket_alone_is_a_list_without_entries() {
    let stack = load_fixture("open_bracket_only");
    assert_eq!(mode(&stack), list(&[]));
}

#[test]
fn an_unreadable_root_is_scanned() {
    let stack = load_fixture("unreadable_root");
    assert_eq!(mode(&stack), TextureListMode::Scan);
    assert_eq!(document(&stack).root, TextureListRoot::Invalid);
}

#[test]
fn a_trailing_comma_keeps_the_entries_before_it() {
    let stack = load_fixture("trailing_comma");
    assert_eq!(mode(&stack), list(&[A]));
}

#[test]
fn content_after_the_root_leaves_the_list_whole() {
    let stack = load_fixture("trailing_content");
    assert_eq!(mode(&stack), list(&[A]));
    assert!(!document(&stack).partial);
}

// jsoncpp's reader takes no comma before a closing bracket at any depth: a list breaks off in
// the element that holds one, and the elements after it are not read.
#[test]
fn a_trailing_comma_inside_an_element_breaks_the_list_off_there() {
    let (list, _) = read(br#"["textures/a", {"p": 1,}, "textures/b"]"#);
    assert_eq!(list.root, TextureListRoot::Array);
    assert_eq!(list.entries, ["textures/a"]);
    assert_eq!(list.skipped_non_strings, 0);
    assert!(list.partial);
}

#[test]
fn a_bom_and_comments_are_read() {
    let stack = load_fixture("bom_and_comments");
    assert_eq!(mode(&stack), list(&[A]));
}

// `resource_packs/vanilla_base/textures/textures_list.json` of the 1.26.45 retail build,
// copied unchanged (CRLF, three-space indent).
#[test]
fn the_shipped_vanilla_base_list_is_read() {
    let stack = load_fixture("vanilla_base_list");
    assert_eq!(
        mode(&stack),
        list(&["textures/ui/White", "textures/ui/cross_hair"])
    );
}
