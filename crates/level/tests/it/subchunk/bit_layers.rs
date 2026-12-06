//! Every `0x2f` `SubChunk` record of every fixture world and the 1.26 seed world, read through
//! the public API:
//!
//! - A zero-bits-per-index layer is "header byte, then exactly one NBT compound" (no palette
//!   length word, no index words); every real occurrence decodes and re-encodes to an equal
//!   value.
//! - The `0x7f` inherit header never appears on a block or liquid layer.
//! - Widths 3, 5 and 6 (whose packed words do not divide 4096 evenly) occur in real data, and
//!   a sample of such records round-trips to an equal value, unpacked greedily and lazily.
//! - Every real layer's header is already the minimal width for its palette size, so
//!   `BitArray::to_disk` deriving the width instead of retaining it changes nothing.
//! - Every record decodes. Re-encoding reproduces every record byte for byte except exactly
//!   20 3-bit records (in `v1_16`, `v1_17_20_caves_and_cliffs`, `v1_17_40` and `v1_18`) whose
//!   packed index words carry non-zero padding bits, which the codec never reads or writes;
//!   the palette bytes (field order of modern and legacy entries alike) always match.

use crate::common as support;
use crate::common::bit_packing::{minimal_width, pack_indices};

use super::entries::legacy_entry_bytes;

use std::collections::BTreeMap;
use std::io::{Cursor, Seek};

use bedrock_level::key::{Key, KeyVariant};
use bedrock_level::subchunk::SubChunk;
use bedrock_level::{Greedy, Lazy, UnpackingMethod};
use byteorder::ReadBytesExt;

/// Calls `visit` with the world's name and the value of every `0x2f` record of every world in
/// the corpus.
fn for_each_subchunk_record(mut visit: impl FnMut(&str, &[u8])) {
    for (name, _tmp, db) in support::open_all_worlds() {
        let mut keys = db.keys().unwrap();
        for kv in &mut keys {
            let mut key_buf = Cursor::new(kv.key());
            let Ok(key) = Key::deserialize(&mut key_buf) else {
                continue;
            };
            if let KeyVariant::SubChunk { .. } = key.data {
                visit(&name, &kv.value());
            }
        }
    }
}

/// Header bytes of every layer in one subchunk record, in order: the value after `>> 1`.
/// A zero-bit header is followed by exactly one NBT compound and no count word, so the walk
/// skips past it and keeps going (a subchunk can have a zero-bit block layer followed by a
/// zero-bit liquid layer). An inherit header has no layout to skip, so the walk stops there.
fn layer_headers(value: &[u8]) -> Vec<u8> {
    let mut headers = Vec::new();
    let mut r = Cursor::new(value);
    let Ok(version) = r.read_u8() else {
        return headers;
    };
    let layer_count = if version == 1 {
        1
    } else {
        match r.read_u8() {
            Ok(v) => v,
            Err(_) => return headers,
        }
    };
    if version == 9 && r.read_i8().is_err() {
        return headers;
    }

    for _ in 0..layer_count {
        let Ok(header) = r.read_u8() else {
            return headers;
        };
        let bits = header >> 1;
        headers.push(bits);

        if bits == 0x7f {
            return headers;
        }
        if bits == 0 {
            if nbtx::from_le_bytes::<nbtx::Value>(&mut r).is_err() {
                return headers;
            }
            continue;
        }

        let per_word = 32u32 / u32::from(bits);
        let word_count = 4096u32.div_ceil(per_word);
        if r.seek_relative(i64::from(word_count) * 4).is_err() {
            return headers;
        }
        let Ok(len) = r.read_u32::<byteorder::LittleEndian>() else {
            return headers;
        };
        for _ in 0..len {
            if nbtx::from_le_bytes::<nbtx::Value>(&mut r).is_err() {
                return headers;
            }
        }
    }

    headers
}

/// Decodes, re-encodes, and decodes again, checking the two decoded values are equal.
fn round_trips_to_an_equal_value<M: UnpackingMethod>(source: &str, value: &[u8], bits: u8) {
    let chunk = SubChunk::from_disk::<M, _>(&mut Cursor::new(value))
        .unwrap_or_else(|e| panic!("{source}: failed to decode a {bits}-bit record: {e}"));

    let mut out = Cursor::new(Vec::new());
    chunk
        .to_disk::<M, _>(&mut out)
        .unwrap_or_else(|e| panic!("{source}: failed to re-encode a {bits}-bit record: {e}"));
    let out = out.into_inner();

    let chunk2 =
        SubChunk::from_disk::<M, _>(&mut Cursor::new(out.as_slice())).unwrap_or_else(|e| {
            panic!("{source}: failed to decode the re-encoded {bits}-bit record: {e}")
        });

    assert_eq!(
        chunk, chunk2,
        "{source}: {bits}-bit record did not round-trip to an equal value"
    );
}

/// Every zero-bit layer is in the 1.26 seed world, `v1_18` or `v1_19_30` (11, 11 and 1 of them),
/// and each one's record decodes and re-encodes to an equal value.
#[test]
fn zero_bit_layers_decode_and_round_trip_to_an_equal_value() {
    let mut by_source = BTreeMap::<String, u64>::new();
    for_each_subchunk_record(|source, value| {
        for bits in layer_headers(value) {
            if bits == 0 {
                *by_source.entry(source.to_string()).or_insert(0) += 1;
                round_trips_to_an_equal_value::<Greedy>(source, value, 0);
            }
        }
    });

    assert_eq!(
        by_source,
        BTreeMap::from([
            ("1_26_seed".to_string(), 11),
            ("v1_18".to_string(), 11),
            ("v1_19_30".to_string(), 1),
        ]),
        "zero-bit layers by source"
    );
}

#[test]
fn block_and_liquid_layers_never_carry_the_inherit_header() {
    let mut records_with_inherit = 0u64;
    for_each_subchunk_record(|_, value| {
        if layer_headers(value).contains(&0x7f) {
            records_with_inherit += 1;
        }
    });

    assert_eq!(
        records_with_inherit, 0,
        "records with a 0x7f inherit header"
    );
}

/// How many records per padded width (3, 5, 6) the test round-trips: a handful is enough to
/// check the unpackers against real data without decoding thousands of records.
const PADDED_WIDTH_SAMPLE_CAP: u64 = 3;

#[test]
fn padded_width_layers_occur_and_a_sample_round_trips_to_an_equal_value() {
    let mut occurrences = BTreeMap::<u8, u64>::new();
    let mut round_tripped = BTreeMap::<u8, u64>::new();
    for_each_subchunk_record(|source, value| {
        for bits in layer_headers(value) {
            if !matches!(bits, 3 | 5 | 6) {
                continue;
            }
            *occurrences.entry(bits).or_insert(0) += 1;
            let count = round_tripped.entry(bits).or_insert(0);
            if *count < PADDED_WIDTH_SAMPLE_CAP {
                round_trips_to_an_equal_value::<Greedy>(source, value, bits);
                round_trips_to_an_equal_value::<Lazy>(source, value, bits);
                *count += 1;
            }
        }
    });

    for bits in [3u8, 5, 6] {
        assert!(
            occurrences.get(&bits).copied().unwrap_or(0) > 0,
            "expected at least one real layer at {bits} bits"
        );
        assert_eq!(
            round_tripped.get(&bits).copied().unwrap_or(0),
            PADDED_WIDTH_SAMPLE_CAP,
            "expected to round-trip a sample of real {bits}-bit records"
        );
    }
}

/// Walks one `0x2f` record's layers, in the same framing `layer_headers` uses, calling
/// `on_layer` with each data layer's bit width, the byte offset its packed index words end
/// at (where the palette-length word starts), and its palette length.
fn for_each_data_layer<F: FnMut(u8, usize, usize)>(value: &[u8], mut on_layer: F) -> Option<()> {
    let mut r = Cursor::new(value);
    let version = r.read_u8().ok()?;
    let layer_count = if version == 1 { 1 } else { r.read_u8().ok()? };
    if version == 9 {
        r.read_i8().ok()?;
    }
    for _ in 0..layer_count {
        let header = r.read_u8().ok()?;
        let bits = header >> 1;
        if bits == 0x7f {
            return Some(());
        }
        if bits == 0 {
            nbtx::from_le_bytes::<nbtx::Value>(&mut r).ok()?;
            continue;
        }
        let per_word = 32u32 / u32::from(bits);
        let word_count = 4096u32.div_ceil(per_word);
        let index_end = usize::try_from(r.position()).ok()? + (word_count as usize * 4);
        r.seek_relative(i64::from(word_count) * 4).ok()?;
        let len = r.read_u32::<byteorder::LittleEndian>().ok()?;
        for _ in 0..len {
            nbtx::from_le_bytes::<nbtx::Value>(&mut r).ok()?;
        }
        on_layer(bits, index_end, len as usize);
    }
    Some(())
}

#[test]
fn every_real_layer_header_is_the_minimal_width_for_its_palette_size() {
    let mut non_minimal: Vec<(String, u8, u8, usize)> = Vec::new();
    for_each_subchunk_record(|source, value| {
        for_each_data_layer(value, |bits, _index_end, palette_len| {
            let minimal = minimal_width(palette_len);
            if minimal != bits {
                non_minimal.push((source.to_string(), bits, minimal, palette_len));
            }
        });
    });

    assert!(
        non_minimal.is_empty(),
        "(source, header bits, minimal bits, palette len) of layers whose header width is not \
         minimal: {non_minimal:?}"
    );
}

/// `v1_12`'s 1,118 pre-flattening `{name, val}` records are the only ones carrying the legacy
/// palette format, and `PaletteEntry::Legacy` models it.
#[test]
fn every_subchunk_record_in_the_corpus_decodes() {
    let mut failed_by_source = BTreeMap::<String, u64>::new();
    for_each_subchunk_record(|source, value| {
        if SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(value)).is_err() {
            *failed_by_source.entry(source.to_string()).or_insert(0) += 1;
        }
    });

    assert_eq!(
        failed_by_source,
        BTreeMap::new(),
        "decode failures by source"
    );
}

/// Where a re-encoded record's first differing byte falls, relative to the layer that
/// contains it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum MismatchRegion {
    /// Inside the packed index words: padding bits the encoder cannot reproduce because it
    /// never read them (see [`padding_bits_in_a_packed_word_are_dropped_on_re_encode`]).
    PackedIndices,
    /// Inside the palette: a gap in the palette entries' field-order handling.
    Palette,
}

/// The records that do not re-encode byte-identically, keyed by `(first layer's bit width,
/// region of the first differing byte)`, then how many do, and how many decoded at all.
fn byte_identity_findings() -> (BTreeMap<(u8, MismatchRegion), u64>, u64, u64) {
    let mut not_identical = BTreeMap::new();
    let mut identical = 0u64;
    let mut decoded = 0u64;
    for_each_subchunk_record(|source, value| {
        // A first differing byte before the end of any layer's packed index words is a
        // padding mismatch; one past all of them is in a palette.
        let mut layer_index_ends = Vec::new();
        for_each_data_layer(value, |_bits, index_end, _palette_len| {
            layer_index_ends.push(index_end);
        });

        let Ok(chunk) = SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(value)) else {
            return;
        };
        decoded += 1;
        let mut out = Cursor::new(Vec::new());
        chunk
            .to_disk::<Greedy, _>(&mut out)
            .unwrap_or_else(|e| panic!("{source}: failed to re-encode a record: {e}"));
        let out = out.into_inner();
        if out == value {
            identical += 1;
            return;
        }
        let n = value.len().min(out.len());
        let first_diff = (0..n)
            .find(|&i| value[i] != out[i])
            .unwrap_or_else(|| panic!("{source}: differing lengths but no differing byte"));
        let region = if layer_index_ends.iter().any(|&end| first_diff < end) {
            MismatchRegion::PackedIndices
        } else {
            MismatchRegion::Palette
        };
        // Every mismatch found is a single-layer 3-bit record, so the first layer's header
        // buckets it.
        let bits = layer_headers(value).first().copied().unwrap_or(0);
        *not_identical.entry((bits, region)).or_insert(0) += 1;
    });
    (not_identical, identical, decoded)
}

/// Exactly 20 records, all 3-bit and all in the packed index words, fail to re-encode
/// byte-identically; every other record does. A change to that number in either direction is
/// worth noticing, and a `Palette` entry in the map would be a gap in the field-order handling.
#[test]
fn exactly_twenty_records_differ_only_in_3_bit_packed_index_padding() {
    let (not_identical, identical, decoded) = byte_identity_findings();

    assert_eq!(
        not_identical,
        BTreeMap::from([((3u8, MismatchRegion::PackedIndices), 20u64)]),
        "records that do not re-encode byte-identically, by (bits, region)"
    );
    assert_eq!(
        identical,
        decoded - 20,
        "every other record round-trips byte-identically"
    );
}

/// A 3-bit single-layer record over five legacy palette entries, `padding` placed in the two
/// spare high bits of the first packed word (a word holds `32 / 3 = 10` indices, 30 bits).
fn three_bit_record_with_padding(padding: u32) -> Vec<u8> {
    let indices: Vec<u16> = (0..4096u32)
        .map(|i| u16::try_from(i % 5).unwrap())
        .collect();
    let mut words = pack_indices(&indices, 3);
    let first = u32::from_le_bytes(words[..4].try_into().unwrap()) | (padding << 30);
    words[..4].copy_from_slice(&first.to_le_bytes());

    let mut record = vec![1, 3 << 1];
    record.extend(words);
    record.extend(5u32.to_le_bytes());
    for i in 0..5i16 {
        record.extend(legacy_entry_bytes(&format!("minecraft:e{i}"), i));
    }
    record
}

/// Widths 3, 5 and 6 leave spare high bits in every packed word. The codec never reads or
/// writes them: a record with them set decodes to the same value as one without, and
/// re-encodes with them zero, so it is not byte-identical to its source.
#[test]
fn padding_bits_in_a_packed_word_are_dropped_on_re_encode() {
    let clean = three_bit_record_with_padding(0);
    let dirty = three_bit_record_with_padding(0b11);
    assert_ne!(clean, dirty);

    let decode = |bytes: &[u8]| SubChunk::from_disk::<Greedy, _>(&mut Cursor::new(bytes)).unwrap();
    assert_eq!(decode(&dirty), decode(&clean));

    let mut out = Cursor::new(Vec::new());
    decode(&dirty).to_disk::<Greedy, _>(&mut out).unwrap();
    assert_eq!(out.into_inner(), clean);
}
