use bedrock_addon_json::UnknownMembers;
use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::Schema;

fn level(_: &Node<'_>, _: &mut Read<'_>) -> Option<u8> {
    None
}

#[derive(Schema)]
struct Inner {
    v: Option<u8>,
}

#[derive(Schema)]
struct Reads {
    #[schema(flatten, read_with = level)]
    inner: Inner,
    #[schema(read_with = level)]
    extra: UnknownMembers,
    #[schema(read_with = level, read_with = level)]
    twice: u8,
}

fn main() {}
