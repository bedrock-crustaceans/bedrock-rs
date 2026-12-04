//! `splashes.json` in a pack stack: which copies the pool takes, replacing and adding, and the
//! copies that are broken or at the wrong place. The reading of one copy is in
//! `bedrock_addon_family_splashes`'s tests.

use bedrock_addon::diagnostic::Severity;
use bedrock_addon::document::Content;
use bedrock_addon::families::splashes::{SplashClient, splash_pool};
use bedrock_addon::pack::{PackStack, Resource};

use super::common::{codes, json, located, pack_number, stack_of, subpack_stacks};

const BOTTOM: &str = r#"{ "splashes": ["a", "b"] }"#;

/// The full game's pool of a stack.
fn pool(stack: &PackStack<Resource>) -> Vec<String> {
    let merged = stack.splashes();
    let pool = merged.texts();
    assert_eq!(
        pool,
        splash_pool(merged.layers(), &SplashClient::default()),
        "the merged value is the default client's pool"
    );
    pool
}

fn stack_codes(stack: &PackStack<Resource>) -> Vec<(&'static str, Severity)> {
    codes(stack.splashes().diagnostics())
}

#[test]
fn a_copy_without_can_merge_replaces_the_lower_splashes() {
    let stack = stack_of(&[
        &[("splashes.json", BOTTOM)],
        &[("splashes.json", r#"{ "splashes": ["c"] }"#)],
    ]);
    assert_eq!(pool(&stack), ["c"]);
    let found: Vec<_> = stack.splashes().diagnostics().collect();
    assert_eq!(
        codes(found.iter().copied()),
        [("core/splashes_replaced", Severity::Info)]
    );
    assert_eq!(pack_number(found[0], 2), Some(1), "about the top pack");
    assert_eq!(
        found[0].location.path.as_ref().unwrap().as_str(),
        "splashes.json"
    );
}

#[test]
fn the_lowest_copy_replaces_nothing_and_is_not_reported() {
    let stack = stack_of(&[&[("other.txt", "")], &[("splashes.json", BOTTOM)]]);
    assert_eq!(pool(&stack), ["a", "b"]);
    assert_eq!(stack_codes(&stack), []);
}

#[test]
fn a_can_merge_of_false_replaces_and_is_reported() {
    let stack = stack_of(&[
        &[("splashes.json", BOTTOM)],
        &[(
            "splashes.json",
            r#"{ "canMerge": false, "splashes": ["c"] }"#,
        )],
    ]);
    assert_eq!(pool(&stack), ["c"]);
    assert_eq!(
        stack_codes(&stack),
        [("core/splashes_replaced", Severity::Info)]
    );
}

#[test]
fn can_merge_true_adds_after_the_lower_splashes() {
    let stack = stack_of(&[
        &[("splashes.json", BOTTOM)],
        &[(
            "splashes.json",
            r#"{ "canMerge": true, "splashes": ["c"] }"#,
        )],
    ]);
    assert_eq!(pool(&stack), ["a", "b", "c"]);
    assert_eq!(stack_codes(&stack), []);
    let merged = stack.splashes();
    let origin = |text: &str| pack_number_of(merged.origin(&text.to_owned()).unwrap());
    assert_eq!((origin("a"), origin("c")), (0, 1));
    assert_eq!(merged.layers().len(), 2);
    assert_eq!(merged.layers()[0].texts(), ["c"], "layers are top first");
}

fn pack_number_of(origin: &bedrock_addon::document::Origin) -> usize {
    1 - origin.pack.index().unwrap()
}

#[test]
fn a_can_merge_of_the_string_true_does_not_merge() {
    let stack = stack_of(&[
        &[("splashes.json", BOTTOM)],
        &[(
            "splashes.json",
            r#"{ "canMerge": "true", "splashes": ["c"] }"#,
        )],
    ]);
    assert_eq!(pool(&stack), ["c"]);
    assert_eq!(
        located(stack.splashes().diagnostics()),
        [
            ("core/invalid_value", Severity::Info, "canMerge".to_owned()),
            ("core/splashes_replaced", Severity::Info, String::new()),
        ]
    );
}

#[test]
fn with_three_packs_the_middle_one_replaces_and_the_top_one_adds() {
    let stack = stack_of(&[
        &[("splashes.json", r#"{ "splashes": ["a"] }"#)],
        &[(
            "splashes.json",
            r#"{ "canMerge": false, "splashes": ["b"] }"#,
        )],
        &[(
            "splashes.json",
            r#"{ "canMerge": true, "splashes": ["c"] }"#,
        )],
    ]);
    assert_eq!(pool(&stack), ["b", "c"]);
    let found: Vec<_> = stack.splashes().diagnostics().collect();
    assert_eq!(
        codes(found.iter().copied()),
        [("core/splashes_replaced", Severity::Info)]
    );
    assert_eq!(pack_number(found[0], 3), Some(1));
    assert!(
        stack.splashes().origin(&"a".to_owned()).is_none(),
        "replaced"
    );
}

#[test]
fn an_empty_replacing_copy_leaves_no_splash() {
    let stack = stack_of(&[
        &[("splashes.json", BOTTOM)],
        &[("splashes.json", r#"{ "splashes": [] }"#)],
    ]);
    assert_eq!(pool(&stack), [] as [&str; 0]);
    assert_eq!(
        stack_codes(&stack),
        [
            ("core/splashes_replaced", Severity::Info),
            ("core/no_splashes", Severity::Info)
        ]
    );
}

#[test]
fn a_stack_without_the_file_reports_nothing() {
    let stack = stack_of(&[&[("other.txt", "")]]);
    assert_eq!(pool(&stack), [] as [&str; 0]);
    assert_eq!(stack_codes(&stack), []);
}

#[test]
fn conditional_splashes_are_added_after_the_pool_is_emptied() {
    let stack = stack_of(&[
        &[("splashes.json", BOTTOM)],
        &[(
            "splashes.json",
            r#"{ "canMerge": false, "splashes": [],
                 "conditional": [{ "requires": {}, "splashes": ["x"] }] }"#,
        )],
    ]);
    assert_eq!(pool(&stack), ["x"]);
    assert_eq!(
        stack_codes(&stack),
        [("core/splashes_replaced", Severity::Info)]
    );
}

#[test]
fn a_trial_collects_only_conditional_splashes_and_never_empties() {
    let stack = stack_of(&[
        &[("splashes.json", r#"{ "splashes": ["a"] }"#)],
        &[(
            "splashes.json",
            r#"{ "canMerge": false, "splashes": ["b"], "conditional": [
                 { "requires": { "trialMode": true }, "splashes": ["t"] },
                 { "requires": { "trialMode": false }, "splashes": ["n"] } ] }"#,
        )],
    ]);
    assert_eq!(pool(&stack), ["b", "n"]);
    let trial = SplashClient {
        trial: true,
        ..SplashClient::default()
    };
    assert_eq!(splash_pool(stack.splashes().layers(), &trial), ["t"]);
}

#[test]
fn a_trial_keeps_the_lower_packs_conditional_splashes() {
    let stack = stack_of(&[
        &[(
            "splashes.json",
            r#"{ "splashes": ["a"], "conditional": [{ "requires": {}, "splashes": ["low"] }] }"#,
        )],
        &[(
            "splashes.json",
            r#"{ "splashes": ["b"], "conditional": [{ "requires": { "trialMode": 1 }, "splashes": ["any"] }] }"#,
        )],
    ]);
    assert_eq!(pool(&stack), ["b", "any"], "a non-boolean trialMode holds");
    let trial = SplashClient {
        trial: true,
        ..SplashClient::default()
    };
    assert_eq!(
        splash_pool(stack.splashes().layers(), &trial),
        ["low", "any"]
    );
}

#[test]
fn a_copy_that_is_not_json_is_skipped() {
    let stack = stack_of(&[
        &[("splashes.json", r#"{ "splashes": ["a"] }"#)],
        &[("splashes.json", "{ nope")],
        &[(
            "splashes.json",
            r#"{ "canMerge": true, "splashes": ["c"] }"#,
        )],
    ]);
    assert_eq!(pool(&stack), ["a", "c"]);
    let found: Vec<_> = stack.splashes().diagnostics().collect();
    assert_eq!(
        codes(found.iter().copied()),
        // A refused file is an error.
        [("core/syntax", Severity::Error)]
    );
    assert_eq!(pack_number(found[0], 3), Some(1));
    assert_eq!(stack.splashes().layers().len(), 2);
}

#[test]
fn a_broken_top_copy_does_not_replace() {
    let stack = stack_of(&[
        &[("splashes.json", r#"{ "splashes": ["a"] }"#)],
        &[("splashes.json", "[")],
    ]);
    assert_eq!(pool(&stack), ["a"]);
    assert_eq!(stack_codes(&stack), [("core/syntax", Severity::Error)]);
}

#[test]
fn the_active_subpack_s_copy_stands_for_the_pack_s() {
    let set = subpack_stacks(&[
        ("splashes.json", br#"{ "splashes": ["root"] }"#),
        ("subpacks/hi/splashes.json", br#"{ "splashes": ["sub"] }"#),
    ]);
    assert_eq!(pool(&set.resource), ["sub"]);
    assert_eq!(
        set.resource.splashes().layers()[0].origin().path.as_str(),
        "subpacks/hi/splashes.json"
    );
}

#[test]
fn a_root_that_is_no_object_replaces_and_adds_nothing() {
    let stack = stack_of(&[
        &[("splashes.json", r#"{ "splashes": ["a"] }"#)],
        &[("splashes.json", r#"["b"]"#)],
    ]);
    assert_eq!(pool(&stack), [] as [&str; 0]);
    assert_eq!(
        stack_codes(&stack),
        [
            ("core/invalid_value", Severity::Info),
            ("core/splashes_replaced", Severity::Info),
            ("core/no_splashes", Severity::Info),
        ]
    );
}

#[test]
fn the_merged_value_writes_the_pool_and_nothing_the_packs_did_not_say() {
    let stack = stack_of(&[
        &[("splashes.json", BOTTOM)],
        &[(
            "splashes.json",
            r#"{ "canMerge": true, "splashes": ["c"] }"#,
        )],
    ]);
    assert_eq!(
        json(&stack.splashes().to_json().unwrap()),
        json(r#"{ "splashes": ["a", "b", "c"] }"#)
    );
}
