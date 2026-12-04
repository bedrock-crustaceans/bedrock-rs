//! `r/26_u4_hotfix4`

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod packets;

#[cfg(feature = "version")]
mod generated;
#[cfg(feature = "version")]
pub use generated::*;
