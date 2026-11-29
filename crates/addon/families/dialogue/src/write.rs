//! Write-back: a dialogue file as JSON text, and the compact text vanilla stores for an object.
//! The scene, the button and the texts write through their derived `ToJson`; what stays here is
//! the file's envelope, a scene's member order and a command's bare text.
use super::{DialogueFile, DialogueScene, StoredCommand};
use bedrock_addon_core::version::SemVersion;
use bedrock_addon_json::Object;
use bedrock_addon_json::Writing;
use bedrock_addon_json::{EncodeError, Indent, ToJson, Value, WriteStyle, Writer, write_text};

/// The file's known members, and no member the author did not write. Not core's
/// `write_envelope`: the version is written as the file spelled it (a `SemVersion`, not a
/// `FormatVersion`), and dialogue is no family chain.
impl ToJson for DialogueFile {
    fn write_to(&self, w: &mut Writer) -> Result<(), EncodeError> {
        w.begin_object()?;
        w.member("format_version", &version_text(&self.format_version))?;
        w.key("minecraft:npc_dialogue")?;
        w.begin_object()?;
        w.member("scenes", &self.scenes)?;
        w.end_object()?;
        w.end_object()
    }
}

/// The version as vanilla reads it back: the beta sentinel as the literal `beta`, any other
/// version in full.
fn version_text(version: &SemVersion) -> String {
    if SemVersion::parse("beta").as_ref() == Some(version) {
        "beta".to_owned()
    } else {
        version.to_string()
    }
}

/// A scene: its tag first, though the members are declared in the order the game reads them.
pub(crate) fn scene(scene: &DialogueScene, w: &mut Writer) -> Result<(), EncodeError> {
    w.begin_object()?;
    w.member("scene_tag", &scene.scene_tag)?;
    w.member_opt("npc_name", &scene.npc_name)?;
    w.member("text", &scene.text)?;
    w.member_opt("buttons", &scene.buttons)?;
    w.member_opt("on_open_commands", &scene.on_open_commands)?;
    w.member_opt("on_close_commands", &scene.on_close_commands)?;
    w.end_object()
}

/// A command: its text; the command version is the pack's, never written.
pub(crate) fn command(command: &StoredCommand, w: &mut Writer) -> Result<(), EncodeError> {
    w.str(&command.raw)
}

/// `Json::FastWriter::write` of `value`: compact JSON and one newline. Object members come in
/// key order, as `Json::Value`'s sorted member map would hold them (inferred, not observed:
/// the trailing newline is the game's, the member order and the number spelling follow
/// jsoncpp's conventions). A value JSON cannot spell (a non-finite number) gives the empty
/// text.
pub(crate) fn fast_writer(value: &Value) -> String {
    let mut out = Vec::new();
    let style = WriteStyle {
        indent: Indent::Compact,
        trailing_newline: true,
    };
    if write_text(&by_key(value), &mut out, style, Writing::REAL).is_err() {
        return String::new();
    }
    String::from_utf8(out).unwrap_or_default()
}

/// `value` with every object's members sorted by key (bytewise, as `strcmp`).
fn by_key(value: &Value) -> Value {
    if let Some(object) = value.as_object() {
        let mut members: Vec<(&str, &Value)> = object
            .iter()
            .map(|(key, member)| (key.as_str(), member))
            .collect();
        members.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        let mut sorted = Object::new();
        for (key, member) in members {
            sorted.insert(key, by_key(member));
        }
        return Value::from(sorted);
    }
    if let Some(array) = value.as_array() {
        let mut elements = Vec::new();
        for element in array {
            elements.push(by_key(element));
        }
        return Value::from(elements);
    }
    value.clone()
}
