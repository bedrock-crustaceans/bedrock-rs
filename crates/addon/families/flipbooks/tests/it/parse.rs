//! Reading one pack's file: the entries and their members as the game coerces them, what reads
//! as absent, and a file that is refused.

use bedrock_addon_core::diagnostic::Severity::Info;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_family_flipbooks::Flipbooks;

use super::common::{
    NULLS, clamped, entries, finding, findings, invalid, load_fixture, parse, path, tiles,
};

// The vanilla file is `resource_pack/textures/flipbook_textures.json`,
// copied unchanged (its first line is a `//` comment).
#[test]
fn the_vanilla_file_reads_every_entry_in_file_order() {
    let flipbooks = load_fixture("vanilla_1_26_50");
    assert_eq!(entries(&flipbooks).len(), 83);
    assert_eq!(findings(&flipbooks), []);
    // In file order.
    assert_eq!(entries(&flipbooks)[0].atlas_tile(), "fire_0");
    let water = entries(&flipbooks)
        .iter()
        .find(|e| e.atlas_tile() == "flowing_water_grey");
    assert_eq!(water.unwrap().replicate(), 2);
    let lava = entries(&flipbooks)
        .iter()
        .find(|e| e.atlas_tile() == "flowing_lava");
    assert_eq!(lava.unwrap().replicate, Some(2));
}

#[test]
fn elements_that_are_no_objects_are_dropped() {
    // The game keeps such an element as an empty entry, four entries here, three of them with
    // the tile `""`; we drop it with an information.
    let flipbooks = load_fixture("non_object_elements");
    assert_eq!(tiles(&flipbooks), ["magma"]);
    assert_eq!(
        findings(&flipbooks),
        [invalid("0"), invalid("1"), invalid("2")]
    );
}

#[test]
fn an_absent_member_reads_as_the_game_s_default_and_is_not_held() {
    let flipbooks = load_fixture("defaults");
    let entry = &entries(&flipbooks)[0];
    assert_eq!(entry.atlas_index(), 0);
    assert_eq!(entry.atlas_tile_variant, None);
    assert_eq!(entry.ticks_per_frame(), 1);
    assert_eq!(entry.frames, None);
    assert_eq!(entry.replicate(), 1);
    assert!(entry.blend_frames());
    // Nothing the entry does not write is held.
    assert_eq!(
        (
            entry.atlas_index,
            entry.ticks_per_frame,
            entry.replicate,
            entry.blend_frames
        ),
        (None, None, None, None)
    );
    assert_eq!(entry.tile().as_str(), "magma");
    assert_eq!(findings(&flipbooks), []);
}

#[test]
fn frames_written_as_an_integer_are_ignored() {
    // The game ignores it in silence; we say so with an information.
    let flipbooks = load_fixture("frames_integer");
    assert_eq!(entries(&flipbooks)[0].frames, None);
    assert_eq!(findings(&flipbooks), [invalid("0/frames")]);
}

#[test]
fn an_empty_frames_array_reads_as_absent() {
    let flipbooks = load_fixture("frames_empty_array");
    assert_eq!(entries(&flipbooks)[0].frames, None);
    assert_eq!(findings(&flipbooks), []);
}

#[test]
fn members_of_the_wrong_type_are_coerced_as_the_game_coerces_them() {
    // The game coerces them in silence; we say so with an information each.
    let flipbooks = load_fixture("type_coercions");
    let entry = &entries(&flipbooks)[0];
    assert_eq!(entry.ticks_per_frame, Some(0));
    assert_eq!(entry.blend_frames, Some(true));
    assert_eq!(entry.flipbook_texture.as_deref(), Some(""));
    assert_eq!(entry.atlas_index, Some(1));
    assert_eq!(entry.atlas_tile_variant, Some(0));
    assert_eq!(entry.frames, Some(vec![1, 0, 2]));
    assert_eq!(
        findings(&flipbooks),
        [
            invalid("0/flipbook_texture"),
            invalid("0/atlas_index"),
            invalid("0/atlas_tile_variant"),
            invalid("0/ticks_per_frame"),
            invalid("0/blend_frames"),
            invalid("0/frames/1"),
            invalid("0/frames/2"),
            clamped("0/ticks_per_frame"),
        ]
    );
}

#[test]
fn a_null_member_reads_as_absent_through_the_loader() {
    let flipbooks = load_fixture("nulls");
    let entry = &entries(&flipbooks)[0];
    assert_eq!(entry.atlas_tile_variant, None);
    assert_eq!(entry.ticks_per_frame(), 1);
    // The member is held as absent (it held the default, `Some(1)`, and was written as a
    // `1` the author did not write).
    assert_eq!(entry.ticks_per_frame, None);
    assert_eq!(findings(&flipbooks), []);
}

/// Every member of an entry written `null` is held as absent; the same member with a value is
/// held.
#[test]
fn a_null_member_is_held_as_absent_when_the_file_is_read_alone() {
    let nulls = parse(NULLS);
    let entry = &nulls.entries[0];
    assert_eq!(
        (
            entry.atlas_index,
            entry.atlas_tile_variant,
            entry.ticks_per_frame,
            entry.replicate,
            entry.blend_frames
        ),
        (None, None, None, None, None)
    );
    let values = parse(
        br#"[{"flipbook_texture": "textures/x", "atlas_tile": "x", "atlas_index": 0, "ticks_per_frame": 1, "replicate": 1, "blend_frames": true}]"#,
    );
    let entry = &values.entries[0];
    assert_eq!(
        (
            entry.atlas_index,
            entry.ticks_per_frame,
            entry.replicate,
            entry.blend_frames
        ),
        (Some(0), Some(1), Some(1), Some(true))
    );
}

#[test]
fn line_and_block_comments_are_allowed() {
    let flipbooks = load_fixture("comments");
    assert_eq!(tiles(&flipbooks), ["x"]);
    assert_eq!(findings(&flipbooks), []);
}

#[test]
fn an_unknown_member_is_kept_with_an_information() {
    let flipbooks = load_fixture("unknown_member");
    assert!(entries(&flipbooks)[0].extra.get("fps").is_some());
    assert_eq!(
        findings(&flipbooks),
        [finding(
            "core/unrecognized_field",
            Info,
            "0/fps",
            "unrecognized field"
        )]
    );
}

#[test]
fn replicate_is_read_and_a_string_reads_as_zero() {
    let flipbooks = load_fixture("replicate");
    assert_eq!(entries(&flipbooks)[0].replicate, Some(2));
    // A string reads as 0, not as the default.
    assert_eq!(entries(&flipbooks)[1].replicate, Some(0));
    assert_eq!(findings(&flipbooks), [invalid("1/replicate")]);
}

#[test]
fn a_comment_after_a_member_s_comma_is_allowed() {
    let flipbooks = load_fixture("trailing_line_comment");
    assert_eq!(
        entries(&flipbooks)[0].flipbook_texture(),
        "textures/blocks/a"
    );
    assert_eq!(findings(&flipbooks), []);
}

#[test]
fn integers_outside_32_bits_wrap_and_reals_saturate() {
    let flipbooks = load_fixture("integer_wrap");
    let entry = &entries(&flipbooks)[0];
    assert_eq!(entry.atlas_index, Some(1));
    assert_eq!(entry.ticks_per_frame, Some(i32::MIN));
    assert_eq!(entry.effective_ticks_per_frame(), 1);
    assert_eq!(entry.replicate, Some(i32::MAX));
    assert_eq!(
        findings(&flipbooks),
        [
            invalid("0/atlas_index"),
            invalid("0/ticks_per_frame"),
            invalid("0/replicate"),
            clamped("0/ticks_per_frame"),
        ]
    );
}

#[test]
fn a_file_that_is_no_array_is_rejected_on_its_own() {
    let rejected = Flipbooks::parse(&path(), b"{}", &LoadContext::detached()).unwrap_err();
    assert_eq!(
        rejected.diagnostics.iter().next().unwrap().code.id(),
        "core/invalid_value"
    );
}

#[test]
fn a_file_that_is_no_json_is_rejected_on_its_own() {
    let rejected = Flipbooks::parse(&path(), b"[", &LoadContext::detached()).unwrap_err();
    assert_eq!(
        rejected.diagnostics.iter().next().unwrap().code.id(),
        "core/syntax"
    );
}
