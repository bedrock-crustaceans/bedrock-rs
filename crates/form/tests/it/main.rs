//! Integration tests for form JSON reading and writing, over every backend the build has.
#[cfg(any(feature = "serde", feature = "facet"))]
mod common;
#[cfg(any(feature = "serde", feature = "facet"))]
mod read;
#[cfg(any(feature = "serde", feature = "facet"))]
mod write;
