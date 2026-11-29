//! Writing a texture set, and the chain's view of the newest struct: the payload object (the
//! envelope is core's `write_envelope`), through the derived `ToJson`. A layer the value does
//! not hold is not written; what stays here is how a uniform colour is spelt.

use super::read::{Schema, V1_21_30, read_layers};
use super::types::{LayerValue, Rgb, Rgba, TextureSet};
use bedrock_addon_core::diagnostic::codes as core_codes;
use bedrock_addon_core::diagnostic::{Code, Diagnostic, Diagnostics};
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{ParseCx, VersionStruct, Versioned, write_payload};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::jsoncpp::lenient::read_lenient;
use bedrock_addon_json::{EncodeError, JsonSlice, Value, Writer};

impl Versioned for TextureSet {
    const VERSION: FormatVersion = V1_21_30;
}

impl VersionStruct for TextureSet {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        parse_layers(payload, Schema::V1_21_30, &cx.at, d)
    }

    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(self)
    }
}

/// The layers of the payload text under `schema`: the schema pass alone, for the chain. The
/// file's own rules (version, envelope, post-validation) are the loader's.
pub(super) fn parse_layers(
    payload: JsonSlice<'_>,
    schema: Schema,
    at: &JsonPath,
    d: &mut Diagnostics,
) -> Option<TextureSet> {
    let Some(read) = read_lenient(payload.text.as_bytes()).ok() else {
        let code = Code::from(&core_codes::INVALID_TYPE);
        d.push(Diagnostic::error(code).at(at.clone()));
        return None;
    };
    read_layers(&read.value, schema, at, d)
}

/// A channel as the integer the client stores: rounded and held to 0 to 255.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to 0..=255 first"
)]
fn channel(value: f32) -> u8 {
    if value.is_nan() {
        return 0;
    }
    value.round().clamp(0.0, 255.0) as u8
}

/// An array of channels.
fn array(channels: &[f32], w: &mut Writer) -> Result<(), EncodeError> {
    w.begin_array()?;
    for value in channels {
        w.i64(i64::from(channel(*value)))?;
    }
    w.end_array()
}

/// A four-channel layer: the name, `#AARRGGBB`, or `[r, g, b, a]`.
pub(crate) fn rgba(value: &LayerValue<Rgba>, w: &mut Writer) -> Result<(), EncodeError> {
    match value {
        LayerValue::Texture(texture) => w.write(texture),
        LayerValue::Hex(c) => w.str(&format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            channel(c.a),
            channel(c.r),
            channel(c.g),
            channel(c.b)
        )),
        LayerValue::Array(c) => array(&[c.r, c.g, c.b, c.a], w),
    }
}

/// A three-channel layer: the name, `#RRGGBB`, or `[r, g, b]`.
pub(crate) fn rgb(value: &LayerValue<Rgb>, w: &mut Writer) -> Result<(), EncodeError> {
    match value {
        LayerValue::Texture(texture) => w.write(texture),
        LayerValue::Hex(c) => w.str(&format!(
            "#{:02X}{:02X}{:02X}",
            channel(c.r),
            channel(c.g),
            channel(c.b)
        )),
        LayerValue::Array(c) => array(&[c.r, c.g, c.b], w),
    }
}
