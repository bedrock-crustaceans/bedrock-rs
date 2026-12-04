//! The pack the skin stack test opens: a format-2 manifest with one module and in-memory files.

use bedrock_addon::pack::{OpenOptions, Pack};
use bedrock_addon::storage::PackPath;

/// A format-2 manifest of a pack whose only module has the type `module`.
pub fn manifest(module: &str) -> String {
    format!(
        r#"{{"format_version": 2, "header": {{"name": "pack", "description": "", "uuid": "{}", "version": [1, 0, 0], "min_engine_version": [1, 21, 0]}}, "modules": [{{"type": "{module}", "uuid": "{}", "version": [1, 0, 0]}}]}}"#,
        uuid::Uuid::from_u128(1),
        uuid::Uuid::from_u128(2)
    )
}

/// A pack of module type `module` holding `files`.
pub fn pack_with(module: &str, files: &[(&str, &[u8])]) -> Pack {
    let mut all: Vec<(PackPath, bytes::Bytes)> = vec![(
        PackPath::from_static("manifest.json"),
        bytes::Bytes::from(manifest(module)),
    )];
    all.extend(files.iter().map(|(path, bytes)| {
        (
            PackPath::new(path).unwrap(),
            bytes::Bytes::from(bytes.to_vec()),
        )
    }));
    Pack::from_files(all, &OpenOptions::default()).expect("the pack opens")
}
