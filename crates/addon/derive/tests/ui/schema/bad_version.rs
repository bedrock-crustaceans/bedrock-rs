use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Gated {
    #[schema(since_format = "1.21")]
    a: Option<i32>,
    #[schema(since_engine = "1.+2.0")]
    b: Option<i32>,
    #[schema(since_format = SINCE)]
    c: Option<i32>,
}

const SINCE: &str = "1.21.60";

fn main() {}
