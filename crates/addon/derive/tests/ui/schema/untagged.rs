use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[json(untagged, string_only, unknown = "keep")]
#[repr(u8)]
enum Arms {
    Pair(i32, i32),
    #[json(min = 0)]
    Count(i32),
    #[json(unknown = "kept")]
    Params { a: i32 },
}

#[derive(Schema)]
#[json(order = "declared")]
#[repr(u8)]
enum Slot {
    Head,
}

#[derive(Schema)]
#[json(order = "game")]
struct Ordered {
    a: i32,
}

fn main() {}
