//! The findings of `ticks_per_frame`: a value below 1 plays as 1.

use super::common::{clamped, entries, findings, load, load_fixture};

#[test]
fn ticks_per_frame_below_one_plays_as_one_with_an_information() {
    // The game clamps it in silence; we keep the value as written and say so with an
    // information.
    let flipbooks = load_fixture("ticks_per_frame_zero");
    assert_eq!(entries(&flipbooks)[0].ticks_per_frame, Some(0));
    assert_eq!(entries(&flipbooks)[1].ticks_per_frame, Some(-4));
    assert_eq!(entries(&flipbooks)[1].effective_ticks_per_frame(), 1);
    assert_eq!(
        findings(&flipbooks),
        [clamped("0/ticks_per_frame"), clamped("1/ticks_per_frame")]
    );
}

#[test]
fn ticks_per_frame_of_one_is_no_finding() {
    let flipbooks = load(br#"[ { "atlas_tile": "x", "ticks_per_frame": 1 } ]"#);
    assert_eq!(findings(&flipbooks), []);
}
