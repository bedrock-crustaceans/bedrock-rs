//! Writing fog settings: the derived `ToJson` of the types writes everything but the time keys of
//! a keyframed member, which the game spells as the shortest text of the time.

use super::read::read_settings;
use super::{ColorNorm, FogSettings, Keyframed, LATEST};
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::schema::write_value_with;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{ParseCx, VersionStruct, Versioned};
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::Writing;
use bedrock_addon_json::{EncodeError, JsonSlice, ToJson, Unrepresentable, Value, Writer};
use bedrock_addon_shared_shapes::Keyframe;

/// A keyframed member: the value, or an object of its values under their times as `f32` prints
/// them (`"0"`, `"0.25"`), refused at a time that is not finite.
pub(crate) fn keyframed<T: ToJson>(
    value: &Keyframed<T>,
    w: &mut Writer,
) -> Result<(), EncodeError> {
    keyframed_by(value, w, |value, w| w.write(value))
}

/// [`keyframed`] for a coefficient colour, whose channels are written by the writer's float
/// rule (a whole `0` stays `0`) where the colour's own writer makes reals.
pub(crate) fn keyframed_color(
    value: &Keyframed<ColorNorm>,
    w: &mut Writer,
) -> Result<(), EncodeError> {
    keyframed_by(value, w, |color, w| match color {
        ColorNorm::Hex(text) => w.str(text),
        ColorNorm::Array(rgb) => {
            w.begin_array()?;
            for channel in rgb {
                w.f32(*channel)?;
            }
            w.end_array()
        }
    })
}

fn keyframed_by<T>(
    value: &Keyframed<T>,
    w: &mut Writer,
    write: impl Fn(&T, &mut Writer) -> Result<(), EncodeError>,
) -> Result<(), EncodeError> {
    match value {
        Keyframed::Single(value) => write(value, w),
        Keyframed::Keys(keys) => {
            w.begin_object()?;
            for Keyframe { time, value } in keys {
                if !time.is_finite() {
                    return Err(w.refuse(Unrepresentable::NaN));
                }
                w.key(&time.to_string())?;
                write(value, w)?;
            }
            w.end_object()
        }
    }
}

impl Versioned for FogSettings {
    const VERSION: FormatVersion = LATEST;
}

impl VersionStruct for FogSettings {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        read_settings(payload, &cx.at, d)
    }

    /// The payload (the value of `minecraft:fog_settings`); a whole number is written as an
    /// integer.
    fn write(&self) -> Result<Value, EncodeError> {
        write_value_with(self, Writing::WHOLE)
    }
}

impl FogSettings {
    /// The refusal before the document is written (`JsonDocument::refuse_write`): the first
    /// rule V15–V20 the value breaks, at its path below the payload key, then a time written
    /// twice in a keyed member, at the second keyframe of that time. The document itself is
    /// `format_version` 1.26.20, the only version the game reads this shape at, and the
    /// payload, through core's `write_envelope`.
    pub(crate) fn refuse_write_rules(&self) -> Result<(), EncodeError> {
        let at = JsonPath::new().child("minecraft:fog_settings");
        let mut found = Diagnostics::default();
        super::rules::cereal_rules(self, &at, &mut found);
        if let Some(broken) = found.first_error() {
            return Err(EncodeError::unsupported(broken.location.json_path.clone()));
        }
        // One time is one keyframe: a hand-built list holding a time twice has no text that
        // reads back to it.
        if let Some(at) = super::rules::repeated_time(self, &at) {
            return Err(EncodeError::unsupported(at));
        }
        Ok(())
    }
}
