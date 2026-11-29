//! Writing a settings payload: the derived writer writes the members the value holds, in
//! declaration order and nothing else, each in a form the loader of this module reads back.
//! This module holds the rules the derive cannot say: a value the loader would refuse (outside
//! its range, not finite, keyframes it drops) is not written, and the writer returns
//! `EncodeError::NotRepresentable` with the member's path.

use super::read::Range;
use super::value::{Description, Keyframes, Rgb8, Rgba8, Vec3};
use bedrock_addon_core::id::Kind;
use bedrock_addon_core::schema;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::{EncodeError, ToJson, Unrepresentable, Value, Writer};
use bedrock_addon_json::{Unknowns, Writing};

/// The outcome of writing one value.
pub(crate) type Written<T = Value> = Result<T, EncodeError>;

/// The path of the payload member `key`, below which a payload's writer reports.
pub(crate) fn payload(key: &str) -> JsonPath {
    JsonPath::new().child(key)
}

/// The payload `value` of the member `key`, by its derived writer: an unknown member named
/// like a member of its struct would be read back as that member, so it is refused. A refusal
/// is at its path below `key`.
pub(crate) fn json<T: ToJson>(value: &T, key: &str) -> Written {
    let writing = Writing::REAL.unknown(Unknowns::NoneNamedKnown);
    schema::write_value_with(value, writing).map_err(|error| error.below(&payload(key)))
}

/// A number as the shortest text that reads back to the same `f32`; a value that is not
/// finite is refused.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "the shape of a field writer"
)]
pub(crate) fn finite(value: &f32, w: &mut Writer) -> Result<(), EncodeError> {
    if value.is_finite() {
        w.f32(*value)
    } else {
        Err(w.refuse(Unrepresentable::Unsupported))
    }
}

/// A number in `range`; one outside it is refused (the loader refuses the file).
pub(crate) fn float_in(range: Range) -> impl Fn(&f32, &mut Writer) -> Result<(), EncodeError> {
    move |value, w| {
        if range.contains(f64::from(*value)) {
            finite(value, w)
        } else {
            Err(w.refuse(Unrepresentable::Unsupported))
        }
    }
}

/// An integer in `[min, max]`; one outside it is refused.
pub(crate) fn whole_in<T: Copy + PartialOrd + Into<i64>>(
    (min, max): (T, T),
) -> impl Fn(&T, &mut Writer) -> Result<(), EncodeError> {
    move |value, w| {
        if (min..=max).contains(value) {
            w.i64((*value).into())
        } else {
            Err(w.refuse(Unrepresentable::Unsupported))
        }
    }
}

/// `[r, g, b]`.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "the shape of a write_with function"
)]
pub(crate) fn rgb(value: &Rgb8, w: &mut Writer) -> Result<(), EncodeError> {
    channels(&[value.red, value.green, value.blue], w)
}

/// `[r, g, b, a]`.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "the shape of a write_with function"
)]
pub(crate) fn rgba(value: &Rgba8, w: &mut Writer) -> Result<(), EncodeError> {
    channels(&[value.red, value.green, value.blue, value.alpha], w)
}

/// An array of channel values.
fn channels(values: &[u8], w: &mut Writer) -> Result<(), EncodeError> {
    w.begin_array()?;
    for value in values {
        w.i64(i64::from(*value))?;
    }
    w.end_array()
}

/// The key of a keyframe at `time`, as the loader reads it back to the same `f32`.
pub(crate) fn time_key(time: f32) -> String {
    format!("{time:?}")
}

/// A keyframed value, each value by `item`: the single value, or the object of its keyframes.
/// Keyframes the loader would not read back as they are refused: none at all, a time outside
/// `[0, 1]`, two of one time.
pub(crate) fn keyframes_with<T>(
    item: impl Fn(&T, &mut Writer) -> Result<(), EncodeError>,
) -> impl Fn(&Keyframes<T>, &mut Writer) -> Result<(), EncodeError> {
    move |value, w| match value {
        Keyframes::Single(value) => item(value, w),
        Keyframes::Keys(frames) => {
            // Checked before the object opens, so a refusal is at the keyframes' own path.
            let mut keys = Vec::with_capacity(frames.len());
            for frame in frames {
                if !(0.0..=1.0).contains(&frame.time) {
                    return Err(w.refuse(Unrepresentable::Unsupported));
                }
                // `-0.0` is the time `0.0`.
                let key = time_key(frame.time + 0.0);
                if keys.contains(&key) {
                    return Err(w.refuse(Unrepresentable::Unsupported));
                }
                keys.push(key);
            }
            if keys.is_empty() {
                return Err(w.refuse(Unrepresentable::Unsupported));
            }
            w.begin_object()?;
            for (frame, key) in frames.iter().zip(&keys) {
                w.key(key)?;
                item(&frame.value, w)?;
            }
            w.end_object()
        }
    }
}

/// Keyframed numbers, each in `range`.
pub(crate) fn keyframes_in(
    range: Range,
) -> impl Fn(&Keyframes<f32>, &mut Writer) -> Result<(), EncodeError> {
    keyframes_with(float_in(range))
}

/// Keyframed values, each by its own writer.
pub(crate) fn keyframes<T: ToJson>(
    value: &Keyframes<T>,
    w: &mut Writer,
) -> Result<(), EncodeError> {
    keyframes_with(|v: &T, w: &mut Writer| w.write(v))(value, w)
}

/// `[x, y, z]`, each component in `range`, whatever the value's `form`; its `extra` is not
/// written.
pub(crate) fn vec3_in(range: Range) -> impl Fn(&Vec3, &mut Writer) -> Result<(), EncodeError> {
    let component = float_in(range);
    move |value, w| {
        w.begin_array()?;
        for part in [value.x, value.y, value.z] {
            component(&part, w)?;
        }
        w.end_array()
    }
}

/// A `description` object: the identifier, then the members the game does not know; one named
/// `identifier` would be read back as it, so it is refused.
pub(crate) fn description<K: Kind>(
    value: &Description<K>,
    w: &mut Writer,
) -> Result<(), EncodeError> {
    w.begin_object()?;
    w.member("identifier", value.identifier.as_str())?;
    for (key, extra) in value.extra.iter() {
        w.key(key)?;
        if key == "identifier" {
            return Err(w.refuse(Unrepresentable::Unsupported));
        }
        w.write(extra)?;
    }
    w.end_object()
}
