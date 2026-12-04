//! The tags of a pack's group: the edges between tags, the members of a tag, and the documents
//! of one tag that are unioned.

use bedrock_addon_core::diagnostic::{Diagnostic, Severity};

use super::{referenced, sorted, tg, ty};
use crate::common::{block, block_of, clean, describe, file, fixture_group, group, tag_of};

/// A type document of `blocks` (a JSON array) carrying `tags` (a JSON array).
fn tagged(identifier: &str, blocks: &str, tags: &str) -> String {
    block_of(identifier, "", &format!(r#"{blocks}, "tags": {tags}"#))
}

#[test]
fn an_unknown_tag_reference_is_dropped_with_an_info() {
    let poi = fixture_group("unknown_tag_reference");
    let a = tg("test:a");
    assert!(poi.tags.contains(&a), "the tag loads");
    assert!(poi.children(&a).is_empty(), "the reference is dropped");
    assert!(
        !poi.contains_tag(&tg("test:missing")),
        "the missing tag is not created"
    );
    assert_eq!(
        sorted(&poi.tag_names().cloned().collect::<Vec<_>>()),
        ["test:a"]
    );
    let all: Vec<&Diagnostic> = poi.diagnostics().collect();
    assert_eq!(all.len(), 1, "{}", describe(poi.diagnostics()));
    assert!(matches!(all[0].code.id(), "core/unresolved_reference"));
    assert_eq!(all[0].severity, Severity::Info);
    assert_eq!(file(all[0]), Some("poi/tags/a.json"));
    assert_eq!(
        all[0].location.json_path.to_string(),
        "minecraft:poi_tag/children/0"
    );
    assert_eq!(referenced(all[0]), Some(("poi tag", "test:missing")));
}

#[test]
fn a_parent_naming_no_tag_is_dropped_with_an_info() {
    let poi = group(&[
        (
            "poi/tags/a.json",
            &tag_of("test:a", r#", "parents": ["test:b", "test:missing"]"#),
        ),
        ("poi/tags/b.json", &tag_of("test:b", "")),
    ]);
    assert_eq!(
        poi.parents(&tg("test:a")),
        [tg("test:b")],
        "the known parent stays"
    );
    assert!(!poi.contains_tag(&tg("test:missing")));
    let all: Vec<&Diagnostic> = poi.diagnostics().collect();
    assert_eq!(all.len(), 1, "{}", describe(poi.diagnostics()));
    assert!(matches!(all[0].code.id(), "core/unresolved_reference"));
    assert_eq!(all[0].severity, Severity::Info);
    assert_eq!(
        all[0].location.json_path.to_string(),
        "minecraft:poi_tag/parents/1"
    );
    assert_eq!(referenced(all[0]), Some(("poi tag", "test:missing")));
}

#[test]
fn a_tag_only_a_type_names_is_a_leaf_tag() {
    let poi = fixture_group("type_tag_without_document");
    let smithy = tg("test:smithy");
    assert!(poi.types.contains(&ty("test:forge")));
    assert!(poi.contains_tag(&smithy), "created on first use");
    assert!(poi.tags.get(&smithy).is_none(), "it has no document");
    assert_eq!(poi.members(&smithy), [ty("test:forge")]);
    assert!(poi.has_tag(&ty("test:forge"), &smithy));
    assert!(poi.parents(&smithy).is_empty() && poi.children(&smithy).is_empty());
    assert_eq!(poi.tag_names().cloned().collect::<Vec<_>>(), [smithy]);
    clean(&poi);
}

#[test]
fn an_edge_to_a_tag_only_a_type_names_resolves() {
    // The tag exists once a type names it, so the edge has something to point at.
    let poi = group(&[
        (
            "poi/blocks/forge.json",
            &tagged("test:forge", r#"["minecraft:anvil"]"#, r#"["test:smithy"]"#),
        ),
        (
            "poi/tags/craft.json",
            &tag_of("test:craft", r#", "children": ["test:smithy"]"#),
        ),
    ]);
    clean(&poi);
    assert_eq!(poi.children(&tg("test:craft")), [tg("test:smithy")]);
    assert_eq!(poi.parents(&tg("test:smithy")), [tg("test:craft")]);
    assert_eq!(poi.members(&tg("test:craft")), [ty("test:forge")]);
}

#[test]
fn the_tags_of_a_type_that_did_not_load_are_not_created() {
    let poi = group(&[
        // Rejected: no blocks.
        (
            "poi/blocks/broken.json",
            &block(r#"{"description": {"identifier": "test:broken"}, "tags": ["test:ghost"]}"#),
        ),
    ]);
    assert!(!poi.contains_tag(&tg("test:ghost")));
    assert_eq!(poi.tag_names().count(), 0);
}

#[test]
fn a_parent_entry_and_a_child_entry_are_the_same_edge() {
    let job = tg("test:job");
    let town = tg("test:town");
    for side in ["a", "b"] {
        let poi = fixture_group(&format!("parent_child_equivalence/{side}"));
        clean(&poi);
        assert_eq!(poi.parents(&job), std::slice::from_ref(&town), "{side}");
        assert_eq!(poi.children(&town), std::slice::from_ref(&job), "{side}");
        assert!(
            poi.children(&job).is_empty() && poi.parents(&town).is_empty(),
            "{side}"
        );
    }
}

#[test]
fn an_edge_said_from_both_sides_is_one_edge() {
    let poi = group(&[
        (
            "poi/tags/job.json",
            &tag_of("test:job", r#", "parents": ["test:town", "test:town"]"#),
        ),
        (
            "poi/tags/town.json",
            &tag_of("test:town", r#", "children": ["test:job"]"#),
        ),
    ]);
    clean(&poi);
    assert_eq!(poi.parents(&tg("test:job")), [tg("test:town")]);
    assert_eq!(poi.children(&tg("test:town")), [tg("test:job")]);
}

#[test]
fn tag_documents_of_one_pack_are_unioned_without_a_finding() {
    let poi = group(&[
        (
            "poi/tags/t_a.json",
            &tag_of(
                "test:t",
                r#", "parents": ["test:p1"], "children": ["test:c1"]"#,
            ),
        ),
        (
            "poi/tags/t_b.json",
            &tag_of(
                "test:t",
                r#", "parents": ["test:p1", "test:p2"], "children": ["test:c2"]"#,
            ),
        ),
        ("poi/tags/p1.json", &tag_of("test:p1", "")),
        ("poi/tags/p2.json", &tag_of("test:p2", "")),
        ("poi/tags/c1.json", &tag_of("test:c1", "")),
        ("poi/tags/c2.json", &tag_of("test:c2", "")),
    ]);
    clean(&poi);
    let document = poi.tags.get(&tg("test:t")).unwrap();
    assert_eq!(
        sorted(document.parents()),
        ["test:p1", "test:p2"],
        "duplicates removed"
    );
    assert_eq!(sorted(document.children()), ["test:c1", "test:c2"]);
    assert_eq!(sorted(poi.parents(&tg("test:t"))), ["test:p1", "test:p2"]);
    assert_eq!(sorted(poi.children(&tg("test:t"))), ["test:c1", "test:c2"]);
    assert_eq!(poi.tags.len(), 5);
}

#[test]
fn a_type_is_a_member_of_the_tags_above_its_tags() {
    let poi = fixture_group("inherited_membership");
    clean(&poi);
    let forge = ty("test:forge");
    for tag in ["test:smithy", "test:craft", "test:town"] {
        assert!(poi.has_tag(&forge, &tg(tag)), "{tag}");
        assert_eq!(poi.members(&tg(tag)), std::slice::from_ref(&forge), "{tag}");
    }
    assert!(!poi.has_tag(&forge, &tg("test:other")));
}

#[test]
fn a_type_reached_twice_is_a_member_once() {
    // A diamond: `forge` is in `a` and `b`, both children of `top`, and names `top` itself.
    let poi = group(&[
        (
            "poi/blocks/forge.json",
            &tagged(
                "test:forge",
                r#"["minecraft:anvil"]"#,
                r#"["test:a", "test:b", "test:top", "test:a"]"#,
            ),
        ),
        (
            "poi/tags/a.json",
            &tag_of("test:a", r#", "parents": ["test:top"]"#),
        ),
        (
            "poi/tags/b.json",
            &tag_of("test:b", r#", "parents": ["test:top"]"#),
        ),
        ("poi/tags/top.json", &tag_of("test:top", "")),
    ]);
    assert_eq!(poi.members(&tg("test:top")), [ty("test:forge")]);
    assert_eq!(poi.members(&tg("test:a")), [ty("test:forge")]);
}

/// The findings of a tag document that is unioned into an earlier one of its pack are kept.
#[test]
fn a_merged_tag_document_keeps_its_findings() {
    let poi = group(&[
        ("poi/tags/t_a.json", &tag_of("test:t", "")),
        (
            "poi/tags/t_b.json",
            &tag_of("test:t", r#", "parents": ["test:t"]"#),
        ),
    ]);
    let texts: Vec<String> = poi.diagnostics().map(|d| d.code.to_string()).collect();
    assert_eq!(texts, ["test:t was a part of a cycle"]);
    assert_eq!(poi.tags.len(), 1);
}

#[test]
fn a_tag_naming_itself_as_a_parent_exists_without_a_parent() {
    let poi = fixture_group("tag_self_parent");
    let id = tg("test:a");
    assert!(poi.contains_tag(&id));
    assert!(poi.parents(&id).is_empty());
}
