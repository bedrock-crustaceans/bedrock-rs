//! Texture sets (`TextureSet`): one pack's set files read through the family's own loader, their
//! versions and upgrade, their findings and their write-back.

mod common;
mod parse;
mod rules;
mod upgrade;
mod versions;
mod write;
