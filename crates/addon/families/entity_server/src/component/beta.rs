//! The components only the beta slice binds: `spherical_look_control` and `time_marker_sensor`
//! (`entity_rotation_always_follows_head`, a marker without members, is among the markers).
//!
//! No stable document has them: the reader gives each an unknown component below the beta
//! format version.
use bedrock_addon_core::schema::Schema;
use bedrock_addon_core::shared::EventTrigger;
use bedrock_addon_json::JsonPath;
use bedrock_addon_json::Value;

use super::parse::{ComponentCheck, Typed};

/// `minecraft:spherical_look_control`: the head turns toward a look target along the shortest
/// arc in 3D.
#[doc(alias = "minecraft:spherical_look_control")]
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct SphericalLookControl {
    /// `pitch_recovery_speed`: degrees per second the pitch returns to its limits at when nothing
    /// is looked at, 0 to 3600; the game takes 60 when absent
    /// ([`pitch_recovery_speed`](Self::pitch_recovery_speed())).
    #[schema(fallback = 60.0, min = 0.0, max = 3600.0)]
    pub pitch_recovery_speed: Option<f32>,
    /// `reference_distance`: the distance in blocks beyond which the turn speed is scaled down;
    /// above 0, absent for no scaling.
    #[schema(above = 0.0)]
    pub reference_distance: Option<f32>,
    /// `pitch_limits`: the allowed pitch range, `{min, max}` (the game's default is
    /// `{min: -90, max: 90}`), kept as written: its bounds are not checked.
    pub pitch_limits: Option<Value>,
}

impl Typed for SphericalLookControl {
    fn check(&mut self, cx: &mut ComponentCheck<'_>) {
        cx.bounds(JsonPath::new(), self);
    }
}

/// `minecraft:time_marker_sensor`: events fired when a world clock's time marker fires.
#[doc(alias = "minecraft:time_marker_sensor")]
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct TimeMarkerSensor {
    /// `triggers`: the markers to listen for; an entry equal to an earlier one is ignored.
    pub triggers: Vec<TimeMarkerTrigger>,
}

impl Typed for TimeMarkerSensor {}

/// One of a [`TimeMarkerSensor`]'s `triggers`.
#[derive(Clone, Debug, PartialEq, Schema)]
pub struct TimeMarkerTrigger {
    /// `clock`: the world clock to listen to.
    pub clock: String,
    /// `time_marker`: the marker on the clock.
    pub time_marker: String,
    /// `on_time_marker`: the event fired on the entity when the marker fires.
    pub on_time_marker: EventTrigger,
}
