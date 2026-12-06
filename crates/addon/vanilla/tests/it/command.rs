//! The command table: its size and aliases in the committed metadata, and the lookups by name,
//! alias and enum name.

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
fn the_command_table_has_the_counts_of_the_tag() {
    // 84 commands, 279 overloads, 236 enums (v1.26.50.4); permission levels
    // 1 → 61, 4 → 10, 2 → 7, 0 → 5, 3 → 1; 70 require cheats.
    let commands = vanilla::commands();
    assert_eq!(commands.len(), 84);
    let overloads: usize = commands.iter().map(|c| c.overloads.len()).sum();
    assert_eq!(overloads, 279);
    assert_eq!(vanilla::command_enums().len(), 236);
    let mut levels = [0_usize; 5];
    for command in commands {
        levels[usize::from(command.permission_level)] += 1;
    }
    assert_eq!(levels, [5, 61, 7, 1, 10]);
    assert_eq!(commands.iter().filter(|c| c.requires_cheats).count(), 70);
}

#[test]
fn the_command_table_lists_the_aliases_of_the_tag() {
    let aliases: Vec<(&str, &[&str])> = vanilla::commands()
        .iter()
        .filter(|c| !c.aliases.is_empty())
        .map(|c| (c.name, c.aliases))
        .collect();
    assert_eq!(
        aliases,
        [
            ("allowlist", &["whitelist"][..]),
            ("daylock", &["alwaysday"][..]),
            ("help", &["?"][..]),
            ("permission", &["ops"][..]),
            ("teleport", &["tp"][..]),
            ("tell", &["w", "msg"][..]),
            ("wsserver", &["connect"][..]),
        ]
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
