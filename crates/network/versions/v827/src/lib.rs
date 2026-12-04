//! `r/21_u10`

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod enums;
pub mod packets;
pub mod types;

#[cfg(feature = "version")]
mod generated;
#[cfg(feature = "version")]
pub use generated::*;
