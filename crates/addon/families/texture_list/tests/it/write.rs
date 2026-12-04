//! Writing a list back.

use bedrock_addon_core::document::{Content, Placed};
use bedrock_addon_core::load::LoadContext;
use bedrock_addon_core::pack_identity::PackPath;
use bedrock_addon_family_texture_list::TextureList;

use super::common::{FILE, fixture_file, read};

#[test]
fn a_list_is_written_as_an_array_of_its_entries() {
    let bytes = fixture_file("sample_list", FILE);
    let path = PackPath::new(FILE).unwrap();
    let parse = |bytes: &[u8]| {
        TextureList::parse(&path, bytes, &LoadContext::detached())
            .unwrap()
            .into_value()
    };
    let first = parse(&bytes);
    let written = first.to_json().unwrap();
    // The sample ends without a newline; the rest is byte for byte.
    assert_eq!(written.trim_end().as_bytes(), bytes.trim_ascii_end());
    assert_eq!(parse(written.as_bytes()), first);
}

#[test]
fn a_list_is_placed_at_its_one_path() {
    let (list, _) = read(b"[]");
    assert_eq!(list.default_path().as_str(), FILE);
}
