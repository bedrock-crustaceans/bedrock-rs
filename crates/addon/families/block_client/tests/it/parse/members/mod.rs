//! The six members of an entry, each read on its own, and the members the client never reads.

mod ambient_occlusion;
mod blockshape;
mod isotropic;
mod sound;
mod textures;
mod unread;

use crate::common::{Found, Loaded, file, load_one};

/// The block `obsidian` of a file whose one entry is `obsidian: {members}`, and the findings.
fn obsidian(members: &str) -> (Loaded, Vec<Found>) {
    let loaded = load_one(&file(&format!(r#""obsidian": {{{members}}}"#)));
    let found = loaded.found();
    (loaded, found)
}
