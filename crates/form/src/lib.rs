//! The JSON forms the client renders: [`Form`](forms::Form) and the elements it holds.
//!
//! The JSON is read and written by serde (feature `serde`, on by default) or facet (feature
//! `facet`). Each has its module, [`serde`] and [`facet`], with a `from_str` and a `to_string`;
//! `Form`'s `TryFrom` conversions to and from text use serde when its feature is on and facet
//! otherwise. A crate that wants facet alone turns off the default features.
//!
//! Both write the same text, but they do not read the same texts. `serde_json` is strict JSON and
//! refuses any member a form has no place for. `facet-json` takes texts `serde_json` refuses: a
//! trailing comma, a duplicate key, a string or `null` where a number goes, a number for a
//! string, and an unknown member beside the `type` tag of a form, an element or a button image.
//! It reads `1e999` as an infinity, which a write then refuses.
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(
    all(feature = "serde", feature = "facet"),
    allow(
        clippy::unsafe_derive_deserialize,
        reason = "the unsafe methods are facet's derived reflection, which serde's derived `Deserialize` never calls"
    )
)]

pub mod elements;
pub mod error;
#[cfg(feature = "facet")]
#[cfg_attr(docsrs, doc(cfg(feature = "facet")))]
pub mod facet;
pub mod forms;
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub mod serde;
