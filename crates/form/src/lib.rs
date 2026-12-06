//! The JSON forms the client renders: [`Form`](forms::Form) and the elements it holds.
//!
//! The JSON is read and written by serde (feature `serde`, on by default) or facet (feature
//! `facet`). Each has its module, [`serde`] and [`facet`], with a `from_str` and a `to_string`;
//! `Form`'s `TryFrom` conversions to and from text use serde when its feature is on and facet
//! otherwise. Both write the same text.
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(
    all(feature = "serde", feature = "facet"),
    allow(
        clippy::unsafe_derive_deserialize,
        reason = "the unsafe methods are facet's derived reflection, which serde's derived `Deserialize` never calls"
    )
)]

pub mod elems;
pub mod error;
#[cfg(feature = "facet")]
pub mod facet;
pub mod forms;
#[cfg(feature = "serde")]
pub mod serde;
