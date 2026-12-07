//! The 1.20.80 slice (`[1.20.80, 1.26.70)`): the members of [`crate::ParticleEffect`], read
//! strictly. The game's newest slice reads the same JSON; its step from this one copies every
//! value and changes none.

/// A particle effect of the 1.20.80 format (also 1.20.81-1.26.69): [`crate::ParticleEffect`]'s
/// members.
pub type ParticleEffect = crate::ModernParticle<crate::slice::V1_20_80>;
