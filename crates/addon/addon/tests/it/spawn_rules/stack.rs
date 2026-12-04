//! `bp.spawn_rules()`: the registry of a behaviour stack through the accessor list: every file
//! below `spawn_rules/`, the higher pack's rules winning, routed by the world's experiment, and
//! the rules the game does not register left out.

use bedrock_addon::families::spawn_rules::SpawnRules;
use bedrock_addon::id::{EntityId, SpawnRulesId, kind};
use bedrock_addon::load::{Experiment, Experiments, LoadOptions};
use bedrock_addon::pack::{Behavior, OpenOptions, Pack, PackOrigin, PackStack};
use bedrock_addon::storage::PackPath;

/// The options of a world with the Simplified Spawn Rules experiment on.
fn simplified_options() -> LoadOptions {
    let mut experiments = Experiments::new();
    experiments.insert(Experiment::SimplifiedSpawnRules);
    LoadOptions {
        experiments,
        ..LoadOptions::default()
    }
}

/// A behaviour pack `n` with `files` besides its manifest.
fn pack(n: u128, files: Vec<(&str, String)>) -> Pack {
    let manifest = format!(
        r#"{{"format_version": 2, "header": {{"name": "bp{n}", "uuid": "{}", "version": [1, 0, 0], "min_engine_version": [1, 26, 20]}}, "modules": [{{"type": "data", "uuid": "{}", "version": [1, 0, 0]}}]}}"#,
        uuid::Uuid::from_u128(n),
        uuid::Uuid::from_u128(n + 1000),
    );
    let files = std::iter::once(("manifest.json", manifest))
        .chain(files)
        .map(|(path, text)| (PackPath::new(path).expect("a pack path"), text.into_bytes()));
    let options = OpenOptions {
        origin: PackOrigin::User,
        ..OpenOptions::default()
    };
    Pack::from_files(files, &options).expect("the pack opens")
}

/// Standard rules for `id` in `pool` with one condition of weight `weight`.
fn rules(id: &str, pool: &str, weight: i32) -> String {
    format!(
        r#"{{"format_version": "1.8.0", "minecraft:spawn_rules": {{"description": {{"identifier": "{id}", "population_control": "{pool}"}}, "conditions": [{{"minecraft:weight": {{"default": {weight}}}}}]}}}}"#
    )
}

/// The weight of the first condition of the standard rules of `id`.
fn weight(stack: &PackStack<Behavior>, id: &str) -> i32 {
    let document = stack
        .spawn_rules()
        .get(&SpawnRulesId::parse(id))
        .unwrap_or_else(|| panic!("{id} is not registered"));
    let SpawnRules::Standard(rules) = document.value() else {
        panic!("simplified");
    };
    rules.conditions.as_ref().unwrap()[0].spawn_weight()
}

/// A stack of a top pack with one pig and a low pack with the same pig, a cow in a folder and a
/// file that is no JSON.
fn two_packs() -> PackStack<Behavior> {
    let top = pack(
        1,
        vec![("spawn_rules/pig.json", rules("x:pig", "animal", 9))],
    );
    let low = pack(
        2,
        vec![
            ("spawn_rules/pig.json", rules("x:pig", "animal", 1)),
            ("spawn_rules/deep/cow.json", rules("x:cow", "animal", 3)),
            ("spawn_rules/cow.txt", rules("x:txt", "animal", 3)),
        ],
    );
    PackStack::<Behavior>::of([top, low], LoadOptions::default()).unwrap()
}

/// A stack of one pack whose three rules have a pool the game does not register, none, and one
/// it does.
fn pools_stack() -> PackStack<Behavior> {
    let bp = pack(
        1,
        vec![
            ("spawn_rules/a.json", rules("x:boss", "boss", 1)),
            ("spawn_rules/b.json", rules("x:none", "", 1)),
            ("spawn_rules/c.json", rules("x:monster", "Monster", 1)),
        ],
    );
    PackStack::<Behavior>::of([bp], LoadOptions::default()).unwrap()
}

#[test]
fn the_higher_pack_s_rules_win() {
    assert_eq!(weight(&two_packs(), "x:pig"), 9);
}

#[test]
fn every_json_file_below_spawn_rules_is_read() {
    assert_eq!(weight(&two_packs(), "x:cow"), 3);
}

#[test]
fn a_file_that_is_no_json_is_not_read() {
    let stack = two_packs();
    assert!(!stack.spawn_rules().contains(&SpawnRulesId::parse("x:txt")));
}

#[test]
fn an_entity_id_casts_to_the_key_of_its_spawn_rules() {
    let entity = EntityId::parse("x:cow").cast::<kind::SpawnRules>();
    assert!(two_packs().spawn_rules().contains(&entity));
}

#[test]
fn rules_without_a_known_pool_are_not_registered() {
    let stack = pools_stack();
    let registry = stack.spawn_rules();
    assert!(registry.contains(&SpawnRulesId::parse("x:monster")));
    assert!(!registry.contains(&SpawnRulesId::parse("x:boss")));
    assert!(!registry.contains(&SpawnRulesId::parse("x:none")));
    assert!(registry.rejected().is_empty());
}

#[test]
fn the_warning_for_a_missing_pool_is_the_registry_s() {
    let stack = pools_stack();
    assert!(stack.spawn_rules().diagnostics().any(|d| {
        d.code
            .is(&bedrock_addon::families::spawn_rules::codes::NO_POPULATION_CONTROL)
    }));
}

#[test]
fn the_world_experiment_routes_a_new_shape_file_to_the_simplified_rules() {
    let on = PackStack::<Behavior>::of([new_shape_pack()], simplified_options()).unwrap();
    let document = on.spawn_rules().get(&SpawnRulesId::parse("x:new")).unwrap();
    assert!(matches!(document.value(), SpawnRules::Simplified(_)));
}

#[test]
fn without_the_experiment_a_new_shape_file_has_no_pool_and_is_not_registered() {
    let off = PackStack::<Behavior>::of([new_shape_pack()], LoadOptions::default()).unwrap();
    assert!(!off.spawn_rules().contains(&SpawnRulesId::parse("x:new")));
}

/// A pack with one 1.21.60 spawn rules file.
fn new_shape_pack() -> Pack {
    let modern = r#"{"format_version": "1.21.60", "minecraft:spawn_rules": {"description": {"identifier": "x:new"}, "conditions": [{"weight": 4}]}}"#;
    pack(1, vec![("spawn_rules/new.json", modern.to_owned())])
}
