//! Reading one atlas file on its own and writing an atlas back: `Content` and `Placed` for
//! [`TextureAtlas`]. A member the value does not hold is not written.

use super::read::read_atlas;
use super::types::{AtlasKind, Color, TextureAtlas};
use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics};
use bedrock_addon_core::document::{Content, Document, JsonContent, Placed, Rejected, unversioned};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::{PackPath, PackSide};
use bedrock_addon_json::Writing;
use bedrock_addon_json::jsoncpp::lenient::read_lenient;
use bedrock_addon_json::{EncodeError, WriteStyle, Writer, write_text};

impl Content for TextureAtlas {
    const NAME: &'static str = "texture atlas";
    const SIDES: &'static [PackSide] = &[PackSide::Resource];

    /// Reads one atlas file on its own, as a stack of one pack would: `item_texture.json` is
    /// the item atlas, any other name the terrain atlas. Rejected when the file is no JSON or
    /// names no `texture_name`.
    fn parse(path: &PackPath, bytes: &[u8], _: &LoadContext) -> Result<Document<Self>, Rejected> {
        // A number no double holds is read as the largest finite one, with a warning.
        bedrock_addon_core::document::FiniteText::load(bytes, |bytes| {
            let origin = unversioned::lone(path);
            let kind = if path.as_str().ends_with("item_texture.json") {
                AtlasKind::Item
            } else {
                AtlasKind::Terrain
            };
            let mut diagnostics = Diagnostics::default();
            let read = match read_lenient(bytes) {
                Ok(read) => read,
                Err(message) => {
                    let code =
                        bedrock_addon_core::diagnostic::builders::syntax(message.to_string());
                    diagnostics.push(Diagnostic::error(code).in_file(&origin));
                    return Err(unversioned::rejected(origin, diagnostics));
                }
            };
            match read_atlas(kind, &read.value, &mut diagnostics) {
                Some(atlas) => Ok(unversioned::document(atlas, origin, diagnostics)),
                None => Err(unversioned::rejected(origin, diagnostics)),
            }
        })
    }

    fn write_json(&self, out: &mut Vec<u8>, style: WriteStyle) -> Result<(), EncodeError> {
        write_text(self, out, style, Writing::REAL)
    }
}

impl JsonContent for TextureAtlas {}

impl Placed for TextureAtlas {
    /// `textures/terrain_texture.json` or `textures/item_texture.json`, by the kind.
    fn default_path(&self) -> PackPath {
        PackPath::from_static(self.kind.path())
    }
}

/// The atlas as JSON: vanilla's own member order, then the unread members.
pub(crate) fn atlas(atlas: &TextureAtlas, w: &mut Writer) -> Result<(), EncodeError> {
    w.begin_object()?;
    w.member_opt(
        "resource_pack_name",
        &atlas.ignored.get("resource_pack_name"),
    )?;
    w.member("texture_name", &atlas.texture_name)?;
    w.member_opt("padding", &atlas.padding)?;
    w.member_opt("num_mip_levels", &atlas.num_mip_levels)?;
    w.member_opt("default_leather_color", &atlas.default_leather_color)?;
    w.member_opt(
        "default_horse_leather_color",
        &atlas.default_horse_leather_color,
    )?;
    // Not core's `write_envelope`: `format_version` is a member the game ignores, written back
    // as read among the others, and there is no payload key.
    w.member_opt("format_version", &atlas.ignored.get("format_version"))?;
    w.member_opt("texture_data", &atlas.texture_data)?;
    for (key, value) in atlas.extra.iter() {
        w.member(key, value)?;
    }
    w.end_object()
}

/// A colour: an array of bytes, or `#` and the eight hex digits vanilla reads back to the same
/// bits.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "the shape of a `write_with` function"
)]
pub(crate) fn color(color: &Color, w: &mut Writer) -> Result<(), EncodeError> {
    match color {
        Color::Rgb(bytes) => w.write(bytes),
        Color::Rgba(bytes) => w.write(bytes),
        Color::Hex(bits) => w.str(&format!("#{bits:08x}")),
    }
}
