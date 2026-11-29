use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Range {
    #[json(min = "zero")]
    a: f32,
    #[json(min = a + 1.0)]
    b: f32,
    #[json(max = c)]
    c: f32,
    #[json(below = missing)]
    d: f32,
    #[json(min = 0.0, above = 1.0)]
    e: f32,
    #[json(max = 1.0, max = 2.0)]
    f: f32,
}

fn main() {}
