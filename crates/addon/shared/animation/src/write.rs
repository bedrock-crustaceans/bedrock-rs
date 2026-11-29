//! The path an animation file is written at.

use bedrock_addon_core::pack_identity::PackPath;

/// `<directory>/<first key without its prefix>.json`.
pub fn file_path(directory: &str, prefix: &str, first: Option<&String>) -> PackPath {
    let name = first.map_or("unnamed", |key| {
        key.get(..prefix.len())
            .filter(|head| head.eq_ignore_ascii_case(prefix))
            .map_or(key.as_str(), |_| &key[prefix.len()..])
    });
    PackPath::new(&format!("{directory}/{name}.json"))
        .unwrap_or_else(|_| PackPath::from_static("animations/unnamed.json"))
}
