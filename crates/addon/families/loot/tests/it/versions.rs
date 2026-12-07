//! What depends on the engine version or the experiments: the ignored `format_version`, `carry_over_block_entity_data` and `biome_has_tag`.

use crate::common::{
    conditions, cx_at, findings, fixture, functions, load, load_fixture, load_in, path, summary,
    text, texts, with_conditions, with_functions,
};
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::document::Document;
use bedrock_addon_core::load::{Experiment, LoadContext};
use bedrock_addon_family_loot::{ConditionKind, FunctionKind, LootCondition, LootTable};

/// The findings of a `carry_over_block_entity_data` function named `name` in `cx`, and whether
/// it was kept.
fn carry_over(name: &str, cx: &LoadContext) -> (bool, Vec<String>) {
    let table = load_in(&with_functions(&format!(r#"{{"function": "{name}"}}"#)), cx).unwrap();
    let kept = !functions(&table).is_empty();
    (kept, texts(&findings(&table)))
}

/// Requires `table` to read as `pools_only.json` does: no finding, no written version.
fn assert_reads_as_the_table_without_a_version(table: &Document<LootTable>) {
    let plain = load_fixture("pools_only.json");
    assert!(findings(table).is_empty(), "{:?}", findings(table));
    assert_eq!(table.version().written, None);
    assert_eq!(table.pools, plain.pools);
}

#[test]
fn an_old_format_version_is_ignored() {
    assert_reads_as_the_table_without_a_version(&load_fixture("with_format_version.json"));
}

#[test]
fn a_future_format_version_is_ignored() {
    let text = String::from_utf8(fixture("with_format_version.json")).unwrap();
    let future_text = text.replace("\"1.8.0\"", "\"99.0.0\"");
    assert_ne!(
        future_text, text,
        "the fixture no longer names version 1.8.0"
    );
    let future = load(&future_text);
    assert_reads_as_the_table_without_a_version(&future);
}

/// A table with a `format_version` at its root and another inside its pool.
const FORMAT_VERSIONS: &str =
    r#"{"format_version": 2, "pools": [{"format_version": "1.0.0", "rolls": 1, "entries": []}]}"#;

#[test]
fn a_format_version_at_the_root_is_kept_without_a_finding() {
    let table = load(FORMAT_VERSIONS);
    assert!(table.extra.get("format_version").is_some());
    assert!(
        findings(&table).iter().all(|d| path(d) != "format_version"),
        "{:?}",
        findings(&table)
    );
}

#[test]
fn a_format_version_inside_a_pool_is_an_unknown_member() {
    let table = load(FORMAT_VERSIONS);
    assert_eq!(
        summary(&table),
        [(
            "core/unrecognized_field",
            Severity::Info,
            "pools/0/format_version".to_owned()
        )]
    );
}

/// The text of `carry_over.json`, a table with one `carry_over_block_entity_data` function.
fn carry_over_text() -> String {
    String::from_utf8(fixture("carry_over.json")).unwrap()
}

#[test]
fn carry_over_without_the_experiment_is_an_error_with_the_retail_text() {
    let off = load_in(&carry_over_text(), &cx_at(1, 26, 50, false)).unwrap();
    assert!(functions(&off).is_empty());
    let found = findings(&off);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].code.id() == "loot/ucf_function" && found[0].code.vanilla().is_some());
    assert_eq!(found[0].severity, Severity::Error);
    assert_eq!(path(found[0]), "pools/0/entries/0/functions/0");
    assert_eq!(
        text(&found[0].code),
        "Unsupported looting function outside of Upcoming Creator Features Experiment: carry_over_block_entity_data"
    );
}

#[test]
fn carry_over_with_the_experiment_is_accepted_without_dynamic_properties() {
    let on = load_in(&carry_over_text(), &cx_at(1, 26, 50, true)).unwrap();
    assert!(findings(&on).is_empty(), "{:?}", findings(&on));
    assert_eq!(
        functions(&on)[0].kind,
        FunctionKind::CarryOverBlockEntityData {
            dynamic_properties: None,
            entity_storage: None
        }
    );
}

const CARRY_OVER: &str = "carry_over_block_entity_data";
const CARRY_OVER_NEEDS_THE_EXPERIMENT: &str = "Unsupported looting function outside of Upcoming Creator Features Experiment: carry_over_block_entity_data";
const CARRY_OVER_IS_UNKNOWN: &str = "Unsupported looting function: carry_over_block_entity_data";

#[test]
fn carry_over_at_engine_1_26_40_is_decided_by_the_experiment() {
    assert_eq!(
        carry_over(CARRY_OVER, &cx_at(1, 26, 40, true)),
        (true, vec![])
    );
    assert_eq!(
        carry_over(CARRY_OVER, &cx_at(1, 26, 40, false)),
        (false, vec![CARRY_OVER_NEEDS_THE_EXPERIMENT.to_owned()])
    );
}

#[test]
fn carry_over_one_patch_below_engine_1_26_40_is_unknown_with_or_without_the_experiment() {
    for experiment in [true, false] {
        assert_eq!(
            carry_over(CARRY_OVER, &cx_at(1, 26, 39, experiment)),
            (false, vec![CARRY_OVER_IS_UNKNOWN.to_owned()])
        );
    }
}

#[test]
fn carry_over_takes_either_spelling_of_the_experiment() {
    // The experiment set alone turns it on, as the toggle alone does.
    let mut by_experiment = cx_at(1, 26, 50, false);
    by_experiment
        .experiments
        .insert(Experiment::UpcomingCreatorFeatures);
    assert_eq!(carry_over(CARRY_OVER, &by_experiment), (true, vec![]));
    assert_eq!(
        carry_over(CARRY_OVER, &cx_at(1, 26, 50, true)),
        (true, vec![])
    );
}

#[test]
fn the_carry_over_gate_looks_at_the_name_after_the_last_colon_and_prints_it_as_written() {
    assert_eq!(
        carry_over("minecraft:carry_over_block_entity_data", &cx_at(1, 26, 50, false)),
        (
            false,
            vec!["Unsupported looting function outside of Upcoming Creator Features Experiment: minecraft:carry_over_block_entity_data".to_owned()]
        )
    );
}

#[test]
fn a_function_other_than_carry_over_is_not_gated_by_the_experiment() {
    let table = load_in(
        &with_functions(r#"{"function": "furnace_smelt"}"#),
        &cx_at(1, 26, 50, false),
    )
    .unwrap();
    assert_eq!(functions(&table).len(), 1);
}

#[test]
fn biome_has_tag_reads_its_tag_from_engine_1_26_30() {
    let text_ = String::from_utf8(fixture("biome_has_tag.json")).unwrap();
    let table = load_in(&text_, &cx_at(1, 26, 30, false)).unwrap();
    assert!(findings(&table).is_empty(), "{:?}", findings(&table));
    let conditions = table.pools.as_deref().unwrap()[0]
        .conditions
        .clone()
        .unwrap();
    assert_eq!(
        conditions,
        [
            LootCondition::new(ConditionKind::BiomeHasTag {
                tag: Some("overworld".to_owned())
            }),
            LootCondition::new(ConditionKind::BiomeHasTag { tag: None }),
        ]
    );
}

#[test]
fn biome_has_tag_before_engine_1_26_30_is_dropped_with_information() {
    let text_ = String::from_utf8(fixture("biome_has_tag.json")).unwrap();
    let old = load_in(&text_, &cx_at(1, 26, 20, false)).unwrap();
    assert_eq!(
        old.pools.as_deref().unwrap()[0].conditions.as_deref(),
        Some(&[][..])
    );
    let found = findings(&old);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found
            .iter()
            .all(|d| d.severity == Severity::Info && d.code.id() == "loot/unknown_condition")
    );
}

#[test]
fn biome_has_tag_is_known_from_exactly_engine_1_26_30() {
    let text_ = with_conditions(r#"{"condition": "biome_has_tag", "tag": "caves"}"#);
    for (patch, known) in [(29, false), (30, true), (31, true)] {
        let table = load_in(&text_, &cx_at(1, 26, patch, false)).unwrap();
        assert_eq!(conditions(&table).len(), usize::from(known), "1.26.{patch}");
        assert_eq!(findings(&table).len(), usize::from(!known), "1.26.{patch}");
    }
}

#[test]
fn a_condition_other_than_biome_has_tag_is_not_gated_by_the_engine() {
    let old = load_in(
        &with_conditions(r#"{"condition": "is_baby"}"#),
        &cx_at(1, 26, 29, false),
    )
    .unwrap();
    assert_eq!(conditions(&old), [ConditionKind::IsBaby]);
}
