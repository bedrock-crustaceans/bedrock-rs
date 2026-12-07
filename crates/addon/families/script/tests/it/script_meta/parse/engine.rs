//! The engine files: the order of the after-events per module version, and the Molang
//! queries and math functions. Documents hand-written in the generator's shapes.

use bedrock_addon_family_script::meta::model::engine::AfterEventsOrdering;
use bedrock_addon_family_script::meta::model::molang::MolangQueriesFile;

#[test]
fn after_events_ordering_reads_versions_and_their_order() {
    let text = r#"{ "after_events_order_by_version": [
        { "event_order": [ { "name": "ButtonPushAfterEvent" }, { "name": "PlayerJoinAfterEvent" } ],
          "name": "@minecraft/server 1.3.0", "version": "1.3.0" },
        { "event_order": [], "name": "@minecraft/server 3.0.0-alpha", "version": "3.0.0-alpha" } ],
      "module_type": "after_events_ordering", "name": "engine-after_events_ordering" }"#;
    let file = AfterEventsOrdering::parse(text.as_bytes()).unwrap();
    let first = &file.after_events_order_by_version[0];
    assert_eq!(first.module(), "@minecraft/server");
    assert_eq!(first.event_order[1].name, "PlayerJoinAfterEvent");
    assert_eq!(file.after_events_order_by_version[1].version, "3.0.0-alpha");
}

const MOLANG: &str = r#"{ "math_functions": [ { "description": "Absolute Value", "max_args": 1, "min_args": 1, "name": "math.abs" } ],
      "module_type": "molang", "name": "engine-molang",
      "queries": [ { "description": "Height.", "min_args": 0, "name": "query.above_top_solid", "return_type": "float",
        "version_ranges": [ { "first_version": "0.0.0", "query_sets": [ "world_gen" ] } ] },
        { "description": "Old.", "max_args": 2, "min_args": 1, "name": "query.old", "return_type": "bool",
        "version_ranges": [ { "first_version": "1.0.0", "last_version": "1.20.0", "query_sets": [ "default", "tags" ] } ] },
        { "description": "Laying.", "experiments": [ "gametest" ], "max_args": 0, "min_args": 0, "name": "query.is_laying", "return_type": "bool",
        "version_ranges": [ { "first_version": "0.0.0", "query_sets": [ "default" ] } ] } ] }"#;

#[test]
fn molang_queries_read_their_argument_counts_and_version_ranges() {
    let file = MolangQueriesFile::parse(MOLANG.as_bytes()).unwrap();
    assert_eq!(file.queries[0].max_args, None);
    assert_eq!(file.queries[1].max_args, Some(2));
    assert_eq!(
        file.queries[1].version_ranges[0].last_version.as_deref(),
        Some("1.20.0")
    );
}

#[test]
fn a_molang_query_reads_the_experiments_that_gate_it() {
    let file = MolangQueriesFile::parse(MOLANG.as_bytes()).unwrap();
    assert_eq!(file.queries[0].experiments, None);
    assert_eq!(
        file.queries[2].experiments.as_deref(),
        Some(&["gametest".to_owned()][..])
    );
}

#[test]
fn molang_math_functions_read_their_argument_counts() {
    let file = MolangQueriesFile::parse(MOLANG.as_bytes()).unwrap();
    assert_eq!(file.math_functions[0].max_args, 1);
}
