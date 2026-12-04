use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[schema(untagged)]
#[repr(u8)]
enum Arms {
    #[schema(unknown = "keep")]
    Count(i32),
    #[schema(unknown = "report")]
    Off,
    #[schema(unknown = "keep")]
    Params { a: i32 },
}

fn main() {}
