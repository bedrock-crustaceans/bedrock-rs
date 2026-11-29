use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[json(tag_with = name_of)]
struct Plain {
    n: u8,
}

#[derive(Schema)]
#[json(tag_with = name_of)]
#[repr(u8)]
enum External {
    A(u8),
    B,
}

fn main() {}
