use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Goal {
    #[json(default = 1)]
    priority: Option<i32>,
    #[json(default)]
    speed: Option<f32>,
}

fn main() {}
