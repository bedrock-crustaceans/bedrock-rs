//! The Molang version of an item's expressions is the window of its `format_version`.

use bedrock_addon_core::molang::{MolangVersion, RawVersion, format_molang_version};
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput};

use crate::item::common::*;

#[test]
fn the_molang_version_is_the_format_version_window() {
    let window = |version: Option<FormatVersion>| {
        format_molang_version(&FormatVersionInput {
            version,
            beta_literal: false,
            prerelease: false,
        })
    };
    // "1.10" is 1.10.0, a missing version 0.0.0 (the loader's effective version)
    let ten = loads(&item("1.10", "demo:x", ""), &third_party());
    assert_eq!(
        window(Some(ten.version().effective)),
        RawVersion::from(MolangVersion::V0)
    );
    assert_eq!(
        window(Some(FormatVersion::new(1, 20, 50))),
        RawVersion::from(MolangVersion::V11)
    );
    assert_eq!(
        window(Some(FormatVersion::new(0, 0, 0))),
        RawVersion::from(MolangVersion::V0)
    );
    assert_ne!(
        window(Some(FormatVersion::new(1, 10, 0))),
        RawVersion::from(MolangVersion::Invalid)
    );
}
