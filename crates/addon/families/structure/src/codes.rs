//! The structure family's codes: the game's content-log lines of the structure loader, byte for byte.

use bedrock_addon_core::diagnostic::{Class, CodeDef, CodeMeta, Kind};

/// The bytes are not an NBT compound; the argument is `format_version`, and the finding carries
/// the reader's message as its `DiagnosticDetail::Syntax`.
pub static NOT_NBT: CodeDef<1> = CodeDef::new(
    "structure/not_nbt",
    Kind::Syntax,
    Class::Error,
    "the file is not an NBT compound",
)
.game("\"{}\" field, a required field, is missing from the structure.");

/// A required field is missing.
pub static REQUIRED: CodeDef<1> = CodeDef::new(
    "structure/required",
    Kind::MissingRequired,
    Class::Error,
    "the required field {} is missing",
)
.game("\"{}\" field, a required field, is missing from the structure.");

/// `format_version` is above the current version.
pub static LARGER_VERSION: CodeDef<3> = CodeDef::new(
    "structure/larger_version",
    Kind::UnsupportedVersion,
    Class::Error,
    "{} is above the current version {} (got {})",
)
.game("\"{}\" field has a value larger than the current version.  We expect a format version with a value at most {} and got {}.");

/// `format_version` is below 0.
pub static SMALLER_VERSION: CodeDef<3> = CodeDef::new(
    "structure/smaller_version",
    Kind::UnsupportedVersion,
    Class::Error,
    "{} is below the current version {} (got {})",
)
.game("\"{}\" field has a value smaller than the current version.  We expect a format version with a value at most {} and got {}.");

/// A field is not an Int.
pub static NOT_AN_INTEGER: CodeDef<1> = CodeDef::new(
    "structure/not_an_integer",
    Kind::InvalidValue,
    Class::Error,
    "{} is not an integer",
)
.game("\"{}\" field is not an integer.");

/// An Int is outside its valid range.
pub static INVALID_VALUE: CodeDef<4> = CodeDef::new(
    "structure/invalid_value",
    Kind::InvalidValue,
    Class::Error,
    "{} has the invalid value {} (valid: {} to {})",
)
.game("\"{}\" field has an invalid value of {}. Valid values are {} and up to {}.");

/// `size` or `structure_world_origin` does not have 3 elements.
pub static THREE_ELEMENTS: CodeDef<1> = CodeDef::new(
    "structure/three_elements",
    Kind::InvalidValue,
    Class::Error,
    "{} does not have 3 elements",
)
.game("The \"{}\" field expects 3 elements.");

/// `size` has a negative value.
pub static NEGATIVE: CodeDef<1> = CodeDef::new(
    "structure/negative",
    Kind::InvalidValue,
    Class::Error,
    "{} has a negative value",
)
.game("The \"{}\" field shouldn't have any negative values.");

/// `compression` is present and not an Int.
pub static COMPRESSION_NOT_AN_INTEGER: CodeDef<0> = CodeDef::new(
    "structure/compression_not_an_integer",
    Kind::WrongType,
    Class::Error,
    "compression is not an integer",
)
.game("Structure compression must be an integer: 0 (none) or 1 (zlib).");

/// `compression` is an Int other than 0 and 1.
pub static UNSUPPORTED_COMPRESSION: CodeDef<0> = CodeDef::new(
    "structure/unsupported_compression",
    Kind::InvalidValue,
    Class::Error,
    "compression is neither 0 nor 1",
)
.game("Structure compression must be 0 (none) or 1 (zlib).");

/// `compression` is 1 and `structure` is not a non-empty `ByteArray` that inflates.
pub static INVALID_ZLIB: CodeDef<0> = CodeDef::new(
    "structure/invalid_zlib",
    Kind::InvalidValue,
    Class::Error,
    "the compressed structure is not a zlib stream",
)
.game("Invalid zlib-compressed structure.");

/// The stream inflates to bytes that are not exactly one NBT compound.
pub static INVALID_ZLIB_NBT: CodeDef<0> = CodeDef::new(
    "structure/invalid_zlib_nbt",
    Kind::InvalidValue,
    Class::Error,
    "the compressed structure is not one NBT compound",
)
.game("Zlib-compressed structure does not contain a valid NBT compound.");

/// The stream inflates to more than
/// [`Structure::MAX_INFLATED_BYTES`](crate::Structure::MAX_INFLATED_BYTES); the game has no
/// limit, so this finding is the crate's own.
pub static INFLATED_TOO_LARGE: CodeDef<0> = CodeDef::new(
    "structure/inflated_too_large",
    Kind::OutOfRange,
    Class::Error,
    "Zlib decompression exceeded the maximum allowed output size.",
);

/// A format 1 `block_indices` does not hold 2 arrays.
pub static TWO_ARRAYS: CodeDef<3> = CodeDef::new(
    "structure/two_arrays",
    Kind::InvalidValue,
    Class::Error,
    "{} of format version {} holds {} arrays, not 2",
)
.game("The \"{}\" field should be an array with 2 arrays for format version {} and instead we have {} arrays.");

/// A format 2 `block_indices` does not hold 1 or 2 arrays.
pub static ONE_OR_TWO_ARRAYS: CodeDef<2> = CodeDef::new(
    "structure/one_or_two_arrays",
    Kind::InvalidValue,
    Class::Error,
    "{} holds {} arrays, not 1 or 2",
)
.game("The \"{}\" field should be an array with 1 or 2 arrays and instead we have {} arrays.");

/// The first `block_indices` array is missing or not a list.
pub static FIRST_ARRAY: CodeDef<1> = CodeDef::new(
    "structure/first_array",
    Kind::InvalidValue,
    Class::Error,
    "the first array of {} is missing or not a list",
)
.game("The \"{}\" field's first array is either missing or not a list.");

/// The `block_indices` arrays differ in size.
pub static SAME_SIZE: CodeDef<1> = CodeDef::new(
    "structure/same_size",
    Kind::InvalidValue,
    Class::Error,
    "the arrays of {} differ in size",
)
.game("The \"{}\" field's arrays need to both be the same size.");

/// `block_indices` does not hold one element per position of `size`.
pub static VOLUME: CodeDef<2> = CodeDef::new(
    "structure/volume",
    Kind::InvalidValue,
    Class::Error,
    "{} does not hold one element per position of {}",
)
.game("The \"{}\" field should have as many elements as defined by the \"{}\" field.");

/// An element of a palette map is not a compound.
pub static COMPOUND_ELEMENTS: CodeDef<1> = CodeDef::new(
    "structure/compound_elements",
    Kind::InvalidValue,
    Class::Error,
    "an element of {} is not a compound",
)
.game("Expected a compound tag when parsing elements of \"{}\" field.");

/// A `block_palette` entry is not a compound.
pub static INVALID_BLOCK: CodeDef<2> = CodeDef::new(
    "structure/invalid_block",
    Kind::InvalidValue,
    Class::Error,
    "the palette entry {} of {} is not a compound",
)
.game("At index {} while reading \"{}\", we found an invalid block in the palette, we were expecting a compound tag here.");

/// A `block_position_data` key is not a decimal number.
pub static NOT_A_NUMBER: CodeDef<2> = CodeDef::new(
    "structure/not_a_number",
    Kind::InvalidValue,
    Class::Error,
    "a key of {} is not a number: {}",
)
.game("Expected a string formatted as a number when parsing contents of the \"{}\" field, but got \"{}\"");

/// A `block_position_data` value is not a compound.
pub static COMPOUND_VALUE: CodeDef<2> = CodeDef::new(
    "structure/compound_value",
    Kind::InvalidValue,
    Class::Error,
    "the value of {} at {} is not a compound",
)
.game("Expected a compound tag when parsing elements of \"{}\" field at the value for \"{}\".");

/// `block_entity_data` is not a compound.
pub static COMPOUND_FIELD: CodeDef<1> = CodeDef::new(
    "structure/compound_field",
    Kind::InvalidValue,
    Class::Error,
    "{} is not a compound",
)
.game("Expected a compound tag for the \"{}\" field.");

/// `tick_queue_data` is not a list.
pub static LIST_FIELD: CodeDef<1> = CodeDef::new(
    "structure/list_field",
    Kind::InvalidValue,
    Class::Error,
    "{} is not a list",
)
.game("Expected a list tag for the \"{}\" field.");

/// A `tick_queue_data` element is not a compound.
pub static COMPOUND_AT: CodeDef<2> = CodeDef::new(
    "structure/compound_at",
    Kind::InvalidValue,
    Class::Error,
    "the element {} of {} is not a compound",
)
.game("Expected a compound tag at index {} when parsing elements of \"{}\" field.");

/// An `entities` element is not a compound.
pub static INVALID_ENTITY: CodeDef<2> = CodeDef::new(
    "structure/invalid_entity",
    Kind::InvalidValue,
    Class::Error,
    "the entity {} of {} is not a compound",
)
.game("At index {} while reading \"{}\", we found an invalid entity in the list of entities.");

/// A structure is looked up by an identifier without a namespace.
pub static NOT_NAMESPACED: CodeDef<1> = CodeDef::new(
    "structure/not_namespaced",
    Kind::Identifier,
    Class::Error,
    "the structure {} has no namespace",
)
.game("Structure '{}' must be prefixed by a namespace");

pub static ALL: &[&CodeMeta] = &[
    NOT_NBT.meta(),
    REQUIRED.meta(),
    LARGER_VERSION.meta(),
    SMALLER_VERSION.meta(),
    NOT_AN_INTEGER.meta(),
    INVALID_VALUE.meta(),
    THREE_ELEMENTS.meta(),
    NEGATIVE.meta(),
    COMPRESSION_NOT_AN_INTEGER.meta(),
    UNSUPPORTED_COMPRESSION.meta(),
    INVALID_ZLIB.meta(),
    INVALID_ZLIB_NBT.meta(),
    INFLATED_TOO_LARGE.meta(),
    TWO_ARRAYS.meta(),
    ONE_OR_TWO_ARRAYS.meta(),
    FIRST_ARRAY.meta(),
    SAME_SIZE.meta(),
    VOLUME.meta(),
    COMPOUND_ELEMENTS.meta(),
    INVALID_BLOCK.meta(),
    NOT_A_NUMBER.meta(),
    COMPOUND_VALUE.meta(),
    COMPOUND_FIELD.meta(),
    LIST_FIELD.meta(),
    COMPOUND_AT.meta(),
    INVALID_ENTITY.meta(),
    NOT_NAMESPACED.meta(),
];
