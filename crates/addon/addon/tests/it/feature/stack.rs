//! `bp.features()`: the walk of `features/` top-down, the app's `definitions/features` after the
//! packs, the first definition claiming its identifier.

use bedrock_addon::diagnostic::{Kind, Severity, codes};
use bedrock_addon::families::feature::Feature;
use bedrock_addon::id::FeatureId;
use bedrock_addon::load::{AppData, LoadOptions};
use bedrock_addon::pack::{Behavior, PackStack};
use bedrock_addon::storage::PackPath;

use super::pack_common::bp;

const HIGH: &[u8] = br#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "demo:vein"}, "count": 16}}"#;
const LOW: &[u8] = br#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "demo:vein"}, "count": 4}}"#;
const BROKEN: &[u8] = br#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "demo:claimed"}, "count": 0}}"#;
const VALID: &[u8] = br#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "demo:claimed"}, "count": 2}}"#;

fn id(text: &str) -> FeatureId {
    FeatureId::new(text).unwrap()
}

/// The count of an ore feature.
fn count(feature: &Feature) -> i32 {
    match feature {
        Feature::Ore(ore) => ore.count.0,
        other => panic!("not an ore: {other:?}"),
    }
}

/// A stack of a top pack defining `demo:vein` with count 16 in `features/vein.json` and a
/// bottom pack defining it with count 4 in `features/sub/vein.json`.
fn two_packs_defining_one_vein() -> PackStack<Behavior> {
    let top = bp(1).file("features/vein.json", HIGH).open();
    let bottom = bp(2).file("features/sub/vein.json", LOW).open();
    PackStack::<Behavior>::of([top, bottom], LoadOptions::default()).unwrap()
}

#[test]
fn the_top_pack_s_definition_wins() {
    let stack = two_packs_defining_one_vein();
    assert_eq!(count(stack.features().get(&id("demo:vein")).unwrap()), 16);
}

/// The game is silent; ours is an information at the lower pack's file.
#[test]
fn the_lower_pack_s_definition_is_one_duplicate_information_at_its_file() {
    let stack = two_packs_defining_one_vein();
    let duplicates: Vec<_> = stack
        .features()
        .diagnostics()
        .filter(|f| f.is(&codes::DUPLICATE_IDENTIFIER) && f.severity == Severity::Info)
        .collect();
    assert_eq!(duplicates.len(), 1);
    assert_eq!(
        duplicates[0].location.path.as_ref().unwrap().as_str(),
        "features/sub/vein.json"
    );
}

/// One pack defining `demo:vein` in `features/a.json` (count 16) and again in `features/b.json`.
fn one_pack_defining_one_vein_twice() -> PackStack<Behavior> {
    let pack = bp(1)
        .file("features/a.json", HIGH)
        .file("features/b.json", LOW)
        .open();
    PackStack::<Behavior>::of([pack], LoadOptions::default()).unwrap()
}

/// The first in walk order (bytewise path order within a pack) is kept.
#[test]
fn within_one_pack_the_first_definition_in_walk_order_wins() {
    let stack = one_pack_defining_one_vein_twice();
    assert_eq!(count(stack.features().get(&id("demo:vein")).unwrap()), 16);
}

/// The game's level-3 line, and the second document is dropped: a refusal, an error that is
/// not kept.
#[test]
fn a_second_definition_in_one_pack_is_refused_with_the_game_s_text() {
    let stack = one_pack_defining_one_vein_twice();
    let features = stack.features();
    assert!(
        features.diagnostics().any(|f| f.rejects()
            && f.code.to_string() == "Feature with identifier 'demo:vein' already exists"),
        "{:#?}",
        features.diagnostics().collect::<Vec<_>>()
    );
}

#[test]
fn a_failed_top_definition_still_claims_its_identifier() {
    let top = bp(1).file("features/claimed.json", BROKEN).open();
    let bottom = bp(2).file("features/claimed.json", VALID).open();
    let stack = PackStack::<Behavior>::of([top, bottom], LoadOptions::default()).unwrap();
    let features = stack.features();
    assert!(features.get(&id("demo:claimed")).is_none());
    assert_eq!(features.rejected().len(), 1);
}

/// A stack of one pack defining `demo:vein` (count 16) over the app's definitions of
/// `demo:vein` (count 4), `minecraft:own` and `demo:custom`.
fn a_pack_over_the_app_s_definitions() -> PackStack<Behavior> {
    let app = AppData::from_files([
        (
            PackPath::from_static("definitions/features/vein.json"),
            LOW.to_vec(),
        ),
        (
            PackPath::from_static("definitions/features/own.json"),
            br#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "minecraft:own"}, "count": 3}}"#.to_vec(),
        ),
        (
            PackPath::from_static("definitions/features/custom.json"),
            br#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "demo:custom"}, "count": 3}}"#.to_vec(),
        ),
    ]);
    let options = LoadOptions {
        app_data: Some(app),
        ..LoadOptions::default()
    };
    let pack = bp(1).file("features/vein.json", HIGH).open();
    PackStack::<Behavior>::of([pack], options).unwrap()
}

#[test]
fn a_pack_s_definition_wins_over_the_app_s() {
    let stack = a_pack_over_the_app_s_definitions();
    assert_eq!(count(stack.features().get(&id("demo:vein")).unwrap()), 16);
}

#[test]
fn the_app_s_definition_in_the_minecraft_namespace_is_read() {
    let stack = a_pack_over_the_app_s_definitions();
    assert!(stack.features().contains(&id("minecraft:own")));
}

#[test]
fn an_app_definition_outside_the_minecraft_namespace_is_refused() {
    let stack = a_pack_over_the_app_s_definitions();
    let features = stack.features();
    assert!(!features.contains(&id("demo:custom")));
    assert!(features.diagnostics().any(|f| f.code.to_string()
        == "The feature identifer 'demo:custom' should be in the 'minecraft' namespace"));
}

#[test]
fn a_pack_s_definition_replacing_the_app_s_is_no_duplicate() {
    let stack = a_pack_over_the_app_s_definitions();
    assert!(
        !stack
            .features()
            .diagnostics()
            .any(|f| f.code.kind() == Kind::Duplicate)
    );
}

/// This deliberately differs from the game, which drops the lower pack's definition
/// silently: ours is a duplicate-identifier information without text, and nothing above it.
#[test]
fn a_duplicate_across_packs_is_only_an_information() {
    const ORE: &[u8] = br#"{"format_version": "1.13.0", "minecraft:ore_feature": {"description": {"identifier": "demo:o"}, "count": 1}}"#;
    let top = bp(1).file("features/o.json", ORE).open();
    let bottom = bp(2).file("features/o.json", ORE).open();
    let stack = PackStack::<Behavior>::of([top, bottom], LoadOptions::default()).unwrap();
    assert!(
        stack
            .features()
            .diagnostics()
            .any(|f| f.severity == Severity::Info && f.is(&codes::DUPLICATE_IDENTIFIER))
    );
    assert!(
        stack
            .features()
            .diagnostics()
            .all(|f| f.severity < Severity::Warning),
        "{:#?}",
        stack.features().diagnostics().collect::<Vec<_>>()
    );
}
