use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Radius {
    #[schema(default = 2.0, min = 0)]
    radius: f32,
}

fn main() {}
