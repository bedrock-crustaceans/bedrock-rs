//! `0x2b` (paletted 3D biomes) decode/encode against the version-diverse imported fixtures,
//! mirroring `data_2d` for `0x2d`. Written directly against `Biomes3d` and the raw records, not
//! the level layer, so it stays a check of the format decode itself.

use crate::common as support;

use std::collections::BTreeMap;
use std::io::Cursor;

use byteorder::{LittleEndian, ReadBytesExt};

use bedrock_level::Greedy;
use bedrock_level::biome::Biomes3d;
use bedrock_level::greedy::GreedyArray;
use bedrock_level::key::KeyVariant;

/// The fixtures that carry `0x2b` records.
fn biomes_3d_fixtures() -> Vec<support::Fixture> {
    support::fixtures()
        .into_iter()
        .filter(|f| f.capabilities.biomes_3d)
        .collect()
}

/// Every `0x2b` record in every `biomes_3d` fixture decodes and re-encodes to the exact original
/// bytes -- checked first as byte identity, and where that fails, as the weaker guarantee that
/// re-decoding the re-encoded bytes gives the `Biomes3d` the original bytes decoded to
/// (`Biomes3d` derives `PartialEq`).
///
/// The fallback exists because a paletted fragment's packed 32-bit words carry unused high bits
/// in their final, partially filled word at widths that do not divide 32 (3/5/6), and the game
/// does not always write them as zero: the same finding as
/// `subchunk::bit_layers::exactly_twenty_records_differ_only_in_3_bit_packed_index_padding` for block layers.
/// Byte identity belongs to the raw layer (`ChunkRecords` passes the bytes through unmodified),
/// not to `Biomes3d`, whose contract is semantic fidelity.
///
/// Decode-equal alone could not tell "only the padding bits differ" from any other
/// decode-invisible byte difference. `every_real_biome_header_sets_the_low_bit` rules out the one
/// other decode-invisible bit this format has (the storage header's low bit, discarded by
/// `BitArray::from_disk`), and a genuine corruption still fails here because it changes the
/// decoded palette or index values.
#[test]
fn decodes_and_round_trips_every_record() {
    let fixtures = biomes_3d_fixtures();
    assert!(
        fixtures.len() >= 2,
        "expected at least two biomes_3d fixtures, found {}",
        fixtures.len()
    );

    let mut byte_identical: BTreeMap<String, usize> = BTreeMap::new();
    let mut decode_equal_only: BTreeMap<String, usize> = BTreeMap::new();

    for fixture in &fixtures {
        let (_tmp, db) = fixture.open();

        for (record, bytes) in support::scan_values(&db, KeyVariant::Biome3d)
            .into_iter()
            .enumerate()
        {
            let mut reader = Cursor::new(bytes.as_slice());
            let decoded = Biomes3d::from_disk::<Greedy, _>(&mut reader).unwrap_or_else(|e| {
                panic!(
                    "{}: 0x2b record {record}: failed to decode: {e}",
                    fixture.name
                )
            });

            let mut writer = Cursor::new(Vec::new());
            decoded.to_disk(&mut writer).unwrap_or_else(|e| {
                panic!(
                    "{}: 0x2b record {record}: failed to re-encode: {e}",
                    fixture.name
                )
            });
            let re_encoded = writer.into_inner();

            if re_encoded == bytes {
                *byte_identical.entry(fixture.name.clone()).or_insert(0) += 1;
                continue;
            }

            let mut re_reader = Cursor::new(re_encoded.as_slice());
            let re_decoded = Biomes3d::from_disk::<Greedy, _>(&mut re_reader).unwrap_or_else(|e| {
                panic!(
                    "{}: 0x2b record {record}: re-encoded bytes failed to decode: {e}",
                    fixture.name
                )
            });
            assert_eq!(
                decoded, re_decoded,
                "{}: 0x2b record {record}: re-encoded record decodes to a different value \
                 (a genuine mismatch, not just padding bits)",
                fixture.name
            );
            *decode_equal_only.entry(fixture.name.clone()).or_insert(0) += 1;
        }
    }

    for fixture in &fixtures {
        let total_for_fixture = byte_identical.get(&fixture.name).copied().unwrap_or(0)
            + decode_equal_only.get(&fixture.name).copied().unwrap_or(0);
        assert!(
            total_for_fixture > 0,
            "{}: capability biomes_3d is set but no 0x2b records were found",
            fixture.name
        );
    }

    // Printed rather than asserted on: a record of coverage, not an invariant with a "right"
    // number.
    println!("0x2b records byte-identical per fixture: {byte_identical:?}");
    println!("0x2b records decode-equal only per fixture: {decode_equal_only:?}");
}

/// Reads one fragment header byte directly (bypassing `BitArray::from_disk`,
/// which discards the low bit via its own `>> 1` -- see `Biomes3d::to_disk`'s
/// doc comment) and then advances `reader` past the rest of that fragment
/// exactly the way `Biomes3d::from_disk` does, so a Data fragment's
/// variable-length packed words and palette are consumed correctly rather
/// than guessed at. Returns the raw header byte.
///
/// Reuses [`GreedyArray::from_disk`] (the same production word-packing code
/// [`Biomes3d::to_disk`]/`from_disk` themselves go through) for the packed
/// index array specifically so this test's notion of "how many bytes does a
/// Data fragment occupy" cannot silently drift from what the crate actually
/// implements.
fn read_fragment_header<R: AsRef<[u8]>>(
    reader: &mut Cursor<R>,
) -> bedrock_level::error::Result<u8> {
    let header = reader.read_u8()?;
    let bits = header >> 1;
    match bits {
        0x00 => {
            // Single: header already consumed, one u32 biome id follows.
            reader.read_u32::<LittleEndian>()?;
        }
        0x7f => {
            // Inherit: header only, nothing else belongs to this fragment.
        }
        bits => {
            // Data: packed words sized by `bits`, then a u32 palette length
            // and that many u32 palette entries -- identical structure to
            // `Biomes3d::from_disk`'s own `IndicesType::Data` arm.
            GreedyArray::from_disk(reader, bits)?;
            let len = reader.read_u32::<LittleEndian>()?;
            for _ in 0..len {
                reader.read_u32::<LittleEndian>()?;
            }
        }
    }
    Ok(header)
}

/// Every real biome storage header sets the low bit (see `Biomes3d::to_disk`'s doc comment). The
/// decoder never checks that bit, so this pins it as a corpus fact: a record that violates it is
/// noticed instead of silently accepted.
///
/// Walks every fragment of every record: `read_fragment_header` advances through a Data
/// fragment's packed words and palette the way production decode does. The per-kind totals over
/// the corpus are 23,845 Single, 124,386 Data and 44,245 Inherit (192,476 fragments); they are
/// printed, not asserted, so this comment goes stale if the fixtures change.
#[test]
fn every_real_biome_header_sets_the_low_bit() {
    let mut single_count = 0usize;
    let mut data_count = 0usize;
    let mut inherit_count = 0usize;

    for fixture in biomes_3d_fixtures() {
        let (_tmp, db) = fixture.open();
        for (record, bytes) in support::scan_values(&db, KeyVariant::Biome3d)
            .into_iter()
            .enumerate()
        {
            if bytes.len() < 512 {
                continue;
            }

            let mut reader = Cursor::new(&bytes[512..]);
            loop {
                let before = reader.position();
                let header = match read_fragment_header(&mut reader) {
                    Ok(header) => header,
                    Err(bedrock_level::error::Error::IoError(io))
                        if io.kind() == std::io::ErrorKind::UnexpectedEof =>
                    {
                        break; // end of the fragment array
                    }
                    Err(e) => panic!(
                        "{}: 0x2b record {record}: failed to walk a biome fragment at offset {}: {e}",
                        fixture.name,
                        512 + before
                    ),
                };
                assert_eq!(
                    header & 1,
                    1,
                    "{}: 0x2b record {record}: biome fragment header byte {header:#x} at \
                     offset {} does not set the low bit",
                    fixture.name,
                    512 + before
                );
                match header >> 1 {
                    0x00 => single_count += 1,
                    0x7f => inherit_count += 1,
                    _ => data_count += 1,
                }
            }
        }
    }

    let total = single_count + data_count + inherit_count;
    assert!(total > 0, "no biome fragment headers were checked");
    println!(
        "biome fragment headers checked: {single_count} Single, {data_count} Data, \
         {inherit_count} Inherit, {total} total"
    );
}
