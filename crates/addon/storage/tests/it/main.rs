//! The containers of `bedrock_addon_storage` through its public API: magic detection, the
//! zip reader and writer, marketplace decryption, `\x7FMCB` documents, and content keys.
//! The brarchive reader and the contents table are tested beside their code, where their
//! test-only accessors are.

mod common;
#[cfg(feature = "encrypted")]
mod encrypted;
mod key;
mod magic;
mod mcb;
#[cfg(feature = "zip")]
mod zip;
