//! What loading the lists of a large pack costs: linear in its files and entries.

// The crate's one protocol for cost tests, and this binary's one lock.
use bedrock_addon_core::test_cost as cost;

use crate::texture_list::common::{FILE, found, stack_of_files};

/// `count` images below `textures/blocks/`, as pack files.
fn many_images(count: usize) -> Vec<(String, Vec<u8>)> {
    (0..count)
        .map(|n| (format!("textures/blocks/i{n:05}.png"), Vec::new()))
        .collect()
}

// The list lints look entries and claims up in sets: 20 000 entries over 20 000 images took
// 8 s when each lookup was a scan. Four times the entries may take
// about four times the time (5 000 against 20 000).
#[test]
fn a_list_of_twenty_thousand_entries_is_linted_in_linear_time() {
    let load = |count: usize| {
        let mut files = many_images(count);
        let entries: Vec<String> = (0..count)
            .map(|n| format!("\"textures/blocks/i{n:05}\""))
            .collect();
        files.push((
            FILE.to_owned(),
            format!("[{}]", entries.join(",")).into_bytes(),
        ));
        let files: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
            .collect();
        let stack = stack_of_files(&[&files]);
        let (textures, elapsed) = cost::timed(|| stack.texture_lists());
        assert_eq!(found(&stack), [], "a complete list");
        assert_eq!(textures.claims().len(), count);
        elapsed
    };
    cost::assert_linear_timed_at("a listed pack", 5_000, load);
}

// The claims of a stack are computed once, at load: a scan of 20 000 images took 2.35 s per
// call The scan itself is linear, and a call hands out the same map.
#[test]
fn the_claims_of_a_scanned_pack_are_computed_once() {
    let load = |count: usize| {
        let files = many_images(count);
        let files: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
            .collect();
        let stack = stack_of_files(&[&files]);
        let (textures, elapsed) = cost::timed(|| stack.texture_lists());
        let claims = textures.claims();
        assert_eq!(claims.len(), count);
        assert!(
            std::ptr::eq(claims, textures.claims()),
            "one map, not one per call"
        );
        let first = claims.get_index(0).unwrap().1;
        assert_eq!(first.location, "textures/blocks/i00000");
        assert_eq!(first.stack_index, 0);
        elapsed
    };
    cost::assert_linear_timed_at("a scanned pack", 5_000, load);
}
