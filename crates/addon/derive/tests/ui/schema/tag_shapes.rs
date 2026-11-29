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
#[json(tag = "type", content = "value")]
#[repr(u8)]
enum Adjacent {
    One(Inner),
}

#[derive(Schema)]
#[json(tag = "type")]
#[repr(u8)]
enum Internal {
    One(#[json(read_with = inner)] Inner),
}

fn main() {}
