//! Reading [`SoundMetadataFile`]: what is told of a text that is not parsed, and the one struct's
//! `VersionStruct`, its payload read strictly by core's reader (`versioning::read_payload`) under
//! the slice's reading.

use super::{MetadataFamily, SoundMetadataFile, V1_26_60};
use bedrock_addon_core::diagnostic::{Diagnostic, Diagnostics, codes as core_codes};
use bedrock_addon_core::version::{FormatVersion, FormatVersionInput, PickedVersion};
use bedrock_addon_core::versioning::{
    ParseCx, Selection, VersionStruct, Versioned, no_parser_version, read_payload, select,
    write_payload,
};
use bedrock_addon_json::{EncodeError, JsonPath, JsonSlice, Prepared, Value};

const VERSION_KEY: &str = "\"format_version\"";

/// The finding of a file whose text the game does not parse; `None` for one it parses.
///
/// The loader picks the version out of the raw text before anything else: it takes the first
/// `"format_version"`, the value after the next `:`, cut at the next `,` or `}` (an array after
/// its `]`). With no such key, with a value it cannot read (one nothing ends included) or with a
/// version below the slice, it keeps the text as it is, so nothing else wrong with it is told.
pub(crate) fn unparsed(bytes: &[u8]) -> Option<Diagnostic> {
    // Bytes that are no text are the generic read's to reject.
    let text = Prepared::new(bytes).ok()?;
    let at_version = || JsonPath::of_keys(["format_version"]);
    let malformed = || Some(Diagnostic::of(&core_codes::MALFORMED_FORMAT_VERSION).at(at_version()));
    let Some((_, after_key)) = text.as_str().split_once(VERSION_KEY) else {
        return Some(Diagnostic::of(&core_codes::NO_VALID_VERSION));
    };
    let value = after_key
        .split_once(':')
        .map(|(_, value)| value.trim_start_matches([' ', '\t', '\n', '\r']));
    let Some(value) = value.and_then(|value| {
        let end = if value.starts_with('[') {
            value.find(']')? + 1
        } else {
            value.find([',', '}'])?
        };
        value.get(..end)
    }) else {
        return malformed();
    };
    // The cut value is read as every document input's is.
    match FormatVersionInput::pick(&format!("{VERSION_KEY}:{value}}}")) {
        PickedVersion::Version { input, written } => {
            (select::<MetadataFamily>(&input) == Selection::BelowFloor).then(|| {
                let version = no_parser_version(&input, &written);
                Diagnostic::of(core_codes::NO_PARSER_FOR_VERSION.with([version])).at(at_version())
            })
        }
        _ => malformed(),
    }
}

impl Versioned for SoundMetadataFile {
    const VERSION: FormatVersion = V1_26_60;
}

impl VersionStruct for SoundMetadataFile {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        read_payload(payload, cx, d)
    }

    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(self)
    }
}
