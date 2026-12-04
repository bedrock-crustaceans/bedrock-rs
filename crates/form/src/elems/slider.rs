use crate::error::FormError;
use crate::read::{self, Members, try_from_value};
use bedrock_addon_json::Json;
use bedrock_addon_json::{JsonPath, Object};

/// [`Slider`] represents a slider element,
/// allowing players to move it within its defined range to select a value.
#[derive(Debug, Clone, PartialEq, Json)]
pub struct Slider {
    /// Represents the text displayed over the slider element.
    /// It may include Minecraft formatting codes.
    pub text: String,
    /// Specifies the lowest value that can be selected on the slider.
    pub min: f64,
    /// Specifies the highest value that can be selected on the slider
    pub max: f64,
    /// Determines the amount of space each slider step occupies.
    /// For instance, setting it to 1.0 allows the player to select only whole values.
    #[schema(rename = "step")]
    pub step_size: f64,
    /// Default value filled out for the slider.
    pub default: f64,
}

impl Members for Slider {
    const KEYS: &'static [&'static str] = &["text", "min", "max", "step", "default"];

    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError> {
        Ok(Self {
            text: read::str(object, at, "text")?,
            min: read::f64(object, at, "min")?,
            max: read::f64(object, at, "max")?,
            step_size: read::f64(object, at, "step")?,
            default: read::f64(object, at, "default")?,
        })
    }
}

try_from_value!(Slider);
