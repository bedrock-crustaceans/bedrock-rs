use crate::elements::button::Button;

/// [`SimpleForm`] represents a form consisting of a title,
/// body, and a set of buttons beneath the body.
/// These [`Buttons`](Button) can optionally include images alongside them.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "facet", derive(facet::Facet))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[cfg_attr(feature = "facet", facet(deny_unknown_fields))]
pub struct SimpleForm {
    /// Refers to the title.
    pub title: String,
    /// Refers to the body.
    #[cfg_attr(feature = "serde", serde(rename = "content"))]
    #[cfg_attr(feature = "facet", facet(rename = "content"))]
    pub body: String,
    /// Refers to all available buttons. Sequence is maintained.
    pub buttons: Vec<Button>,
}
