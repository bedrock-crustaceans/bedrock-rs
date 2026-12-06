//! `compression`: a structure stored as zlib data.

use bedrock_addon_family_structure::{Compression, Structure};
use nbtx::{Named, Value};

use super::common::{
    BODY, ROOT, bytes, compressed, deflate, document, fails_with_code, fixture, loads, loads_v1,
    with_structure,
};

fn outer(file: &[u8]) -> nbtx::Compound {
    let root: Named<Value> = nbtx::from_le_bytes(&mut &file[..]).unwrap();
    let Value::Compound(root) = root.value else {
        panic!("a compound");
    };
    root
}

#[test]
fn a_compressed_capture_is_read_with_its_contents() {
    let capture = fixture("capture_reimagined_iris_tower_bottom");
    let structure = loads(&capture).into_value();
    assert_eq!(structure.size, [57, 32, 57]);
    assert_eq!(
        structure.structure.block_indices.primary.len(),
        57 * 32 * 57
    );
    assert!(
        structure
            .structure
            .palette
            .contains_key(Structure::DEFAULT_PALETTE)
    );
    let mut root = outer(&capture);
    let Some(Value::ByteArray(data)) = root.get_mut(b"structure".as_slice()) else {
        panic!("structure is not a ByteArray");
    };
    data.extend_from_slice(&[1, 2, 3]);
    let padded = nbtx::to_le_bytes(&Value::Compound(root)).unwrap();
    assert_eq!(loads(&padded).into_value(), structure);
}

#[test]
fn an_edited_compressed_structure_is_written_compressed_and_reads_back_equal() {
    let mut structure = loads(&fixture("capture_reimagined_iris_tower_bottom")).into_value();
    structure.structure_world_origin = [5, -6, 7];
    let written = structure.to_bytes().unwrap();
    let root = outer(&written);
    assert_eq!(root.get(b"compression".as_slice()), Some(&Value::Int(1)));
    let Some(Value::ByteArray(data)) = root.get(b"structure".as_slice()) else {
        panic!("structure is not a ByteArray");
    };
    assert_eq!(data[0], 0x78, "a zlib header");
    assert_eq!(loads(&written).into_value(), structure);
}

#[test]
fn a_compression_value_other_than_0_and_1_is_refused() {
    for value in [2, -1] {
        let file = with_structure(
            Some(Value::Int(value)),
            Some(Value::Compound(nbtx::Compound::new())),
        );
        fails_with_code(&file, "structure/unsupported_compression");
    }
}

#[test]
fn a_compression_of_another_type_is_refused() {
    let file = with_structure(
        Some(Value::String("1".into())),
        Some(Value::Compound(nbtx::Compound::new())),
    );
    fails_with_code(&file, "structure/compression_not_an_integer");
}

#[test]
fn a_structure_tag_of_the_wrong_kind_for_its_compression_is_refused() {
    let compound = || Value::Compound(nbtx::Compound::new());
    let byte_array = || Value::ByteArray(vec![1]);
    let cases = [
        (Some(1), Some(compound()), "structure/invalid_zlib"),
        (
            Some(1),
            Some(Value::ByteArray(Vec::new())),
            "structure/invalid_zlib",
        ),
        (Some(1), None, "structure/invalid_zlib"),
        (Some(0), Some(byte_array()), "structure/required"),
        (None, Some(byte_array()), "structure/required"),
    ];
    for (compression, structure, code) in cases {
        let file = with_structure(compression.map(Value::Int), structure);
        fails_with_code(&file, code);
    }
}

#[test]
fn bytes_that_do_not_inflate_are_refused() {
    let mut truncated = deflate(&[7; 4096]);
    truncated.truncate(truncated.len() / 2);
    for data in [vec![1, 2, 3], truncated] {
        let file = with_structure(Some(Value::Int(1)), Some(Value::ByteArray(data)));
        fails_with_code(&file, "structure/invalid_zlib");
    }
}

#[test]
fn inflated_data_that_is_not_one_nbt_compound_is_refused() {
    let named = |value| nbtx::to_le_bytes(&Named::new("", value)).unwrap();
    let mut trailing = named(Value::Compound(nbtx::Compound::new()));
    trailing.push(0);
    for inner in [vec![0xff; 16], named(Value::Int(3)), trailing] {
        let file = with_structure(Some(Value::Int(1)), Some(Value::ByteArray(deflate(&inner))));
        fails_with_code(&file, "structure/invalid_zlib_nbt");
    }
}

#[test]
fn data_that_inflates_past_the_cap_is_refused() {
    use std::io::Write;
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    let zeros = vec![0_u8; 1 << 20];
    for _ in 0..=(Structure::MAX_INFLATED_BYTES >> 20) {
        encoder.write_all(&zeros).unwrap();
    }
    let file = with_structure(
        Some(Value::Int(1)),
        Some(Value::ByteArray(encoder.finish().unwrap())),
    );
    fails_with_code(&file, "structure/inflated_too_large");
}

#[test]
fn a_format_1_compressed_structure_is_read_as_format_1_and_upgraded_compressed() {
    let input = compressed(&document(ROOT, BODY));
    let old = loads_v1(&input);
    assert_eq!(old.to_bytes().unwrap(), input);
    let upgraded = loads(&input).into_value();
    assert_eq!(upgraded.structure.block_indices.primary, [0]);
    let written = upgraded.to_bytes().unwrap();
    assert_eq!(
        outer(&written).get(b"compression".as_slice()),
        Some(&Value::Int(1))
    );
    assert_eq!(loads(&written).into_value(), upgraded);
}

#[test]
fn an_explicit_compression_of_0_reads_the_plain_structure_and_is_written_back() {
    let input = bytes(&format!(
        "{{compression: 0, format_version: 1, {ROOT}, structure: {{{BODY}}}}}"
    ));
    assert_eq!(loads_v1(&input).to_bytes().unwrap(), input);
}

#[test]
fn a_structure_built_in_code_can_be_written_compressed() {
    let built = Structure::new([1, 1, 1]).with_compression(Compression::Zlib);
    let written = built.to_bytes().unwrap();
    assert_eq!(
        outer(&written).get(b"compression".as_slice()),
        Some(&Value::Int(1))
    );
    let read = loads(&written).into_value();
    assert_eq!(read, built);
    assert_eq!(read.compression(), Compression::Zlib);
}
