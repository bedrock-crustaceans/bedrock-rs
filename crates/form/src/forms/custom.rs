use crate::elems::Element;
use crate::error::FormError;
use crate::read::{self, Members, try_from_value};
use bedrock_addon_json::Json;
use bedrock_addon_json::{JsonPath, Object};

/// [`CustomForm`] represents a form that can be sent to a player,
/// containing fields that the player may fill out.
/// All possible fields are in the [`Element`] enum.
#[derive(Debug, Clone, PartialEq, Json)]
pub struct CustomForm {
    /// Refers to the title.
    pub title: String,
    /// All elements in the [`CustomForm`](CustomForm). Sequence is maintained.
    #[schema(rename = "content")]
    pub elements: Vec<Element>,
}

impl Members for CustomForm {
    const KEYS: &'static [&'static str] = &["title", "content"];

    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError> {
        Ok(Self {
            title: read::str(object, at, "title")?,
            elements: read::list(object, at, "content")?,
        })
    }
}

try_from_value!(CustomForm);
