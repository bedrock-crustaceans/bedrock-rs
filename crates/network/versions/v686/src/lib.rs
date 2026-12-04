//! `r/21_u0` (hotfix)

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod packets;

#[cfg(feature = "version")]
mod generated;
#[cfg(feature = "version")]
pub use generated::*;
