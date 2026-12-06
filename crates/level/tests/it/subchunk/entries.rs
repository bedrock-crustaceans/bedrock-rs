//! Palette entries as the NBT bytes a `0x2f` record carries, shared by the tests that build
//! records by hand.

/// A pre-flattening `{name, val}` palette entry's NBT bytes.
pub fn legacy_entry_bytes(name: &str, val: i16) -> Vec<u8> {
    let c = nbtx::Compound::from_iter([
        ("name".into(), nbtx::Value::String(name.into())),
        ("val".into(), nbtx::Value::Short(val)),
    ]);
    nbtx::to_le_bytes(&nbtx::Value::Compound(c)).unwrap()
}
