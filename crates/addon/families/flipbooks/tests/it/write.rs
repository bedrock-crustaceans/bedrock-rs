//! Writing the file back: round trips, the members written, and the file's place.

use bedrock_addon_core::document::{Content, Placed};

use super::common::{FILE, NULLS, fixture, parse};

#[test]
fn flipbooks_are_written_back_to_the_same_flipbooks() {
    for name in ["vanilla_1_26_50", "unknown_member", "defaults"] {
        let first = parse(&fixture(name));
        let written = first.to_json().unwrap();
        let second = parse(written.as_bytes());
        assert_eq!(first, second, "{name}");
        assert_eq!(
            second.to_json().unwrap(),
            written,
            "{name}: the rewrite differs"
        );
    }
}

#[test]
fn a_member_the_entry_does_not_write_is_not_written() {
    let flipbooks = parse(br#"[ { "atlas_tile": "x" } ]"#);
    assert_eq!(
        flipbooks.to_json().unwrap(),
        "[\n  {\n    \"atlas_tile\": \"x\"\n  }\n]\n"
    );
}

/// A member of an entry written `null` is not written back.
#[test]
fn a_null_member_of_an_entry_is_not_written() {
    let written = parse(NULLS).to_json().expect("written");
    for member in [
        "atlas_index",
        "atlas_tile_variant",
        "ticks_per_frame",
        "replicate",
        "blend_frames",
    ] {
        assert!(!written.contains(member), "{member}: {written}");
    }
}

#[test]
fn the_file_is_placed_at_its_one_path() {
    let flipbooks = parse(br#"[ { "atlas_tile": "x" } ]"#);
    assert_eq!(flipbooks.default_path().as_str(), FILE);
}
