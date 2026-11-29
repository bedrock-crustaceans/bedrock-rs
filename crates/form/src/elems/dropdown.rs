use crate::error::FormError;
use crate::read::{self, Members, try_from_value};
use bedrock_addon_json::Json;
use bedrock_addon_json::{JsonPath, Object};

/// [`Dropdown`] represents a dropdown which, when clicked,
/// opens a window with the options set in the Options field.
#[derive(Debug, Clone, PartialEq, Json)]
pub struct Dropdown {
    /// Refers to the content shown above the dropdown element.
    /// It may include Minecraft formatting codes.
    pub text: String,
    /// Contains a list of choices that a player can select from.
    pub options: Vec<String>,
    /// Refers to the index in the Options slice designated as the default.
    /// The value at this index within the Options slice will be chosen.
    pub default: i32,
}

impl Members for Dropdown {
    const KEYS: &'static [&'static str] = &["text", "options", "default"];

    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError> {
        Ok(Self {
            text: read::str(object, at, "text")?,
            options: read::list(object, at, "options")?,
            default: read::i32(object, at, "default")?,
        })
    }
}

try_from_value!(Dropdown);
