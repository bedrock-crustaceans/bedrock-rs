//! The `entity_client_atomic` family's codes: the game's content-log lines, byte for byte, each a
//! definition beside the rules that raise it. Each id is `entity_client_atomic/<name>`, the name
//! its constant's in lower case.

use bedrock_addon_core::diagnostic::{Class, CodeDef, CodeMeta, Kind};

/// The identifier matches `^(?:.)+:(?:.)+$`: a namespace is required.
pub static NAMESPACE_TEXT: CodeDef<0> = CodeDef::new(
    "entity_client_atomic/namespace_text",
    Kind::InvalidValue,
    Class::Error,
    "identifier has no namespace",
)
.game("string must be prefixed with a namespace (eg. namespace:value)");

/// A number member whose minimum is 0.0, inclusive.
pub static NOT_NEGATIVE_TEXT: CodeDef<0> = CodeDef::new(
    "entity_client_atomic/not_negative_text",
    Kind::InvalidValue,
    Class::Error,
    "number below 0",
)
.game("the input must be a number >= 0");

/// `Json::Reader::parse` refused the file; the argument is the reader's messages. The finding
/// carries them again as its `DiagnosticDetail::Syntax`.
pub static FAILED_TO_PARSE_JSON: CodeDef<1> = CodeDef::new(
    "entity_client_atomic/failed_to_parse_json",
    Kind::Syntax,
    Class::Error,
    "the JSON does not parse: {}",
)
.game("Failed to parse atomic client entity JSON:\n{}");

/// An `animate` entry whose name is no key of `description.animations`; the argument is the
/// name.
pub static ANIMATION_ALIAS_MISSING: CodeDef<1> = CodeDef::new(
    "entity_client_atomic/animation_alias_missing",
    Kind::InvalidReference,
    Class::Error,
    "animate entry {} names no animation",
)
.game("Animation alias '{}' in description.scripts.animate does not reference an entry in description.animations.");

/// The closing line of a file whose scripts do not compile or whose `animate` names no
/// animation: the file is dropped. The argument is the identifier.
pub static CONTAINS_INVALID_MOLANG: CodeDef<1> = CodeDef::new(
    "entity_client_atomic/contains_invalid_molang",
    Kind::Closing,
    Class::Error,
    "the entity {} has invalid scripts",
)
.game("Atomic client entity '{}' contains invalid Molang scripts or animation aliases. Review the preceding diagnostics and ensure scripts.animate aliases match description.animations.");

/// Every definition of this module.
pub static ALL: &[&CodeMeta] = &[
    NAMESPACE_TEXT.meta(),
    NOT_NEGATIVE_TEXT.meta(),
    FAILED_TO_PARSE_JSON.meta(),
    ANIMATION_ALIAS_MISSING.meta(),
    CONTAINS_INVALID_MOLANG.meta(),
];
