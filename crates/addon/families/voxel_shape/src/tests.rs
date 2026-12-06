//! Unit tests of the crate-private parts: the chain and the vanilla texts.

use super::FLOOR;
use super::VoxelShapeFamily;
use super::validate::extent_too_wide;
use bedrock_addon_core::version::FormatVersion;
use bedrock_addon_core::versioning::{
    EnvelopeCheck, Family, MissingVersion, RangeModel, VersionChain, check_chain,
};

#[test]
fn the_chain_is_one_struct_from_1_21_110_to_the_engine() {
    assert_eq!(check_chain::<VoxelShapeFamily>(), Ok(()));
    assert_eq!(FLOOR, FormatVersion::new(1, 21, 110));
    assert_eq!(
        <<VoxelShapeFamily as Family>::History as VersionChain<VoxelShapeFamily>>::VERSIONS,
        [FLOOR]
    );
    let has_beta =
        <<VoxelShapeFamily as Family>::History as VersionChain<VoxelShapeFamily>>::HAS_BETA;
    assert!(!has_beta);
    assert_eq!(VoxelShapeFamily::FLOOR, FLOOR);
    assert_eq!(VoxelShapeFamily::RANGE_MODEL, RangeModel::ClosedToEngine);
    assert_eq!(VoxelShapeFamily::PAYLOAD_KEY, "minecraft:voxel_shape");
    assert!(matches!(
        VoxelShapeFamily::ENVELOPE.missing,
        MissingVersion::Reject { .. }
    ));
    assert_eq!(VoxelShapeFamily::ENVELOPE.check, EnvelopeCheck::From(FLOOR));
}

#[test]
fn an_extent_is_printed_with_six_significant_digits() {
    let printed = |extent: f32| {
        let text = extent_too_wide("a", "x", extent).to_string();
        let (_, rest) = text.split_once(" is ").unwrap();
        rest.split_once(" pixels").unwrap().0.to_owned()
    };
    assert_eq!(printed(32.0), "32");
    assert_eq!(printed(40.0), "40");
    assert_eq!(printed(30.5), "30.5");
    assert_eq!(printed(30.25), "30.25");
    assert_eq!(printed(30.000_1), "30.0001");
    assert_eq!(printed(30.000_04), "30");
    assert_eq!(printed(43.999_96), "44");
    assert_eq!(printed(31.415_927), "31.4159");
}
