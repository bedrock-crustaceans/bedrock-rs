//! World generation: feature rules, features, biomes and dimensions.

use bedrock_addon::families::feature_rules::PlacementPass;
use bedrock_addon::id::{DimensionId, Id};

use super::common::{
    behavior, behavior_copies, effective, errors_at, from_pack, refused, rejected_packs, source,
};

// ---- feature rules ------------------------------------------------------------------------
// A parse failure skips the file; the pack and the other files continue. The insert is
// first-wins. A skipped file inserts nothing, so fallback follows.
// Present behaviour: fallback. A rejected rule never names its identifier to the registry.

/// A valid `demo:r` in the surface pass.
const FEATURE_RULE: &str = r#"{"format_version": "1.13.0", "minecraft:feature_rules": {"description": {"identifier": "demo:r", "places_feature": "demo:f"}, "conditions": {"placement_pass": "surface_pass"}}}"#;
/// `demo:r` refused after its identifier is read: the required `places_feature` is missing.
const FEATURE_RULE_REFUSED: &str = r#"{"format_version": "1.13.0", "minecraft:feature_rules": {"description": {"identifier": "demo:r"}, "conditions": {"placement_pass": "surface_pass"}}}"#;

#[test]
fn feature_rules_two_packs_a_refused_top_rule_leaves_the_lower_rule_effective() {
    let stack = behavior(&[
        ("feature_rules/x.json", FEATURE_RULE_REFUSED),
        ("feature_rules/l.json", FEATURE_RULE),
    ]);
    let rules = stack.feature_rules();
    assert_eq!(
        source(rules.get(PlacementPass::Surface, &Id::parse("demo:r"))),
        Some(from_pack(1, "feature_rules/l.json"))
    );
    assert_eq!(
        refused(rules.rejected()),
        [(Some(0), "feature_rules/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(rules.diagnostics(), "top", "feature_rules/x.json"),
        ["core/missing_required_field"]
    );
}

#[test]
fn feature_rules_three_packs_a_refused_top_rule_leaves_the_middle_rule_effective() {
    let stack = behavior(&[
        ("feature_rules/x.json", FEATURE_RULE_REFUSED),
        ("feature_rules/m.json", FEATURE_RULE),
        ("feature_rules/l.json", FEATURE_RULE),
    ]);
    let rules = stack.feature_rules();
    assert_eq!(
        source(rules.get(PlacementPass::Surface, &Id::parse("demo:r"))),
        Some(from_pack(1, "feature_rules/m.json"))
    );
    assert_eq!(
        refused(rules.rejected()),
        [(Some(0), "feature_rules/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(rules.diagnostics(), "top", "feature_rules/x.json"),
        ["core/missing_required_field"]
    );
}

// ---- features, a schema failure -----------------------------------------------------------
// If the identifier is already present, the file is dropped silently, so the first
// (highest-priority) pack wins per identifier. A failure leaves the feature not registered;
// references to it then log "No definition found for feature '%s'". The identifier enters the
// map before the schema is checked.
// Present behaviour: taken (`ClaimBeforeValidate`): the failed top definition keeps its
// identifier and no lower definition is effective.

/// A valid `demo:vein`.
const FEATURE: &str = r#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "demo:vein"}, "count": 2}}"#;
/// `demo:vein` refused after its identifier is read: `count` is below its range.
const FEATURE_REFUSED: &str = r#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "demo:vein"}, "count": 0}}"#;
/// A file that is not JSON: its identifier is never read.
const FEATURE_UNPARSABLE: &str = r#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "demo:vein"}, "count": "#;

#[test]
fn features_two_packs_a_schema_refused_top_feature_keeps_its_identifier_taken() {
    let stack = behavior(&[
        ("features/x.json", FEATURE_REFUSED),
        ("features/l.json", FEATURE),
    ]);
    let features = stack.features();
    assert_eq!(source(features.get(&Id::parse("demo:vein"))), None);
    assert_eq!(
        refused(features.rejected()),
        [(Some(0), "features/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(features.diagnostics(), "top", "features/x.json"),
        ["core/outside_range"]
    );
}

#[test]
fn features_three_packs_a_schema_refused_top_feature_keeps_its_identifier_taken_from_both_lower_packs()
 {
    let stack = behavior(&[
        ("features/x.json", FEATURE_REFUSED),
        ("features/m.json", FEATURE),
        ("features/l.json", FEATURE),
    ]);
    let features = stack.features();
    assert_eq!(source(features.get(&Id::parse("demo:vein"))), None);
    assert_eq!(
        refused(features.rejected()),
        [(Some(0), "features/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(features.diagnostics(), "top", "features/x.json"),
        ["core/outside_range"]
    );
}

// ---- features, unparsable JSON ------------------------------------------------------------
// Invalid JSON logs "[Feature Registry] Passed in contents could not be evaluated as valid JSON
// in the following file: {}" and skips the file, before its identifier is looked up.
// Present behaviour: fallback. Unlike a schema failure, a file that is not JSON claims nothing.

#[test]
fn features_two_packs_an_unparsable_top_feature_leaves_the_lower_feature_effective() {
    let stack = behavior(&[
        ("features/x.json", FEATURE_UNPARSABLE),
        ("features/l.json", FEATURE),
    ]);
    let features = stack.features();
    assert_eq!(
        source(features.get(&Id::parse("demo:vein"))),
        Some(from_pack(1, "features/l.json"))
    );
    assert_eq!(
        refused(features.rejected()),
        [(Some(0), "features/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(features.diagnostics(), "top", "features/x.json"),
        ["feature/invalid_json"]
    );
}

#[test]
fn features_three_packs_an_unparsable_top_feature_leaves_the_middle_feature_effective() {
    let stack = behavior(&[
        ("features/x.json", FEATURE_UNPARSABLE),
        ("features/m.json", FEATURE),
        ("features/l.json", FEATURE),
    ]);
    let features = stack.features();
    assert_eq!(
        source(features.get(&Id::parse("demo:vein"))),
        Some(from_pack(1, "features/m.json"))
    );
    assert_eq!(
        refused(features.rejected()),
        [(Some(0), "features/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(features.diagnostics(), "top", "features/x.json"),
        ["feature/invalid_json"]
    );
}

// ---- biomes -------------------------------------------------------------------------------
// A file that fails anywhere (world gate, parse, upgrade, glue validation) is skipped and nothing
// else is affected; the first document with an identifier wins, a later one is discarded.
// Present behaviour: fallback. The highest valid definition is effective; in the three-pack
// form the low one is the discarded duplicate.

/// A valid `test:biome`.
const BIOME: &str = r#"{"format_version": "1.26.30", "minecraft:biome": {"description": {"identifier": "test:biome"}, "components": {"minecraft:climate": {"temperature": 1.0}}}}"#;
/// `test:biome` refused after its identifier is read: `components` is not an object.
const BIOME_REFUSED: &str = r#"{"format_version": "1.26.30", "minecraft:biome": {"description": {"identifier": "test:biome"}, "components": []}}"#;

#[test]
fn biomes_two_packs_a_refused_top_biome_leaves_the_lower_biome_effective() {
    let stack = behavior(&[("biomes/x.json", BIOME_REFUSED), ("biomes/l.json", BIOME)]);
    let biomes = stack.biomes_server();
    assert_eq!(
        source(biomes.get(&Id::parse("test:biome"))),
        Some(from_pack(1, "biomes/l.json"))
    );
    assert_eq!(
        refused(biomes.rejected()),
        [(Some(0), "biomes/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(biomes.diagnostics(), "top", "biomes/x.json"),
        ["core/invalid_type"]
    );
}

#[test]
fn biomes_three_packs_a_refused_top_biome_leaves_the_middle_biome_effective() {
    let stack = behavior(&[
        ("biomes/x.json", BIOME_REFUSED),
        ("biomes/m.json", BIOME),
        ("biomes/l.json", BIOME),
    ]);
    let biomes = stack.biomes_server();
    assert_eq!(
        source(biomes.get(&Id::parse("test:biome"))),
        Some(from_pack(1, "biomes/m.json"))
    );
    assert_eq!(
        refused(biomes.rejected()),
        [(Some(0), "biomes/x.json".to_owned())]
    );
    assert_eq!(
        errors_at(biomes.diagnostics(), "top", "biomes/x.json"),
        ["core/invalid_type"]
    );
}

// ---- dimensions -----------------------------------------------------------------------------
//
// The file is skipped on a parse error (missing required member, ...) or an `Error` from the
// validator. Nothing is inserted, and the other files and packs continue. An insert happens only
// when the key is absent, so the lowest-priority pack's file wins.
// Present behaviour: fallback. The winner's place is the lowest pack; its refused file claims
// nothing and the lowest valid definition above it is effective.

const DIMENSION_PATH: &str = "dimensions/overworld.json";
const DIMENSION: &str = r#"{"format_version": "1.21.60", "minecraft:dimension": {"description": {"identifier": "minecraft:overworld"}, "components": {"minecraft:dimension_bounds": {"min": -64, "max": 320}, "minecraft:generation": {"generator_type": "void"}}}}"#;
/// No component: the document names the overworld and is refused.
const DIMENSION_REFUSED: &str = r#"{"format_version": "1.21.60", "minecraft:dimension": {"description": {"identifier": "minecraft:overworld"}, "components": {}}}"#;

fn overworld() -> DimensionId {
    DimensionId::new("minecraft:overworld").unwrap()
}

#[test]
fn dimension_two_packs_a_refused_lowest_file_leaves_the_higher_dimension_effective() {
    let stack = behavior_copies(DIMENSION_PATH, &[DIMENSION, DIMENSION_REFUSED]);
    let dimensions = stack.dimensions();
    assert_eq!(effective(dimensions, &overworld()), Some("top"));
    assert_eq!(rejected_packs(dimensions.rejected()), ["low"]);
    assert_eq!(
        errors_at(dimensions.diagnostics(), "low", DIMENSION_PATH),
        ["core/missing_required_field"]
    );
}

#[test]
fn dimension_three_packs_a_refused_lowest_file_leaves_the_middle_dimension_effective() {
    let stack = behavior_copies(DIMENSION_PATH, &[DIMENSION, DIMENSION, DIMENSION_REFUSED]);
    let dimensions = stack.dimensions();
    assert_eq!(effective(dimensions, &overworld()), Some("middle"));
    assert_eq!(rejected_packs(dimensions.rejected()), ["low"]);
    assert_eq!(
        errors_at(dimensions.diagnostics(), "low", DIMENSION_PATH),
        ["core/missing_required_field"]
    );
}
