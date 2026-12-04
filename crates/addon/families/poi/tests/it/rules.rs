//! The validation findings the content log prints for a document that loads (severity, code,
//! path, text), and the closing line of one that fails.

use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, Kind, Severity};
use bedrock_addon_core::id::{BlockId, PoiTagId, PoiTypeId};
use bedrock_addon_core::load::LoadOptions;
use bedrock_addon_core::pack_identity::{PackPath, PackRef};
use bedrock_addon_family_poi::{PoiTag, PoiType};

use super::common::{
    FORGE, block, block_document, block_of, context, context_with, describe, errors_at, fixture,
    forge_with, load_with, loads, names, rejected, tag_of,
};

#[test]
fn a_type_with_one_block_loads_without_findings() {
    let loaded = loads::<PoiType>(&block(FORGE));
    assert!(
        loaded.diagnostics().is_empty(),
        "{}",
        describe(loaded.diagnostics().iter())
    );
}

#[test]
fn a_repeated_block_keeps_its_first_entry_in_order() {
    let loaded = loads::<PoiType>(&block_of(
        "test:forge",
        "",
        r#"["minecraft:bell", "minecraft:anvil", "minecraft:bell", "minecraft:bell", "minecraft:anvil"]"#,
    ));
    assert_eq!(
        loaded.blocks,
        [
            BlockId::from_static("minecraft:bell"),
            BlockId::from_static("minecraft:anvil")
        ],
        "the first of each stays, in order"
    );
}

#[test]
fn each_repeat_of_a_block_is_an_info_at_its_entry() {
    let loaded = loads::<PoiType>(&block_of(
        "test:forge",
        "",
        r#"["minecraft:bell", "minecraft:anvil", "minecraft:bell", "minecraft:bell", "minecraft:anvil"]"#,
    ));
    let infos: Vec<String> = loaded
        .diagnostics()
        .iter()
        .map(|d| {
            assert_eq!(d.code.id(), "core/no_effect");
            assert_eq!(d.severity, Severity::Info);
            d.location.json_path.to_string()
        })
        .collect();
    assert_eq!(
        infos,
        [
            "minecraft:poi_block/blocks/2",
            "minecraft:poi_block/blocks/3",
            "minecraft:poi_block/blocks/4"
        ]
    );
}

#[test]
fn distinct_blocks_give_no_finding() {
    let distinct = loads::<PoiType>(&block_of(
        "test:forge",
        "",
        r#"["minecraft:bell", "minecraft:anvil"]"#,
    ));
    assert!(distinct.diagnostics().is_empty());
    assert_eq!(distinct.blocks.len(), 2);
}

#[test]
fn a_type_without_blocks_loads_with_an_info() {
    let forge = loads::<PoiType>(&fixture("empty_blocks/poi/blocks/forge.json"));
    assert!(forge.blocks.is_empty());
    assert_eq!(
        names(forge.diagnostics().iter(), Severity::Info),
        ["core/poi_no_blocks"]
    );
    assert_eq!(forge.diagnostics().iter().count(), 1);
    let finding = forge.diagnostics().iter().next().unwrap();
    assert_eq!(
        finding.location.json_path.to_string(),
        "minecraft:poi_block/blocks"
    );
}

#[test]
fn a_tag_naming_itself_as_a_parent_loses_that_edge_with_an_info() {
    let a = loads::<PoiTag>(&fixture("tag_self_parent/poi/tags/a.json"));
    assert!(a.parents().is_empty(), "the edge to itself is dropped");
    assert_eq!(a.diagnostics().iter().count(), 1);
    let finding = a.diagnostics().iter().next().unwrap();
    assert_eq!(finding.code.id(), "poi/part_of_a_cycle");
    assert_eq!(finding.severity, Severity::Info);
    assert_eq!(finding.code.to_string(), "test:a was a part of a cycle");
    assert_eq!(
        finding.location.json_path.to_string(),
        "minecraft:poi_tag/parents/0"
    );
}

#[test]
fn a_tag_naming_itself_as_a_child_loses_that_edge_and_keeps_its_member() {
    let a = loads::<PoiTag>(&tag_of("test:a", r#", "children": ["test:a"]"#));
    assert!(a.children().is_empty());
    assert_eq!(
        a.children,
        Some(Vec::new()),
        "the member the author wrote stays"
    );
    let findings: Vec<&Diagnostic> = a.diagnostics().iter().collect();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].code.id(), "poi/part_of_a_cycle");
    assert_eq!(findings[0].severity, Severity::Info);
    assert_eq!(
        findings[0].location.json_path.to_string(),
        "minecraft:poi_tag/children/0"
    );
}

/// Among others, on both sides: the other entries stay, each self-entry is reported where it
/// was written.
#[test]
fn a_self_entry_among_others_is_reported_where_it_was_written() {
    let a = loads::<PoiTag>(&tag_of(
        "test:a",
        r#", "children": ["test:c", "test:a"], "parents": ["test:b", "test:a", "test:d"]"#,
    ));
    assert_eq!(a.children(), [PoiTagId::from_static("test:c")]);
    assert_eq!(
        a.parents(),
        [
            PoiTagId::from_static("test:b"),
            PoiTagId::from_static("test:d")
        ]
    );
    let at: Vec<String> = a
        .diagnostics()
        .iter()
        .map(|d| {
            assert_eq!(d.code.id(), "poi/part_of_a_cycle");
            assert_eq!(d.code.to_string(), "test:a was a part of a cycle");
            d.location.json_path.to_string()
        })
        .collect();
    assert_eq!(
        at,
        [
            "minecraft:poi_tag/children/1",
            "minecraft:poi_tag/parents/1"
        ]
    );
}

#[test]
fn a_tag_naming_other_tags_is_no_cycle_of_one() {
    let clean = loads::<PoiTag>(&tag_of(
        "test:a",
        r#", "parents": ["test:b"], "children": ["test:c"]"#,
    ));
    assert!(clean.diagnostics().is_empty());
}

// ---- validating a built value ---------------------------------------------------------------

#[test]
fn a_built_type_with_a_block_validates_clean() {
    let good = PoiType::new(
        PoiTypeId::from_static("test:forge"),
        vec![BlockId::from_static("minecraft:anvil")],
    );
    assert!(good.validate(&context()).is_empty());
}

#[test]
fn a_built_type_without_blocks_validates_to_an_info() {
    let empty = PoiType::new(PoiTypeId::from_static("test:forge"), Vec::new());
    assert_eq!(
        names(empty.validate(&context()).iter(), Severity::Info),
        ["core/poi_no_blocks"]
    );
}

#[test]
fn a_built_type_with_bad_names_validates_to_errors_at_each() {
    let bad = PoiType::new(
        PoiTypeId::parse("forge"),
        vec![BlockId::parse("minecraft:oak-log")],
    );
    assert_eq!(
        errors_at(&bad.validate(&context())),
        [
            (
                "core/invalid_value",
                "minecraft:poi_block/description/identifier".to_owned()
            ),
            (
                "core/invalid_value",
                "minecraft:poi_block/blocks/0".to_owned()
            ),
        ]
    );
}

#[test]
fn a_built_tag_naming_itself_validates_to_a_cycle_info() {
    let cx = context();
    let looped = PoiTag {
        parents: Some(vec![PoiTagId::from_static("test:a")]),
        ..PoiTag::new(PoiTagId::from_static("test:a"))
    };
    assert_eq!(
        names(looped.validate(&cx).iter(), Severity::Info),
        ["poi/part_of_a_cycle"]
    );
    assert!(
        PoiTag::new(PoiTagId::from_static("test:a"))
            .validate(&cx)
            .is_empty()
    );
}

// ---- where a finding is ---------------------------------------------------------------------

#[track_caller]
fn assert_in_the_file<'a>(findings: impl IntoIterator<Item = &'a Diagnostic>) {
    let mut count = 0;
    for finding in findings {
        assert_eq!(
            finding.location.pack,
            Some(PackRef::app_data()),
            "{finding:?}"
        );
        assert_eq!(
            finding.location.path,
            PackPath::new("poi/document.json").ok(),
            "{finding:?}"
        );
        count += 1;
    }
    assert!(count > 0, "the input gives findings");
}

#[test]
fn the_findings_of_a_loaded_document_carry_its_file_and_pack() {
    let no_blocks = loads::<PoiType>(&block(
        r#"{"description": {"identifier": "test:empty"}, "blocks": []}"#,
    ));
    assert_in_the_file(no_blocks.diagnostics().iter());
}

#[test]
fn the_findings_of_a_rejected_document_carry_its_file_and_pack() {
    assert_in_the_file(rejected::<PoiType>("{").iter());
}

// ---- the closing line -----------------------------------------------------------------------

/// The closing error a failed file of either loader ends with (the type loader
/// and the tag loader both use the one string).
#[track_caller]
fn closes_with_failed_to_load(d: &Diagnostics) {
    let last = d.iter().last().expect("a finding");
    assert!(
        matches!(last.code.id(), "poi/failed_to_load"),
        "{}",
        describe(d.iter())
    );
    assert_eq!(last.severity, Severity::Error);
    assert_eq!(last.location.json_path.to_string(), "");
    assert_eq!(last.code.to_string(), "Failed to load POI Type");
    let closing = d
        .iter()
        .filter(|f| matches!(f.code.id(), "poi/failed_to_load"))
        .count();
    assert_eq!(closing, 1, "one closing line");
}

#[test]
fn a_type_file_that_fails_closes_with_failed_to_load_poi_type() {
    closes_with_failed_to_load(&rejected::<PoiType>(&forge_with(r#""radius": 2"#)));
    closes_with_failed_to_load(&rejected::<PoiType>(&block_document("1.26.39", FORGE)));
    closes_with_failed_to_load(&rejected::<PoiType>(r#"{"minecraft:poi_block": {}}"#));
}

#[test]
fn a_tag_file_that_fails_closes_with_the_same_type_text() {
    closes_with_failed_to_load(&rejected::<PoiTag>(&tag_of("test:civic", r#", "x": 1"#)));
    closes_with_failed_to_load(&rejected::<PoiTag>(&tag_of("Civic", "")));
}

#[test]
fn a_file_that_loads_has_no_closing_line() {
    let loaded = loads::<PoiType>(&block(FORGE));
    assert!(
        !loaded
            .diagnostics()
            .iter()
            .any(|f| f.code.kind() == Kind::Closing)
    );
}

#[test]
fn a_file_the_experiment_gate_refuses_has_no_closing_line() {
    let off = context_with(&LoadOptions::default(), false);
    let gated = load_with::<PoiType>(&block(FORGE), &off).expect_err("gated");
    assert!(
        !gated
            .diagnostics
            .iter()
            .any(|f| f.code.kind() == Kind::Closing)
    );
}
