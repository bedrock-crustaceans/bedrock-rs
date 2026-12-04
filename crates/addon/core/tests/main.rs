//! The one test binary of this crate. Every file of `tests/` is a module here: a test binary
//! each cost a link and a copy of every dependency on disk.
//!
//! A new test file needs its `mod` line below; `every_test_file_is_a_module` fails without it.

#![allow(
    clippy::duplicate_mod,
    reason = "the files a few suites share stay `#[path]` modules of each suite"
)]

#[path = "api_traits.rs"]
mod api_traits;
#[path = "characterize_lex.rs"]
mod characterize_lex;
#[path = "diagnostic.rs"]
mod diagnostic;
#[path = "diagnostic_codes.rs"]
mod diagnostic_codes;
#[path = "diagnostic_fault.rs"]
mod diagnostic_fault;
#[path = "diagnostic_lines.rs"]
mod diagnostic_lines;
#[path = "diagnostic_molang.rs"]
mod diagnostic_molang;
#[path = "document.rs"]
mod document;
#[path = "document_combine.rs"]
mod document_combine;
#[path = "document_component.rs"]
mod document_component;
#[path = "document_deref.rs"]
mod document_deref;
#[path = "document_files.rs"]
mod document_files;
#[path = "document_merged.rs"]
mod document_merged;
#[path = "document_registry.rs"]
mod document_registry;
#[path = "family_skeleton.rs"]
mod family_skeleton;
#[path = "id.rs"]
mod id;
#[path = "id_syntax.rs"]
mod id_syntax;
#[path = "json_duplicates.rs"]
mod json_duplicates;
#[path = "json_entries.rs"]
mod json_entries;
#[path = "json_envelope.rs"]
mod json_envelope;
#[path = "json_finite.rs"]
mod json_finite;
#[path = "json_flatten.rs"]
mod json_flatten;
#[path = "json_parse_cost.rs"]
mod json_parse_cost;
#[path = "json_read.rs"]
mod json_read;
#[path = "json_read_generated.rs"]
mod json_read_generated;
#[path = "json_rules.rs"]
mod json_rules;
#[path = "json_skip_field.rs"]
mod json_skip_field;
#[path = "json_stack.rs"]
mod json_stack;
#[path = "json_strict.rs"]
mod json_strict;
#[path = "json_unknown.rs"]
mod json_unknown;
#[path = "json_unknown_members.rs"]
mod json_unknown_members;
#[path = "json_wide_integers.rs"]
mod json_wide_integers;
#[path = "json_wide_integers_generated.rs"]
mod json_wide_integers_generated;
#[path = "json_write.rs"]
mod json_write;
#[path = "json_write_unknown.rs"]
mod json_write_unknown;
#[path = "json_write_with.rs"]
mod json_write_with;
#[path = "load.rs"]
mod load;
#[path = "load_built_ins.rs"]
mod load_built_ins;
#[path = "load_collection.rs"]
mod load_collection;
#[path = "load_context.rs"]
mod load_context;
#[path = "load_experiment.rs"]
mod load_experiment;
#[path = "molang_api.rs"]
mod molang_api;
#[path = "molang_check.rs"]
mod molang_check;
#[path = "molang_diagnostics.rs"]
mod molang_diagnostics;
#[path = "molang_fields.rs"]
mod molang_fields;
#[path = "molang_list.rs"]
mod molang_list;
#[path = "molang_read.rs"]
mod molang_read;
#[path = "molang_spec_presets.rs"]
mod molang_spec_presets;
#[path = "molang_version.rs"]
mod molang_version;
#[path = "molang_versions.rs"]
mod molang_versions;
#[path = "pack_identity.rs"]
mod pack_identity;
#[path = "schema_cx.rs"]
mod schema_cx;
#[path = "schema_id_map.rs"]
mod schema_id_map;
#[path = "schema_read_accessors.rs"]
mod schema_read_accessors;
#[path = "schema_read_lenient.rs"]
mod schema_read_lenient;
#[path = "schema_read_members.rs"]
mod schema_read_members;
#[path = "schema_read_molang_leaf.rs"]
mod schema_read_molang_leaf;
#[path = "schema_read_sound.rs"]
mod schema_read_sound;
#[path = "schema_read_tree.rs"]
mod schema_read_tree;
#[path = "schema_read_value.rs"]
mod schema_read_value;
#[path = "schema_skip_sink.rs"]
mod schema_skip_sink;
#[path = "shared_event_trigger.rs"]
mod shared_event_trigger;
#[path = "shared_filter.rs"]
mod shared_filter;
#[path = "shared_findings.rs"]
mod shared_findings;
#[path = "shared_fixtures.rs"]
mod shared_fixtures;
#[path = "shared_range.rs"]
mod shared_range;
#[path = "to_json_leaves.rs"]
mod to_json_leaves;
#[path = "vanilla.rs"]
mod vanilla;
#[path = "version.rs"]
mod version;
#[path = "version_command.rs"]
mod version_command;
#[path = "version_pick.rs"]
mod version_pick;
#[path = "versioning.rs"]
mod versioning;

#[test]
fn every_test_file_is_a_module() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let main = include_str!("main.rs");
    for entry in std::fs::read_dir(dir).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if let Some(stem) = name.strip_suffix(".rs")
            && stem != "main"
        {
            assert!(
                main.lines().any(|line| line == format!("mod {stem};")),
                "tests/{name} is not a module of tests/main.rs"
            );
        }
    }
}
