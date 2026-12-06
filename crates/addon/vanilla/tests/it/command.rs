//! The command table: its order and the lookups by name, alias and enum name.

use bedrock_addon_vanilla as vanilla;

#[test]
fn the_commands_are_sorted_by_name() {
    assert!(
        vanilla::commands()
            .windows(2)
            .all(|pair| pair[0].name < pair[1].name)
    );
}

#[test]
fn a_command_is_found_by_its_alias_as_written_only() {
    let teleport = vanilla::command("tp").map(|command| command.name);
    assert_eq!(teleport, Some("teleport"));
    assert!(vanilla::command("TP").is_none());
}

#[test]
fn an_enum_is_found_by_its_name() {
    assert!(vanilla::command_enum("GAMEMODE").is_some());
}

#[test]
fn an_unknown_command_is_not_found() {
    assert!(vanilla::command("not_a_command").is_none());
    assert!(vanilla::command_enum("NOT_AN_ENUM").is_none());
}

#[test]
fn every_command_is_found_by_name_and_alias() {
    for command in vanilla::commands() {
        assert_eq!(
            vanilla::command(command.name).map(|c| c.name),
            Some(command.name)
        );
        for alias in command.aliases {
            assert_eq!(vanilla::command(alias).map(|c| c.name), Some(command.name));
        }
    }
}

#[test]
fn every_command_enum_is_referenced_by_a_parameter() {
    let referenced: std::collections::BTreeSet<&str> = vanilla::commands()
        .iter()
        .flat_map(|command| command.overloads)
        .flat_map(|overload| overload.params)
        .filter_map(|param| vanilla::command_enum(param.type_name))
        .map(|found| found.name)
        .collect();
    assert_eq!(referenced.len(), vanilla::command_enums().len());
}

#[test]
fn an_enum_is_found_by_its_upper_case_name_and_keeps_its_own_case() {
    let aim = vanilla::command_enum("AIMASSISTACTIONSET").unwrap();
    assert_eq!(aim.name, "AimAssistActionSet");
    assert_eq!(aim.values, ["set"]);
}
