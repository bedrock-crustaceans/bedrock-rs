use crate::error::FormError;
use crate::read::{self, Members, try_from_value};
use bedrock_addon_json::Json;
use bedrock_addon_json::{JsonPath, Object};

/// [`Label`] represents a static text box on a form.
/// It is used purely for displaying text and does not accept any player input.
#[derive(Debug, Clone, PartialEq, Json)]
pub struct Label {
    /// Represents the [`Label's`](Label) content, which may include Minecraft formatting codes.
    pub text: String,
}

impl Members for Label {
    const KEYS: &'static [&'static str] = &["text"];

    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError> {
        Ok(Self {
            text: read::str(object, at, "text")?,
        })
    }
}

try_from_value!(Label);
