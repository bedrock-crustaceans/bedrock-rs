//! `loading_messages.json` in a pack stack: the highest pack's copy is read whole, and a broken
//! one leaves no tips. The reading of one file is in `bedrock_addon_family_loading_messages`'s
//! tests; the tips no language translates wait for the link stage (`link.rs`).

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::families::loading_messages::{LoadingMessages, MessageList};

use super::common::{codes, pack_number, shown, stack_of};

const STAGES: &str = r#"{
  "beginner_loading_messages": ["b1", "b2"],
  "mid_game_loading_messages": ["m1"],
  "late_game_loading_messages": ["l1"],
  "realms_loading_messages": ["r1"],
  "addons_loading_messages": ["a1"],
  "creative_loading_messages": ["c1"],
  "editor_loading_messages": ["e1"]
}"#;

const BEGINNER_MISSING: &str =
    "Beginner messages are missing in ProgressTips::_parseLoadingMessages";

#[test]
fn the_top_pack_s_file_is_read_whole() {
    let stack = stack_of(&[
        &[("loading_messages.json", STAGES)],
        &[(
            "loading_messages.json",
            r#"{ "store_progress_tooltips": ["t"] }"#,
        )],
    ]);
    let merged = stack.loading_messages();
    assert_eq!(merged.tooltips(), ["t"]);
    assert_eq!(merged.list(MessageList::Beginner), None);
    let found: Vec<_> = merged.diagnostics().collect();
    assert_eq!(shown(found[0]).2, BEGINNER_MISSING);
    assert_eq!(found.len(), 7);
    assert!(found.iter().all(|d| pack_number(d, 2) == Some(1)));
    assert_eq!(merged.layers().len(), 2);
    assert!(
        merged.layers()[1].list(MessageList::Beginner).is_some(),
        "top first"
    );
    let origin = merged
        .origin(&"store_progress_tooltips".to_owned())
        .unwrap();
    assert_eq!(origin.pack.index(), Some(0));
}

#[test]
fn with_three_packs_the_highest_file_wins_and_the_lower_ones_report_nothing() {
    let stack = stack_of(&[
        &[("loading_messages.json", "{ nope")],
        &[(
            "loading_messages.json",
            r#"{ "mid_game_loading_messages": [7] }"#,
        )],
        &[("loading_messages.json", STAGES)],
    ]);
    let merged = stack.loading_messages();
    assert_eq!(merged.tips(MessageList::Beginner), ["b1", "b2"]);
    assert_eq!(codes(merged.diagnostics()), []);
    assert_eq!(
        merged
            .origin(&"beginner_loading_messages".to_owned())
            .unwrap()
            .pack
            .index(),
        Some(0)
    );
}

#[test]
fn a_broken_highest_copy_leaves_no_tips_and_the_lower_file_is_not_used() {
    for lower in [
        &[&[("loading_messages.json", STAGES)][..]][..],
        &[
            &[("loading_messages.json", STAGES)][..],
            &[("loading_messages.json", STAGES)][..],
        ][..],
    ] {
        let mut packs = lower.to_vec();
        packs.push(&[("loading_messages.json", "[")]);
        let stack = stack_of(&packs);
        let merged = stack.loading_messages();
        assert_eq!(merged.value(), &LoadingMessages::default());
        assert_eq!(
            codes(merged.diagnostics()),
            [("loading_messages/loading_not_json", Severity::Error)]
        );
        assert_eq!(merged.layers().len(), lower.len());
    }
}

#[test]
fn a_stack_without_the_file_has_no_tips_and_no_finding() {
    let stack = stack_of(&[&[("other.txt", "")]]);
    assert_eq!(
        stack.loading_messages().value(),
        &LoadingMessages::default()
    );
    assert_eq!(codes(stack.loading_messages().diagnostics()), []);
}
