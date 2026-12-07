//! `\x7FMCB` binary documents → JSON text.
//!
//! An MCB document is a baked "Minecraft document" `{ format_version, <payload key> }`. Its
//! output here is JSON **text**, written by core's `json` writer from a `Value`, so it reads as
//! a `.json` file does. The text keeps the stored types in the lexical form: a float always
//! gets a fraction or an exponent and an integer never does, so the int/float tag survives the
//! parse.
//!
//! The header is read (magic, the version of the body's layout, payload key). The body is typed per payload: it
//! has no type tags, its fields are in the order of the payload's schema, and a component is
//! keyed by the FNV-1a 32 hash of its name. Each layout is that of the game's own
//! documents, checked against their JSON twins (the loose file of the same path, which each
//! pack ships beside its archive); there is one module per payload. A body is decoded only
//! where those pairs show what every byte is; any other body is `UnsupportedBody`, which the pack layer turns into
//! `unsupported_file_format`.
//!
//! The decoder is picked by the table `ROWS`: payload key, the header versions vanilla bakes it at,
//! decoder. It is not a per-family hook (`Family::MCB`, as the rework plan had it), on purpose:
//! a document is decoded before it is routed, by its own header key (the stack's read path
//! has no collection at hand, the writer's copy of a pack has no family at all), a decoder
//! yields an `McbValue` and needs its baked versions, which a family's version chain does not
//! carry, and a table assembled from the enabled families would stop decoding the documents
//! of a family whose feature is off. Splitting the rows out to the families is behaviour-bearing
//! for that last reason and is not done here.

mod camera;
mod catalog;
mod item;
mod particle;
mod poi;
mod reader;
mod trade;
mod voxel;

use bedrock_addon_json::{EncodeError, Indent, MAX_JSON_DEPTH, Unrepresentable, Value, WriteStyle};

use bedrock_addon_json::{Object, Writing, write_text};

use super::magic::MCB_MAGIC;
use super::{McbFault, StorageError};

/// The header of an MCB document: `\x7FMCB`, u16 major, u16 minor, u16 patch, the empty
/// pre-release and build-metadata strings (a zero byte each), then the payload key with a
/// one-byte length.
///
/// The version names the slice whose layout the body has, and the game loads the body at
/// exactly that version. Up to 1.26.60 the game wrote the source document's `format_version`
/// there (`1.26.10` for a particle); from 1.26.70 it writes the `VERSION` of the newest slice
/// the body was saved as (`1.26.70` for a particle, `1.21.30` for a trade table, `0.0.0` for a
/// camera).
// The layout is the same in every MCB document the game ships (1,055 in the two installs
// 1.26.60 and 1.26.70); `1.26.30` with `minecraft:item` is the form its item files carry. The
// payload key's length is one byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McbHeader<'a> {
    /// Major of the version of the body's layout.
    pub major: u16,
    /// Minor of the version of the body's layout.
    pub minor: u16,
    /// Patch of the version of the body's layout. The file stores a `u16`, as it does for the
    /// major and the minor, and `FormatVersion` holds one: nothing a caller does with the header
    /// needs more.
    pub patch: u16,
    /// The document's payload key (`minecraft:item`, `particle_effect`, …).
    pub payload_key: &'a str,
    /// Where the body starts.
    pub body_offset: usize,
}

impl<'a> McbHeader<'a> {
    /// Reads the header of `bytes`; `Mcb { Header }` when the magic is missing, the header is
    /// cut short, its key is not UTF-8, or the pre-release or build-metadata string of its
    /// version is not empty.
    pub fn parse(bytes: &'a [u8]) -> Result<McbHeader<'a>, StorageError> {
        const HEADER: StorageError = StorageError::Mcb {
            fault: McbFault::Header,
        };
        if !bytes.starts_with(&MCB_MAGIC) {
            return Err(HEADER);
        }
        let fixed = bytes.get(4..13).ok_or(HEADER)?;
        let major = u16::from_le_bytes([fixed[0], fixed[1]]);
        let minor = u16::from_le_bytes([fixed[2], fixed[3]]);
        let patch = u16::from_le_bytes([fixed[4], fixed[5]]);
        // The pre-release and build-metadata strings of the version: empty in every file the
        // game ships. A longer one is read as a malformed header, as the layout after it is
        // not known.
        if fixed[6] != 0 || fixed[7] != 0 {
            return Err(HEADER);
        }
        let key_len = usize::from(fixed[8]);
        let key = bytes.get(13..13 + key_len).ok_or(HEADER)?;
        let payload_key = std::str::from_utf8(key).map_err(|_| HEADER)?;
        Ok(McbHeader {
            major,
            minor,
            patch,
            payload_key,
            body_offset: 13 + key_len,
        })
    }

    /// The version text, `major.minor.patch`, which `to_json_text` writes as the document's
    /// `format_version`: the game reads the body at exactly that version, so the text then reads
    /// at the right slice.
    pub fn format_version(&self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// A decoded MCB value, in the types an MCB body stores.
// No known layout holds a null or a 64-bit float; the writer is ready for both.
#[allow(
    dead_code,
    reason = "no known layout holds a null or a 64-bit float, so only tests build those variants"
)]
#[derive(Clone, Debug, PartialEq)]
pub enum McbValue {
    /// `null`.
    Null,
    /// A boolean.
    Bool(bool),
    /// A signed integer.
    Int(i64),
    /// An unsigned integer.
    UInt(u64),
    /// A 32-bit float, written in its shortest form (`0.1`, not `0.100000001…`).
    F32(f32),
    /// A 64-bit float.
    F64(f64),
    /// A string.
    String(Box<str>),
    /// An array.
    Array(Vec<McbValue>),
    /// An object, members in order.
    Object(Vec<(Box<str>, McbValue)>),
}

/// The JSON text of an MCB document: `{"format_version":"<version>","<payload key>":<body>}`.
/// Fails with `Mcb { Header }` for a bad header, `Mcb { UnsupportedBody }` for a body that is
/// not one of the known layouts, and `Mcb { NonFiniteFloat }` for a float JSON cannot write.
pub fn to_json_text(bytes: &[u8]) -> Result<String, StorageError> {
    let header = McbHeader::parse(bytes)?;
    let body = bytes.get(header.body_offset..).ok_or(reader::UNSUPPORTED)?;
    let body = decode_body(&header, body)?;
    write_json(&McbValue::Object(vec![
        (
            "format_version".into(),
            McbValue::String(header.format_version().into()),
        ),
        (header.payload_key.into(), body),
    ]))
}

/// A body decoder: the bytes after the header to the value of the payload key.
type Decoder = fn(&[u8]) -> Result<McbValue, StorageError>;

/// One payload the game bakes: its key, the header versions vanilla bakes it at (one layout
/// for all of them), and the decoder of that layout.
struct McbRow {
    payload_key: &'static str,
    versions: &'static [(u16, u16, u16)],
    decode: Decoder,
}

/// Every payload with a known layout.
const ROWS: &[McbRow] = &[
    McbRow {
        payload_key: "minecraft:voxel_shape",
        versions: &[(1, 21, 110)],
        decode: voxel::decode,
    },
    McbRow {
        payload_key: "tiers",
        versions: &[(1, 21, 30), (1, 26, 10)],
        decode: trade::decode,
    },
    // Items are baked at 1.26.30, 1.26.40 and 1.26.50 with one layout.
    McbRow {
        payload_key: "minecraft:item",
        versions: &[(1, 26, 30), (1, 26, 40), (1, 26, 50)],
        decode: item::decode,
    },
    // At 1.26.70 only the projectile's `minimum_critical_power` differs.
    McbRow {
        payload_key: "minecraft:item",
        versions: &[(1, 26, 70)],
        decode: item::decode_1_26_70,
    },
    McbRow {
        payload_key: "minecraft:camera_entity",
        versions: &[(0, 0, 0), (1, 26, 10)],
        decode: camera::decode,
    },
    // The Drop 4 experiment's freezing effects are baked at 1.26.50 under the one effect
    // document; the 1.26.70 game bakes every effect at 1.26.70.
    McbRow {
        payload_key: "particle_effect",
        versions: &[
            (1, 20, 80),
            (1, 26, 10),
            (1, 26, 30),
            (1, 26, 50),
            (1, 26, 70),
        ],
        decode: particle::decode,
    },
    // POI documents are baked at 1.26.40.
    McbRow {
        payload_key: "minecraft:poi_block",
        versions: &[(1, 26, 40)],
        decode: poi::decode_type,
    },
    McbRow {
        payload_key: "minecraft:poi_tag",
        versions: &[(1, 26, 40)],
        decode: poi::decode_tag,
    },
    // The crafting catalogue is baked at several versions; the older ones share the 1.21.60 layout.
    McbRow {
        payload_key: "minecraft:crafting_items_catalog",
        versions: &[
            (1, 21, 60),
            (1, 21, 70),
            (1, 21, 110),
            (1, 26, 10),
            (1, 26, 30),
            (1, 26, 40),
            (1, 26, 50),
        ],
        decode: catalog::decode,
    },
];

/// The decoder of `payload_key` at `version`, if vanilla bakes it there.
fn decoder_for(payload_key: &str, version: (u16, u16, u16)) -> Option<Decoder> {
    ROWS.iter()
        .find(|row| row.payload_key == payload_key && row.versions.contains(&version))
        .map(|row| row.decode)
}

/// The body of a document with `header`: the value of its payload key.
///
/// A layout is known for a payload at the header versions vanilla bakes it at (the header's
/// version names the slice whose layout the body has, and a body does not say which layout it
/// is in), so any other payload or version is unsupported.
fn decode_body(header: &McbHeader<'_>, body: &[u8]) -> Result<McbValue, StorageError> {
    let decode = decoder_for(
        header.payload_key,
        (header.major, header.minor, header.patch),
    )
    .ok_or(reader::UNSUPPORTED)?;
    decode(body)
}

/// `value` as compact JSON text, written by core's `json` writer. A float keeps a fraction
/// or an exponent (`1.0`, `-0.0`, `1e300`) and an integer never gets one; a NaN or infinite
/// float is `Mcb { NonFiniteFloat }` and a value nested past `MAX_JSON_DEPTH` is
/// `Mcb { TooDeep }`.
pub fn write_json(value: &McbValue) -> Result<String, StorageError> {
    let value = to_value(value, 0)?;
    let mut out = Vec::new();
    write_text(&value, &mut out, COMPACT, Writing::REAL).map_err(|error| fault(&error))?;
    String::from_utf8(out).map_err(|_| StorageError::Mcb {
        fault: McbFault::UnsupportedBody,
    })
}

/// How the text is laid out: no spaces and no final newline.
const COMPACT: WriteStyle = WriteStyle {
    indent: Indent::Compact,
    trailing_newline: false,
};

/// The `Value` for `value`. An `f32` goes through its own shortest text, so `0.1f32` is
/// `0.1` and not the `f64` that holds the same `f32`.
fn to_value(value: &McbValue, depth: usize) -> Result<Value, StorageError> {
    let too_deep = || StorageError::Mcb {
        fault: McbFault::TooDeep,
    };
    Ok(match value {
        McbValue::Null => Value::NULL,
        McbValue::Bool(value) => Value::from(*value),
        McbValue::Int(value) => Value::from(*value),
        McbValue::UInt(value) => Value::from(*value),
        McbValue::F32(value) => Value::from(*value),
        McbValue::F64(value) => Value::from(*value),
        McbValue::String(text) => Value::from(&**text),
        McbValue::Array(items) => {
            if depth >= MAX_JSON_DEPTH {
                return Err(too_deep());
            }
            Value::Array(
                items
                    .iter()
                    .map(|item| to_value(item, depth + 1))
                    .collect::<Result<Vec<_>, _>>()?,
            )
        }
        McbValue::Object(members) => {
            if depth >= MAX_JSON_DEPTH {
                return Err(too_deep());
            }
            let mut object = Object::new();
            for (key, item) in members {
                object.insert(&**key, to_value(item, depth + 1)?);
            }
            Value::Object(object)
        }
    })
}

/// The storage fault for a writer refusal.
fn fault(error: &EncodeError) -> StorageError {
    StorageError::Mcb {
        fault: match *error {
            EncodeError::NotRepresentable {
                what:
                    Unrepresentable::NaN | Unrepresentable::Infinity | Unrepresentable::NegativeInfinity,
                ..
            } => McbFault::NonFiniteFloat,
            _ => McbFault::TooDeep,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The dispatch as it was written before the table: the oracle the table is held to.
    fn by_match(payload_key: &str, version: (u16, u16, u16)) -> Option<Decoder> {
        match (payload_key, version) {
            ("minecraft:voxel_shape", (1, 21, 110)) => Some(voxel::decode),
            ("tiers", (1, 21, 30) | (1, 26, 10)) => Some(trade::decode),
            ("minecraft:item", (1, 26, 30 | 40 | 50)) => Some(item::decode),
            ("minecraft:item", (1, 26, 70)) => Some(item::decode_1_26_70),
            ("minecraft:camera_entity", (0, 0, 0) | (1, 26, 10)) => Some(camera::decode),
            ("particle_effect", (1, 20, 80) | (1, 26, 10 | 30 | 50 | 70)) => Some(particle::decode),
            ("minecraft:poi_block", (1, 26, 40)) => Some(poi::decode_type),
            ("minecraft:poi_tag", (1, 26, 40)) => Some(poi::decode_tag),
            (
                "minecraft:crafting_items_catalog",
                (1, 21, 60 | 70 | 110) | (1, 26, 10 | 30 | 40 | 50),
            ) => Some(catalog::decode),
            _ => None,
        }
    }

    /// Every key and version the match names, crossed, plus a key and versions it does not
    /// name: the table picks the decoder the match picked, or none where it picked none.
    #[test]
    fn the_table_picks_the_decoder_the_match_picked() {
        let keys = [
            "minecraft:voxel_shape",
            "tiers",
            "minecraft:item",
            "minecraft:camera_entity",
            "particle_effect",
            "minecraft:poi_block",
            "minecraft:poi_tag",
            "minecraft:crafting_items_catalog",
            "minecraft:block",
        ];
        let versions = [
            (0, 0, 0),
            (1, 20, 80),
            (1, 21, 30),
            (1, 21, 60),
            (1, 21, 70),
            (1, 21, 110),
            (1, 26, 10),
            (1, 26, 20),
            (1, 26, 30),
            (1, 26, 40),
            (1, 26, 50),
            (1, 26, 60),
            (1, 26, 70),
        ];
        let mut named = 0;
        for key in keys {
            for version in versions {
                let expected = by_match(key, version);
                let found = decoder_for(key, version);
                named += usize::from(expected.is_some());
                match (expected, found) {
                    (None, None) => {}
                    (Some(expected), Some(found)) => assert!(
                        std::ptr::fn_addr_eq(expected, found),
                        "{key} {version:?}: another decoder"
                    ),
                    _ => panic!(
                        "{key} {version:?}: the match decodes {}, the table {}",
                        expected.is_some(),
                        found.is_some()
                    ),
                }
            }
        }
        // 1 + 2 + 4 + 2 + 5 + 1 + 1 + 7 pairs.
        assert_eq!(named, 23);
    }
}
