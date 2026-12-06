use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Steps {
    #[schema(multiple_of = 0)]
    a: i32,
    #[schema(multiple_of = -16)]
    b: i32,
    #[schema(multiple_of = "16")]
    c: i32,
    #[schema(multiple_of = a)]
    d: i32,
    #[schema(multiple_of = 16, multiple_of = 32)]
    e: i32,
}

fn main() {}
