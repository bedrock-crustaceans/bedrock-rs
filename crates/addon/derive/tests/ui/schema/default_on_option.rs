use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Goal {
    #[schema(default = 1)]
    priority: Option<i32>,
    #[schema(default)]
    speed: Option<f32>,
}

fn main() {}
