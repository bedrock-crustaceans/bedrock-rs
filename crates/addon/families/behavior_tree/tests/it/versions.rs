//! `format_version`: a tree file has none. A member of that name is no version: it is kept as
//! an unknown member and nothing is read from it.

use bedrock_addon_family_behavior_tree::Node;
use bedrock_addon_json::{JsonPath, Value};

use super::common::*;

const FIXTURE: &str = "format_version_ignored";

#[test]
fn a_format_version_member_is_read_without_a_finding() {
    let tree = loaded_fixture(FIXTURE, "versioned.json");
    assert!(matches!(tree.root, Node::PlaceBlock { .. }));
    silent(tree.diagnostics());
}

/// The member is not read, and kept where it was written: at the document, not in the payload.
#[test]
fn a_format_version_member_is_kept_where_it_was_written() {
    let tree = loaded_fixture(FIXTURE, "versioned.json");
    assert_eq!(
        tree.unknown()
            .get(&JsonPath::new(), "format_version")
            .and_then(Value::as_str),
        Some("1.99.0")
    );
    assert!(
        tree.unknown()
            .members_at(&JsonPath::of_keys(["minecraft:behavior_tree"]))
            .next()
            .is_none()
    );
}

/// The family has no version: nothing was written, whatever the member says.
#[test]
fn a_tree_has_no_written_version() {
    let tree = loaded_fixture(FIXTURE, "versioned.json");
    assert_eq!(tree.version().written, None);
}
