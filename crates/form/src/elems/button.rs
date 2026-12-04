use crate::error::FormError;
use crate::read::{self, Members, try_from_value};
use bedrock_addon_json::Json;
use bedrock_addon_json::{JsonPath, Object};

/// [`Button`] signifies a button incorporated into a [`SimpleForm`](crate::forms::simple::SimpleForm)
/// or [`ModalForm`](crate::forms::modal::ModalForm) form.
/// This button features text and may optionally include an image,
/// which can be sourced from a website or the game's local assets.
#[derive(Debug, Clone, PartialEq, Json)]
pub struct Button {
    /// Contains the text shown on the button.
    /// It can include Minecraft formatting codes and may contain newlines.
    pub text: String,
    /// Holds an optional image for the button.
    pub image: Option<ButtonImage>,
}

/// An image for a [`Button`].
/// Can either be an url or a path to a resource location.
#[derive(Debug, Clone, PartialEq, Json)]
#[repr(u8)]
#[schema(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ButtonImage {
    /// Refers to an image stored at the given resource location in the local game/texture packs.
    Path(String),
    /// Refers to an image stored at the given url.
    Url(String),
}

impl Members for Button {
    const KEYS: &'static [&'static str] = &["text", "image"];

    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError> {
        Ok(Self {
            text: read::str(object, at, "text")?,
            image: read::opt(object, at, "image")?,
        })
    }
}

impl Members for ButtonImage {
    const KEYS: &'static [&'static str] = &["type", "data"];

    fn from_members(object: &Object, at: &JsonPath) -> Result<Self, FormError> {
        let kind = read::tag(object, at, &["path", "url"])?;
        let data = read::str(object, at, "data")?;
        Ok(if kind == "path" {
            Self::Path(data)
        } else {
            Self::Url(data)
        })
    }
}

try_from_value!(Button, ButtonImage);
