//! The derived check of a struct that holds descriptors: each leaf tells its own findings at
//! its member, and only when the check asks for leaf findings.

use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::schema::{Schema, SchemaCx};
use bedrock_addon_core::shared::IntRange;
use bedrock_addon_core::versioning::Reading;
use bedrock_addon_json::JsonPath;
use bedrock_addon_shared_shapes::{BlockDescriptor, BlockSpecifier};

/// `text` read as `T`.
fn read<T: bedrock_addon_core::schema::FromJson>(text: &str) -> T {
    bedrock_addon_test_support::value::read(text).expect("JSON of the type")
}

/// A family's struct holding the descriptors (and a core range beside them).
#[derive(Schema)]
struct Holder {
    block: BlockDescriptor,
    specifier: Option<BlockSpecifier>,
    blocks: Vec<BlockDescriptor>,
    heights: IntRange,
}

/// A holder whose every member has a finding of its own but the range and the plain block.
fn holder() -> Holder {
    Holder {
        block: read(r#"{"name": "minecraft:stone", "tags": "q.any_tag('x')", "extra": 1}"#),
        specifier: Some(read(r#"{"name": "minecraft:stone", "colour": 1}"#)),
        blocks: vec![read(r#"{"states": {}}"#), read(r#""minecraft:stone""#)],
        heights: IntRange::new(1, 2, bedrock_addon_core::shared::RangeForm::MinMax),
    }
}

/// The paths and severities the check of `holder` tells, with or without leaf findings.
fn told(holder: &mut Holder, leaf_findings: bool) -> Vec<(String, Severity)> {
    let mut out = Diagnostics::default();
    let reading = Reading::NULL_ABSENT;
    {
        let mut cx = SchemaCx::new(reading, JsonPath::of_keys(["feature"]), &mut out)
            .with_leaf_findings(leaf_findings);
        holder.check(&mut cx);
    }
    out.iter()
        .map(|d| (d.location.json_path.to_string(), d.severity))
        .collect()
}

#[test]
fn a_leaf_with_findings_of_its_own_tells_them_at_its_member_when_the_check_asks() {
    assert_eq!(told(&mut holder(), false), []);
    // The mixed descriptor's unknown member and its own line (a kept error), the specifier's
    // unknown member, and the descriptor of no block, each at its path; the unknown ones at
    // the reading's unknown severity.
    assert_eq!(
        told(&mut holder(), true),
        [
            ("feature/block/extra".to_owned(), Severity::Warning),
            ("feature/block".to_owned(), Severity::Error),
            ("feature/specifier/colour".to_owned(), Severity::Warning),
            ("feature/blocks/0".to_owned(), Severity::Error),
        ]
    );
}

#[test]
fn a_range_whose_ends_were_swapped_tells_it_where_the_check_asks() {
    let mut swapped = holder();
    swapped.heights = read("[5, 2]");
    assert_eq!(told(&mut swapped, false), []);
    let found = told(&mut swapped, true);
    assert!(found.contains(&("feature/heights".to_owned(), Severity::Info)));
}
