/// [`Label`] represents a static text box on a form.
/// It is used purely for displaying text and does not accept any player input.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "facet", derive(facet::Facet))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[cfg_attr(feature = "facet", facet(deny_unknown_fields))]
pub struct Label {
    /// Represents the [`Label's`](Label) content, which may include Minecraft formatting codes.
    pub text: String,
}
