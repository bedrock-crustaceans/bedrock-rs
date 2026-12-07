//! Writing the files of a folder and `commands.json` back as JSON text: members in the
//! model's order, unknown members after them, nothing the author did not write.

use bedrock_addon_json::Object;
use indexmap::IndexMap;

use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{write_value, write_value_with};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{EncodeError, MAX_JSON_DEPTH, Value, WriteStyle, write_text};
use bedrock_addon_json::{Unknowns, Writing};

use super::read::folder_read;
use super::{
    CommandsConfig, PackPermissions, PackScriptConfig, SERVER_MODULE, SERVER_NET_MODULE, ServerNet,
    net, server,
};

/// `value` as JSON text in the default style. Core's writer refuses a value nested past
/// the depth a reader takes (`Unrepresentable::TooDeep`, at the place that is too deep), so
/// no writer here makes a file its reader refuses whole (F6).
fn text(value: &Value) -> Result<String, EncodeError> {
    let mut out = Vec::new();
    write_text(value, &mut out, WriteStyle::default(), Writing::REAL)?;
    // The writer emits only UTF-8.
    Ok(String::from_utf8(out).unwrap_or_default())
}

/// How many levels of a `permissions.json` lie above a `module_permissions` entry: the root
/// and `module_permissions`.
const LEVELS_ABOVE_AN_ENTRY: usize = 2;

/// What the module entry `entry` means when `load` loads it; `None` when no file loads with
/// it: it nests deeper than a file may below the two levels above it.
fn meaning<T>(
    entry: &Value,
    load: impl FnOnce(&Node<'_>, &mut Read<'_>) -> T,
) -> Result<Option<T>, EncodeError> {
    let text = text(entry)?;
    // The depth bound before the parse, as for a file (F6). The entry may be hand-built.
    if bedrock_addon_json::check_depth(text.as_bytes(), MAX_JSON_DEPTH - LEVELS_ABOVE_AN_ENTRY)
        .is_err()
    {
        return Ok(None);
    }
    // The entry as a file holds it: the text written, read back.
    let Ok(entry) = bedrock_addon_json::from_str_jsonc(&text) else {
        return Ok(None);
    };
    // What the load has to say was said when the file was read.
    let mut unused = Diagnostics::default();
    let mut read = folder_read(&mut unused);
    Ok(Some(load(&Node::new(&entry, JsonPath::new()), &mut read)))
}

impl PackPermissions {
    /// The file as JSON text: `allowed_modules` when the file had the member or the list is
    /// not empty, `module_permissions` when it is not empty, `commands_permission_level`
    /// when set, then the unknown members.
    ///
    /// `module_permissions` is written as it is held, but for the entries of
    /// `@minecraft/server-net` and `@minecraft/server`, where [`server_net`](Self::server_net)
    /// and [`max_player_command_permission_level`](Self::max_player_command_permission_level)
    /// decide: while the entry held still loads to it, the entry is written as its author wrote
    /// it; once the two differ (an edit of either), or without an entry, the value is written as
    /// the entry, and `ServerNet::Unrestricted` or no maximum as none. A held entry nested so deep that no
    /// file loads with it counts as differing. `ServerNet::Denied` over no entry, or
    /// over one that loads, has no JSON form and is refused, as is an unknown member named
    /// like a known one, and a setting of another module or an unknown member nested so
    /// deep that the file would not load.
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError::NotRepresentable`] for the cases named above: an `Unrepresentable` setting
    /// of `server_net` or a member too deeply nested for the file to load.
    pub fn to_json(&self) -> Result<String, EncodeError> {
        const KNOWN: [&str; 3] = [
            "allowed_modules",
            "module_permissions",
            "commands_permission_level",
        ];
        let mut root = Object::new();
        if self.allowed_modules_written || !self.allowed_modules.is_empty() {
            root.insert(KNOWN[0], write_value(&self.allowed_modules)?);
        }
        // The server-net entry as held, when it still means `server_net`.
        let authored = match self.module_permissions.get(SERVER_NET_MODULE) {
            Some(settings) => {
                let entry = write_value(settings)?;
                (meaning(&entry, |node, read| net::load(node, read).0)?.as_ref()
                    == Some(&self.server_net))
                .then_some(entry)
            }
            None => None,
        };
        let net = match (authored, &self.server_net) {
            (Some(entry), _) => Some(entry),
            (None, ServerNet::Unrestricted) => None,
            (None, ServerNet::Configured(config)) => Some(write_value(config)?),
            (None, ServerNet::Denied) => {
                return Err(EncodeError::unsupported(
                    JsonPath::new().child(KNOWN[1]).child(SERVER_NET_MODULE),
                ));
            }
        };
        // The server entry as held, when it still means the maximum.
        let authored = match self.module_permissions.get(SERVER_MODULE) {
            Some(settings) => {
                let entry = write_value(settings)?;
                let meant = meaning(&entry, |node, read| server::load(node, read).0)?;
                (meant == Some(self.max_player_command_permission_level)).then_some(entry)
            }
            None => None,
        };
        let server = match (authored, self.max_player_command_permission_level) {
            (Some(entry), _) => Some(entry),
            (None, None) => None,
            (None, Some(level)) => {
                let at = JsonPath::new()
                    .child(KNOWN[1])
                    .child(SERVER_MODULE)
                    .child(server::MEMBER);
                let name = server::name_of(level).ok_or(EncodeError::unsupported(at))?;
                let mut entry = Object::new();
                entry.insert(server::MEMBER, Value::from(name));
                Some(Value::from(entry))
            }
        };
        let mut modules = Object::new();
        for (module, settings) in &self.module_permissions {
            let entry = match module.as_str() {
                // In the place its author gave it.
                SERVER_NET_MODULE => net.as_ref(),
                SERVER_MODULE => server.as_ref(),
                _ => {
                    modules.insert(module.as_str(), write_value(settings)?);
                    continue;
                }
            };
            if let Some(entry) = entry {
                modules.insert(module.as_str(), entry.clone());
            }
        }
        for (module, entry) in [(SERVER_NET_MODULE, net), (SERVER_MODULE, server)] {
            if let Some(entry) = entry
                && !self.module_permissions.contains_key(module)
            {
                modules.insert(module, entry);
            }
        }
        if !modules.is_empty() {
            root.insert(KNOWN[1], Value::from(modules));
        }
        if let Some(level) = self.commands_permission_level {
            root.insert(KNOWN[2], write_value(&level)?);
        }
        for (name, value) in self.extra.iter() {
            if KNOWN.contains(&name) {
                return Err(EncodeError::unsupported(JsonPath::new().child(name)));
            }
            root.insert(name, value.clone());
        }
        text(&Value::from(root))
    }
}

impl PackScriptConfig {
    /// `variables.json` as JSON text: every variable, in order. A variable nested so deep
    /// that the file would not load is refused, at the place that is too deep.
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError::NotRepresentable`] for a value nested so deep that the file would not load.
    pub fn variables_json(&self) -> Result<String, EncodeError> {
        text(&write_value(&self.variables)?)
    }

    /// `secrets.json` as JSON text: every secret **with its value**, in order.
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError`] when the text cannot be written; every secret is a string, so a
    /// refusal is not expected in practice.
    pub fn secrets_json(&self) -> Result<String, EncodeError> {
        let secrets: IndexMap<&str, &str> = self
            .secrets
            .iter()
            .map(|(name, secret)| (name.as_str(), secret.expose()))
            .collect();
        text(&write_value(&secrets)?)
    }
}

impl CommandsConfig {
    /// The file as JSON text: `default_permission_level` when set, `permission_levels` when
    /// not empty, then the unknown members. An unknown member named like a known one is
    /// refused, as is one nested so deep that the file would not load.
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError::NotRepresentable`] for an unknown member named like a known one, or
    /// one nested so deep that the file would not load.
    pub fn to_json(&self) -> Result<String, EncodeError> {
        text(&write_value_with(
            self,
            Writing::REAL.unknown(Unknowns::NoneNamedKnown),
        )?)
    }
}
