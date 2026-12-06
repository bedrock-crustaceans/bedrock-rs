//! The check of the validate stage in the words of the game's older schema tree: the bound of a
//! wrapper, a range or a list's elements, a float's value, a list's length.

use bedrock_addon_core::diagnostic::{Code, Diagnostics, Phase, Severity, codes};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::schema::{Schema, SchemaCx};
use bedrock_addon_core::shared::IntRange;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{MemberFailure, Reading};
use bedrock_addon_json::JsonPath;

use super::{Counted, TREE_WORDING, TreeBounds, check, paths, schema_range_form, tree_bounds};

fn told_as_the_older_tree(value: &mut TreeBounds) -> Vec<(String, String)> {
    let load = LoadContext::detached();
    let mut out = Diagnostics::default();
    let mut cx = SchemaCx::validating(
        Reading::DOCUMENT,
        JsonPath::of_keys(["feature"]),
        &load,
        FormatVersion::new(1, 0, 0),
        &mut out,
    )
    .with_tree_wording(TREE_WORDING);
    value.check(&mut cx);
    out.iter()
        .map(|d| (d.location.json_path.to_string(), d.code.to_string()))
        .collect()
}

#[test]
fn a_bound_on_a_wrapper_or_a_range_is_the_bound_of_the_numbers_it_holds() {
    assert!(told_as_the_older_tree(&mut tree_bounds()).is_empty());
    let mut outside = tree_bounds();
    outside.count = Counted(0, false);
    outside.span = Some(IntRange::new(-1, 9, schema_range_form()));
    outside.steps = Some(vec![
        Counted(2, false),
        Counted(0, false),
        Counted(-3, false),
    ]);
    // The first number outside is the one finding of a range, the first element of a list.
    assert_eq!(
        told_as_the_older_tree(&mut outside),
        [
            (
                "feature/count".to_owned(),
                "Value '0' outside valid range [1, 2147483647]".to_owned()
            ),
            (
                "feature/span".to_owned(),
                "range_min -1 is outside [0, 4]".to_owned()
            ),
            (
                "feature/steps/1".to_owned(),
                "Value '0' outside valid range [1, 2147483647]".to_owned()
            ),
        ]
    );
    let mut upper = tree_bounds();
    upper.span = Some(IntRange::new(2, 5, schema_range_form()));
    assert_eq!(
        told_as_the_older_tree(&mut upper),
        [(
            "feature/span".to_owned(),
            "range_max 5 is outside [0, 4]".to_owned()
        )]
    );
}

#[test]
fn a_float_outside_its_range_states_the_value_in_its_own_type() {
    let mut value = tree_bounds();
    value.chance = Some(1.1);
    assert_eq!(
        told_as_the_older_tree(&mut value),
        [(
            "feature/chance".to_owned(),
            "Value '1.1' outside valid range [0, 1]".to_owned()
        )]
    );
}

#[test]
fn a_finding_of_the_validate_stage_is_a_validate_phase_invalid_value() {
    let load = LoadContext::detached();
    let mut out = Diagnostics::default();
    let mut cx = SchemaCx::validating(
        Reading::DOCUMENT,
        JsonPath::new(),
        &load,
        FormatVersion::new(1, 0, 0),
        &mut out,
    );
    let mut value = tree_bounds();
    value.count = Counted(0, false);
    value.check(&mut cx);
    assert!(cx.failed());
    let found: Vec<_> = out.iter().collect();
    let [finding] = found.as_slice() else {
        panic!("one finding: {out:?}")
    };
    assert_eq!(finding.phase, Phase::Validate);
    assert_eq!(finding.code, Code::from(&codes::INVALID_VALUE));
}

/// [`tree_bounds`] with an empty list of items.
fn too_few_items() -> TreeBounds {
    TreeBounds {
        items: Some(Vec::new()),
        ..tree_bounds()
    }
}

/// [`tree_bounds`] with three items, one more than the list takes.
fn too_many_items() -> TreeBounds {
    TreeBounds {
        items: Some(vec![1, 2, 3]),
        ..tree_bounds()
    }
}

#[test]
fn a_list_of_the_wrong_length_is_one_finding_at_the_field() {
    assert_eq!(
        told_as_the_older_tree(&mut too_few_items()),
        [(
            "feature/items".to_owned(),
            "Array too small (0 < 1)".to_owned()
        )]
    );
    assert_eq!(
        told_as_the_older_tree(&mut too_many_items()),
        [(
            "feature/items".to_owned(),
            "Array too large (3 > 2)".to_owned()
        )]
    );
    let mut absent = tree_bounds();
    absent.items = None;
    assert!(told_as_the_older_tree(&mut absent).is_empty());
}

#[test]
fn a_list_of_the_wrong_length_has_no_text_without_the_trees_wording() {
    let (out, failed) = check(&mut too_few_items(), MemberFailure::Refuse);
    assert!(failed);
    assert_eq!(
        out.iter().next().map(|d| d.code.clone()),
        Some(Code::from(&codes::INVALID_VALUE))
    );
}

#[test]
fn an_optional_list_of_the_wrong_length_resets_whole_under_default_and_tell() {
    let mut long = too_many_items();
    let (out, failed) = check(&mut long, MemberFailure::DefaultAndTell);
    assert!(!failed);
    assert_eq!(paths(&out), [("items".to_owned(), Severity::Info)]);
    assert_eq!(long.items, None);
}
