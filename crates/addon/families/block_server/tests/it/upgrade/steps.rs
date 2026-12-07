//! The upgrade steps of the block chain: each step on a document before it, compared with the
//! document after it and the findings it gives, and whole documents upgraded to the newest
//! format.

use bedrock_addon_core::diagnostic::Code;
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::diagnostic::Kind;
use bedrock_addon_core::diagnostic::Severity;
use bedrock_addon_core::diagnostic::codes;
use bedrock_addon_core::document::Content;
use bedrock_addon_core::document::JsonDocument;
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_core::vanilla::ActorType;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::version::FormatVersionInput;
use bedrock_addon_core::versioning::ParseCx;
use bedrock_addon_core::versioning::Upgrade;
use bedrock_addon_core::versioning::UpgradeCx;
use bedrock_addon_core::versioning::VersionStruct;
use bedrock_addon_core::versioning::testing::Checks;
use bedrock_addon_core::versioning::testing::Run;
use bedrock_addon_core::versioning::testing::step_output;
use bedrock_addon_family_block_server::Block;
use bedrock_addon_family_block_server::component::ChestObstruction;
use bedrock_addon_family_block_server::component::CollisionBox;
use bedrock_addon_family_block_server::component::DestructibleByMining;
use bedrock_addon_family_block_server::component::Flammable;
use bedrock_addon_family_block_server::component::Friction;
use bedrock_addon_family_block_server::component::LightEmission;
use bedrock_addon_family_block_server::component::Loot;
use bedrock_addon_family_block_server::component::MapColor;
use bedrock_addon_family_block_server::component::RedstoneConductivity;
use bedrock_addon_family_block_server::history;
use bedrock_addon_family_block_server::history::BlockHistory;
use bedrock_addon_family_block_server::history::v1_16_0;
use bedrock_addon_family_block_server::history::v1_16_100;
use bedrock_addon_family_block_server::history::v1_18_0;
use bedrock_addon_family_block_server::history::v1_19_10;
use bedrock_addon_family_block_server::history::v1_19_20;
use bedrock_addon_family_block_server::history::v1_19_30;
use bedrock_addon_family_block_server::history::v1_19_40;
use bedrock_addon_family_block_server::history::v1_19_80;
use bedrock_addon_family_block_server::history::v1_20_10;
use bedrock_addon_family_block_server::history::v1_20_60;
use bedrock_addon_family_block_server::history::v1_21_30;
use bedrock_addon_family_block_server::history::v1_21_60;
use bedrock_addon_family_block_server::history::v1_21_90;
use bedrock_addon_family_block_server::history::v1_26_0;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::JsonSlice;
use bedrock_addon_json::Object;
use bedrock_addon_json::Value;
use bedrock_addon_test_support::json::strict as json;

#[allow(unused_imports)]
use crate::common::*;

/// One step on a document's text: the written result (the whole document) and the findings.
fn step<S>(text: &str, cx: &LoadContext) -> (Value, Diagnostics)
where
    S: Upgrade + VersionStruct,
    S::Next: VersionStruct,
{
    step_from::<S>(text, cx, None)
}

/// One step on a document's text, the original version `original` (the document's own when
/// `None`): what a document of that version that reached this step gives.
fn step_from<S>(
    text: &str,
    cx: &LoadContext,
    original: Option<FormatVersion>,
) -> (Value, Diagnostics)
where
    S: Upgrade + VersionStruct,
    S::Next: VersionStruct,
{
    let root: Value = bedrock_addon_json::from_str_jsonc(text).expect("fixture JSON");
    let written = root
        .as_object()
        .and_then(|o| o.get("format_version"))
        .and_then(Value::as_str)
        .and_then(FormatVersionInput::parse)
        .and_then(|v| v.version)
        .expect("a format_version");
    let version = original.unwrap_or(written);
    let parse = ParseCx {
        load: cx,
        written: FormatVersionInput {
            version: Some(version),
            beta_literal: false,
            prerelease: false,
        },
        original_version: version,
        at: JsonPath::new(),
    };
    let mut d = Diagnostics::default();
    let parsed =
        S::parse(JsonSlice::new(text), &parse, &mut d).expect("the before document parses");
    let next = parsed.upgrade(&mut UpgradeCx {
        load: cx,
        original_version: version,
        identifier: "demo:x",
        actor_type: ActorType::Mob,
        skip_section_a: false,
        reading: cx.reading,
        diagnostics: &mut d,
    });
    let written = next.write().expect("written");
    let root = if written
        .as_object()
        .is_some_and(|o| o.contains_key("minecraft:block"))
    {
        written
    } else {
        let mut root = Object::new();
        root.insert("format_version", "1.26.20");
        root.insert("minecraft:block", written);
        root.into()
    };
    (root, d)
}

/// Runs the step of `S` on fixture `name` and compares with its `.after.json`.
#[track_caller]
fn compare<S>(name: &str, cx: &LoadContext) -> Diagnostics
where
    S: Upgrade + VersionStruct,
    S::Next: VersionStruct,
{
    let before = fixture(&format!("upgrade/{name}.before.json"));
    let after: Value =
        bedrock_addon_json::from_str_jsonc(&fixture(&format!("upgrade/{name}.after.json")))
            .expect("after JSON");
    let (out, d) = step::<S>(&before, cx);
    assert_eq!(
        bedrock_addon_json::to_text(&out).unwrap(),
        bedrock_addon_json::to_text(&after).unwrap(),
        "{name}: the step's output differs from the .after.json; findings: {d:#?}"
    );
    d
}

/// The codes of the findings.
fn codes(d: &Diagnostics) -> Vec<String> {
    d.iter().map(|f| f.code.id().to_owned()).collect()
}

/// How many findings have `code`.
fn count(d: &Diagnostics, code: fn(&Code) -> bool) -> usize {
    d.iter().filter(|f| code(&f.code)).count()
}

#[test]
fn the_1_16_0_step_drops_the_description_flags() {
    let d = compare::<v1_16_0::Block>("1_16_0_description_flags", &context());
    assert_eq!(
        count(&d, |c| matches!(c.id(), "core/dropped_field")),
        2,
        "{d:#?}"
    );
    assert_eq!(d.len(), 2, "{d:#?}");
}

#[test]
fn the_1_16_100_step_renames_and_clamps() {
    let d = compare::<v1_16_100::Block>("1_16_100_renames_and_filter_clamp", &context());
    // The `grid_size: 3` the step removes is noted; the absorption 7.8 is
    // truncated to 7 (told) and 16 is clamped to 15.
    assert_eq!(
        codes(&d),
        [
            "core/dropped_field",
            "core/invalid_value",
            "core/clamped_value"
        ],
        "{d:#?}"
    );
}

#[test]
fn an_input_the_1_16_100_step_refuses_fails_the_upgrade_and_the_load() {
    for name in ["absorption_input_check", "grid_size_input_check"] {
        let text = fixture(&format!("upgrade/{name}.before.json"));
        let (_, d) = step::<v1_16_100::Block>(&text, &context());
        assert!(
            has(
                &d,
                |c| matches!(c.id(), "block_server/invalid_component"),
                Severity::Error,
                "invalid component"
            ),
            "{d:#?}"
        );
        assert!(has(
            &d,
            |c| matches!(c.id(), "block_server/upgrade_failed"),
            Severity::Error,
            "Failed to upgrade to version '1.18.0' from document version '1.16.100'"
        ));
        assert!(has(
            &d,
            |c| matches!(c.id(), "block_server/final_upgrade_failed"),
            Severity::Error,
            "Final json version"
        ));
        assert!(
            load(&text, &context()).is_err(),
            "{name}: the block is not loaded"
        );
    }
}

#[test]
fn the_1_18_0_step_unwraps_the_object_forms() {
    let d = compare::<v1_18_0::Block>("1_18_0_unwrap_all", &context());
    assert!(
        has(&d, |c| c.is(&codes::DROPPED_FIELD), Severity::Info, ""),
        "{d:#?}"
    );
    // The unwrap's text is its own, not the collision upgrade's.
    assert!(
        !d.iter().any(|f| f
            .code
            .to_string()
            .contains("minecraft:block_collision will be thrown away")),
        "{d:#?}"
    );
    assert!(has(
        &d,
        |c| matches!(c.id(), "block_server/component_missing_field"),
        Severity::Error,
        "Component minecraft:flammable is missing required field burn_odds, component will be discarded"
    ));
}

#[test]
fn the_1_18_0_step_discards_a_component_without_its_required_field() {
    let d = compare::<v1_18_0::Block>("unwrap_missing_field", &context());
    assert!(
        has(
            &d,
            |c| matches!(c.id(), "block_server/component_missing_field"),
            Severity::Error,
            "Component minecraft:loot is missing required field loot_table, component will be discarded"
        ),
        "{d:#?}"
    );
    assert_eq!(
        count(&d, |c| matches!(c.id(), "core/clamped_value")),
        1,
        "{d:#?}"
    );
}

#[test]
fn the_1_19_10_step_converts_menu_friction_and_destructible() {
    let d = compare::<v1_19_10::Block>("1_19_10_menu_friction_destructible", &context());
    assert_eq!(codes(&d), ["core/clamped_value"], "{d:#?}");
}

#[test]
fn a_friction_the_1_19_10_step_refuses_fails_the_load() {
    let text = fixture("upgrade/friction_input_check.before.json");
    let (_, d) = step::<v1_19_10::Block>(&text, &context());
    assert!(
        has(
            &d,
            |c| matches!(c.id(), "block_server/invalid_component"),
            Severity::Error,
            "minecraft:friction:  invalid component"
        ),
        "{d:#?}"
    );
    assert!(load(&text, &context()).is_err(), "the block is not loaded");
}

#[test]
fn the_1_19_10_step_takes_the_creative_category_of_the_last_permutation() {
    let d = compare::<v1_19_10::Block>("permutation_creative_category", &context());
    // The base's category is replaced by the permutation's (the last one wins): noted at
    // the base's component.
    let told: Vec<String> = d
        .iter()
        .map(|f| format!("{:?} at {}", f.severity, f.location.json_path))
        .collect();
    assert_eq!(codes(&d), ["core/dropped_field"], "{d:#?}");
    assert_eq!(
        told,
        ["Info at minecraft:block/components/minecraft:creative_category"]
    );
}

#[test]
fn the_1_19_20_step_converts_the_display_name_key() {
    let d = compare::<v1_19_20::Block>("1_19_20_display_name_key", &context());
    assert!(d.is_empty(), "{d:#?}");
}

#[test]
fn the_1_19_30_step_converts_the_menu_category() {
    let d = compare::<v1_19_30::Block>("1_19_30_menu_category_rules", &context());
    assert!(d.is_empty(), "{d:#?}");
}

/// The 1.19.30 step's seven cases of a menu category: what is written, the category it
/// gives, `is_hidden_in_commands`, and what the game logs.
#[test]
fn the_1_19_30_step_rewrites_each_menu_category() {
    type Row<'a> = (Option<&'a str>, Option<&'a str>, bool, Option<&'a str>);
    let rows: [Row<'_>; 7] = [
        (None, None, false, None),
        (
            Some(""),
            Some("none"),
            true,
            Some("Block Menu Category should not have an empty value"),
        ),
        (
            Some("bogus"),
            Some("none"),
            true,
            Some("Block Menu Category has an invalid value of bogus"),
        ),
        (Some("all"), Some("none"), true, None),
        (Some("commands"), Some("none"), false, None),
        (Some("none"), Some("none"), true, None),
        (Some("Nature"), Some("Nature"), false, None),
    ];
    for (written, category, hidden, logged) in rows {
        let menu = match written {
            Some(w) => format!(r#"{{"category": "{w}"}}"#),
            None => r#"{"category": 7}"#.to_owned(),
        };
        let text = document(
            "1.19.30",
            &format!(
                r#"{{"description": {{"identifier": "demo:x", "menu_category": {menu}}}, "components": {{}}}}"#
            ),
        );
        let (out, d) = step::<v1_19_30::Block>(&text, &context());
        let out_menu = out
            .as_object()
            .and_then(|o| o.get("minecraft:block"))
            .and_then(|p| p.as_object()?.get("description"))
            .and_then(|p| p.as_object()?.get("menu_category"))
            .and_then(Value::as_object)
            .expect("menu_category");
        let out_category = out_menu
            .get("category")
            .and_then(Value::as_str)
            .map(std::borrow::ToOwned::to_owned);
        if let Some(category) = category {
            assert_eq!(out_category.as_deref(), Some(category), "{written:?}");
        } else {
            assert!(
                out_menu.get("category").is_some_and(|c| !c.is_string()),
                "a non-string is left alone"
            );
        }
        assert_eq!(
            out_menu
                .get("is_hidden_in_commands")
                .and_then(Value::as_bool),
            Some(hidden),
            "{written:?}"
        );
        match logged {
            Some(text) => assert!(
                has(
                    &d,
                    |c| c.kind() == Kind::InvalidValue,
                    Severity::Error,
                    text
                ),
                "{written:?}: {d:#?}"
            ),
            // `commands` and `all` are written `none` with no log of the game's: our note.
            None if matches!(written, Some("commands" | "all")) => {
                assert_eq!(d.len(), 1, "{d:#?}");
                assert!(
                    has(&d, |c| c.kind() == Kind::Deprecated, Severity::Info, ""),
                    "{d:#?}"
                );
            }
            None => assert!(d.is_empty(), "{written:?}: {d:#?}"),
        }
    }
}

#[test]
fn the_1_19_40_step_converts_rotation_and_part_visibility() {
    let d = compare::<v1_19_40::Block>("1_19_40_rotation_part_visibility", &context());
    assert!(
        d.iter().any(|f| f
            .code
            .args_of(&codes::DUPLICATE_COMPONENT_VERSION)
            .is_some_and(
                |args| args[0] == "minecraft:rotation" && args[1] == "minecraft:transformation"
            )),
        "{d:#?}"
    );
    assert!(has(
        &d,
        |c| matches!(c.id(), "block_server/part_visibility_deprecated"),
        Severity::Info,
        "The part_visibility component has been deprecated"
    ));
    assert!(has(
        &d,
        |c| matches!(c.id(), "block_server/part_visibility_unsupported"),
        Severity::Info,
        "The part_visibility component is no longer supported"
    ));
}

#[test]
fn the_1_19_80_step_keeps_only_boolean_bone_visibility() {
    let d = compare::<v1_19_80::Block>("1_19_80_bone_visibility_bools", &context());
    assert_eq!(d.len(), 1, "{d:#?}");
    assert!(has(
        &d,
        |c| matches!(c.id(), "block_server/bone_visibility_boolean"),
        Severity::Error,
        "bone_visibility | lid: Only boolean values are supported for bone visibilities in format versions before 1.20.10."
    ));
}

#[test]
fn the_1_20_10_step_converts_the_unit_cube() {
    let d = compare::<v1_20_10::Block>("1_20_10_unit_cube_sections", &context());
    assert_eq!(d.len(), 1, "{d:#?}");
    assert!(has(
        &d,
        |c| matches!(c.id(), "block_server/unit_cube_and_geometry"),
        Severity::Error,
        "A block cannot have both a unit cube and a geometry component."
    ));
}

#[test]
fn unit_cube_is_not_valid_from_1_20_60() {
    let text = document(
        "1.20.60",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:unit_cube": {}}}"#,
    );
    let block = loads(&text, &context());
    assert!(block.deprecated.unit_cube.is_none(), "no side-car");
    assert!(
        block.diagnostics().iter().any(|f| matches!(
            f.code.id(),
            "block_server/component_not_valid_from"
        ) && f
            .code
            .to_string()
            .contains("minecraft:unit_cube component is not valid from 1.20.60 onward.")),
        "{:#?}",
        block.diagnostics()
    );
}

/// The 1.20.10 step turns `properties` into `states`: the fixture's own `states.demo:lit` is
/// replaced by the property of that name, which lists other values, noted at the state.
#[test]
fn the_1_20_10_step_turns_properties_into_states() {
    let d = compare::<v1_20_10::Block>("property_to_state", &context());
    let told: Vec<String> = d
        .iter()
        .map(|f| format!("{:?} at {}", f.severity, f.location.json_path))
        .collect();
    assert_eq!(codes(&d), ["core/dropped_field"], "{d:#?}");
    assert_eq!(
        told,
        ["Info at minecraft:block/description/states/demo:lit"]
    );
}

/// The same input at 1.20.20: unchanged except `properties`, dropped with `DroppedField`.
#[test]
fn properties_of_a_1_20_20_document_are_dropped() {
    let before = fixture("upgrade/property_to_state.before.json");
    let at_1_20_20 = before.replacen(
        "\"format_version\": \"1.20.10\"",
        "\"format_version\": \"1.20.20\"",
        1,
    );
    let (out, d) = step::<v1_20_10::Block>(&at_1_20_20, &context());
    let text = bedrock_addon_json::to_text(&out).unwrap();
    assert!(
        !text.contains("properties")
            && text.contains("block_property")
            && !text.contains("set_block_state"),
        "{text}"
    );
    assert_eq!(codes(&d), ["core/dropped_field"], "{d:#?}");
}

/// A 1.19.50 document with `properties` and no legacy creator features: converted, then the
/// states gate drops the states, told at the member the file has (`properties`), not at the
/// `states` the 1.20.10 step made of it.
#[test]
fn properties_of_a_1_19_50_document_are_dropped_where_the_file_has_them() {
    let old = document(
        "1.19.50",
        r#"{"description": {"identifier": "demo:x", "properties": {"demo:open": [false, true]}}, "components": {}}"#,
    );
    let block = loads(&old, &context());
    assert!(block.description.states.is_empty());
    assert!(
        block
            .diagnostics()
            .iter()
            .any(|f| matches!(f.code.id(), "core/dropped_field")
                && f.location
                    .json_path
                    .to_string()
                    // Told at the member the file has (`properties`), not at the
                    // `states` the 1.20.10 step made of it.
                    .ends_with("description/properties")),
        "{:#?}",
        block.diagnostics()
    );
}

#[test]
fn the_1_20_60_step_synthesises_redstone_conductivity() {
    let d = compare::<v1_20_60::Block>("1_20_60_redstone_synthesis", &context());
    assert_eq!(
        codes(&d),
        ["core/dropped_field"],
        "item_specific_speeds dropped: {d:#?}"
    );
}

#[test]
fn the_1_20_60_step_leaves_an_opaque_block_without_a_unit_cube_alone() {
    let d = compare::<v1_20_60::Block>("opaque_without_unit_cube", &context());
    assert!(d.is_empty(), "{d:#?}");
}

#[test]
fn the_1_21_30_step_namespaces_the_group() {
    let d = compare::<v1_21_30::Block>("1_21_30_group_namespace", &context());
    // The namespaced group is told as the item's is.
    let told: Vec<String> = d
        .iter()
        .map(|f| format!("{} {:?} {}", f.code.id(), f.severity, f.location.json_path))
        .collect();
    assert_eq!(
        told,
        ["core/deprecated_member Info minecraft:block/description/menu_category/group"]
    );
}

#[test]
fn the_1_21_30_step_leaves_a_numeric_group_alone() {
    compare::<v1_21_30::Block>("numeric_group", &context());
}

#[test]
fn the_1_21_60_step_converts_the_v1_custom_components() {
    let d = compare::<v1_21_60::Block>("1_21_60_custom_components_v1", &context());
    assert!(d.is_empty(), "{d:#?}");
}

#[test]
fn custom_components_is_not_valid_from_1_21_90() {
    let text = document(
        "1.21.90",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:custom_components": ["demo:glow"]}}"#,
    );
    let block = loads(&text, &context());
    assert!(
        !block.components.iter().any(|c| matches!(
            c,
            bedrock_addon_core::document::ComponentRef::Unknown { .. }
                | bedrock_addon_core::document::ComponentRef::Custom(_)
        )),
        "the list is removed"
    );
    assert!(block.diagnostics().iter().any(|f| {
        matches!(f.code.id(), "block_server/component_not_valid_from")
            && f.code
                .to_string()
                .contains("minecraft:custom_components component is not valid from 1.21.90 onward.")
    }));
}

#[test]
fn the_1_21_90_step_converts_liquid_clipping() {
    let d = compare::<v1_21_90::Block>("1_21_90_liquid_clipping", &context());
    assert!(d.is_empty(), "{d:#?}");
}

/// At 1.26.0 the deprecated `unit_cube` is removed (from 1.20.60) before the side-car, and the
/// triggers and `breathability` move into it.
#[test]
fn the_1_26_0_step_moves_the_legacy_components_into_the_side_car() {
    let d = compare::<v1_26_0::Block>("1_26_0_conversion", &allow_listed());
    assert_eq!(count(&d, |c| c.kind() == Kind::Deprecated), 3, "{d:#?}");
    assert!(
        d.iter().any(|f| f.code.to_string()
            == "minecraft:unit_cube component is not valid from 1.20.60 onward.")
    );
}

/// A document below 1.20.60 that reached this step keeps the unit cube in its side-car.
#[test]
fn the_1_26_0_step_keeps_the_unit_cube_of_a_document_below_1_20_60() {
    let before = fixture("upgrade/1_26_0_conversion.before.json");
    let (out, _) = step_from::<v1_26_0::Block>(
        &before,
        &allow_listed(),
        Some(FormatVersion::new(1, 20, 10)),
    );
    let after: Value =
        bedrock_addon_json::from_str_jsonc(&fixture("upgrade/unit_cube_below_1_20_60.after.json"))
            .unwrap();
    assert_eq!(
        bedrock_addon_json::to_text(&out).unwrap(),
        bedrock_addon_json::to_text(&after).unwrap()
    );
}

/// The whole block loads, from its 1.26.0 source.
#[test]
fn the_1_26_0_conversion_document_loads() {
    let block = loads(
        &fixture("upgrade/1_26_0_conversion.before.json"),
        &allow_listed(),
    );
    assert_eq!(block.source_format_version, FormatVersion::new(1, 26, 0));
}

#[test]
fn a_refused_legacy_block_still_tells_of_its_events_and_triggers() {
    // The legacy `breathability` of the same input needs the legacy creator features too, so
    // the block is not loaded; the events and the trigger are still reported.
    let d = rejected(
        &fixture("upgrade/1_26_0_conversion.before.json"),
        &context(),
    );
    assert!(
        d.iter().any(|f| f.code.is(&codes::MISSING_TOGGLES)
            && f.severity == Severity::Error
            && f.location
                .json_path
                .to_string()
                .ends_with("components/minecraft:breathability")),
        "{d:#?}"
    );
    let d = &d;
    assert!(
        d.iter().any(|f| matches!(f.code.id(), "core/dropped_field")
            && f.location.json_path.to_string().ends_with("events")),
        "{d:#?}"
    );
    assert!(
        d.iter()
            .any(|f| matches!(f.code.id(), "core/unrecognized_component")
                && f.location
                    .json_path
                    .to_string()
                    .ends_with("minecraft:on_step_on")),
        "{d:#?}"
    );
}

/// The `obstruction_rule` of the chest obstruction of the base (`None`) or of a permutation.
fn obstruction_rule(
    block: &bedrock_addon_family_block_server::Block,
    permutation: Option<usize>,
) -> Option<bedrock_addon_family_block_server::component::ObstructionRule> {
    use bedrock_addon_family_block_server::component::ChestObstruction;
    let map = match permutation {
        None => &block.components,
        Some(i) => &block.permutations[i].components,
    };
    map.get::<ChestObstruction>()
        .and_then(|c| c.obstruction_rule)
}

/// The 1.26.0 step gives a chest obstruction its rule, in the base and in a permutation.
#[test]
fn the_1_26_0_step_gives_a_chest_obstruction_its_rule() {
    use bedrock_addon_family_block_server::component::ObstructionRule;
    let text = fixture("upgrade/chest_obstruction.before.json");
    let rule = obstruction_rule;
    let block = loads(&text, &allow_listed());
    assert_eq!(rule(&block, None), Some(ObstructionRule::Always));
    assert_eq!(rule(&block, Some(0)), Some(ObstructionRule::Never));
}

/// From 1.26.10 the step inserts nothing.
#[test]
fn chest_obstruction_is_not_inserted_from_1_26_10() {
    let text = fixture("upgrade/chest_obstruction.before.json");
    let rule = obstruction_rule;
    let later = text.replacen(
        "\"format_version\": \"1.26.0\"",
        "\"format_version\": \"1.26.10\"",
        1,
    );
    let block = loads(&later, &allow_listed());
    assert_eq!(rule(&block, None), None, "nothing inserted at 1.26.10");
}

/// After the 1.19.40 fixer keeps the author's case, the 1.26.20 parse reads the category
/// case-insensitively.
#[test]
fn a_kept_category_in_another_case_loads() {
    let text = document(
        "1.19.30",
        r#"{"description": {"identifier": "demo:x", "menu_category": {"category": "Nature"}}, "components": {}}"#,
    );
    let block = loads(&text, &context());
    assert_eq!(
        block
            .description
            .menu_category
            .as_ref()
            .and_then(|m| m.category),
        Some(bedrock_addon_shared_shapes::CreativeCategory::Nature)
    );
}

/// `block_light_emission {}` does not read its `emission` as 0: the game's 1.19.10
/// upgrade removes the component if `emission` is missing, before the unwrap: the component goes, in the base and in a permutation, each with the
/// game's level-3 line, a kept error.
#[test]
fn an_emission_object_without_emission_is_discarded_with_the_game_line() {
    let text = document(
        "1.18.0",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:block_light_emission": {}},
            "permutations": [{"condition": "1", "components": {"minecraft:block_light_emission": {}}}]}"#,
    );
    let (out, d) = step::<v1_18_0::Block>(&text, &context());
    let text = bedrock_addon_json::to_text(&out).unwrap();
    assert!(!text.contains("light_emission"), "{text}");
    let told: Vec<&bedrock_addon_core::diagnostic::Diagnostic> = d
        .iter()
        .filter(|f| {
            f.kept
                && f.code.to_string()
                    == "Component minecraft:block_light_emission is missing required field emission, component will be discarded"
        })
        .collect();
    assert_eq!(told.len(), 2, "{d:#?}");
    assert_eq!(d.len(), 2, "{d:#?}");
}

/// A `ticking` without `range` names `range` in vanilla's text.
#[test]
fn a_ticking_without_range_names_range() {
    let text = document(
        "1.18.0",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:ticking": {"on_tick": {"event": "e"}}}}"#,
    );
    let (_, d) = step::<v1_18_0::Block>(&text, &context());
    assert!(d.iter().any(|f| matches!(f.code.id(), "block_server/component_missing_field")
        && f.code.to_string()
            == "Component minecraft:ticking is missing required field range, component will be discarded"));
}

/// The game's missing-field removal looks only at a component that is an
/// object and only for the member's presence:
/// a `ticking` that is no object, a `range` that is no array and a `flammable` odds member
/// written `null` are not discarded with the missing-field line.
#[test]
fn only_an_object_without_the_member_is_discarded_with_the_missing_field_line() {
    for components in [
        r#""minecraft:ticking": 7"#,
        r#""minecraft:ticking": {"on_tick": {"event": "e"}, "range": 3}"#,
        r#""minecraft:flammable": {"flame_odds": null, "burn_odds": 3}"#,
    ] {
        let text = document(
            "1.18.0",
            &format!(
                r#"{{"description": {{"identifier": "demo:x"}}, "components": {{{components}}}, "events": {{"e": {{}}}}}}"#
            ),
        );
        let (out, d) = step::<v1_18_0::Block>(&text, &context());
        assert!(
            !d.iter()
                .any(|f| f.code.to_string().contains("is missing required field")),
            "{components}: {d:#?}"
        );
        let text = bedrock_addon_json::to_text(&out).unwrap();
        assert!(
            text.contains("queued_ticking") || text.contains("flammable"),
            "{components}: {text}"
        );
    }
}

/// The `null` odds the typed read takes as the default: told at the member (ours).
#[test]
fn a_null_flammable_odds_is_told_at_the_member() {
    let text = document(
        "1.18.0",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:flammable": {"flame_odds": null, "burn_odds": 3}}}"#,
    );
    let (_, d) = step::<v1_18_0::Block>(&text, &context());
    assert!(
        d.iter().any(|f| matches!(f.code.id(), "core/invalid_type")
            && f.severity == Severity::Info
            && f.location.json_path.to_string()
                == "minecraft:block/components/minecraft:flammable/flame_odds"),
        "{d:#?}"
    );
}

/// The value at a `/`-separated path.
fn value_at<'v>(value: &'v Value, path: &str) -> Option<&'v Value> {
    let mut value = value;
    for step in path.split('/') {
        value = match step.parse::<usize>() {
            Ok(index) if value.is_array() => value.as_array()?.get(index)?,
            _ => value.as_object()?.get(step)?,
        };
    }
    Some(value)
}

/// The number at `path`.
fn number(value: &Value, path: &str) -> Option<f64> {
    value_at(value, path)?.as_f64()
}

#[test]
fn light_emission_scales_to_fifteen_and_clamps() {
    let out = step_output::<v1_18_0::Block>(
        &json(
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:block_light_emission": {"emission": 0.5}},
                "permutations": [{"condition": "1", "components": {"minecraft:block_light_emission": 2.0}}]}"#,
        ),
        Run::default(),
        &Checks::default(),
    )
    .expect("the step runs");
    let p = value_at(&out.payload, "minecraft:block").unwrap_or(&out.payload);
    assert_eq!(number(p, "components/minecraft:light_emission"), Some(7.0));
    assert_eq!(
        number(p, "permutations/0/components/minecraft:light_emission"),
        Some(15.0),
        "2.0 → 30 → 15"
    );
    assert!(
        out.diagnostics
            .iter()
            .any(|d| d.code.id() == "core/clamped_value"),
        "the clamp is reported"
    );
}

#[test]
fn ticking_becomes_queued_ticking_in_ticks() {
    let out = step_output::<v1_18_0::Block>(
        &json(
            r#"{"description": {"identifier": "demo:x"}, "components": {
                "minecraft:ticking": {"on_tick": {"event": "e"}, "range": [2.5, 1.0], "looping": true}},
                "permutations": [{"condition": "1", "components": {"minecraft:ticking": {"range": [1, 2]}}}]}"#,
        ),
        Run::default(),
        &Checks::default(),
    )
    .expect("the step runs");
    let p = value_at(&out.payload, "minecraft:block").unwrap_or(&out.payload);
    let range: Vec<f64> = value_at(p, "components/minecraft:queued_ticking/interval_range")
        .and_then(Value::as_array)
        .expect("queued_ticking.interval_range")
        .iter()
        .filter_map(bedrock_addon_json::Value::as_f64)
        .collect();
    assert_eq!(range, [20.0, 50.0], "[2.5, 1.0] → [20, 50]");
    assert!(
        value_at(p, "components/minecraft:queued_ticking/looping").is_some(),
        "looping kept"
    );
    assert!(
        value_at(p, "permutations/0/components/minecraft:queued_ticking").is_none(),
        "a ticking without on_tick is dropped"
    );
}

/// A 1.16.100 block using every legacy shape the chain converts.
const FULL_CHAIN: &str = r##"{
  "format_version": "1.16.100",
  "minecraft:block": {
    "description": {
      "identifier": "demo:everything",
      "properties": { "demo:open": [false, true] }
    },
    "components": {
      "minecraft:entity_collision": { "origin": [-8, 0, -8], "size": [16, 8, 16] },
      "minecraft:pick_collision": { "origin": [-8, 0, -8], "size": [16, 8, 16], "enabled": true },
      "minecraft:block_light_absorption": 3,
      "minecraft:block_light_emission": 0.5,
      "minecraft:destroy_time": 2,
      "minecraft:explosion_resistance": { "resistance": 6 },
      "minecraft:friction": 0.6,
      "minecraft:flammable": { "flame_odds": 5, "burn_odds": 20 },
      "minecraft:display_name": "everything",
      "minecraft:geometry": "geometry.everything",
      "minecraft:material_instances": { "*": { "texture": "everything", "render_method": "alpha_test" } },
      "minecraft:loot": { "loot_table": "loot_tables/everything.json" },
      "minecraft:map_color": "#123456",
      "minecraft:creative_category": { "category": "construction", "group": "itemGroup.name.stone" },
      "minecraft:rotation": [0, 90, 0],
      "minecraft:ticking": { "on_tick": { "event": "demo:tick" }, "range": [1, 2], "looping": true },
      "tag:stone": {}
    },
    "permutations": [
      {
        "condition": "q.block_property('demo:open') == 1",
        "components": { "minecraft:block_light_emission": 1.0, "minecraft:friction": 0.1 }
      }
    ],
    "events": {
      "demo:tick": { "set_block_property": { "demo:open": "!q.block_property('demo:open')" } }
    }
  }
}"##;

#[test]
fn a_1_16_100_document_of_every_legacy_shape_upgrades_to_the_snapshot() {
    let block = loads(FULL_CHAIN, &allow_listed());
    assert!(block.version().upgraded);
    let written = bedrock_addon_core::document::Content::to_json(block.value()).unwrap();
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(fixture_dir("full_chain_1_16_100.snapshot.json"), &written).unwrap();
    }
    let expected = fixture("full_chain_1_16_100.snapshot.json");
    assert_eq!(
        written.trim(),
        expected.trim(),
        "the upgraded block differs from the snapshot"
    );
}

#[test]
fn a_1_16_0_document_upgrades_to_the_components_it_stands_for() {
    let block = loads(
        &fixture("upgrade/1_16_0_description_flags.before.json"),
        &context(),
    );
    let c = &block.components;
    assert!(
        matches!(c.get::<DestructibleByMining>(), Some(DestructibleByMining::Params(p)) if p.base_time_to_destroy.total_cmp(&4.0).is_eq())
    );
    assert!((c.get::<Friction>().unwrap().0 - 0.4).abs() < 1e-6);
    assert_eq!(c.get::<LightEmission>(), Some(&LightEmission(15)));
    assert_eq!(
        c.get::<Loot>().map(|l| l.0.as_str()),
        Some("loot_tables/chests/simple_dungeon.json")
    );
    assert!(matches!(c.get::<MapColor>(), Some(MapColor::Hex(h)) if h == "#00ff00"));
    assert!(
        matches!(c.get::<Flammable>(), Some(Flammable::Params(f)) if f.catch_chance_modifier() == 50 && f.destroy_chance_modifier() == 0)
    );
    assert!(c.get::<RedstoneConductivity>().is_some_and(
        bedrock_addon_family_block_server::component::RedstoneConductivity::redstone_conductor
    ));
    assert!(c.get::<ChestObstruction>().is_some());
    let synthesized = c
        .iter()
        .filter(|e| {
            matches!(
                e,
                bedrock_addon_core::document::ComponentRef::Typed {
                    synthesized: true,
                    ..
                }
            )
        })
        .count();
    assert_eq!(
        synthesized, 2,
        "redstone_conductivity and chest_obstruction are synthesised"
    );
}

/// The game's `BlockWithLegacyOriginSizeObject` load test: the 1.26.20 box `(0,0,0)+(8,12,8)` loads as an array of one
/// box with `min` (0, 0, 8) and `max` (8, 12, 16).
#[test]
fn a_1_26_20_box_is_upgraded_to_an_array_of_min_and_max() {
    let block = loads(&game_test_document("loader-8"), &base_game());
    assert_eq!(
        collision(&block),
        CollisionBox::Boxes(vec![min_max([0.0, 0.0, 8.0], [8.0, 12.0, 16.0])])
    );
    assert!(block.version().upgraded);
}

/// Every `vanilla_1.26.50` block runs the 1.26.60 → 1.26.70 step, which turns its boxes into
/// `min`/`max`: `shelf_mushroom_block` in the base and in its permutations.
#[test]
fn the_vanilla_1_26_50_blocks_are_upgraded_by_the_1_26_70_step() {
    let shelf = loads(
        &fixture("vanilla_1_26_50/shelf_mushroom_block.json"),
        &base_game(),
    );
    assert_eq!(
        collision(&shelf),
        CollisionBox::Boxes(vec![min_max([3.0, 4.0, 9.0], [13.0, 11.0, 16.0])])
    );
    let boxed: Vec<_> = shelf
        .permutations
        .iter()
        .filter_map(|p| p.components.get::<CollisionBox>())
        .collect();
    assert_eq!(boxed.len(), 4, "the four permutation boxes");
    for b in boxed {
        assert_eq!(
            b,
            &CollisionBox::Boxes(vec![min_max([1.0, 4.0, 6.0], [15.0, 11.0, 16.0])])
        );
    }
}

/// The 1.26.70 step renames `seconds_to_destroy` to `base_time_to_destroy`, copying the value,
/// and turns the `origin`/`size` boxes into `min`/`max`, in the base and in a permutation.
#[test]
fn a_1_26_60_block_upgrades_to_1_26_70() {
    let block = loads(
        &document(
            "1.26.60",
            r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:destructible_by_mining": {"seconds_to_destroy": 2.0}, "minecraft:collision_box": [{"origin": [-8, 0, -8], "size": [16, 16, 16]}]}, "permutations": [{"condition": "1", "components": {"minecraft:destructible_by_mining": {"seconds_to_destroy": 3.5, "item_specific_speeds": [{"item": "minecraft:stick", "destroy_speed": 1}]}}}]}"#,
        ),
        &context(),
    );
    assert!(
        warnings(block.diagnostics()).is_empty(),
        "{:#?}",
        block.diagnostics()
    );
    assert!(block.version().upgraded);
    let newest = sorted(&newest_shape(&block));
    assert!(
        newest.contains(r#""minecraft:destructible_by_mining":{"base_time_to_destroy":2"#)
            && newest.contains(r#""base_time_to_destroy":3.5"#)
            && !newest.contains("seconds_to_destroy"),
        "{newest}"
    );
    assert_eq!(
        collision(&block),
        CollisionBox::Boxes(vec![min_max([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])])
    );
}

/// `red_shrub`'s `false` passes through the 1.26.70 step.
#[test]
fn a_collision_box_of_false_passes_through_the_1_26_70_step() {
    let shrub = loads(
        &fixture("vanilla_1_26_50/red_shrub.block.json"),
        &base_game(),
    );
    assert_eq!(collision(&shrub), CollisionBox::Enabled(false));
}

/// The loader's legacy ↔ modern pairs: the legacy file and its modern twin give the same block, but
/// for the source version and what the legacy steps synthesise.
#[test]
fn the_game_s_legacy_blocks_upgrade_to_their_modern_twins() {
    use bedrock_addon_core::document::ComponentRef;
    // The legacy files use components released after their version: the game's test world has
    // the experiments on (a base-game pack with Upcoming Creator Features here).
    let mut world = ucf();
    world.is_base_game_pack = true;
    let same = |legacy: &str, modern: &str| {
        let a = loads(&game_test_document(legacy), &world);
        let b = loads(&game_test_document(modern), &world);
        assert_eq!(a.description, b.description, "{legacy}");
        assert_eq!(a.permutations.len(), b.permutations.len(), "{legacy}");
        let authored = |map: &bedrock_addon_core::document::ComponentMap<
            bedrock_addon_family_block_server::component::BlockComponent,
        >|
         -> Vec<String> {
            map.iter()
                .filter(|e| {
                    !matches!(
                        e,
                        ComponentRef::Typed {
                            synthesized: true,
                            ..
                        }
                    )
                })
                .map(|e| format!("{e:?}"))
                .collect()
        };
        assert_eq!(authored(&a.components), authored(&b.components), "{legacy}");
        for (pa, pb) in a.permutations.iter().zip(&b.permutations) {
            assert_eq!(
                authored(&pa.components),
                authored(&pb.components),
                "{legacy}"
            );
        }
    };
    same("loader-1", "loader-2");
    same("loader-3", "loader-4");
    same("loader-5", "loader-6");
}

/// `loader-7`, an allow-listed pack's deprecated syntax, keeps its two events and its legacy
/// components.
#[test]
fn the_game_s_deprecated_block_syntax_keeps_its_events_and_legacy_components() {
    let mut world = ucf();
    world.is_base_game_pack = true;
    let mut cx = world.clone();
    cx.pack_uuid = uuid::Uuid::from_u128(0xb4a0_f58d_fccb_4198_86f5_b44a_4fb1_62cd);
    let legacy = loads(&game_test_document("loader-7"), &cx);
    assert_eq!(legacy.deprecated_event_handlers.len(), 2, "two events");
    assert!(legacy.deprecated.queued_ticking.is_some());
    assert!(legacy.deprecated.random_ticking.is_some());
    assert!(legacy.deprecated.breathability.is_some());
}

#[test]
fn parse_as_written_keeps_the_old_struct_and_upgrade_gives_the_parse_result() {
    let text = fixture("upgrade/1_16_0_description_flags.before.json");
    let path = PackPath::from_static("blocks/demo/x.json");
    let cx = context();
    let written = Block::parse_as_written(&path, text.as_bytes(), &cx).expect("parses");
    assert!(matches!(written.value(), BlockHistory::V1_16_0(_)));
    assert_eq!(written.parsed_version(), FormatVersion::new(1, 16, 0));
    // Written in its own version, unchanged.
    let own: bedrock_addon_json::Value =
        bedrock_addon_json::from_str_jsonc(&written.to_json().unwrap()).unwrap();
    let input: bedrock_addon_json::Value = bedrock_addon_json::from_str_jsonc(&text).unwrap();
    assert_eq!(own, input);
    let upgraded = history::upgrade(written, &cx).expect("upgrades");
    let parsed = <Block as Content>::parse(&path, text.as_bytes(), &cx).expect("loads");
    assert_eq!(upgraded.value(), parsed.value());
}

/// The game inverts a legacy friction as `1 - n` without a clamp; we clamp the result to the
/// range of the newest format.
#[test]
fn friction_is_clamped_after_its_inversion() {
    let block = loads(
        &document(
            "1.19.10",
            r#"{"description": {"identifier": "demo:x"}, "components": {},
                "permutations": [{"condition": "1", "components": {"minecraft:friction": 0.01}}]}"#,
        ),
        &context(),
    );
    assert_eq!(
        block.permutations[0].components.get::<Friction>(),
        Some(&Friction(0.9))
    );
}

/// The game scales a legacy light emission without a clamp; we clamp it to 15.
#[test]
fn a_block_light_emission_above_1_is_clamped_to_15() {
    let block = loads(
        &document(
            "1.18.0",
            r#"{"description": {"identifier": "demo:x"}, "components": {},
                "permutations": [{"condition": "1", "components": {"minecraft:block_light_emission": 3.0}}]}"#,
        ),
        &context(),
    );
    assert_eq!(
        block.permutations[0].components.get::<LightEmission>(),
        Some(&LightEmission(15))
    );
}

#[test]
fn upgrade_keeps_the_unknown_members_a_parse_keeps() {
    // A 1.16.0 document: the upgrade rebuilds the payload, so its members are moved.
    let text = r#"{"format_version": "1.16.0", "minecraft:block": {
        "description": {"identifier": "design:x", "zz_description": 1},
        "components": {
            "minecraft:destroy_time": 4.0,
            "minecraft:flammable": {"flame_odds": 50, "burn_odds": 0, "zz_flammable": 2}
        },
        "zz_payload": 3
    }}"#;
    let path = PackPath::from_static("blocks/demo/x.json");
    let cx = context();
    let parsed = <Block as Content>::parse(&path, text.as_bytes(), &cx).expect("loads");
    assert!(!parsed.unknown().is_empty(), "the parse keeps a member");
    let written = Block::parse_as_written(&path, text.as_bytes(), &cx).expect("parses");
    let upgraded = history::upgrade(written, &cx).expect("upgrades");
    assert_eq!(upgraded.value(), parsed.value());
    assert_eq!(upgraded.unknown(), parsed.unknown());
}

/// `parse_as_written` keeps a 1.26.20 block in the 1.26.20 struct, written as one object
/// with `origin` and `size`.
#[test]
fn parse_as_written_keeps_a_1_26_20_box_by_origin_and_size() {
    use bedrock_addon_core::document::JsonDocument;
    let text = game_test_document("loader-8");
    let written = bedrock_addon_family_block_server::Block::parse_as_written(
        &bedrock_addon_core::pack_identity::PackPath::from_static("blocks/x.json"),
        text.as_bytes(),
        &base_game(),
    )
    .expect("parses");
    assert!(matches!(
        written.value(),
        bedrock_addon_family_block_server::history::BlockHistory::V1_26_20(_)
    ));
    // As written: the one object, with `origin` and `size`.
    let again = written.to_json().expect("its own shape");
    assert!(
        again.contains(r#""origin""#) && !again.contains(r#""min""#),
        "{again}"
    );
}

/// An allow-listed legacy block's `unit_cube` is no rejected key: it is kept beside the
/// components.
#[test]
fn a_legacy_unit_cube_of_an_allow_listed_pack_is_kept() {
    let legacy = document(
        "1.20.10",
        r#"{"description": {"identifier": "demo:x"}, "components": {"minecraft:unit_cube": {}, "minecraft:material_instances": {"*": {"texture": "x"}}}}"#,
    );
    let block = loads(&legacy, &allow_listed());
    assert!(
        !block
            .diagnostics()
            .iter()
            .any(|f| f.code.to_string().ends_with("is not allowed")),
        "{:#?}",
        block.diagnostics()
    );
    assert_eq!(block.deprecated.unit_cube, Some(true));
}
