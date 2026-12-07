//! The `shifts` family's codes: the game's content-log lines, each a definition beside the rules
//! that raise it. Each id is `shifts/<name>`, the name its constant's in lower case.

use bedrock_addon_core::diagnostic::{Class, CodeDef, CodeMeta, Kind};

/// The namespace constraint's text for a collection without `namespace:value`.
pub static NEEDS_NAMESPACE: CodeDef<0> = CodeDef::new(
    "shifts/needs_namespace",
    Kind::Identifier,
    Class::Error,
    "shift collection without a namespace",
)
.game("string must be prefixed with a namespace (eg. namespace:value)");

/// The namespace constraint's text for a user pack's collection in the `minecraft` namespace;
/// the argument is the namespace as written.
pub static INVALID_NAMESPACE: CodeDef<1> = CodeDef::new(
    "shifts/invalid_namespace",
    Kind::Identifier,
    Class::Error,
    "shift collection in the {} namespace",
)
.game("string has invalid namespace ({})");

/// A collection name that an earlier pack or entry registered already: the later one replaces
/// it whole (the game logs it at its information level, which a finding of this class is
/// raised at: `Severity::Info`); the argument is the collection.
pub static OVERRIDDEN: CodeDef<1> = CodeDef::new(
    "shifts/overridden",
    Kind::Overridden,
    Class::Warning,
    "shift collection {} replaced by a later one",
)
.game("Shift collection '{}' overridden by higher priority pack");

/// The line after a pack's `shifts.json` that did not load: the pack's collections are dropped;
/// the argument is the pack's name and version, `<name>_<version>`.
pub static FAILED_TO_LOAD: CodeDef<1> = CodeDef::new(
    "shifts/failed_to_load",
    Kind::Closing,
    Class::Error,
    "shifts.json of pack {} failed to load",
)
.game("Failed to load shifts.json from pack '{}'");

/// Every definition of this module.
pub static ALL: &[&CodeMeta] = &[
    NEEDS_NAMESPACE.meta(),
    INVALID_NAMESPACE.meta(),
    OVERRIDDEN.meta(),
    FAILED_TO_LOAD.meta(),
];
