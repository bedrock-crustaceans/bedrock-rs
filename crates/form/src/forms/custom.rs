use crate::elems::Element;

/// [`CustomForm`] represents a form that can be sent to a player,
/// containing fields that the player may fill out.
/// All possible fields are in the [`Element`] enum.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "facet", derive(facet::Facet))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[cfg_attr(feature = "facet", facet(deny_unknown_fields))]
pub struct CustomForm {
    /// Refers to the title.
    pub title: String,
    /// All elements in the [`CustomForm`](CustomForm). Sequence is maintained.
    #[cfg_attr(feature = "serde", serde(rename = "content"))]
    #[cfg_attr(feature = "facet", facet(rename = "content"))]
    pub elements: Vec<Element>,
}
