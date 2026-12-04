//! Versions the modules of `version` are built from.

use bedrock_addon_core::version::{FormatVersion, SemVersion};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub(super) fn sem(text: &str) -> SemVersion {
    SemVersion::parse(text).unwrap_or_else(|| panic!("{text:?} parses"))
}

pub(super) fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

pub(super) const fn fv(major: u16, minor: u16, patch: u16) -> FormatVersion {
    FormatVersion::new(major, minor, patch)
}
