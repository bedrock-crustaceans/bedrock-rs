//! The subpacks and their memory tiers.

use bedrock_addon_manifest::MemoryTier;

#[test]
fn the_memory_tiers_are_0_to_5() {
    let tiers: Vec<Option<u8>> = (0..=6)
        .map(|n| MemoryTier::from_number(n).map(MemoryTier::number))
        .collect();
    assert_eq!(
        tiers,
        [Some(0), Some(1), Some(2), Some(3), Some(4), Some(5), None]
    );
    assert_eq!(MemoryTier::from_number(255), None);
}
