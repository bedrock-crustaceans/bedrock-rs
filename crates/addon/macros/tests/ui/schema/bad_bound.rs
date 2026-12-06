use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Range {
    #[schema(min = "zero")]
    a: f32,
    #[schema(min = a + 1.0)]
    b: f32,
    #[schema(max = c)]
    c: f32,
    #[schema(below = missing)]
    d: f32,
    #[schema(min = 0.0, above = 1.0)]
    e: f32,
    #[schema(max = 1.0, max = 2.0)]
    f: f32,
}

fn main() {}
