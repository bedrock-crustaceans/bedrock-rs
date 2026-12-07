//! The `@minecraft/server` entry of `module_permissions` (from 1.26.70), which the server loads
//! strictly like the `@minecraft/server-net` one: an unknown member or a wrong value fails the
//! entry, and the entry's one error ([`EntryRejection`]) tells each failure. The entry's one
//! member is the highest command permission level a script may give a player.

use bedrock_addon_core::diagnostic::cereal::{enum_expects, enum_expects_string};
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Diagnostics, Severity};
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{Schema, read_document};

use super::net::{self, EntryRejection, LOAD, UNKNOWN_MEMBER};
use super::{CommandPermissionLevel, SERVER_MODULE};

/// The scope of the member's enum (`script_command_permission_level`).
const BOUND: &str = "script_command_permission_level";

/// The member's names, in the order of their values. They are not those of
/// `commands_permission_level`: `gamedirectors` has no underscore and there is no `internal`.
const NAMES: [(&str, CommandPermissionLevel); 5] = [
    ("any", CommandPermissionLevel::Any),
    ("gamedirectors", CommandPermissionLevel::GameDirectors),
    ("admin", CommandPermissionLevel::Admin),
    ("host", CommandPermissionLevel::Host),
    ("owner", CommandPermissionLevel::Owner),
];

/// The entry's one member.
pub(super) const MEMBER: &str = "max_player_command_permission_level";

/// The entry as the server loads it (`script_server_module_config`).
#[derive(Debug, PartialEq, Schema)]
#[schema(unknown = "report")]
struct Entry {
    #[schema(read_with = level)]
    max_player_command_permission_level: Option<CommandPermissionLevel>,
}

/// The member's JSON name of `level`; `None` for a level the member has no name for.
pub(super) fn name_of(level: CommandPermissionLevel) -> Option<&'static str> {
    NAMES
        .iter()
        .find_map(|(name, named)| (*named == level).then_some(*name))
}

/// A level of the member: one of [`NAMES`], compared with case.
fn level(node: &Node<'_>, read: &mut Read<'_>) -> Option<CommandPermissionLevel> {
    let written = read.string(node)?;
    let level = NAMES
        .iter()
        .find_map(|(name, level)| (*name == written).then_some(*level));
    if level.is_none() {
        let names: Vec<&str> = NAMES.iter().map(|(name, _)| *name).collect();
        read.refuse(node, enum_expects(BOUND, &names, written));
    }
    level
}

/// Loads the entry `entry`, an object, telling to `outer` what the load says at each failing
/// member. When anything failed, the server's one error at the entry comes back and the
/// maximum is `None`, as for an entry without the member.
pub(super) fn load(
    entry: &Node<'_>,
    outer: &mut Read<'_>,
) -> (Option<CommandPermissionLevel>, Option<EntryRejection>) {
    let mut found = Diagnostics::default();
    let loaded = read_document::<Entry>(entry, &mut Read::new(LOAD, &mut found));
    let mut errors = Vec::new();
    for finding in &found {
        let member = net::member_of(entry, finding);
        if finding.is(&core_codes::UNRECOGNIZED_FIELD) {
            // An unknown member refuses the entry; the entry's error names it.
            errors.push(format!(" -> {member}:  {UNKNOWN_MEMBER}"));
            continue;
        }
        if finding.severity == Severity::Error {
            // A value that is no string is no named value of the enum.
            let message = if finding.is(&core_codes::INVALID_TYPE) {
                enum_expects_string(BOUND).to_string()
            } else {
                finding.code.to_string()
            };
            errors.push(format!(" -> {member}:  {message}"));
        }
        outer.push(finding.clone());
    }
    if !errors.is_empty() {
        return (
            None,
            Some(EntryRejection::new(entry, SERVER_MODULE, errors)),
        );
    }
    (
        loaded.and_then(|entry| entry.max_player_command_permission_level),
        None,
    )
}
