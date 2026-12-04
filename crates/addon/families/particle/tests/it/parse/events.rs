//! The events of an effect: the tree a file holds, its Molang and its random options.

use crate::common::{CEREAL, effect_with, found, loaded, number, refusals};

/// The text of an event that is a chain of `depth` nodes below it.
fn nested(depth: usize) -> String {
    let text = format!(
        r#"{{{}"log": "x"{}}}"#,
        r#""sequence": [{"#.repeat(depth),
        "}]".repeat(depth)
    );
    effect_with(CEREAL, &format!(r#""events": {{"e": {text}}}"#))
}

/// What `EventNode` documents of its derived impls: a tree a file can hold is shallow enough
/// to clone, compare and print, because the loader refuses a file that nests one node deeper.
#[test]
fn an_event_tree_reads_as_deep_as_a_file_may_be() {
    // `{ particle_effect { events { e {` is 4 levels; each `sequence` step adds `[` and `{`.
    let deepest = (128 - 4) / 2;
    let read = loaded(&nested(deepest));
    let event = &read.events.as_ref().unwrap()["e"];
    let mut depth = 0;
    let mut node = event;
    while let Some(sequence) = &node.sequence {
        node = &sequence[0];
        depth += 1;
    }
    assert_eq!(depth, deepest);
    assert_eq!(node.log(), "x");
    // The derived impls, on the deepest tree a file gives.
    let copy = event.clone();
    assert_eq!(&copy, event);
    assert!(format!("{event:?}").matches("sequence").count() > deepest);
    // One node deeper is no file the loader reads.
    assert_eq!(
        refusals(&nested(deepest + 1)),
        [(String::new(), "core/syntax")]
    );
}

/// From 1.20.80 a number is a constant and an absent expression stays absent.
#[test]
fn a_1_20_80_event_expression_may_be_a_number_or_absent() {
    let cereal = loaded(&effect_with(
        CEREAL,
        r#""events": {"e": {"expression": 5}, "f": {}}"#,
    ));
    let events = cereal.events.as_ref().unwrap();
    assert_eq!(events["e"].expression, Some(number(5.0)));
    assert_eq!(events["f"].expression, None);
    assert_eq!(events["f"].expression(), number(0.0));
}

/// The legacy parser skips a random option of a negative weight; the 1.20.80 reader takes it.
#[test]
fn a_negative_random_weight_is_read_from_1_20_80() {
    let negative = effect_with(
        CEREAL,
        r#""events": {"e": {"randomize": [{"weight": -0.5}]}}"#,
    );
    assert_eq!(found(&negative), [] as [&str; 0]);
}
