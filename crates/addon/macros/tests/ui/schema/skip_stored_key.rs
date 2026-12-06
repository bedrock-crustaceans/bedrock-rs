use bedrock_addon_core::schema::Schema;

// A `skip` field is not read, so the reader never reads its stored keys either.
#[derive(Schema)]
struct Skipped {
    #[schema(skip, since_format = "1.21.60")]
    a: Option<i32>,
    #[schema(skip, since_engine = "1.20.0")]
    b: Option<i32>,
    #[schema(skip, unknown = "keep")]
    c: Option<i32>,
}

fn main() {}
