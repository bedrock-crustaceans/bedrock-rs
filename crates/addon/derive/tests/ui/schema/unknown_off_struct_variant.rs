use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[json(untagged)]
#[repr(u8)]
enum Arms {
    #[json(unknown = "keep")]
    Count(i32),
    #[json(unknown = "report")]
    Off,
    #[json(unknown = "keep")]
    Params { a: i32 },
}

fn main() {}
