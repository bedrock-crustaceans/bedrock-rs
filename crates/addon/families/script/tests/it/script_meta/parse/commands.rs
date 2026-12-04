//! The command file: commands with their aliases, overloads and parameters, and the command
//! enums. Documents hand-written in the generator's shapes.

use bedrock_addon_family_script::meta::model::commands::CommandsFile;

#[test]
fn commands_read_overloads_params_and_enums() {
    let text = r#"{ "command_enums": [ { "name": "AimAssistActionSet", "values": [ { "value": "set" } ] } ],
      "commands": [ { "aliases": [ { "name": "tp" } ], "description": "Teleports entities.", "name": "teleport",
        "overloads": [ { "name": "1", "params": [
          { "is_optional": false, "name": "destination", "type": { "name": "POSITION" } },
          { "is_optional": true, "name": "x angle", "type": { "name": "VAL" } } ] } ],
        "permission_level": 1, "requires_cheats": true } ],
      "module_type": "commands", "name": "mojang-commands" }"#;
    let file = CommandsFile::parse(text.as_bytes()).unwrap();
    let command = &file.commands[0];
    assert_eq!(command.aliases[0].name, "tp");
    assert_eq!(command.permission_level, 1);
    assert!(command.requires_cheats);
    let param = &command.overloads[0].params[1];
    assert_eq!(param.name, "x angle");
    assert!(param.is_optional);
    assert_eq!(param.ty.name, "VAL");
    assert_eq!(file.command_enums[0].values[0].value, "set");
}
