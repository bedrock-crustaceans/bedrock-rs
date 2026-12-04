//! What the structure stack tests share: the family's fixture files and `.mcstructure` bytes
//! built from SNBT.

/// The fixture directory of the structure family, which the family's crate owns.
pub fn dir() -> String {
    bedrock_addon_test_support::fixture::of("families/structure")
        .to_string_lossy()
        .into_owned()
}

/// A file's bytes under the fixture directory.
pub fn read(name: &str) -> Vec<u8> {
    let path = format!("{}/{name}", dir());
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The NBT tree of an SNBT text (lines starting with `//` are comments).
pub fn tree(snbt: &str) -> nbtx::Value {
    let text: String = snbt
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    nbtx::from_string::<nbtx::Value>(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// Little-endian NBT bytes of an SNBT text, with an empty root name: what `/structure save`
/// writes.
pub fn bytes(snbt: &str) -> Vec<u8> {
    nbtx::to_le_bytes(&tree(snbt)).expect("encodes")
}

/// The `.mcstructure` bytes of fixture `name`: the capture `<name>.mcstructure` if there is
/// one, else `<name>.snbt` encoded.
pub fn fixture(name: &str) -> Vec<u8> {
    let capture = format!("{}/{name}.mcstructure", dir());
    if std::path::Path::new(&capture).exists() {
        return read(&format!("{name}.mcstructure"));
    }
    bytes(&String::from_utf8(read(&format!("{name}.snbt"))).unwrap())
}

/// A valid `structure` compound: one stone block in the `default` palette.
pub const BODY: &str = r#"block_indices: [[0], [-1]], entities: [], palette: {default: {block_palette: [{name: "minecraft:stone"}], block_position_data: {}}}"#;
