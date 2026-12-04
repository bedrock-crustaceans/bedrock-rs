//! Tags that name each other: the cycle is reported once per tag, the tags stay, and no tag
//! inherits round the cycle.

use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::id::{PoiTagId, PoiTypeId};

use super::{sorted, tg, ty};
use crate::common::{block_of, describe, file, fixture_group, found, group, names, tag_of};

/// A type document of `blocks` (a JSON array) carrying `tags` (a JSON array).
fn tagged(identifier: &str, blocks: &str, tags: &str) -> String {
    block_of(identifier, "", &format!(r#"{blocks}, "tags": {tags}"#))
}

#[test]
fn a_tag_cycle_keeps_its_tags_and_ignores_the_cycle() {
    let poi = fixture_group("tag_cycle");
    let cycles = found(&poi, "poi/part_of_a_cycle");
    assert_eq!(
        poi.diagnostics().count(),
        3,
        "{}",
        describe(poi.diagnostics())
    );
    let mut texts: Vec<String> = cycles.iter().map(|d| d.code.to_string()).collect();
    texts.sort();
    assert_eq!(
        texts,
        [
            "test:t1 was a part of a cycle",
            "test:t2 was a part of a cycle",
            "test:t3 was a part of a cycle"
        ]
    );
    assert!(cycles.iter().all(|d| d.severity == Severity::Info));
    let mut files: Vec<Option<&str>> = cycles.iter().map(|d| file(d)).collect();
    files.sort();
    assert_eq!(
        files,
        [
            Some("poi/tags/t1.json"),
            Some("poi/tags/t2.json"),
            Some("poi/tags/t3.json")
        ],
        "each at its tag's document"
    );
    for cycle in &cycles {
        assert_eq!(
            cycle.location.json_path.to_string(),
            "minecraft:poi_tag/description/identifier"
        );
        // Each names its own tag: the one whose document it is at.
        let own = file(cycle)
            .unwrap()
            .trim_start_matches("poi/tags/")
            .trim_end_matches(".json");
        assert_eq!(
            cycle.code.to_string(),
            format!("test:{own} was a part of a cycle")
        );
        assert_eq!(
            cycle
                .location
                .pack
                .as_ref()
                .and_then(bedrock_addon_core::pack_identity::PackRef::index),
            Some(0)
        );
    }
    for tag in ["test:t1", "test:t2", "test:t3"] {
        assert!(poi.contains_tag(&tg(tag)), "{tag} still exists");
        assert!(
            poi.parents(&tg(tag)).is_empty(),
            "{tag} inherits nothing through the cycle"
        );
    }
    // `test:ok` registers, and its edge into the cycle is kept.
    let ok = tg("test:ok");
    assert!(poi.contains_tag(&ok));
    assert_eq!(poi.parents(&ok), [tg("test:t1")]);
    assert_eq!(poi.children(&tg("test:t1")), [ok]);
    assert!(poi.children(&tg("test:t2")).is_empty() && poi.children(&tg("test:t3")).is_empty());
}

#[test]
fn an_edge_into_a_cycle_member_is_kept_but_does_not_travel_round_the_cycle() {
    let poi = group(&[
        (
            "poi/tags/t1.json",
            &tag_of("test:t1", r#", "parents": ["test:t2", "test:top"]"#),
        ),
        (
            "poi/tags/t2.json",
            &tag_of("test:t2", r#", "parents": ["test:t1"]"#),
        ),
        ("poi/tags/top.json", &tag_of("test:top", "")),
        (
            "poi/tags/ok.json",
            &tag_of("test:ok", r#", "parents": ["test:t1"]"#),
        ),
        (
            "poi/blocks/i.json",
            &tagged("test:i", r#"["minecraft:anvil"]"#, r#"["test:ok"]"#),
        ),
        (
            "poi/blocks/j.json",
            &tagged("test:j", r#"["minecraft:bell"]"#, r#"["test:t1"]"#),
        ),
    ]);
    let mut texts: Vec<String> = found(&poi, "poi/part_of_a_cycle")
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    texts.sort();
    assert_eq!(
        texts,
        [
            "test:t1 was a part of a cycle",
            "test:t2 was a part of a cycle"
        ],
        "a two-tag cycle; the tags outside it are not reported"
    );
    assert_eq!(poi.diagnostics().count(), 2);
    assert_eq!(
        sorted(poi.members(&tg("test:t1"))),
        ["test:i", "test:j"],
        "its own type and its child's"
    );
    assert!(
        poi.members(&tg("test:t2")).is_empty(),
        "nothing through the cycle"
    );
    assert_eq!(
        sorted(poi.members(&tg("test:top"))),
        ["test:i", "test:j"],
        "the edge out of the cycle is kept too"
    );
    assert_eq!(poi.parents(&tg("test:t1")), [tg("test:top")]);
}

#[test]
fn a_cycle_through_a_tag_without_a_document_is_reported_for_both() {
    let poi = group(&[
        (
            "poi/tags/a.json",
            &tag_of(
                "test:a",
                r#", "children": ["test:leaf"], "parents": ["test:leaf"]"#,
            ),
        ),
        (
            "poi/blocks/i.json",
            &tagged("test:i", r#"["minecraft:anvil"]"#, r#"["test:leaf"]"#),
        ),
    ]);
    let cycles = found(&poi, "poi/part_of_a_cycle");
    let mut texts: Vec<String> = cycles.iter().map(|d| d.code.to_string()).collect();
    texts.sort();
    assert_eq!(
        texts,
        [
            "test:a was a part of a cycle",
            "test:leaf was a part of a cycle"
        ]
    );
    assert_eq!(poi.members(&tg("test:leaf")), [ty("test:i")]);
    assert!(poi.members(&tg("test:a")).is_empty());
}

#[test]
fn a_cycle_keeps_the_direct_types_of_its_tags() {
    let poi = fixture_group("cycle_keeps_direct_types");
    for n in 1..=3 {
        assert_eq!(
            poi.members(&tg(&format!("test:t{n}"))),
            [ty(&format!("test:i{n}"))],
            "test:t{n} holds only its own type"
        );
    }
    let cycles = found(&poi, "poi/part_of_a_cycle");
    assert_eq!(cycles.len(), 3, "{}", describe(poi.diagnostics()));
    assert_eq!(poi.diagnostics().count(), 3);
    assert!(cycles.iter().all(|d| d.severity == Severity::Info));
}

/// The length of the long cycle of tags.
const CYCLE_LENGTH: usize = 600;

/// The files of a long cycle: t0 ⊂ t1 ⊂ … ⊂ t599 ⊂ t0, a type on every tag, and a tail below t0.
fn long_cycle_files() -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = Vec::new();
    for i in 0..CYCLE_LENGTH {
        files.push((
            format!("poi/tags/t{i:04}.json"),
            tag_of(
                &format!("test:t{i}"),
                &format!(r#", "parents": ["test:t{}"]"#, (i + 1) % CYCLE_LENGTH),
            ),
        ));
        files.push((
            format!("poi/blocks/i{i:04}.json"),
            block_of(
                &format!("test:i{i}"),
                &format!(r#""tags": ["test:t{i}"],"#),
                &format!(r#"["test:block{i}"]"#),
            ),
        ));
    }
    files.push((
        "poi/tags/tail.json".to_owned(),
        tag_of("test:tail", r#", "parents": ["test:t0"]"#),
    ));
    files.push((
        "poi/blocks/tail.json".to_owned(),
        block_of(
            "test:tailed",
            r#""tags": ["test:tail"],"#,
            r#"["test:tail_block"]"#,
        ),
    ));
    files
}

#[test]
fn a_tag_naming_itself_as_parent_and_child_loses_both_edges() {
    let poi = group(&[(
        "poi/tags/a.json",
        &tag_of(
            "test:a",
            r#", "parents": ["test:a"], "children": ["test:a"]"#,
        ),
    )]);
    assert_eq!(
        names(poi.diagnostics(), Severity::Info),
        ["poi/part_of_a_cycle", "poi/part_of_a_cycle"]
    );
    let a = PoiTagId::from_static("test:a");
    assert!(poi.parents(&a).is_empty() && poi.children(&a).is_empty());
}

#[test]
fn two_tags_naming_each_other_are_each_reported_once() {
    // Each side says it twice over.
    let poi = group(&[
        (
            "poi/tags/a.json",
            &tag_of(
                "test:a",
                r#", "parents": ["test:b"], "children": ["test:b"]"#,
            ),
        ),
        (
            "poi/tags/b.json",
            &tag_of(
                "test:b",
                r#", "parents": ["test:a"], "children": ["test:a"]"#,
            ),
        ),
    ]);
    let texts: Vec<String> = poi.diagnostics().map(|d| d.code.to_string()).collect();
    assert_eq!(
        texts,
        [
            "test:a was a part of a cycle",
            "test:b was a part of a cycle"
        ]
    );
}

/// A tag naming itself, a two-tag cycle and a 600-tag cycle (with a type on every tag and a
/// tail hanging off it) each load quickly with the documented finding.
#[test]
fn a_long_cycle_is_reported_once_per_tag_and_not_for_its_tail() {
    use std::time::{Duration, Instant};
    let started = Instant::now();
    let files = long_cycle_files();
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let poi = group(&borrowed);
    assert_eq!(
        names(poi.diagnostics(), Severity::Info).len(),
        CYCLE_LENGTH,
        "one information per tag of the cycle, none for the tail"
    );
    assert!(
        poi.diagnostics()
            .all(|d| d.code.id() == "poi/part_of_a_cycle" && d.severity == Severity::Info)
    );
    // A guard against a hang, not a cost bound.
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn no_tag_of_a_long_cycle_inherits_round_the_cycle() {
    let files = long_cycle_files();
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let poi = group(&borrowed);
    for i in [1, 299, 599] {
        assert_eq!(
            poi.members(&PoiTagId::parse(format!("test:t{i}"))),
            [PoiTypeId::parse(format!("test:i{i}"))],
            "only its own type"
        );
    }
    assert_eq!(
        poi.members(&PoiTagId::from_static("test:t0")),
        [
            PoiTypeId::from_static("test:i0"),
            PoiTypeId::from_static("test:tailed")
        ],
        "its own type and the tail's, nothing round the cycle"
    );
}
