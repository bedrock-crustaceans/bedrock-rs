use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[schema(unknown = "kept")]
struct Loose {
    #[schema(unknown = "drop")]
    a: Option<i32>,
}

fn main() {}
