//! The template-item filter of world start: a pattern stays only when its template item exists
//! and carries `minecraft:trim_templates`.

use bedrock_addon_core::diagnostic::{DiagnosticDetail, Phase, Severity, codes};
use bedrock_addon_core::id::ItemId;
use bedrock_addon_family_item::codes as item_codes;
use bedrock_addon_family_item::trim::{ItemTags, TrimData};

use super::common::{
    BOLT, PatternRow, TRIM_TEMPLATES, item, material_entry, material_rows, no_pack_items,
    pack_item, pattern_entry, pattern_rows, tags, vanilla_items, vanilla_table,
};

/// The fixture's patterns without `bolt`, in build order.
fn all_but_bolt() -> Vec<PatternRow> {
    let mut expected = vanilla_table().patterns;
    assert_eq!(expected.pop().unwrap().item_name, BOLT);
    expected
}

/// The one finding of a filter that left `bolt` out: an info naming the item.
fn assert_left_out(data: &TrimData, kind: &str) {
    let findings: Vec<_> = data.diagnostics().iter().collect();
    assert_eq!(findings.len(), 1, "{findings:?}");
    let finding = findings[0];
    assert!(finding.code.is(&codes::UNRESOLVED_REFERENCE));
    assert_eq!(finding.severity, Severity::Info);
    assert_eq!(finding.phase, Phase::Link);
    match finding.detail.as_deref() {
        Some(DiagnosticDetail::Reference {
            kind: found,
            id,
            hint,
        }) => {
            assert_eq!(*found, kind);
            assert_eq!(id, BOLT);
            assert_eq!(*hint, None);
        }
        other => panic!("a reference detail, found {other:?}"),
    }
}

/// Bedrock-samples' item list has every template and every ingredient of the table.
#[test]
fn every_item_of_the_table_is_a_vanilla_item() {
    for pattern in TrimData::vanilla().patterns() {
        assert!(
            vanilla_items(&pattern.item_name).is_some(),
            "{}",
            pattern.item_name
        );
    }
    for material in TrimData::vanilla().materials() {
        assert!(
            vanilla_items(&material.item_name).is_some(),
            "{}",
            material.item_name
        );
    }
}

#[test]
fn a_complete_tagged_item_set_keeps_the_whole_table() {
    let items = no_pack_items();
    let filtered = TrimData::vanilla().filtered(&items, vanilla_items);
    assert_eq!(filtered, *TrimData::vanilla());
    assert_eq!(pattern_rows(&filtered), vanilla_table().patterns);
    assert_eq!(material_rows(&filtered), vanilla_table().materials);
    assert!(filtered.diagnostics().is_empty());
}

#[test]
fn a_missing_template_item_leaves_its_pattern_out() {
    let items = no_pack_items();
    let filtered = TrimData::vanilla().filtered(&items, |id| {
        (*id != item(BOLT)).then(|| vanilla_items(id)).flatten()
    });

    assert_eq!(filtered.patterns().len(), 17);
    assert_eq!(pattern_rows(&filtered), all_but_bolt());
    assert_eq!(filtered.pattern("bolt"), None);
    assert_eq!(filtered.pattern_for_item(&item(BOLT)), None);
    assert!(filtered.pattern("flow").is_some());
    // The materials are not filtered.
    assert_eq!(material_rows(&filtered), vanilla_table().materials);
    assert_ne!(filtered, *TrimData::vanilla());
}

#[test]
fn an_untagged_template_item_leaves_its_pattern_out() {
    let items = no_pack_items();
    let filtered = TrimData::vanilla().filtered(&items, |id| {
        if *id == item(BOLT) {
            Some(tags(&["minecraft:is_tool"]))
        } else {
            vanilla_items(id)
        }
    });

    assert_eq!(filtered.patterns().len(), 17);
    assert_eq!(pattern_rows(&filtered), all_but_bolt());
    assert_eq!(filtered.pattern("bolt"), None);
    assert_eq!(filtered.pattern_for_item(&item(BOLT)), None);
    assert_eq!(material_rows(&filtered), vanilla_table().materials);
}

/// The game says nothing here; it only asserts in a debug build ("Initializing trim pattern
/// with item that did not exist"). We report an information.
#[test]
fn a_missing_template_item_is_reported_as_an_info() {
    let items = no_pack_items();
    let filtered = TrimData::vanilla().filtered(&items, |id| {
        (*id != item(BOLT)).then(|| vanilla_items(id)).flatten()
    });
    assert_left_out(&filtered, "item");
}

/// The game says nothing here; it only asserts in a debug build ("Initializing trim pattern
/// with a template item that is not a trim template"). We report an information.
#[test]
fn an_untagged_template_item_is_reported_as_an_info() {
    let items = no_pack_items();
    let filtered = TrimData::vanilla().filtered(&items, |id| {
        if *id == item(BOLT) {
            Some(tags(&[]))
        } else {
            vanilla_items(id)
        }
    });
    assert_left_out(&filtered, "trim template");
}

/// The game compares the tag's hashed string: the full name, byte for byte.
#[test]
fn the_template_tag_is_compared_as_written() {
    let items = no_pack_items();
    for wrong in [
        "trim_templates",
        "minecraft:Trim_Templates",
        "minecraft:trim_templates ",
        "minecraft:trim_materials",
    ] {
        let filtered = TrimData::vanilla().filtered(&items, |id| {
            if *id == item(BOLT) {
                Some(tags(&[wrong]))
            } else {
                vanilla_items(id)
            }
        });
        assert_eq!(filtered.pattern("bolt"), None, "{wrong:?}");
        assert_eq!(filtered.patterns().len(), 17, "{wrong:?}");
    }
}

#[test]
fn the_template_tag_may_be_any_of_the_items_tags() {
    let items = no_pack_items();
    let filtered = TrimData::vanilla().filtered(&items, |id| {
        if *id == item(BOLT) {
            Some(tags(&["minecraft:is_tool", TRIM_TEMPLATES]))
        } else {
            vanilla_items(id)
        }
    });
    assert_eq!(filtered, *TrimData::vanilla());
    assert!(filtered.diagnostics().is_empty());
}

#[test]
fn item_tags_are_compared_as_written() {
    let own = tags(&["minecraft:trim_templates", "demo:shiny"]);
    assert!(own.contains("minecraft:trim_templates"));
    assert!(own.contains("demo:shiny"));
    assert!(!own.contains("trim_templates"));
    assert!(!own.contains("demo:Shiny"));
    assert!(!ItemTags::default().contains("minecraft:trim_templates"));
}

/// A pack's definition of a template item is the item the filter reads, not the built-in.
#[test]
fn a_pack_item_without_the_tag_replaces_the_tagged_built_in() {
    let items = pack_item(
        br#"{"format_version": "1.26.30", "minecraft:item": {"description": {"identifier": "minecraft:bolt_armor_trim_smithing_template"}, "components": {"minecraft:max_stack_size": 16}}}"#,
    );
    let filtered = TrimData::vanilla().filtered(&items, vanilla_items);
    assert_eq!(pattern_rows(&filtered), all_but_bolt());
    assert_left_out(&filtered, "trim template");
}

#[test]
fn a_pack_item_with_other_tags_only_is_no_template() {
    let items = pack_item(
        br#"{"format_version": "1.26.30", "minecraft:item": {"description": {"identifier": "minecraft:bolt_armor_trim_smithing_template"}, "components": {"minecraft:tags": {"tags": ["minecraft:is_tool"]}}}}"#,
    );
    let filtered = TrimData::vanilla().filtered(&items, vanilla_items);
    assert_eq!(pattern_rows(&filtered), all_but_bolt());
    assert_left_out(&filtered, "trim template");
}

/// A pack item's tag is compared as the built-in's is: the full name, byte for byte.
#[test]
fn a_pack_item_s_tag_is_compared_as_written() {
    let items = pack_item(
        br#"{"format_version": "1.26.30", "minecraft:item": {"description": {"identifier": "minecraft:bolt_armor_trim_smithing_template"}, "components": {"minecraft:tags": {"tags": ["demo:trim_templates", "trim_templates", "minecraft:Trim_Templates", "minecraft:trim_templates2"]}}}}"#,
    );
    let filtered = TrimData::vanilla().filtered(&items, vanilla_items);
    assert_eq!(pattern_rows(&filtered), all_but_bolt());
    assert_left_out(&filtered, "trim template");
}

#[test]
fn a_pack_item_with_the_tag_is_a_template_without_a_built_in() {
    let items = pack_item(
        br#"{"format_version": "1.26.30", "minecraft:item": {"description": {"identifier": "minecraft:bolt_armor_trim_smithing_template"}, "components": {"minecraft:tags": {"tags": ["minecraft:is_tool", "minecraft:trim_templates"]}}}}"#,
    );
    let filtered = TrimData::vanilla().filtered(&items, |id| {
        (*id != item(BOLT)).then(|| vanilla_items(id)).flatten()
    });
    assert_eq!(filtered, *TrimData::vanilla());
    assert!(filtered.diagnostics().is_empty());
}

/// A pack item that is not one of the table's templates maps to no pattern, tagged or not:
/// the list is hard-coded.
#[test]
fn a_tagged_pack_item_outside_the_table_adds_no_pattern() {
    let items = pack_item(
        br#"{"format_version": "1.26.30", "minecraft:item": {"description": {"identifier": "demo:spiral_template"}, "components": {"minecraft:tags": {"tags": ["minecraft:trim_templates"]}}}}"#,
    );
    let filtered = TrimData::vanilla().filtered(&items, vanilla_items);
    assert_eq!(filtered, *TrimData::vanilla());
    assert_eq!(
        filtered.pattern_for_item(&item("demo:spiral_template")),
        None
    );
}

#[test]
fn without_any_item_no_pattern_stays() {
    let items = no_pack_items();
    let filtered = TrimData::vanilla().filtered(&items, |_| None);
    assert_eq!(filtered.patterns().len(), 0);
    for row in vanilla_table().patterns {
        assert_eq!(filtered.pattern(&row.pattern_id), None);
    }
    // One unresolved reference to each template item, an information.
    let mut found: Vec<(&str, Severity, String)> = filtered
        .diagnostics()
        .iter()
        .map(|finding| match finding.detail.as_deref() {
            Some(DiagnosticDetail::Reference { kind, id, .. }) => {
                (finding.code.id(), finding.severity, format!("{kind} {id}"))
            }
            other => panic!("a reference detail, found {other:?}"),
        })
        .collect();
    found.sort();
    let mut expected: Vec<(&str, Severity, String)> = vanilla_table()
        .patterns
        .into_iter()
        .map(|row| {
            (
                codes::UNRESOLVED_REFERENCE.id(),
                Severity::Info,
                format!("item {}", row.item_name),
            )
        })
        .collect();
    expected.sort();
    assert_eq!(found, expected);
}

/// The materials are an unfiltered list: no item has to exist for them.
#[test]
fn the_filter_keeps_every_material() {
    let items = no_pack_items();
    let filtered = TrimData::vanilla().filtered(&items, |_| None);
    assert_eq!(material_rows(&filtered), vanilla_table().materials);
    assert!(filtered.material("resin").is_some());
}

/// Registries built from a list with a template item sent twice: one kept error, and the
/// identifier of the overwritten pattern still in the identifier map.
fn overwritten_registries() -> TrimData {
    let data = TrimData::from_packet(
        &[
            pattern_entry("demo:a_template", "one"),
            pattern_entry("demo:a_template", "three"),
            pattern_entry("demo:b_template", "two"),
        ],
        &[material_entry("ruby", "§c", "demo:ruby")],
    );
    assert_eq!(data.diagnostics().len(), 1);
    assert!(data.pattern("one").is_some());
    data
}

/// Only `demo:a_template` exists, as a template.
fn only_a_template(id: &ItemId) -> Option<ItemTags> {
    (*id == item("demo:a_template")).then(|| tags(&[TRIM_TEMPLATES]))
}

/// The filter works on whatever registries it is given and keeps what building them found,
/// before its own findings.
#[test]
fn the_filter_keeps_the_findings_of_building_the_registries() {
    let items = no_pack_items();
    let data = overwritten_registries();
    let filtered = data.filtered(&items, only_a_template);
    assert_eq!(filtered.materials(), data.materials());
    let findings: Vec<_> = filtered
        .diagnostics()
        .iter()
        .map(|finding| (finding.code.id(), finding.severity, finding.phase))
        .collect();
    assert_eq!(
        findings,
        [
            (
                item_codes::DUPLICATE_TEMPLATE.id(),
                Severity::Error,
                Phase::Parse
            ),
            (
                codes::UNRESOLVED_REFERENCE.id(),
                Severity::Info,
                Phase::Link
            )
        ]
    );
}

/// The filter fills both maps from the template items that pass, as the game's server
/// initialisation does.
#[test]
fn the_filter_fills_both_maps_from_the_template_items_that_pass() {
    let items = no_pack_items();
    let filtered = overwritten_registries().filtered(&items, only_a_template);
    assert_eq!(filtered.patterns().len(), 1);
    assert_eq!(
        filtered.pattern("three").unwrap().item_name.as_str(),
        "demo:a_template"
    );
    assert_eq!(
        filtered.pattern("one"),
        None,
        "the identifier of the overwritten entry is not in a map filled from the items"
    );
    assert_eq!(filtered.pattern("two"), None);
}
