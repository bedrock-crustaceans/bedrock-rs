//! Several packs' files through the stack accessor `rp.flipbooks()`: merged entry by entry from
//! the lowest pack up, a copy that is refused, and the merge's cost.

use bedrock_addon::diagnostic::Severity::{Error, Info};
use bedrock_addon::families::flipbooks::{Flipbook, FlipbookKey};

use crate::flipbooks::common::{
    FILE, entries, finding, findings, invalid, pack_index, stack, stack_of_files, tiles,
};
use crate::flipbooks::cost;

#[test]
fn distinct_entries_append_lowest_pack_first() {
    let stack = stack("stack/append_distinct");
    assert_eq!(tiles(&stack), ["magma", "sea_lantern"]);
    let flipbooks = &stack.flipbooks();
    let origin = |entry: &Flipbook| flipbooks.origin(&entry.merge_key()).unwrap().pack.index();
    // The stack is top first: `packs/1` is index 0.
    assert_eq!(origin(&entries(&stack)[0]), Some(1));
    assert_eq!(origin(&entries(&stack)[1]), Some(0));
    assert_eq!(flipbooks.layers().len(), 2);
    assert_eq!(flipbooks.layers()[0].origin.pack.index(), Some(0));
}

#[test]
fn entries_of_one_key_merge_member_by_member() {
    let stack = stack("stack/same_key_field_merge");
    let [entry] = entries(&stack) else {
        panic!("{:?}", entries(&stack));
    };
    assert_eq!(entry.flipbook_texture(), "textures/blocks/y");
    // An array is replaced, never concatenated.
    assert_eq!(entry.frames, Some(vec![2, 1]));
    assert_eq!(entry.ticks_per_frame, Some(10));
    assert_eq!(entry.blend_frames, Some(false));
    assert_eq!(findings(&stack), []);
    // The entry is the higher pack's once it wrote to it.
    let origin = stack.flipbooks().origin(&entry.merge_key());
    assert_eq!(origin.unwrap().pack.index(), Some(0));
}

#[test]
fn an_absent_index_and_variant_are_zero_in_the_key() {
    let stack = stack("stack/key_defaults");
    let [entry] = entries(&stack) else {
        panic!("{:?}", entries(&stack));
    };
    // Merged, and now only variant 0 is animated.
    assert_eq!(entry.atlas_tile_variant, Some(0));
    assert_eq!(entry.ticks_per_frame, Some(2));
}

#[test]
fn another_index_or_variant_is_another_entry() {
    let stack = stack("stack/index_or_variant_differs");
    let keys: Vec<_> = entries(&stack).iter().map(Flipbook::merge_key).collect();
    let key = |tile: &str, index, variant| FlipbookKey {
        tile: tile.to_owned(),
        index,
        variant,
    };
    assert_eq!(
        keys,
        [
            key("x", 0, 0),
            key("y", 0, 1),
            key("x", 1, 0),
            key("y", 0, 2)
        ]
    );
}

#[test]
fn the_image_path_is_not_part_of_the_key() {
    let stack = stack("stack/flipbook_texture_not_in_key");
    let [entry] = entries(&stack) else {
        panic!("{:?}", entries(&stack));
    };
    assert_eq!(entry.flipbook_texture(), "textures/blocks/high");
}

#[test]
fn duplicates_in_the_lowest_file_are_merged_into_one_entry() {
    // The game copies the lowest file that parses as it is: it keeps both entries of the
    // lowest file, and only the first gets the higher pack's members. We merge them into one,
    // with an information.
    let stack = stack("stack/first_match_only");
    let [entry] = entries(&stack) else {
        panic!("{:?}", entries(&stack));
    };
    assert_eq!(entry.ticks_per_frame, Some(3));
    assert_eq!(entry.replicate, Some(2));
    assert_eq!(entry.flipbook_texture(), "textures/blocks/high");
    assert_eq!(
        findings(&stack),
        [finding(
            "core/duplicate_identifier",
            Info,
            "1",
            "duplicate identifier"
        )]
    );
    assert_eq!(
        pack_index(stack.flipbooks().diagnostics().next().unwrap()),
        Some(1)
    );
}

#[test]
fn a_duplicate_in_a_higher_file_merges_into_the_first() {
    let stack = stack("stack/duplicate_in_higher_file");
    assert_eq!(tiles(&stack), ["y", "x"]);
    assert_eq!(entries(&stack)[1].ticks_per_frame, Some(3));
    assert_eq!(entries(&stack)[1].replicate, Some(2));
    assert_eq!(
        findings(&stack),
        [finding(
            "core/duplicate_identifier",
            Info,
            "1",
            "duplicate identifier"
        )]
    );
}

#[test]
fn a_lowest_file_that_is_no_json_is_skipped() {
    let stack = stack("stack/parse_error_lowest");
    assert_eq!(tiles(&stack), ["mine"]);
    assert_eq!(
        entries(&stack)[0].flipbook_texture(),
        "textures/blocks/myTexture1"
    );
    let found: Vec<_> = stack.flipbooks().diagnostics().collect();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].code.id(), found[0].severity),
        ("core/syntax", Error)
    );
    // `packs/0` is the lower of the two.
    assert_eq!(pack_index(found[0]), Some(1));
    assert_eq!(found[0].location.path.as_ref().unwrap().as_str(), FILE);
}

#[test]
fn a_middle_file_that_is_no_json_is_skipped() {
    let stack = stack("stack/parse_error_middle");
    assert_eq!(tiles(&stack), ["magma", "sea_lantern"]);
    let found: Vec<_> = stack.flipbooks().diagnostics().collect();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].code.id(), found[0].severity),
        ("core/syntax", Error)
    );
    assert_eq!(pack_index(found[0]), Some(1));
    assert_eq!(stack.flipbooks().layers().len(), 2);
}

#[test]
fn a_higher_file_whose_root_is_no_array_is_ignored() {
    // The game ignores it in silence (and keeps it as the root when it is the lowest file); we
    // say so with an information.
    let stack = stack("stack/non_array_root_higher");
    assert_eq!(tiles(&stack), ["magma"]);
    assert_eq!(findings(&stack), [invalid("")]);
    assert_eq!(
        pack_index(stack.flipbooks().diagnostics().next().unwrap()),
        Some(0)
    );
}

#[test]
fn an_object_root_in_the_lowest_file_is_ignored() {
    // Vanilla keeps the object as the root and collapses it into an all-`null` entry (tile
    // `""`) before `x`.
    let stack = stack("stack/non_array_root_lowest");
    assert_eq!(tiles(&stack), ["x"]);
    assert_eq!(findings(&stack), [invalid("")]);
}

#[test]
fn an_empty_object_root_in_the_lowest_file_is_ignored() {
    let stack = stack("stack/empty_object_root_lowest");
    assert_eq!(tiles(&stack), ["x"]);
    assert_eq!(findings(&stack), [invalid("")]);
}

#[test]
fn a_null_root_in_the_lowest_file_is_ignored() {
    let stack = stack("stack/null_root_lowest");
    assert_eq!(tiles(&stack), ["x"]);
    assert_eq!(findings(&stack), [invalid("")]);
}

/// A flipbook file of `count` entries with distinct tiles.
fn many_flipbooks(count: usize) -> String {
    let entries: Vec<String> = (0..count)
        .map(|n| format!(r#"{{ "flipbook_texture": "textures/f{n}", "atlas_tile": "tile{n}" }}"#))
        .collect();
    format!("[{}]", entries.join(",\n"))
}

// The merge indexes the entries by key once: 20 000 entries took 133 s when each entry scanned
// the merged array. Four times the entries may take about four times
// the time (5 000 against 20 000).
#[test]
fn twenty_thousand_distinct_entries_merge_in_linear_time() {
    let load = |count: usize| {
        let text = many_flipbooks(count);
        let top: &[(&str, &[u8])] = &[(FILE, text.as_bytes())];
        let low: &[(&str, &[u8])] = &[(FILE, text.as_bytes())];
        let stack = stack_of_files(&[top, low]);
        let (textures, elapsed) = cost::timed(|| stack.flipbooks());
        let flipbooks = textures;
        assert_eq!(
            flipbooks.entries.len(),
            count,
            "both files hold the same keys"
        );
        let last = format!("tile{}", count - 1);
        assert_eq!(
            flipbooks.entries[count - 1].atlas_tile.as_deref(),
            Some(last.as_str())
        );
        elapsed
    };
    cost::assert_linear_timed_at("the flipbook merge", 5_000, load);
}
