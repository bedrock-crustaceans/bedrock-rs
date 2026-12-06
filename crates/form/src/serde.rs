//! Reading and writing forms with `serde_json`.

use crate::error::FormError;
use crate::forms::Form;

/// Reads a form from JSON text.
///
/// # Errors
///
/// [`FormError::Serde`] when the text is not JSON or not a form.
pub fn from_str(text: &str) -> Result<Form, FormError> {
    Ok(serde_json::from_str(text)?)
}

/// Writes a form as compact JSON text.
///
/// # Errors
///
/// [`FormError::NotFinite`] when a slider holds NaN or an infinity, which `serde_json` would write
/// as `null`.
pub fn to_string(form: &Form) -> Result<String, FormError> {
    form.check_finite()?;
    Ok(serde_json::to_string(form)?)
}
