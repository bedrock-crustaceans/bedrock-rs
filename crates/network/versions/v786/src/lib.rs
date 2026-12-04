//! `r/21_u7`

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod enums;
pub mod packets;

#[cfg(feature = "version")]
mod generated;
#[cfg(feature = "version")]
pub use generated::*;
