//! The committed command tables against the generator's list of built-in parameter types.

use std::collections::BTreeSet;

use bedrock_addon_core::vanilla;

/// The type name of every parameter of every overload of every committed command.
fn parameter_type_names() -> Vec<&'static str> {
    vanilla::commands()
        .iter()
        .flat_map(|c| c.overloads)
        .flat_map(|o| o.params)
        .map(|param| param.type_name)
        .collect()
}

#[test]
fn every_parameter_type_is_an_enum_or_a_built_in_token() {
    // An upper-cased enum name or one of the 26 tokens.
    let tokens = super::step::COMMAND_TOKENS;
    for type_name in parameter_type_names() {
        let is_enum = vanilla::command_enum(type_name).is_some();
        assert!(is_enum || tokens.contains(&type_name), "{type_name}");
    }
}

#[test]
fn every_command_enum_is_referenced_by_a_parameter() {
    let referenced: BTreeSet<&str> = parameter_type_names()
        .into_iter()
        .filter_map(vanilla::command_enum)
        .map(|found| found.name)
        .collect();
    assert_eq!(referenced.len(), vanilla::command_enums().len());
}

#[test]
fn a_parameter_names_its_enum_in_upper_case_and_the_table_in_its_own_case() {
    let aim = vanilla::command_enum("AIMASSISTACTIONSET").unwrap();
    assert_eq!(aim.name, "AimAssistActionSet");
    assert_eq!(aim.values, ["set"]);
}
