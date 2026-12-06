//! Reading and writing forms with `facet-json`, which reads more texts than `serde_json` does:
//! the [crate docs](crate) list them.

use crate::error::FormError;
use crate::forms::Form;

/// Reads a form from JSON text.
///
/// # Errors
///
/// [`FormError::FacetRead`] when the text is not JSON or not a form.
pub fn from_str(text: &str) -> Result<Form, FormError> {
    Ok(facet_json::from_str(text)?)
}

/// Writes a form as compact JSON text.
///
/// # Errors
///
/// [`FormError::NotFinite`] when a slider holds NaN or an infinity, which `facet-json` would write
/// as `null`; [`FormError::FacetWrite`] when `facet-json` cannot write it.
pub fn to_string(form: &Form) -> Result<String, FormError> {
    form.check_finite()?;
    Ok(facet_json::to_string(form)?)
}
