use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[schema(tag = "type", string_only, unknown = "keep")]
#[repr(u8)]
enum Internal {
    Count(u8),
    #[schema(min = 0)]
    Pair { a: u8 },
    #[schema(unknown = "keep")]
    Bare,
}

#[derive(Schema)]
#[repr(u8)]
enum External {
    Both(u8, u8),
    One(u8),
}

fn main() {}
