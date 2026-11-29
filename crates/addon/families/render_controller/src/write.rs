//! Writing a render controller file back: the controllers by the derived writer, the file around
//! them by hand (its members in the game's order, the dropped controllers among the loaded
//! ones). `materials` and `part_visibility` are written one pattern per element, which keeps the
//! order the game applies them in.

use bedrock_addon_json::Object;

use super::{BonePattern, RenderControllerFile};
use bedrock_addon_core::molang::{Molang, MolangSource};
use bedrock_addon_core::schema::write_value;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{EncodeError, ToJson, Value, Writer};

/// `[{"<pattern>": value}, …]`: one object per bone pattern.
fn write_bones<T>(
    list: &[(BonePattern, T)],
    w: &mut Writer,
    write: impl Fn(&T, &mut Writer) -> Result<(), EncodeError>,
) -> Result<(), EncodeError> {
    w.begin_array()?;
    for (pattern, value) in list {
        w.begin_object()?;
        w.key(&pattern.0)?;
        write(value, w)?;
        w.end_object()?;
    }
    w.end_array()
}

/// `part_visibility`.
pub(crate) fn write_part_visibility(
    list: &[(BonePattern, Molang)],
    w: &mut Writer,
) -> Result<(), EncodeError> {
    write_bones(list, w, ToJson::write_to)
}

/// `materials`. The empty text is what the game reads a JSON number as, and a written `""`
/// would be compiled by the schema and fail the whole file, so it is written as a number.
pub(crate) fn write_materials(
    list: &[(BonePattern, MolangSource)],
    w: &mut Writer,
) -> Result<(), EncodeError> {
    write_bones(list, w, |text, w| {
        if text.is_empty() {
            w.i64(0)
        } else {
            text.write_to(w)
        }
    })
}

impl RenderControllerFile {
    /// The whole file as JSON.
    pub(crate) fn to_value(&self) -> Result<Value, EncodeError> {
        // Loaded and dropped controllers together, in the game's member order (sorted keys):
        // the order a reader gives them again.
        let mut all: Vec<_> = self
            .render_controllers
            .iter()
            .chain(&self.dropped)
            .collect();
        all.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        // The schema requires a controller: `"render_controllers": {}` fails the file. And one
        // key in both maps (a file built by hand): the object has the key once, so one of the
        // two controllers would be lost.
        let at = match all.windows(2).find(|pair| pair[0].0 == pair[1].0) {
            _ if all.is_empty() => Some(JsonPath::of_keys(["render_controllers"])),
            Some(twice) => Some(JsonPath::of_keys([
                "render_controllers",
                twice[0].0.as_str(),
            ])),
            None => None,
        };
        if let Some(at) = at {
            return Err(EncodeError::unsupported(at));
        }
        let mut controllers = Object::new();
        for (key, controller) in all {
            controllers.insert(key.as_str(), write_value(controller)?);
        }
        // Not `write_envelope`: no `Family` reads the file, and the version is as written.
        let mut object = Object::new();
        object.insert("format_version", self.format_version.to_string());
        object.insert("render_controllers", Value::from(controllers));
        Ok(object.into())
    }
}
