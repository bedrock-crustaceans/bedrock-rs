//! Reading [`ShiftsFile`]: the one struct's `VersionStruct`, its payload read by core's reader
//! (`versioning::read_payload`) under the slice's reading.

use super::{FLOOR, ShiftsFile};
use bedrock_addon_core::diagnostic::Diagnostics;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    ParseCx, VersionStruct, Versioned, read_payload, write_payload,
};
use bedrock_addon_json::{EncodeError, JsonSlice, Value};

impl Versioned for ShiftsFile {
    const VERSION: FormatVersion = FLOOR;
}

impl VersionStruct for ShiftsFile {
    fn parse(payload: JsonSlice<'_>, cx: &ParseCx<'_>, d: &mut Diagnostics) -> Option<Self> {
        read_payload(payload, cx, d)
    }

    fn write(&self) -> Result<Value, EncodeError> {
        write_payload(self)
    }
}
