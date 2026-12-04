//! The actions of a scene as the game holds them: one per button, then the open, then the close
//! commands.

use bedrock_addon_family_dialogue::{ActionMode, DialogueText, NpcAction};

use crate::common::*;

#[test]
fn a_button_with_only_a_name_is_a_command_action_with_empty_text() {
    let registry = load_fixture("button_without_action");
    let actions = scene(&registry, "neither").actions();
    assert_eq!(
        actions,
        [NpcAction::Command {
            mode: ActionMode::Button,
            button_name: plain("Only a name"),
            commands: vec![],
        }]
    );
    assert_eq!(actions[0].text(), "");
}

#[test]
fn a_button_s_url_makes_a_url_action_unless_it_is_empty() {
    let registry = load_fixture("url_forms");
    let urls = scene(&registry, "urls");
    assert_eq!(
        urls.actions(),
        [
            NpcAction::Url {
                button_name: plain("Link"),
                url: "https://x".to_owned(),
            },
            NpcAction::Command {
                mode: ActionMode::Button,
                button_name: plain("Empty"),
                commands: vec![],
            },
        ]
    );
    assert_eq!(buttons_of(&registry, "urls")[1].url.as_deref(), Some(""));
}

#[test]
fn actions_are_the_buttons_then_the_open_then_the_close_commands() {
    let (scene, _) = one_scene(
        r#"{"scene_tag": "a", "text": "x",
            "on_close_commands": ["/close"], "on_open_commands": ["/open 1", "/open 2"],
            "buttons": [{"name": "Go", "commands": ["/go"]}, {"name": "Web", "url": "https://x"}]}"#,
    );
    let actions = scene.actions();
    let shape: Vec<(Option<ActionMode>, String, String)> = actions
        .iter()
        .map(|action| match action {
            NpcAction::Command {
                mode, button_name, ..
            } => (Some(*mode), button_name.stored(), action.text()),
            NpcAction::Url { button_name, .. } => (None, button_name.stored(), action.text()),
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(
        shape,
        [
            (
                Some(ActionMode::Button),
                "Go".to_owned(),
                "/go\n".to_owned()
            ),
            (None, "Web".to_owned(), "https://x".to_owned()),
            (
                Some(ActionMode::OnOpen),
                String::new(),
                "/open 1\n/open 2\n".to_owned()
            ),
            (
                Some(ActionMode::OnClose),
                String::new(),
                "/close\n".to_owned()
            ),
        ]
    );
}

#[test]
fn action_modes_are_numbered_as_the_game_numbers_them() {
    assert_eq!(ActionMode::Button as u8, 0);
    assert_eq!(ActionMode::OnClose as u8, 1);
    assert_eq!(ActionMode::OnOpen as u8, 2);
}

#[test]
fn a_button_s_action_is_a_url_action_only_for_a_non_empty_url() {
    use bedrock_addon_family_dialogue::{Button, StoredCommand};
    let name = DialogueText::Plain("b".to_owned());
    let mut button = Button::new(name.clone());
    assert!(matches!(
        button.action(),
        NpcAction::Command { mode: ActionMode::Button, ref commands, .. } if commands.is_empty()
    ));
    button.url = Some(String::new());
    button.commands = Some(vec![StoredCommand::new("/a"), StoredCommand::new("/b")]);
    let action = button.action();
    assert!(matches!(action, NpcAction::Command { .. }));
    assert_eq!(action.text(), "/a\n/b\n");
    button.url = Some("u".to_owned());
    assert_eq!(
        button.action(),
        NpcAction::Url {
            button_name: name,
            url: "u".to_owned()
        }
    );
    assert_eq!(button.action().text(), "u");
}
