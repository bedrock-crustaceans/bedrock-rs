//! `r/21_u9`

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod enums;

#[cfg(feature = "version")]
mod generated;
#[cfg(feature = "version")]
pub use generated::*;
