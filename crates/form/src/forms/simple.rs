use crate::elems::button::Button;
use crate::error::FormError;
use crate::read::{self, Members, try_from_value};
use bedrock_addon_json::Json;
use bedrock_addon_json::{JsonPath, Object};

/// [`SimpleForm`] represents a form consisting of a title,
/// body, and a set of buttons beneath the body.
/// These [`Buttons`](Button) can optionally include images alongside them.
#[derive(Debug, Clone, PartialEq, Json)]
pub struct SimpleForm {
    /// Refers to the title.
    pub title: String,
    /// Refers to the body.
    #[schema(rename = "content")]
    pub body: String,
    /// Refers to all available buttons. Sequence is maintained.
    pub buttons: Vec<Button>,
}

impl Members for SimpleForm {
    const KEYS: &'static [&'static str] = &["title", "content", "buttons"];

    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError> {
        Ok(Self {
            title: read::str(object, at, "title")?,
            body: read::str(object, at, "content")?,
            buttons: read::list(object, at, "buttons")?,
        })
    }
}

try_from_value!(SimpleForm);
