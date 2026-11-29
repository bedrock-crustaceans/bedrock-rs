use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
#[json(unknown = "kept")]
struct Loose {
    #[json(unknown = "drop")]
    a: Option<i32>,
}

fn main() {}
