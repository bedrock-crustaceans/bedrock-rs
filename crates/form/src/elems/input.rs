use crate::error::FormError;
use crate::read::{self, Members, try_from_value};
use bedrock_addon_json::Json;
use bedrock_addon_json::{JsonPath, Object};

/// [`Input`] represents a text input field element
/// where players can enter text of any length without restrictions.
#[derive(Debug, Clone, PartialEq, Json)]
pub struct Input {
    /// Refers to the content displayed over the input element,
    /// which may include Minecraft formatting codes.
    pub text: String,
    /// Represents the pre-filled value in the input field.
    /// The player can remove this value and enter their own text,
    /// which may include Minecraft formatting codes.
    pub default: String,
    /// Is shown in the input box when no player-entered text is present.
    /// This text can include Minecraft formatting codes.
    pub placeholder: String,
}

impl Members for Input {
    const KEYS: &'static [&'static str] = &["text", "default", "placeholder"];

    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError> {
        Ok(Self {
            text: read::str(object, at, "text")?,
            default: read::str(object, at, "default")?,
            placeholder: read::str(object, at, "placeholder")?,
        })
    }
}

try_from_value!(Input);
