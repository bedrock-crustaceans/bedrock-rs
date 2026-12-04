//! Every document that loads is writable, and no value is rewritten or dropped in silence.
//!
//! Two probes of that invariant: `writable::newest` over documents of the newest format, one
//! test per document type, and `writable::legacy` over the documents an upgrade step or a
//! legacy reader starts from, one test per family with an upgrade chain or a legacy reader.
//! `places` is what both read a text with. The tests take minutes each; nextest runs each in a
//! process of its own, within the timeout of `.config/nextest.toml`.

mod legacy;
mod newest;
mod places;
