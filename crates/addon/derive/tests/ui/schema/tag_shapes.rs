use bedrock_addon_core::read::{Node, Read};
use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Inner {
    v: Option<u8>,
}

fn inner(_: &Node<'_>, _: &mut Read<'_>) -> Option<Inner> {
    None
}

#[derive(Schema)]
#[schema(tag = "type", content = "value")]
#[repr(u8)]
enum Adjacent {
    One(Inner),
}

#[derive(Schema)]
#[schema(tag = "type")]
#[repr(u8)]
enum Internal {
    One(#[schema(read_with = inner)] Inner),
}

fn main() {}
