use thiserror::Error;

/// Why a form could not be read from JSON or written as JSON.
///
/// The variants a backend gives exist only under its feature: [`Serde`](Self::Serde) under
/// `serde`, [`FacetRead`](Self::FacetRead) and [`FacetWrite`](Self::FacetWrite) under `facet`.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum FormError {
    /// `serde_json` refused the text, or could not write the form.
    #[cfg(feature = "serde")]
    #[error("serde_json: {0}")]
    Serde(#[from] serde_json::Error),
    /// `facet-json` refused the text.
    #[cfg(feature = "facet")]
    #[error("facet-json could not read the form: {0}")]
    FacetRead(#[from] facet_json::DeserializeError),
    /// `facet-json` could not write the form.
    #[cfg(feature = "facet")]
    #[error("facet-json could not write the form: {0}")]
    FacetWrite(#[from] facet_format::SerializeError<facet_json::JsonSerializeError>),
    /// A slider of a custom form holds NaN or an infinity, which JSON cannot spell.
    #[error("element {element} of the form is a slider holding a number JSON cannot spell")]
    NotFinite {
        /// The index of the slider among the form's elements.
        element: usize,
    },
}
