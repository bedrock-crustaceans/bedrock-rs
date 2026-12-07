//! The 1.26.50 format (`v1_26_50::ItemDocument`): the members of [`crate::Item`], whose
//! `minecraft:projectile` reads an absent `minimum_critical_power` as 0.0 (every shot can be
//! critical). The step to 1.26.70 writes that 0.0 out, for the newest format reads the member
//! left out as -1.0 (no critical hits).

/// An item document of the 1.26.50 format (also 1.26.51–1.26.69): [`crate::Item`]'s members.
pub type Item = crate::ModernItem<{ super::pack(1, 26, 50) }>;
