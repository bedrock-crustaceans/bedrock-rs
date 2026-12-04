use crate::elems::button::Button;
use crate::error::FormError;
use crate::read::{self, Members, try_from_value};
use bedrock_addon_json::Json;
use bedrock_addon_json::{JsonPath, Object};

/// [`ModalForm`] represents a modal form.
/// These forms consist of a body containing text and two [`Buttons`](Button) at the bottom,
/// usually labeled "Yes" (`gui.yes` for automatic translation) and "No" (`gui.no` for automatic translation)
/// While the button text can be customized,
/// unlike a [`SimpleForm`](crate::forms::SimpleForm), they cannot include images next to them.
#[derive(Debug, Clone, PartialEq, Json)]
pub struct ModalForm {
    /// Refers to the title.
    pub title: String,
    /// Refers to the body.
    #[schema(rename = "content")]
    pub body: String,
    /// Refers to the first displayed button.
    pub button1: Button,
    /// Refers to the second displayed button.
    pub button2: Button,
}

impl Members for ModalForm {
    const KEYS: &'static [&'static str] = &["title", "content", "button1", "button2"];

    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError> {
        Ok(Self {
            title: read::str(object, at, "title")?,
            body: read::str(object, at, "content")?,
            button1: read::member(object, at, "button1")?,
            button2: read::member(object, at, "button2")?,
        })
    }
}

try_from_value!(ModalForm);
