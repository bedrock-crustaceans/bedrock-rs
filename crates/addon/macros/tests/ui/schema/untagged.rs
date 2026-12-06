use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[schema(untagged, string_only, unknown = "keep")]
#[repr(u8)]
enum Arms {
    Pair(i32, i32),
    #[schema(min = 0)]
    Count(i32),
    #[schema(unknown = "kept")]
    Params { a: i32 },
}

#[derive(Schema)]
#[schema(order = "declared")]
#[repr(u8)]
enum Slot {
    Head,
}

#[derive(Schema)]
#[schema(order = "game")]
struct Ordered {
    a: i32,
}

fn main() {}
