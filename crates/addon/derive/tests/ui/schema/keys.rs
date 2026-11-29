use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::{KeyPattern, Keys, Schema};
use indexmap::IndexMap;

const NAMES: Keys = Keys::new(KeyPattern::IDENTIFIER);

fn names(_: &Node<'_>, _: &mut Read<'_>) -> Option<IndexMap<String, u8>> {
    None
}

#[derive(Schema)]
struct Bad {
    #[json(keys = NAMES)]
    a: Vec<u8>,
    #[json(keys = NAMES, read_with = names)]
    b: IndexMap<String, u8>,
}

fn main() {}
