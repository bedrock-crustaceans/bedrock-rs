//! The findings about `config/commands.json`: where a finding points, and the commands the
//! game does not have.

use bedrock_addon_core::diagnostic::{DiagnosticDetail, Phase};
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_server_config::CommandPermissionLevel;
use bedrock_addon_json::Span;

use crate::script_config::common::{commands, findings, one};

#[test]
fn a_span_after_a_repeated_member_is_where_the_value_is() {
    let text = r#"{"permission_levels": {"list": "any"}, "permission_levels": {"x": "y"}, "default_permission_level": "bogus"}"#;
    let config = commands(text);
    let finding = config.diagnostics().first_error().unwrap();
    assert_eq!(finding.code.id(), "server_config/bad_level");
    let offset = u32::try_from(text.find("\"bogus\"").unwrap()).unwrap();
    assert_eq!(finding.location.span, Some(Span { offset, len: 7 }));
}

#[test]
fn a_level_for_a_command_the_game_does_not_have_is_an_information() {
    // The keys of `permission_levels` are command names, as typed: a name or an alias (`tp`
    // is `teleport`'s), compared byte for byte.
    let config = commands(
        r#"{"permission_levels": {"give": "admin", "tp": "host", "nosuchcommand": "any",
            "Give": "owner"}}"#,
    );
    assert_eq!(
        findings(config.diagnostics()),
        [
            one(
                "core/unresolved_reference",
                "info",
                "permission_levels/nosuchcommand"
            ),
            one(
                "core/unresolved_reference",
                "info",
                "permission_levels/Give"
            ),
        ]
    );
    let details: Vec<Option<DiagnosticDetail>> = config
        .diagnostics()
        .iter()
        .map(|finding| {
            // The table is the crate's own data: the note is told when the file is read,
            // not by a link pass.
            assert_eq!(finding.phase, Phase::Validate);
            assert_eq!(
                finding.location.path.as_ref().map(PackPath::as_str),
                Some("config/commands.json")
            );
            finding.detail.as_deref().cloned()
        })
        .collect();
    let named = |id: &str| {
        Some(DiagnosticDetail::Reference {
            kind: "command",
            id: id.to_owned(),
            hint: None,
        })
    };
    assert_eq!(details, [named("nosuchcommand"), named("Give")]);
    // The file loads whole: the server keeps a level for a name it has no command for.
    let levels = &config
        .commands
        .as_ref()
        .expect("the file")
        .permission_levels;
    assert_eq!(
        levels.keys().map(String::as_str).collect::<Vec<_>>(),
        ["give", "tp", "nosuchcommand", "Give"]
    );
    assert_eq!(levels["nosuchcommand"], CommandPermissionLevel::Any);
}

#[test]
fn a_refused_commands_json_looks_up_no_command() {
    // An invalid level refuses the whole file: nothing of it is kept, and nothing of it is
    // looked up.
    let config = commands(r#"{"permission_levels": {"nosuchcommand": "bogus", "other": "any"}}"#);
    assert_eq!(config.commands, None);
    assert_eq!(
        findings(config.diagnostics()),
        [one(
            "core/invalid_enum_value",
            "error",
            "permission_levels/nosuchcommand"
        )]
    );
}
