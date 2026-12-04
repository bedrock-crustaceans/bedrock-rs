//! A 1.21.50 preset upgraded to the 1.21.120 shape: the step, the history path, the document.

use bedrock_addon_core::document::{Content, Document, JsonDocument};
use bedrock_addon_core::id::{AimAssistCategoryId, AimAssistPresetId, BlockId, EntityId, ItemId};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::testing::{Checks, Run, StepOutput, step_output};
use bedrock_addon_family_aim_assist::history::{self, PresetHistory};
use bedrock_addon_family_aim_assist::{AimAssistPreset, ExclusionSettings};
use bedrock_addon_json::Value;

use crate::common::*;

const SETTINGS: &str = "minecraft:aim_assist_preset/exclusion_settings";

/// The JSON at `path` (`/`-separated) of `value`.
fn at<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('/')
        .try_fold(value, |v, key| v.as_object().and_then(|o| o.get(key)))
}

/// The strings of the array at `path`.
fn list(value: &Value, path: &str) -> Option<Vec<String>> {
    Some(
        at(value, path)?
            .as_array()?
            .iter()
            .filter_map(|v| Some(v.as_str()?.to_owned()))
            .collect(),
    )
}

/// The whole document the step reads: a 1.21.50 preset with `exclusion_list` set to
/// `entries`, when there are any.
fn old_preset(entries: Option<&[&str]>) -> Value {
    let list = entries.map_or(String::new(), |entries| {
        let list: Vec<String> = entries.iter().map(|e| format!("\"{e}\"")).collect();
        format!(r#""exclusion_list": [{}], "#, list.join(","))
    });
    json(&format!(
        r#"{{"format_version": "1.21.50", "minecraft:aim_assist_preset": {{{list}"identifier": "test:p", "liquid_targeting_list": ["minecraft:bucket"], "item_settings": {{"minecraft:iron_sword": "test:melee"}}, "default_item_settings": "test:default", "hand_settings": "test:empty_hand"}}}}"#
    ))
}

/// The payload and findings of the step from 1.21.50 on `input`.
fn step(input: &Value) -> StepOutput {
    let checks = Checks {
        identifier: "test:p",
        ..Checks::default()
    };
    step_output::<history::v1_21_50::AimAssistPreset>(input, Run::default(), &checks)
        .expect("the step runs")
}

/// A 1.21.50 preset with a full set of members, loaded.
fn upgraded_full_preset() -> Document<AimAssistPreset> {
    loads(preset(&preset_json(
        "1.21.50",
        r#""identifier": "test:p", "exclusion_list": ["minecraft:stone", "minecraft:pig", "minecraft:stone"],
        "liquid_targeting_list": ["minecraft:bucket"],
        "item_settings": {"minecraft:iron_sword": "test:melee"},
        "default_item_settings": "test:default", "hand_settings": "test:empty_hand""#,
    )))
}

/// A 1.21.50 preset with a list entry, as history, with its text.
fn old_preset_text() -> String {
    preset_json(
        "1.21.50",
        r#""identifier": "test:p", "exclusion_list": ["minecraft:stone"]"#,
    )
}

#[test]
fn a_1_21_50_preset_loads_without_a_finding() {
    let document = upgraded_full_preset();
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
}

#[test]
fn a_1_21_50_preset_is_marked_upgraded_from_1_21_50() {
    let document = upgraded_full_preset();
    assert!(document.version().upgraded);
    assert_eq!(document.version().parsed_as, FormatVersion::new(1, 21, 50));
}

#[test]
fn a_1_21_50_exclusion_list_becomes_block_and_entity_exclusions() {
    let document = upgraded_full_preset();
    let mut expected = AimAssistPreset::new(AimAssistPresetId::parse("test:p"));
    // Both lists, in the original order, duplicates kept; tags and families empty.
    expected.exclusion_settings = Some(ExclusionSettings {
        blocks: Some(
            ["minecraft:stone", "minecraft:pig", "minecraft:stone"]
                .map(BlockId::parse)
                .to_vec(),
        ),
        entities: Some(
            ["minecraft:stone", "minecraft:pig", "minecraft:stone"]
                .map(EntityId::parse)
                .to_vec(),
        ),
        block_tags: Some(Vec::new()),
        entity_type_families: Some(Vec::new()),
    });
    expected.liquid_targeting_list = Some(vec![ItemId::parse("minecraft:bucket")]);
    expected.item_settings = Some(
        [(
            "minecraft:iron_sword".to_owned(),
            AimAssistCategoryId::parse("test:melee"),
        )]
        .into_iter()
        .collect(),
    );
    expected.default_item_settings = Some(AimAssistCategoryId::parse("test:default"));
    expected.hand_settings = Some(AimAssistCategoryId::parse("test:empty_hand"));
    assert_eq!(document.value(), &expected);
}

#[test]
fn a_1_21_50_preset_without_an_exclusion_list_gets_four_empty_lists() {
    // The input of the game's unit test `NoExclusionInPresetV1_LoadPreset_ConvertV1toV2`.
    let document = loads(preset(&preset_json(
        "1.21.50",
        r#""identifier": "test:missing_exclusion_preset_identifier", "default_item_settings": "test:default_setting""#,
    )));
    assert!(
        document.diagnostics().is_empty(),
        "{:#?}",
        document.diagnostics()
    );
    assert_eq!(
        document.exclusion_settings,
        Some(ExclusionSettings {
            blocks: Some(Vec::new()),
            entities: Some(Vec::new()),
            block_tags: Some(Vec::new()),
            entity_type_families: Some(Vec::new()),
        })
    );
    assert_eq!(
        document.default_item_settings.as_ref().unwrap().as_str(),
        "test:default_setting"
    );
    assert_eq!(
        document.identifier.as_str(),
        "test:missing_exclusion_preset_identifier"
    );
}

#[test]
fn the_step_copies_the_exclusion_list_into_blocks_and_entities_as_written() {
    let entries = ["minecraft:stone", "minecraft:PIG<e>", "minecraft:stone"];
    let out = step(&old_preset(Some(&entries)));
    // The same source list in both, in order, duplicates kept, the text as written.
    let expected = Some(entries.map(str::to_owned).to_vec());
    assert_eq!(list(&out.payload, &format!("{SETTINGS}/blocks")), expected);
    assert_eq!(
        list(&out.payload, &format!("{SETTINGS}/entities")),
        expected
    );
}

#[test]
fn the_step_removes_the_exclusion_list_and_finds_nothing() {
    let out = step(&old_preset(Some(&["minecraft:stone"])));
    assert_eq!(
        at(&out.payload, "minecraft:aim_assist_preset/exclusion_list"),
        None
    );
    assert!(out.diagnostics.is_empty(), "{:#?}", out.diagnostics);
}

#[test]
fn the_step_gives_the_tags_and_families_the_old_format_had_no_spelling_for_as_empty() {
    let out = step(&old_preset(Some(&["minecraft:stone"])));
    for member in ["block_tags", "entity_type_families"] {
        assert_eq!(
            list(&out.payload, &format!("{SETTINGS}/{member}")),
            Some(Vec::new()),
            "{member}"
        );
    }
}

#[test]
fn the_step_without_a_list_gives_an_empty_entity_list_not_an_absent_one() {
    let out = step(&old_preset(None));
    assert_eq!(
        list(&out.payload, &format!("{SETTINGS}/entities")),
        Some(Vec::new())
    );
}

#[test]
fn a_history_preset_reads_as_its_1_21_50_struct() {
    let text = old_preset_text();
    let path = PackPath::from_static("aim_assist/presets/p.json");
    let written =
        AimAssistPreset::parse_as_written(&path, text.as_bytes(), &LoadContext::detached())
            .unwrap();
    assert_eq!(written.version().parsed_as, FormatVersion::new(1, 21, 50));
    let PresetHistory::V1_21_50(old) = written.value() else {
        panic!("v1_21_50")
    };
    assert_eq!(old.exclusion_list.as_ref().unwrap()[0], "minecraft:stone");
}

#[test]
fn a_history_preset_upgrades_to_the_preset_the_direct_parse_gives() {
    let text = old_preset_text();
    let path = PackPath::from_static("aim_assist/presets/p.json");
    let cx = LoadContext::detached();
    let written = AimAssistPreset::parse_as_written(&path, text.as_bytes(), &cx).unwrap();
    let upgraded = history::upgrade(written, &cx).unwrap();
    let direct = <AimAssistPreset as Content>::parse(&path, text.as_bytes(), &cx).unwrap();
    assert_eq!(upgraded.value(), direct.value());
}

#[test]
fn the_namespace_checks_run_on_the_history_path_too() {
    let path = PackPath::from_static("aim_assist/presets/p.json");
    let cx = LoadContext::detached();
    let bad = preset_json("1.21.50", r#""identifier": "p""#);
    let written = AimAssistPreset::parse_as_written(&path, bad.as_bytes(), &cx).unwrap();
    let rejected = history::upgrade(written, &cx).unwrap_err();
    assert_eq!(
        errors(&rejected.diagnostics)[0].2,
        "Namespace required for preset Id: p"
    );
}
