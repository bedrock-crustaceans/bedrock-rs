use bedrock_addon_core::schema::Schema;

// A key of `#[schema(..)]` is its name alone: one written with a path (the `schema::` of the old
// spelling, or a longer one) is refused at the key, not dropped in silence.
#[derive(Schema)]
struct Pathed {
    #[schema(schema::min = 1)]
    a: i32,
    #[schema(min = 1)]
    plain: i32,
}

#[derive(Schema)]
#[schema(bedrock_addon_core::schema::molang = bedrock_addon_core::molang::NONE)]
struct Qualified {
    b: Option<i32>,
}

fn main() {}
