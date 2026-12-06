//! The backends a test runs every form through.

use bedrock_form::error::FormError;
use bedrock_form::forms::Form;

pub type Read = fn(&str) -> Result<Form, FormError>;
pub type Write = fn(&Form) -> Result<String, FormError>;

/// A JSON backend of the crate, as its feature names it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Backend {
    #[cfg(feature = "serde")]
    Serde,
    #[cfg(feature = "facet")]
    Facet,
}

impl Backend {
    /// Every backend this build has.
    pub fn all() -> Vec<Self> {
        vec![
            #[cfg(feature = "serde")]
            Self::Serde,
            #[cfg(feature = "facet")]
            Self::Facet,
        ]
    }

    pub fn read(self) -> Read {
        match self {
            #[cfg(feature = "serde")]
            Self::Serde => bedrock_form::serde::from_str,
            #[cfg(feature = "facet")]
            Self::Facet => bedrock_form::facet::from_str,
        }
    }

    pub fn write(self) -> Write {
        match self {
            #[cfg(feature = "serde")]
            Self::Serde => bedrock_form::serde::to_string,
            #[cfg(feature = "facet")]
            Self::Facet => bedrock_form::facet::to_string,
        }
    }
}
