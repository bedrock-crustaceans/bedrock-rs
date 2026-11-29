use crate::error::FormError;
use crate::read::{self, Members, try_from_value};
use bedrock_addon_json::Json;
use bedrock_addon_json::{JsonPath, Object};

/// [`Toggle`] represents a switch-like element.
/// Players can turn it either on or off, resulting in a value of `true` when on and `false` when off.
#[derive(Debug, Clone, PartialEq, Json)]
pub struct Toggle {
    /// The text displayed over the toggle element, which may include Minecraft formatting codes.
    pub text: String,
    /// Specifies whether the toggle should be on or off by default.
    pub default: bool,
}

impl Members for Toggle {
    const KEYS: &'static [&'static str] = &["text", "default"];

    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError> {
        Ok(Self {
            text: read::str(object, at, "text")?,
            default: read::bool(object, at, "default")?,
        })
    }
}

try_from_value!(Toggle);
