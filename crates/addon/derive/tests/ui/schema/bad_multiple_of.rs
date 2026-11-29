use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Steps {
    #[json(multiple_of = 0)]
    a: i32,
    #[json(multiple_of = -16)]
    b: i32,
    #[json(multiple_of = "16")]
    c: i32,
    #[json(multiple_of = a)]
    d: i32,
    #[json(multiple_of = 16, multiple_of = 32)]
    e: i32,
}

fn main() {}
