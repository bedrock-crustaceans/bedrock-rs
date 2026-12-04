use crate::error::FormError;
use crate::read::{self, Members, try_from_value};
use bedrock_addon_json::Json;
use bedrock_addon_json::{JsonPath, Object};

/// [`StepSlider`] is an element that functions as a slider with multiple selectable options.
/// It effectively merges the characteristics of a dropdown and a slider,
/// appearing like a slider while incorporating features typical of a dropdown.
#[derive(Debug, Clone, PartialEq, Json)]
pub struct StepSlider {
    /// Represents the text displayed over the step slider element.
    /// It may include Minecraft formatting codes.
    pub text: String,
    /// Contains a list of choices that a player can select from.
    #[schema(rename = "steps")]
    pub options: Vec<String>,
    /// Refers to the index in the Options slice designated as the default.
    /// The value at this index within the Options slice will be chosen.
    pub default: i32,
}

impl Members for StepSlider {
    const KEYS: &'static [&'static str] = &["text", "steps", "default"];

    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError> {
        Ok(Self {
            text: read::str(object, at, "text")?,
            options: read::list(object, at, "steps")?,
            default: read::i32(object, at, "default")?,
        })
    }
}

try_from_value!(StepSlider);
