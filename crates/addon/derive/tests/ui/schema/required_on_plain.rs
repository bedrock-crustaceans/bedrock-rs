use bedrock_addon_core::schema::Schema;

#[derive(Schema)]
struct Boss {
    #[json(required)]
    hud_range: i32,
}

fn main() {}
