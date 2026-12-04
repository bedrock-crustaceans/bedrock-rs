//! One test per fixture pack: the pack loaded alone through `scripts()` and compared, part by
//! part, with its expected file. The packs that are loaded together are in `stack.rs`.

use super::common::case_files;
use super::stacks::check;

/// One test per fixture pack, named for what the pack shows: `test => "folder"`.
macro_rules! packs {
    ($($name:ident => $folder:literal),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check($folder);
            }
        )*
    };
}

// The entry and the discovery of the plugin.
packs!(
    an_entry_whose_file_is_missing_is_a_missing_main_file => "missing_entry",
    an_entry_in_another_case_is_a_missing_main_file => "entry_case",
    an_entry_ending_in_ts_is_not_supported => "entry_ts",
    an_entry_ending_in_mjs_is_not_supported => "entry_mjs",
    an_entry_ending_in_upper_case_js_is_not_supported => "entry_upper_ext",
    an_empty_entry_is_not_supported => "entry_empty",
    a_module_without_an_entry_misses_a_required_field => "entry_absent",
    an_entry_starting_with_dot_slash_is_a_missing_main_file => "entry_dotslash",
    an_entry_outside_scripts_is_a_missing_main_file => "entry_outside",
    an_entry_with_a_backslash_names_its_file => "entry_backslash",
    an_entry_in_a_sub_folder_resolves_its_imports_from_there => "entry_subdir",
    lua_is_an_unsupported_runtime => "lang_lua",
    the_language_in_another_case_is_javascript => "lang_JS_upper",
    a_module_without_a_language_is_javascript => "lang_absent",
    a_second_script_module_is_skipped_with_a_warning => "two_modules",
    the_scripts_of_a_data_pack_are_one_note_that_they_never_load => "data_with_scripts",
);

// The bytes and names of the files.
packs!(
    an_entry_with_a_byte_order_mark_reads_its_imports => "bom_entry",
    an_entry_that_is_not_utf8_is_an_error => "latin1_entry",
    script_files_of_any_name_are_members => "names",
);

// Static imports.
packs!(
    a_static_import_with_its_extension_finds_the_file => "static_ext",
    a_static_import_without_an_extension_finds_the_js_file => "static_noext",
    a_static_import_out_of_scripts_is_missing => "static_dotdot",
    a_bare_static_import_is_missing => "static_bare",
    a_static_import_of_an_unknown_native_module_is_an_error => "static_at_unknown",
    a_static_import_of_an_undeclared_native_module_is_an_error => "static_undeclared",
    a_static_import_of_a_json_file_is_missing => "static_json",
    a_static_import_of_json_with_attributes_is_a_syntax_error => "static_json_attr",
    a_syntax_error_in_the_entry_is_an_error => "syntax_entry",
    a_syntax_error_in_an_imported_file_is_an_error => "syntax_import",
    a_module_that_throws_when_imported_is_no_finding => "import_throw",
    an_entry_that_throws_at_its_top_level_is_no_finding => "toplevel_throw",
    circular_imports_are_no_finding => "circular",
    a_long_specifier_is_looked_up_and_missing => "long_spec",
    specifiers_of_dots_are_missing => "dots",
    a_source_map_is_no_member => "sourcemap",
);

// Where ours says more than the game does: an entry without the `scripts/` prefix is noted
// where the game accepts it silently; a file nothing reaches, which the game never reads, gets
// a note for its bad bytes; a specifier that ends the game's process is an error found before
// anything runs.
packs!(
    an_entry_without_the_scripts_prefix_is_noted => "entry_noprefix",
    a_file_nothing_reaches_is_noted_for_its_bad_bytes => "unused_bad",
    a_dot_specifier_ends_the_engine_s_process => "crash_dot",
    a_dot_slash_specifier_ends_the_engine_s_process => "crash_dotslash",
    a_dot_dot_specifier_ends_the_engine_s_process => "crash_dotdot",
    a_dot_dot_slash_specifier_ends_the_engine_s_process => "crash_dotdotslash",
    a_static_dot_slash_import_ends_the_engine_s_process => "crash_static",
);

// Dynamic imports, one expected import per specifier of the observed table, the native
// modules and the capabilities.
packs!(
    every_dynamic_specifier_of_the_observed_table_resolves_as_observed => "dyn",
    dynamic_imports_of_a_restricted_and_an_undeclared_module_are_notes => "ui_dep",
    eval_without_the_capability_is_noted => "eval_nocap",
    eval_with_the_capability_is_no_finding => "eval_cap",
);

/// Without the `function` reader the two packs open alike and their bundles are the same:
/// the bundle reads nothing of `functions/`.
#[cfg(not(feature = "function"))]
#[test]
fn without_the_function_reader_a_pack_whose_plugin_fails_has_its_bundle() {
    check("fail_with_function");
}

#[cfg(not(feature = "function"))]
#[test]
fn without_the_function_reader_a_pack_whose_script_has_a_syntax_error_has_its_bundle() {
    check("syntax_with_function");
}

/// Every fixture pack has a test above: a pack added to the folder without one fails here.
#[test]
fn every_fixture_pack_has_its_test() {
    let source = [include_str!("fixture_packs.rs"), include_str!("stack.rs")].concat();
    let dir = super::common::fixtures().join("packs");
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_dir() {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        assert!(!case_files(&name).is_empty(), "{name} is empty");
        let named = source.contains(&format!("\"{name}\""));
        if !named {
            missing.push(name);
        }
    }
    assert_eq!(missing, Vec::<String>::new());
}
